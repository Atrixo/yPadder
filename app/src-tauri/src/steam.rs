mod images;
mod library;
#[cfg(test)]
mod tests;
mod vdf;

use crate::{Core, Settings, lock, settings};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use yp_model::i18n::tr;

#[cfg(windows)]
mod imp {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    pub fn is_running() -> bool {
        crate::conflicts::scan().is_ok_and(|programs| programs.contains("Steam"))
    }

    pub fn open_controller_settings() -> Result<(), String> {
        Command::new("cmd")
            .args(["/C", "start", "", "steam://open/settings/controller"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Steam konnte nicht geöffnet werden: {e}"))
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn is_running() -> bool {
        false
    }

    pub fn open_controller_settings() -> Result<(), String> {
        Err("Nur unter Windows verfügbar".into())
    }
}

pub use imp::{is_running, open_controller_settings};

#[derive(Default)]
pub(crate) struct Catalog(Mutex<Cache>);

#[derive(Default)]
struct Cache {
    path: PathBuf,
    games: BTreeMap<u32, (library::Installed, images::Images)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Game {
    app_id: u32,
    name: String,
    profile: Option<String>,
    cover: bool,
    icon: bool,
}

#[derive(Serialize)]
pub(crate) struct Library {
    games: Vec<Game>,
    warnings: Vec<String>,
    automatic: bool,
    multiplayer: bool,
}

fn discover(root: Option<PathBuf>, catalog: &Catalog) -> Vec<String> {
    let Some(root) = root else {
        *lock(&catalog.0) = Cache::default();
        return vec![
            tr(
                "Keine lokale Steam-Installation gefunden.",
                "No local Steam installation found.",
            )
            .into(),
        ];
    };
    let scan = library::scan(&root);
    let path = root.join("appcache/librarycache");
    let games = scan
        .games
        .into_iter()
        .map(|(id, game)| (id, (game, images::Images::discover(&path, id))))
        .collect();
    *lock(&catalog.0) = Cache { path, games };
    if scan.incomplete {
        vec![
            tr(
                "Mindestens eine Steam-Bibliothek ist nicht erreichbar.",
                "At least one Steam library is unavailable.",
            )
            .into(),
        ]
    } else {
        Vec::new()
    }
}

fn view(catalog: &Catalog, settings: &Settings, warnings: Vec<String>) -> Library {
    let mut games: Vec<_> = lock(&catalog.0)
        .games
        .iter()
        .map(|(&id, (game, art))| Game {
            app_id: id,
            name: game.name.clone(),
            profile: settings.steam_profiles.get(&id.to_string()).cloned(),
            cover: art.cover.is_some(),
            icon: art.icon.is_some(),
        })
        .collect();
    games.sort_by_cached_key(|g| g.name.to_lowercase());
    Library {
        games,
        warnings,
        automatic: settings.auto_profiles,
        multiplayer: settings.multiplayer,
    }
}

#[tauri::command]
pub(crate) async fn steam_games(
    core: tauri::State<'_, Core>,
    catalog: tauri::State<'_, Catalog>,
) -> Result<Library, String> {
    let warnings = discover(library::root(), &catalog);
    Ok(view(&catalog, &lock(&core.settings), warnings))
}

#[tauri::command]
pub(crate) async fn steam_image(
    app_id: u32,
    kind: images::Kind,
    catalog: tauri::State<'_, Catalog>,
) -> Result<tauri::ipc::Response, String> {
    let selected = {
        let cached = lock(&catalog.0);
        cached
            .games
            .get(&app_id)
            .and_then(|(_, art)| match kind {
                images::Kind::Cover => art.cover.clone(),
                images::Kind::Icon => art.icon.clone(),
            })
            .map(|file| (cached.path.clone(), file))
    };
    let bytes = selected
        .and_then(|(path, file)| images::read(&path, &file))
        .unwrap_or_default();
    Ok(tauri::ipc::Response::new(bytes))
}

fn check(catalog: &Catalog, id: u32) -> Result<(), String> {
    if lock(&catalog.0)
        .games
        .get(&id)
        .is_some_and(|(game, _)| library::installed(game, id))
    {
        Ok(())
    } else {
        Err(tr(
            "Das Spiel ist nicht mehr installiert. Aktualisiere die Liste.",
            "The game is no longer installed. Refresh the list.",
        )
        .into())
    }
}

fn assign(
    core: &Core,
    catalog: &Catalog,
    app_id: u32,
    profile: Option<String>,
) -> Result<(), String> {
    if profile.is_some() {
        check(catalog, app_id)?;
    }
    let mut old = lock(&core.settings);
    let mut next = old.clone();
    if let Some(profile) = profile {
        core.store.load(&profile)?;
        next.steam_profiles.insert(app_id.to_string(), profile);
    } else {
        next.steam_profiles.remove(&app_id.to_string());
    }
    settings::save_to(&core.settings_path, &next)?;
    *old = next;
    Ok(())
}

#[tauri::command]
pub(crate) async fn assign_steam(
    core: tauri::State<'_, Core>,
    catalog: tauri::State<'_, Catalog>,
    app_id: u32,
    profile: Option<String>,
) -> Result<(), String> {
    assign(&core, &catalog, app_id, profile)
}

#[tauri::command]
pub(crate) fn start_steam(catalog: tauri::State<'_, Catalog>, app_id: u32) -> Result<(), String> {
    check(&catalog, app_id)?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let uri: Vec<_> = format!("steam://rungameid/{app_id}")
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let status = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                uri.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if status as usize > 32 {
            return Ok(());
        }
    }
    Err(tr(
        "Steam konnte nicht geöffnet werden.",
        "Could not open Steam.",
    )
    .into())
}

pub(crate) fn foreground(s: &Settings, fg: &yp_autoprofile::ForegroundInfo) -> Option<u32> {
    if !s.auto_profiles
        || s.steam_profiles.is_empty()
        || yp_autoprofile::is_transient(fg, &s.ignore_apps)
        || !fg
            .exe_path
            .replace('\\', "/")
            .to_lowercase()
            .contains("/steamapps/common/")
    {
        return None;
    }
    library::foreground(
        &library::root()?,
        Path::new(&fg.exe_path),
        &s.steam_profiles,
    )
}
