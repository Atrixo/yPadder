use super::vdf;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[cfg(windows)]
pub(super) fn root() -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
    };
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    for (hive, key, field) in [
        (HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (
            HKEY_LOCAL_MACHINE,
            r"Software\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
        (HKEY_LOCAL_MACHINE, r"Software\Valve\Steam", "InstallPath"),
    ] {
        let mut buf = [0u16; 2048];
        let mut size = (buf.len() * 2) as u32;
        let result = unsafe {
            RegGetValueW(
                hive,
                wide(key).as_ptr(),
                wide(field).as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if result == 0 && size >= 2 {
            let path = PathBuf::from(String::from_utf16_lossy(&buf[..(size as usize / 2) - 1]));
            if local(&path) && path.join("steamapps").is_dir() {
                return Some(path);
            }
        }
    }
    ["ProgramFiles(x86)", "ProgramFiles"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(|p| PathBuf::from(p).join("Steam"))
        .find(|p| local(p) && p.join("steamapps").is_dir())
}

#[cfg(not(windows))]
pub(super) fn root() -> Option<PathBuf> {
    None
}

fn local(path: &Path) -> bool {
    if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
        return false;
    }
    #[cfg(windows)]
    if !matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)))
    {
        return false;
    }
    true
}

fn normalized(path: &Path) -> String {
    path.to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_lowercase()
}

fn libraries(root: &Path) -> (Vec<PathBuf>, bool) {
    let mut paths = vec![root.to_owned()];
    let file = root.join("steamapps/libraryfolders.vdf");
    let file = if file.is_file() {
        file
    } else {
        root.join("config/libraryfolders.vdf")
    };
    let Some(vdf) = vdf::read(&file) else {
        return (paths, file.exists());
    };
    let Some(folders) = vdf.child("libraryfolders") else {
        return (paths, true);
    };
    for (i, entry) in &folders.fields {
        if i.parse::<u32>().is_err() {
            continue;
        }
        let Some(value) = entry.get("path").or(entry.value.as_deref()) else {
            continue;
        };
        let path = PathBuf::from(value);
        if local(&path) && !paths.iter().any(|p| normalized(p) == normalized(&path)) {
            paths.push(path);
        }
    }
    (paths, false)
}

pub(super) struct Installed {
    pub name: String,
    pub directory: PathBuf,
    pub manifest: PathBuf,
}

fn manifest(path: &Path, id: u32) -> Option<Installed> {
    if matches!(id, 0 | 228980 | 1070560 | 1391110 | 1628350) {
        return None;
    }
    let vdf = vdf::read(path)?;
    let game = vdf.child("AppState")?;
    if game.get("appid")?.parse::<u32>().ok()? != id {
        return None;
    }
    if let Some(state) = game.get("StateFlags")
        && state.parse::<u32>().ok()? & 4 == 0
    {
        return None;
    }
    let name = game.get("name")?.trim();
    let dir = game.get("installdir")?.trim();
    if name.is_empty()
        || name.len() > 1024
        || dir.is_empty()
        || dir.contains(['/', '\\', ':'])
        || dir.ends_with('.')
        || !matches!(
            Path::new(dir).components().next(),
            Some(Component::Normal(_))
        )
    {
        return None;
    }
    let directory = path.parent()?.join("common").join(dir);
    if !directory.is_dir() {
        return None;
    }
    Some(Installed {
        name: name.to_owned(),
        directory,
        manifest: path.to_owned(),
    })
}

#[derive(Default)]
pub(super) struct Scan {
    pub games: BTreeMap<u32, Installed>,
    pub incomplete: bool,
}

pub(super) fn scan(root: &Path) -> Scan {
    let (libraries, incomplete) = libraries(root);
    let mut scan = Scan {
        incomplete,
        ..Default::default()
    };
    for library in libraries {
        let Ok(entries) = fs::read_dir(library.join("steamapps")) else {
            scan.incomplete = true;
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(id) = name
                .strip_prefix("appmanifest_")
                .and_then(|n| n.strip_suffix(".acf"))
                .and_then(|i| i.parse::<u32>().ok())
            else {
                continue;
            };
            if let Some(game) = manifest(&path, id) {
                scan.games.entry(id).or_insert(game);
            }
        }
    }
    scan
}

pub(super) fn installed(game: &Installed, id: u32) -> bool {
    manifest(&game.manifest, id)
        .is_some_and(|m| normalized(&m.directory) == normalized(&game.directory))
}

pub(super) fn foreground(
    root: &Path,
    exe: &Path,
    assignments: &BTreeMap<String, String>,
) -> Option<u32> {
    if assignments.is_empty() || !local(exe) {
        return None;
    }
    let target = normalized(exe);
    if !target.contains("/steamapps/common/") {
        return None;
    }
    for library in libraries(root).0 {
        let apps = library.join("steamapps");
        let prefix = format!("{}/", normalized(&apps.join("common")));
        let Some(rest) = target.strip_prefix(&prefix) else {
            continue;
        };
        let (folder, filename) = rest.split_once('/')?;
        if folder.is_empty() || filename.is_empty() {
            return None;
        }
        for id in assignments.keys().filter_map(|s| s.parse::<u32>().ok()) {
            let file = apps.join(format!("appmanifest_{id}.acf"));
            if let Some(game) = manifest(&file, id)
                && normalized(&game.directory) == format!("{prefix}{folder}")
            {
                return Some(id);
            }
        }
    }
    None
}
