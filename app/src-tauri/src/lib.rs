mod auto_profiles;
mod autostart;
#[cfg(windows)]
mod bridge;
mod calibration;
mod conflicts;
mod couch;
mod diagnostics;
mod dialog;
mod digest;
mod elevation;
mod layouts;
mod osk;
mod overlay;
mod portable;
mod preferences;
mod profiles;
mod project;
mod radial;
mod runtime;
mod session;
mod settings;
mod steam;
mod templates;
mod tray;
mod updates;

#[cfg(all(test, target_env = "msvc"))]
#[link(name = "resource", kind = "static", modifiers = "-bundle")]
unsafe extern "C" {}

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState;
use yp_model::i18n::tr;
use yp_model::trf;

use profiles::Store;
pub use session::ProfileView;
use session::{Current, commands};

use runtime::Shared;
use settings::Settings;

const RECENT_APPS: usize = 12;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    enabled: bool,
    has_mapping: bool,
    locked: bool,
    elevated: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ElevationNeeded {
    exe: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SwitchPending {
    name: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AutoSwitch {
    revision: u64,
    from: Option<String>,
    from_name: Option<String>,
    to_name: String,
    exe: String,
}

pub struct Core {
    store: Store,
    current: Mutex<Option<Current>>,
    settings_path: std::path::PathBuf,
    shared: Arc<Shared>,
    settings: Mutex<Settings>,
    recent: Mutex<Vec<String>>,
    switch_log: auto_profiles::SwitchLog,
    locked: std::sync::atomic::AtomicBool,
}

type Res<T> = Result<T, String>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Core {
    pub fn status(&self) -> Status {
        Status {
            enabled: self.shared.enabled(),
            has_mapping: self.shared.has_mapping(),
            locked: self.locked(),
            elevated: elevation::is_elevated(),
        }
    }

    pub fn locked(&self) -> bool {
        self.locked.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn set_locked(&self, locked: bool) {
        let _guard = lock(&self.current);
        self.locked
            .store(locked, std::sync::atomic::Ordering::SeqCst);
    }

    fn remember_app(&self, exe: &str) {
        if exe.is_empty() {
            return;
        }
        let mut r = lock(&self.recent);
        r.retain(|e| !e.eq_ignore_ascii_case(exe));
        r.insert(0, exe.to_owned());
        r.truncate(RECENT_APPS);
    }
}

pub fn set_mapping_enabled(handle: &AppHandle, enabled: bool) {
    let core = handle.state::<Core>();
    core.shared.set_enabled(enabled);
    let _ = handle.emit("status", core.status());
    tray::refresh(handle);
}

pub fn toggle_mapping(handle: &AppHandle) {
    let enabled = handle.state::<Core>().shared.enabled();
    set_mapping_enabled(handle, !enabled);
}

fn find_profile(core: &Core, wanted: &str) -> Option<String> {
    let list = core.store.list();
    list.iter()
        .find(|p| p.id == wanted)
        .or_else(|| list.iter().find(|p| p.name.eq_ignore_ascii_case(wanted)))
        .map(|p| p.id.clone())
}

fn handle_args(handle: &AppHandle, args: &[String]) -> bool {
    let core = handle.state::<Core>();
    let mut commands = false;
    let mut it = args.iter().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--profile" => {
                commands = true;
                if let Some(id) = it.next().and_then(|p| find_profile(&core, p))
                    && let Ok(v) = core.open(&id)
                {
                    let _ = handle.emit("profile-changed", v);
                    tray::refresh(handle);
                }
            }
            "--enable" => {
                commands = true;
                set_mapping_enabled(handle, true);
            }
            "--disable" => {
                commands = true;
                set_mapping_enabled(handle, false);
            }
            "--toggle" => {
                commands = true;
                toggle_mapping(handle);
            }
            a if a == autostart::MINIMIZED_ARG => commands = true,
            a if a == elevation::WAIT_ARG => {
                it.next();
            }
            _ => {}
        }
    }
    commands
}

pub fn restart_elevated_inner(handle: &AppHandle) -> Res<()> {
    if elevation::is_elevated() {
        return Err(tr(
            "yPadder läuft bereits mit Administratorrechten",
            "yPadder is already running with administrator rights",
        )
        .into());
    }
    let core = handle.state::<Core>();
    let mut args = vec![
        elevation::WAIT_ARG.to_owned(),
        std::process::id().to_string(),
    ];
    if let Some(id) = core.current_id() {
        args.push("--profile".into());
        args.push(id);
    }
    if core.shared.enabled() {
        args.push("--enable".into());
    }
    let visible = handle
        .get_webview_window("main")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    args.push(if visible {
        elevation::SHOW_ARG.to_owned()
    } else {
        autostart::MINIMIZED_ARG.to_owned()
    });
    elevation::restart(&args)?;
    quit(handle);
    Ok(())
}

