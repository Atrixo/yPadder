use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Mutex;
use yp_model::i18n::tr;

static WRITE: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    pub folder: String,
    pub favorite: bool,
}

impl Store {
    pub(super) fn placements(&self) -> Result<BTreeMap<String, Placement>, String> {
        match fs::read(self.dir.join(".catalog.json")) {
            Ok(raw) => serde_json::from_slice(&raw).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn organize(
        &self,
        id: &str,
        folder: Option<String>,
        favorite: Option<bool>,
    ) -> Result<(), String> {
        let _guard = crate::lock(&WRITE);
        if !self.path(id)?.is_file() {
            return Err(tr("Profil nicht gefunden", "Profile not found").into());
        }
        let mut rows = self.placements()?;
        let row = rows.entry(id.to_owned()).or_default();
        if let Some(name) = folder {
            let name = name.trim();
            if name.chars().count() > 64 || name.chars().any(char::is_control) {
                return Err(tr("Ungültiger Ordnername", "Invalid folder name").into());
            }
            row.folder = name.to_owned();
        }
        if let Some(value) = favorite {
            row.favorite = value;
        }
        if *row == Placement::default() {
            rows.remove(id);
        }
        let tmp = self.dir.join(".catalog.tmp");
        let bytes = serde_json::to_vec_pretty(&rows).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes)
            .and_then(|_| fs::rename(&tmp, self.dir.join(".catalog.json")))
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_labels_and_follow_the_profile_id() {
        let dir = tempfile::tempdir().unwrap();
        let db = Store::new(dir.path().into());
        let mut m = Mapping {
            name: "One".into(),
            ..Default::default()
        };
        let id = db.create(&m).unwrap();
        db.organize(&id, Some(" Racers / A ".into()), None).unwrap();
        db.organize(&id, None, Some(true)).unwrap();
        m.name = "Two".into();
        db.save(&id, &m).unwrap();
        let reopened = Store::new(dir.path().into());
        let info = &reopened.list()[0];
        assert_eq!(info.placement.folder, "Racers / A");
        assert!(info.placement.favorite);
        assert!(db.organize("../other", None, Some(true)).is_err());
        assert!(db.organize(&id, Some("x".repeat(65)), None).is_err());
        db.organize(&id, Some(String::new()), Some(false)).unwrap();
        assert!(db.placements().unwrap().is_empty());
        assert_eq!(db.backups().unwrap().len(), 1);
    }

    #[test]
    fn unreadable_catalog_never_disables_profiles_or_gets_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let db = Store::new(dir.path().into());
        let id = db
            .create(&Mapping {
                name: "One".into(),
                ..Default::default()
            })
            .unwrap();
        let file = dir.path().join(".catalog.json");
        fs::write(&file, b"{").unwrap();
        assert_eq!(db.list().len(), 1);
        assert!(db.organize(&id, None, Some(true)).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"{");
    }
}
