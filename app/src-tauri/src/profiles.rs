mod backups;
mod catalog;
pub use backups::Backup;

use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use yp_formats::native::{EXTENSION, from_toml, to_toml};
use yp_model::mapping::Mapping;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInfo {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub placement: catalog::Placement,
}

pub struct Store {
    dir: PathBuf,
}

fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let s = s
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if s.is_empty() { "profil".into() } else { s }
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn default_dir() -> PathBuf {
        crate::portable::dir().join("profiles")
    }

    fn path(&self, id: &str) -> Result<PathBuf, String> {
        if id.trim().is_empty() || id.contains(':') || id.contains(['/', '\\', '.']) {
            return Err(format!("Ungültige Profil-ID {id:?}"));
        }
        Ok(self.dir.join(format!("{id}.{EXTENSION}")))
    }

    pub fn list(&self) -> Vec<ProfileInfo> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut catalog = self.placements().unwrap_or_default();
        let mut list: Vec<ProfileInfo> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == EXTENSION))
            .filter_map(|p| {
                let id = p.file_stem()?.to_str()?.to_owned();
                let (m, _) = from_toml(&fs::read_to_string(&p).ok()?).ok()?;
                Some(ProfileInfo {
                    placement: catalog.remove(&id).unwrap_or_default(),
                    id,
                    name: m.name,
                })
            })
            .collect();
        list.sort_by_key(|p| p.name.to_lowercase());
        list
    }

    pub fn load(&self, id: &str) -> Result<(Mapping, Vec<String>), String> {
        let text = fs::read_to_string(self.path(id)?).map_err(|e| e.to_string())?;
        from_toml(&text).map_err(|e| e.to_string())
    }

    pub fn save(&self, id: &str, mapping: &Mapping) -> Result<(), String> {
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.path(id)?;
        let tmp = path.with_extension("tmp");
        let text = to_toml(mapping);
        fs::write(&tmp, &text).map_err(|e| e.to_string())?;
        let result = self.protect(id, Some(text.as_bytes()), || fs::rename(&tmp, &path));
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }

    pub fn create(&self, mapping: &Mapping) -> Result<String, String> {
        let base = slug(&mapping.name);
        let id = (1..)
            .map(|n| {
                if n == 1 {
                    base.clone()
                } else {
                    format!("{base}-{n}")
                }
            })
            .find(|id| self.path(id).is_ok_and(|p| !p.exists()) && !self.archive(id).exists())
            .unwrap_or(base);
        self.save(&id, mapping)?;
        Ok(id)
    }

    pub fn xpadder_original(&self, id: &str) -> Result<PathBuf, String> {
        self.path(id)?;
        Ok(self.archive(id).join("original.xpadderprofile"))
    }

    pub fn import_xpadder(&self, mapping: &Mapping, bytes: &[u8]) -> Result<String, String> {
        use std::io::Write;
        let id = self.create(mapping)?;
        let dir = self.archive(&id);
        let source = self.xpadder_original(&id)?;
        let result = fs::create_dir_all(self.dir().join(".backups"))
            .and_then(|_| fs::create_dir(&dir))
            .and_then(|_| {
                let mut file = fs::File::create_new(&source)?;
                let result = file.write_all(bytes).and_then(|_| file.sync_all());
                drop(file);
                if result.is_err() {
                    let _ = fs::remove_file(&source);
                }
                result
            });
        if let Err(e) = result {
            let _ = fs::remove_file(self.path(&id)?);
            return Err(e.to_string());
        }
        Ok(id)
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let path = self.path(id)?;
        self.protect(id, None, || fs::remove_file(path))
    }

    pub fn dir(&self) -> &std::path::Path {
        &self.dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("ypadder-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Store::new(dir)
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Elden Ring"), "elden-ring");
        assert_eq!(slug("  Für Spiele!! "), "für-spiele");
        assert_eq!(slug("..."), "profil");
    }

    #[test]
    fn create_list_load_delete() {
        let store = temp_store("crud");
        let m = Mapping {
            name: "Elden Ring".into(),
            ..Mapping::default()
        };
        let a = store.create(&m).unwrap();
        let b = store.create(&m).unwrap();
        assert_eq!((a.as_str(), b.as_str()), ("elden-ring", "elden-ring-2"));
        assert_eq!(store.list().len(), 2);
        assert_eq!(store.load(&a).unwrap().0.name, "Elden Ring");
        store.delete(&b).unwrap();
        assert_eq!(store.list().len(), 1);
        assert!(store.load("../x").is_err());
        let _ = fs::remove_dir_all(store.dir());
    }
}