#[tauri::command]
fn restart_elevated(handle: AppHandle) -> Res<()> {
    restart_elevated_inner(&handle)
}

fn core_preferred(handle: &AppHandle) {
    let core = handle.state::<Core>();
    let key = lock(&core.settings).preferred_device.clone();
    core.shared.set_preferred(key);
}

pub fn quit(handle: &AppHandle) {
    handle.state::<Core>().shared.request_stop();
}

#[tauri::command]
fn set_enabled(enabled: bool, core: State<'_, Core>, handle: AppHandle) -> Status {
    core.shared.set_enabled(enabled);
    tray::refresh(&handle);
    core.status()
}

pub fn set_profile_lock_inner(handle: &AppHandle, locked: bool) {
    let core = handle.state::<Core>();
    core.set_locked(locked);
    let _ = handle.emit("status", core.status());
    tray::refresh(handle);
}

#[tauri::command]
fn set_profile_lock(locked: bool, core: State<'_, Core>, handle: AppHandle) -> Status {
    set_profile_lock_inner(&handle, locked);
    core.status()
}

#[tauri::command]
fn osk_text(text: String, core: State<'_, Core>) -> Res<()> {
    core.shared.send_text(&text)
}

#[tauri::command]
fn osk_key(code: String, shift: bool, ctrl: bool, core: State<'_, Core>) -> Res<()> {
    let key = yp_model::keys::by_code(&code)
        .ok_or_else(|| format!("Unbekannte Taste {code:?}"))?
        .key;
    let mut mods = Vec::new();
    if ctrl {
        mods.push(
            yp_model::keys::by_code("ControlLeft")
                .ok_or("Strg fehlt")?
                .key,
        );
    }
    if shift {
        mods.push(
            yp_model::keys::by_code("ShiftLeft")
                .ok_or("Umschalt fehlt")?
                .key,
        );
    }
    core.shared.tap(key, &mods)
}

#[tauri::command]
fn osk_toggle(handle: AppHandle) {
    osk::toggle(&handle);
}

#[tauri::command]
fn set_preferred_device(key: Option<String>, core: State<'_, Core>) -> Res<()> {
    let mut s = lock(&core.settings);
    let mut next = s.clone();
    next.preferred_device = key.clone();
    settings::save_to(&core.settings_path, &next)?;
    *s = next;
    core.shared.set_preferred(key);
    Ok(())
}

#[tauri::command]
fn open_steam_controller_settings() -> Res<()> {
    steam::open_controller_settings()
}

fn start_steam_watch(shared: Arc<Shared>) {
    std::thread::Builder::new()
        .name("yp-steam".into())
        .spawn(move || {
            loop {
                shared.set_steam(steam::is_running());
                std::thread::sleep(Duration::from_secs(5));
            }
        })
        .ok();
}

#[tauri::command]
fn status(core: State<'_, Core>) -> Status {
    core.status()
}

#[tauri::command]
fn set_language(english: bool, handle: AppHandle) {
    yp_model::i18n::set_english(english);
    tray::refresh(&handle);
}

