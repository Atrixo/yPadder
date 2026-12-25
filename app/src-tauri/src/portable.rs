use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug)]
struct Storage {
    dir: PathBuf,
    portable: bool,
}

fn select(exe: Option<&Path>, roaming: PathBuf) -> Storage {
    if let Some(parent) = exe.and_then(Path::parent)
        && parent.join("yPadder.portable").is_file()
    {
        return Storage {
            dir: parent.join("Data"),
            portable: true,
        };
    }
    Storage {
        dir: roaming.join("yPadder"),
        portable: false,
    }
}

fn storage() -> &'static Storage {
    static LOCATION: OnceLock<Storage> = OnceLock::new();
    LOCATION.get_or_init(|| {
        select(
            std::env::current_exe().ok().as_deref(),
            std::env::var_os("APPDATA").map_or_else(|| PathBuf::from("."), PathBuf::from),
        )
    })
}

pub fn dir() -> &'static Path {
    &storage().dir
}

pub fn active() -> bool {
    storage().portable
}

pub fn initialize() {
    #[cfg(windows)]
    if active() {
        unsafe { std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", dir().join("WebView2")) };
    }
}

pub fn startup(s: &mut crate::settings::Settings) {
    s.portable = active();
    s.autostart_elevated = !s.portable && crate::elevation::task_exists();
    s.autostart = !s.portable && (s.autostart_elevated || crate::autostart::is_enabled());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_routes_all_state_to_the_executable_directory() {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path();
        let usb = base.join("USB Stick");
        std::fs::create_dir(&usb).unwrap();
        let exe = usb.join("yPadder.exe");
        let select_dir = || select(Some(&exe), base.join("system"));
        assert_eq!(select_dir().dir, base.join("system/yPadder"));
        std::fs::write(usb.join("yPadder.portable"), "").unwrap();
        let location = select_dir();
        assert!(location.portable);
        let db = crate::Store::new(location.dir.join("profiles"));
        let m = yp_model::mapping::Mapping {
            name: "USB".into(),
            ..Default::default()
        };
        let id = db.create(&m).unwrap();
        db.delete(&id).unwrap();
        assert_eq!(db.backups().unwrap().len(), 1);
        crate::settings::save_to(&location.dir.join("settings.toml"), &Default::default()).unwrap();
        assert!(usb.join("Data/settings.toml").is_file());
        assert!(!base.join("system").exists());
    }
}
