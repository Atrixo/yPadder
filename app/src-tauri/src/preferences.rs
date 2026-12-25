use super::{Core, Res, Settings, autostart, elevation, lock, settings};
use settings::PanicSettings;
use std::time::Duration;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use yp_model::{ids::parse_control, mapping::Control, trf};

fn apply_buttons(core: &Core, panic: &PanicSettings) {
    let buttons: Vec<_> = panic
        .buttons
        .iter()
        .filter_map(|id| match parse_control(id) {
            Some(Control::Button(b)) => Some(b),
            _ => None,
        })
        .collect();
    let hold = Duration::from_millis(u64::from(panic.hold_ms.clamp(200, 5000)));
    core.shared
        .set_panic((panic.enabled && !buttons.is_empty()).then_some((buttons, hold)));
}

fn parse(panic: &PanicSettings) -> Res<Option<Shortcut>> {
    panic
        .hotkey
        .as_deref()
        .map(str::trim)
        .filter(|k| panic.enabled && !k.is_empty())
        .map(|key| {
            key.parse().map_err(|e| {
                trf!(
                    "Das Tastenkürzel {key:?} ist ungültig: {e}",
                    "The shortcut {key:?} is invalid: {e}"
                )
            })
        })
        .transpose()
}

fn register(handle: &AppHandle, key: Shortcut) -> Res<()> {
    handle.global_shortcut().register(key).map_err(|e| {
        trf!(
            "Das Tastenkürzel {key} ist schon belegt oder nicht erlaubt: {e}",
            "The shortcut {key} is already taken or not allowed: {e}"
        )
    })
}

pub(super) fn initialize(handle: &AppHandle) -> Res<()> {
    let core = handle.state::<Core>();
    let panic = lock(&core.settings).panic.clone();
    apply_buttons(&core, &panic);
    if let Some(key) = parse(&panic)? {
        register(handle, key)?;
    }
    Ok(())
}

fn change(
    old: Option<Shortcut>,
    new: &PanicSettings,
    reserve: impl Fn(Shortcut) -> Res<()>,
    release: impl Fn(Shortcut) -> Res<()>,
    persist: impl FnOnce() -> Res<()>,
    restore: impl FnOnce() -> Res<()>,
) -> Res<()> {
    let next = parse(new)?;
    if next == old {
        return persist();
    }
    if let Some(key) = next {
        reserve(key)?;
    }
    let result = persist().and_then(|_| {
        if let Some(key) = old
            && let Err(error) = release(key)
        {
            restore().map_err(|e| format!("{error} / {e}"))?;
            return Err(error);
        }
        Ok(())
    });
    if let Err(error) = result {
        if let Some(key) = next {
            release(key).map_err(|e| format!("{error} / {e}"))?;
        }
        return Err(error);
    }
    Ok(())
}

fn apply_autostart(new: &Settings) -> Res<()> {
    if crate::portable::active() {
        return Ok(());
    }
    let want_task = new.autostart && new.autostart_elevated;
    let want_run = new.autostart && !new.autostart_elevated;
    if want_task != elevation::task_exists() {
        if want_task {
            elevation::install_task()?;
        } else {
            elevation::remove_task()?;
        }
    }
    if want_run != autostart::is_enabled() {
        autostart::set(want_run)?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn get_settings(core: State<'_, Core>) -> Settings {
    let mut s = lock(&core.settings).clone();
    crate::portable::startup(&mut s);
    s
}

#[tauri::command]
pub(crate) fn save_settings(
    mut new: Settings,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<Settings> {
    let mut saved = lock(&core.settings);
    new.portable = crate::portable::active();
    if new.portable {
        new.autostart = false;
        new.autostart_elevated = false;
    }
    new.last_profile.clone_from(&saved.last_profile);
    new.steam_profiles.clone_from(&saved.steam_profiles);
    let shortcuts = handle.global_shortcut();
    let old = parse(&saved.panic)
        .ok()
        .flatten()
        .filter(|k| shortcuts.is_registered(*k));
    let persist = |s: &Settings| {
        apply_autostart(s)?;
        settings::save_to(&core.settings_path, s)
    };
    change(
        old,
        &new.panic,
        |k| register(&handle, k),
        |k| shortcuts.unregister(k).map_err(|e| e.to_string()),
        || {
            persist(&new).map_err(|error| match apply_autostart(&saved) {
                Ok(()) => error,
                Err(e) => format!("{error} / {e}"),
            })
        },
        || persist(&saved),
    )?;
    apply_buttons(&core, &new.panic);
    crate::overlay::configure(&handle, &new);
    if saved.multiplayer != new.multiplayer || saved.players != new.players {
        core.shared.configure_players(&new, &core.store);
    }
    *saved = new.clone();
    Ok(new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn failed_replacement_preserves_active_and_persisted_shortcut() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.toml");
        let saved = Settings::default();
        settings::save_to(&file, &saved).unwrap();
        let old = parse(&saved.panic).unwrap().unwrap();
        for failure in ["parse", "register", "write", "release"] {
            let mut next = saved.clone();
            next.panic.hotkey = Some(
                if failure == "parse" {
                    "Ctrl+??"
                } else {
                    "Alt+F9"
                }
                .into(),
            );
            let keys = RefCell::new(vec![old]);
            let result = change(
                Some(old),
                &next.panic,
                |key| {
                    assert!(keys.borrow().contains(&old));
                    if failure == "register" {
                        return Err("busy".into());
                    }
                    keys.borrow_mut().push(key);
                    Ok(())
                },
                |key| {
                    if failure == "release" && key == old {
                        return Err("busy".into());
                    }
                    keys.borrow_mut().retain(|k| *k != key);
                    Ok(())
                },
                || {
                    if failure == "write" {
                        return Err("full".into());
                    }
                    settings::save_to(&file, &next)
                },
                || settings::save_to(&file, &saved),
            );
            assert!(result.is_err());
            assert_eq!(keys.into_inner(), [old]);
            let reloaded: Settings =
                toml::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            assert_eq!(reloaded, saved);
            assert_eq!(parse(&reloaded.panic).unwrap(), Some(old));
        }
    }

    #[test]
    fn replacement_is_reserved_before_save_and_old_key_is_released_last() {
        let old = parse(&PanicSettings::default()).unwrap().unwrap();
        let proposed = PanicSettings {
            hotkey: Some("Alt+F9".into()),
            ..Default::default()
        };
        let next = parse(&proposed).unwrap().unwrap();
        let events = RefCell::new(Vec::new());
        change(
            Some(old),
            &proposed,
            |key| {
                assert_eq!(key, next);
                events.borrow_mut().push("register");
                Ok(())
            },
            |key| {
                assert_eq!(key, old);
                events.borrow_mut().push("release");
                Ok(())
            },
            || {
                events.borrow_mut().push("save");
                Ok(())
            },
            || panic!(),
        )
        .unwrap();
        assert_eq!(events.into_inner(), ["register", "save", "release"]);
        change(
            Some(next),
            &proposed,
            |_| panic!(),
            |_| panic!(),
            || Ok(()),
            || panic!(),
        )
        .unwrap();
    }
}
