use super::*;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};
use yp_model::{i18n::tr, trf};

const RETAIN: usize = 30;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub id: String,
    pub stamp: u64,
    pub name: Option<String>,
    bindings: usize,
    layers: usize,
    macros: usize,
}

fn stamps(dir: &std::path::Path) -> io::Result<Vec<u64>> {
    let mut list = Vec::new();
    for item in fs::read_dir(dir)? {
        let entry = item?;
        if entry.file_type()?.is_file()
            && let Some(s) = entry
                .file_name()
                .to_str()
                .and_then(|s| s.strip_suffix(".toml"))
            && let Ok(n) = s.parse::<u64>()
            && s == n.to_string()
            && n < 8_640_000_000_000_000
        {
            list.push(n);
        }
    }
    list.sort_unstable_by(|a, b| b.cmp(a));
    Ok(list)
}

fn backup_error(e: io::Error) -> String {
    trf!(
        "Profil konnte nicht gesichert werden. {e}",
        "Could not back up profile. {e}"
    )
}

impl Store {
    fn root(&self) -> PathBuf {
        self.dir().join(".backups")
    }

    pub(super) fn archive(&self, id: &str) -> PathBuf {
        self.root().join(id)
    }

    pub(super) fn protect(
        &self,
        id: &str,
        replacement: Option<&[u8]>,
        commit: impl FnOnce() -> io::Result<()>,
    ) -> Result<(), String> {
        let source = self.path(id)?;
        let bytes = match fs::read(&source) {
            Ok(raw) => raw,
            Err(e) if e.kind() == io::ErrorKind::NotFound && replacement.is_some() => {
                return commit().map_err(|e| e.to_string());
            }
            Err(e) => return Err(backup_error(e)),
        };
        if replacement == Some(bytes.as_slice()) {
            return commit().map_err(|e| e.to_string());
        }
        let dir = self.archive(id);
        fs::create_dir_all(&dir).map_err(backup_error)?;
        let previous = stamps(&dir).map_err(backup_error)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let stamp = now.max(previous.first().copied().unwrap_or_default() + 1);
        let path = dir.join(format!("{stamp}.toml"));
        let mut file = fs::File::create_new(&path).map_err(backup_error)?;
        let saved = file.write_all(&bytes).and_then(|_| file.sync_all());
        drop(file);
        if let Err(e) = saved {
            let _ = fs::remove_file(&path);
            return Err(backup_error(e));
        }
        if let Err(e) = commit() {
            let _ = fs::remove_file(&path);
            return Err(e.to_string());
        }
        for old in previous.iter().skip(RETAIN - 1) {
            let _ = fs::remove_file(dir.join(format!("{old}.toml")));
        }
        Ok(())
    }

    pub fn backup(&self, id: &str, stamp: u64) -> Result<Mapping, String> {
        self.path(id)?;
        let file = self.archive(id).join(format!("{stamp}.toml"));
        let raw = fs::read_to_string(file).map_err(backup_error)?;
        let (mapping, warnings) = from_toml(&raw).map_err(|e| e.to_string())?;
        if !warnings.is_empty() {
            return Err(tr(
                "Sicherung enthält ungültige Einträge",
                "Backup contains invalid entries",
            )
            .into());
        }
        Ok(mapping)
    }

    pub fn backups(&self) -> Result<Vec<Backup>, String> {
        let entries = match fs::read_dir(self.root()) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(backup_error(e)),
        };
        let mut list = Vec::new();
        for entry in entries {
            let entry = entry.map_err(backup_error)?;
            let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !entry.file_type().map_err(backup_error)?.is_dir() || self.path(&id).is_err() {
                continue;
            }
            for stamp in stamps(&entry.path()).map_err(backup_error)? {
                let profile = self.backup(&id, stamp).ok();
                list.push(Backup {
                    id: id.clone(),
                    stamp,
                    name: profile.as_ref().map(|m| m.name.clone()),
                    bindings: profile.as_ref().map_or(0, |m| m.bindings.len()),
                    layers: profile.as_ref().map_or(0, |m| m.layers.len()),
                    macros: profile.as_ref().map_or(0, |m| m.macros.len()),
                });
            }
        }
        list.sort_unstable_by_key(|b| std::cmp::Reverse(b.stamp));
        Ok(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_survives_restart_deletion_and_name_reuse() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().to_owned());
        let mut m = Mapping {
            name: "One".into(),
            ..Default::default()
        };
        let id = store.create(&m).unwrap();
        store.save(&id, &m).unwrap();
        assert!(store.backups().unwrap().is_empty());
        for i in 1..=35 {
            m.name = format!("Name {i}");
            store.save(&id, &m).unwrap();
        }
        store.delete(&id).unwrap();
        let reopened = Store::new(tmp.path().to_owned());
        let history = reopened.backups().unwrap();
        assert_eq!(history.len(), RETAIN);
        assert_eq!(history[0].name.as_deref(), Some("Name 35"));
        assert_eq!(history[29].name.as_deref(), Some("Name 6"));
        assert_eq!(reopened.backup(&id, history[0].stamp).unwrap(), m);
        assert!(reopened.list().is_empty());
        m.name = "One".into();
        assert_ne!(reopened.create(&m).unwrap(), id);
        for id in ["..", "../escape", r"..\folder", "C:", ""] {
            assert!(reopened.backup(id, history[0].stamp).is_err());
        }
    }

    #[test]
    fn failed_backup_protects_original_and_failed_commit_does_not_rotate() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().to_owned());
        let initial = Mapping::default();
        let id = store.create(&initial).unwrap();
        let error = store.protect(&id, None, || Err(io::Error::other("blocked")));
        assert!(error.is_err());
        assert!(store.backups().unwrap().is_empty());
        fs::remove_dir(store.archive(&id)).unwrap();
        fs::write(store.archive(&id), "busy").unwrap();
        let mut next = initial.clone();
        next.name = "Changed".into();
        assert!(store.save(&id, &next).is_err());
        assert!(store.delete(&id).is_err());
        assert_eq!(store.load(&id).unwrap().0, initial);
    }
}