#[tauri::command]
fn recent_apps(core: State<'_, Core>) -> Vec<String> {
    lock(&core.recent).clone()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(windows)]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(bridge::ARG)) {
        bridge::worker();
        return;
    }
    portable::initialize();
    let shared = Arc::new(Shared::default());
    shared.load_calibrations();
    let mut initial = settings::load();
    portable::startup(&mut initial);
    let core = Core {
        store: Store::new(Store::default_dir()),
        current: Mutex::new(None),
        settings_path: settings::path(),
        shared: shared.clone(),
        settings: Mutex::new(initial),
        recent: Mutex::new(Vec::new()),
        switch_log: Default::default(),
        locked: std::sync::atomic::AtomicBool::new(false),
    };
    core.shared
        .configure_players(&lock(&core.settings), &core.store);
    let args: Vec<String> = std::env::args().collect();
    if let Some(pid) = args
        .iter()
        .position(|a| a == elevation::WAIT_ARG)
        .and_then(|i| args.get(i + 1))
        .and_then(|p| p.parse::<u32>().ok())
    {
        elevation::wait_for_exit(pid);
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if !handle_args(app, &argv) {
                tray::show_main(app);
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        runtime::virtual_output::emergency(app);
                    }
                })
                .build(),
        )
        .manage(steam::Catalog::default())
        .manage(overlay::State::default())
        .manage(core)
        .setup(move |app| {
            let handle = app.handle().clone();
            core_preferred(&handle);
            overlay::configure(&handle, &lock(&handle.state::<Core>().settings));
            runtime::spawn(handle.clone(), shared.clone());
            start_steam_watch(shared.clone());
            let core = handle.state::<Core>();
            let (last, enable) = {
                let s = lock(&core.settings);
                (s.last_profile.clone(), s.enable_on_start)
            };
            let opened = last.is_some_and(|id| core.restore_last(&id).is_ok());
            if enable && (opened || core.shared.has_players()) {
                core.shared.set_enabled(true);
            }
            tray::create(&handle)?;
            if let Err(error) = preferences::initialize(&handle) {
                use tauri_plugin_notification::NotificationExt;
                let _ = handle
                    .notification()
                    .builder()
                    .title("yPadder")
                    .body(error)
                    .show();
            }
            auto_profiles::start(handle.clone());
            let minimized =
                handle_args(&handle, &args) && !args.iter().any(|a| a == elevation::SHOW_ARG);
            if !minimized {
                tray::show_main(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == overlay::LABEL {
                return;
            }
            if window.label() == osk::LABEL {
                if let WindowEvent::Destroyed = event {
                    window.app_handle().state::<Core>().shared.set_osk(false);
                }
                return;
            }
            if let WindowEvent::Focused(focused) = event
                && window.label() == "main"
            {
                window
                    .app_handle()
                    .state::<Core>()
                    .shared
                    .couch
                    .focus(*focused);
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let handle = window.app_handle();
                if lock(&handle.state::<Core>().settings).close_to_tray {
                    let _ = window.hide();
                } else {
                    quit(handle);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_profiles,
            project::open_project_page,
            couch::set_couch,
            updates::fetch_catalog,
            updates::check_update,
            updates::install_update,
            commands::organize_profile,
            runtime::rumble_test,
            runtime::dualsense::dualsense_load,
            runtime::dualsense::dualsense_save,
            runtime::dualsense::dualsense_stop,
            runtime::virtual_output::virtual_status,
            runtime::virtual_output::start_virtual,
            runtime::virtual_output::set_virtual_enabled,
            runtime::virtual_output::stop_virtual,
            runtime::virtual_output::open_hidhide,
            runtime::controller::controller_begin,
            runtime::controller::controller_cancel,
            runtime::controller::controller_confirm,
            runtime::controller::controller_save,
            overlay::overlay_ready,
            overlay::overlay_rendered,
            calibration::calibration_action,
            conflicts::running_mappers,
            diagnostics::export_diagnostics,
            commands::list_backups,
            commands::restore_backup,
            auto_profiles::rule_windows,
            auto_profiles::preview_rules,
            auto_profiles::history::switch_history,
            auto_profiles::history::clear_switch_history,
            commands::open_profile,
            commands::create_profile,
            commands::delete_profile,
            commands::rename_profile,
            commands::duplicate_profile,
            commands::open_profiles_folder,
            commands::undo,
            commands::redo,
            commands::replace_bindings,
            session::xpadder::import_xpadder_profile,
            session::xpadder::preview_xpadder_profile,
            session::xpadder::preview_xpadder_export,
            session::xpadder::export_xpadder_profile,
            commands::set_binding,
            commands::set_stick,
            commands::set_one_handed,
            commands::set_gyro,
            commands::set_touchpad,
            commands::set_radial,
            layouts::get_layout,
            layouts::set_layout,
            layouts::import_layout,
            layouts::export_layout,
            commands::add_layer,
            commands::update_layer,
            commands::delete_layer,
            commands::save_macro,
            commands::delete_macro,
            commands::current_profile,
            set_enabled,
            set_profile_lock,
            set_preferred_device,
            set_language,
            osk_text,
            commands::create_desktop_profile,
            commands::create_template_profile,
            session::comparison::preview_comparison,
            session::comparison::apply_comparison,
            session::library::profile_catalog,
            session::library::cache_catalog,
            session::library::save_catalog_profile,
            session::library::preview_shared_profile,
            session::library::save_shared_profile,
            session::library::preview_profile_share,
            session::library::export_shared_profile,
            osk_key,
            osk_toggle,
            open_steam_controller_settings,
            steam::steam_games,
            steam::steam_image,
            steam::assign_steam,
            steam::start_steam,
            restart_elevated,
            status,
            preferences::get_settings,
            preferences::save_settings,
            recent_apps
        ])
        .run(tauri::generate_context!())
        .expect("yPadder konnte nicht gestartet werden");
}
