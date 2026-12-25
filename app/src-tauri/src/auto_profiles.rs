pub(crate) mod history;
use super::*;
pub(crate) use history::SwitchLog;
use history::{Decision, Reason};

#[cfg(windows)]
pub(super) fn start(handle: AppHandle) {
    let (tx, rx) = std::sync::mpsc::channel();
    if yp_autoprofile::watch(tx).is_err() {
        handle.state::<Core>().switch_log.unavailable();
        return;
    }
    let own = std::process::id();
    std::thread::spawn(move || {
        use std::sync::mpsc::RecvTimeoutError;
        use std::time::Instant;
        let mut pending: Option<(String, Instant, Decision)> = None;
        let me_elevated = elevation::is_elevated();
        let mut foreground: Option<yp_autoprofile::ForegroundInfo> = None;
        let mut steam_id = None;
        let mut blocked: Option<String> = None;
        let mut warned: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut waiting: Option<String> = None;
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(fg) => {
                    if fg.pid == own {
                        continue;
                    }
                    let core = handle.state::<Core>();
                    let s = lock(&core.settings).clone();
                    let decision =
                        Decision::select(&s, &fg, core.locked(), core.current_id().as_deref());
                    if yp_autoprofile::is_transient(&fg, &s.ignore_apps) {
                        if let Some(d) = decision {
                            core.switch_log.push(d);
                        }
                        continue;
                    }
                    steam_id = decision.as_ref().and_then(|d| d.steam_app_id);
                    core.remember_app(&fg.exe_name);
                    foreground = Some(fg);
                    if let Some((_, _, previous)) = pending.take() {
                        core.switch_log.record(&previous, Reason::Cancelled);
                    }
                    if let Some(d) = decision {
                        if d.pending()
                            && let Some(id) = d.target.clone()
                        {
                            pending = Some((id, Instant::now(), d.clone()));
                        }
                        core.switch_log.push(d);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    handle.state::<Core>().switch_log.unavailable();
                    break;
                }
            }
            let core = handle.state::<Core>();
            let now_blocked = foreground
                .as_ref()
                .filter(|fg| fg.elevated && !me_elevated && core.shared.enabled())
                .filter(|fg| {
                    let s = lock(&core.settings);
                    !s.ignore_apps
                        .iter()
                        .any(|e| e.eq_ignore_ascii_case(&fg.exe_name))
                        && (steam_id.is_some()
                            || s.rules.iter().any(|r| r.matches(fg))
                            || core.shared.used_within(Duration::from_secs(10)))
                })
                .map(|fg| fg.exe_name.clone());
            if now_blocked != blocked {
                blocked = now_blocked.clone();
                let _ = handle.emit(
                    "elevation-needed",
                    ElevationNeeded {
                        exe: now_blocked.clone(),
                    },
                );
                if let Some(exe) = now_blocked
                    && warned.insert(exe.to_lowercase())
                {
                    use tauri_plugin_notification::NotificationExt;
                    let _ = handle
                        .notification()
                        .builder()
                        .title(tr(
                            "yPadder kann dieses Programm nicht steuern",
                            "yPadder cannot control this program",
                        ))
                        .body(trf!(
                            "{exe} läuft als Administrator. Klicke in yPadder auf „Als Administrator neu starten“.",
                            "{exe} runs as administrator. Click “Restart as administrator” in yPadder."
                        ))
                        .show();
                }
            }
            let wait_for = pending.as_ref().and_then(|(id, since, _)| {
                let s = lock(&core.settings);
                let ready = s.auto_profiles
                    && !core.locked()
                    && since.elapsed() >= Duration::from_millis(u64::from(s.switch_delay_ms));
                (ready && s.wait_for_idle && !core.shared.idle()).then(|| id.clone())
            });
            if wait_for != waiting {
                waiting = wait_for.clone();
                let name = wait_for.map(|id| {
                    if let Some((_, _, d)) = &pending {
                        core.switch_log.record(d, Reason::Waiting);
                    }
                    core.store
                        .list()
                        .into_iter()
                        .find(|p| p.id == id)
                        .map_or(id, |p| p.name)
                });
                let _ = handle.emit("switch-pending", SwitchPending { name });
            }
            let Some((id, since, decision)) = pending.as_ref() else {
                continue;
            };
            let (delay, wait_idle, valid) = {
                let s = lock(&core.settings);
                let valid = s.auto_profiles
                    && foreground.as_ref().is_some_and(|fg| {
                        !yp_autoprofile::is_transient(fg, &s.ignore_apps)
                            && yp_autoprofile::pick(
                                &s.rules,
                                fg,
                                steam_id
                                    .and_then(|app_id| {
                                        s.steam_profiles
                                            .get(&app_id.to_string())
                                            .map(String::as_str)
                                    })
                                    .or(s.default_profile.as_deref()),
                            ) == Some(id.as_str())
                    });
                (s.switch_delay_ms, s.wait_for_idle, valid)
            };
            if !valid || core.locked() {
                core.switch_log.record(
                    decision,
                    if core.locked() {
                        Reason::Locked
                    } else {
                        Reason::Cancelled
                    },
                );
                pending = None;
                continue;
            }
            if since.elapsed() < Duration::from_millis(u64::from(delay))
                || (wait_idle && !core.shared.idle())
            {
                continue;
            }
            match core.auto_switch(id, decision.exe.clone(), decision.selection()) {
                Ok(Some((v, info))) => {
                    core.switch_log.record(decision, Reason::Switched);
                    let _ = handle.emit("profile-changed", v);
                    let _ = handle.emit("auto-switched", info);
                    tray::refresh(&handle);
                }
                Ok(None) => core.switch_log.record(decision, Reason::Cancelled),
                Err(_) => core.switch_log.record(decision, Reason::Failed),
            }
            pending = None;
        }
    });
}

#[cfg(not(windows))]
pub(super) fn start(_handle: AppHandle) {}

#[derive(Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RuleWindow {
    path: String,
    title: String,
    class: String,
    steam_profile: Option<String>,
}

#[tauri::command]
pub(crate) async fn rule_windows(core: State<'_, Core>) -> Res<Vec<RuleWindow>> {
    #[cfg(windows)]
    {
        let settings = lock(&core.settings).clone();
        tauri::async_runtime::spawn_blocking(move || {
            yp_autoprofile::windows()
                .into_iter()
                .map(|fg| {
                    let steam_profile = crate::steam::foreground(&settings, &fg)
                        .and_then(|id| settings.steam_profiles.get(&id.to_string()).cloned());
                    RuleWindow {
                        path: fg.exe_path,
                        title: fg.title,
                        class: fg.class,
                        steam_profile,
                    }
                })
                .collect()
        })
        .await
        .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = core;
        Ok(Vec::new())
    }
}

#[tauri::command]
pub(crate) fn preview_rules(rules: Vec<yp_autoprofile::Rule>, target: RuleWindow) -> Vec<usize> {
    let fg =
        yp_autoprofile::ForegroundInfo::new(0, target.path, target.title).with_class(target.class);
    rules
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.matches(&fg).then_some(i))
        .collect()
}
