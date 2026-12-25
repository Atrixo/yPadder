use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use yp_model::i18n::tr;
use yp_model::trf;

use crate::Core;

const TRAY_ID: &str = "main";

fn menu(handle: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let core = handle.state::<Core>();
    let enabled = core.shared.enabled();
    let current = core.current_id();
    let open = MenuItem::with_id(
        handle,
        "open",
        tr("yPadder öffnen", "Open yPadder"),
        true,
        None::<&str>,
    )?;
    let toggle = CheckMenuItem::with_id(
        handle,
        "toggle",
        tr("Mapping aktiv", "Mapping on"),
        true,
        enabled,
        None::<&str>,
    )?;
    let lock = CheckMenuItem::with_id(
        handle,
        "lock",
        tr(
            "Profil fixieren (kein Auto-Wechsel)",
            "Keep profile (no auto-switch)",
        ),
        true,
        core.locked(),
        None::<&str>,
    )?;
    let profiles = Submenu::with_id(handle, "profiles", tr("Profil", "Profile"), true)?;
    for p in core.store.list() {
        let item = CheckMenuItem::with_id(
            handle,
            format!("profile:{}", p.id),
            &p.name,
            true,
            current.as_deref() == Some(p.id.as_str()),
            None::<&str>,
        )?;
        profiles.append(&item)?;
    }
    let quit = MenuItem::with_id(handle, "quit", tr("Beenden", "Quit"), true, None::<&str>)?;
    let keyboard = MenuItem::with_id(
        handle,
        "osk",
        tr("Bildschirmtastatur", "On-screen keyboard"),
        true,
        None::<&str>,
    )?;
    let elevate = MenuItem::with_id(
        handle,
        "elevate",
        tr("Als Administrator neu starten", "Restart as administrator"),
        !crate::elevation::is_elevated(),
        None::<&str>,
    )?;
    Menu::with_items(
        handle,
        &[
            &open,
            &toggle,
            &profiles,
            &lock,
            &keyboard,
            &elevate,
            &PredefinedMenuItem::separator(handle)?,
            &quit,
        ],
    )
}

pub fn show_main(handle: &AppHandle) {
    if let Some(w) = handle.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn refresh(handle: &AppHandle) {
    if let (Some(tray), Ok(m)) = (handle.tray_by_id(TRAY_ID), menu(handle)) {
        let _ = tray.set_menu(Some(m));
        let core = handle.state::<Core>();
        let tip = match (core.current_name(), core.shared.enabled()) {
            (Some(n), true) => trf!("yPadder · {n} · aktiv", "yPadder · {n} · on"),
            (Some(n), false) => trf!("yPadder · {n} · aus", "yPadder · {n} · off"),
            (None, _) => "yPadder".to_owned(),
        };
        let _ = tray.set_tooltip(Some(tip));
    }
}

pub fn create(handle: &AppHandle) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("yPadder")
        .menu(&menu(handle)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|handle, event| {
            let id = event.id.as_ref();
            let core = handle.state::<Core>();
            match id {
                "open" => show_main(handle),
                "toggle" => {
                    core.shared.set_enabled(!core.shared.enabled());
                    let _ = handle.emit("status", core.status());
                }
                "lock" => crate::set_profile_lock_inner(handle, !core.locked()),
                "osk" => crate::osk::toggle(handle),
                "elevate" => {
                    let _ = crate::restart_elevated_inner(handle);
                }
                "quit" => crate::quit(handle),
                _ => {
                    if let Some(pid) = id.strip_prefix("profile:")
                        && let Ok(view) = core.open(pid)
                    {
                        let _ = handle.emit("profile-changed", view);
                    }
                }
            }
            refresh(handle);
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = handle.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(handle)?;
    refresh(handle);
    Ok(())
}
