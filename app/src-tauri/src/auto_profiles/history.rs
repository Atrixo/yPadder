use super::*;
use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

const LIMIT: usize = 100;

#[derive(Default)]
pub(crate) struct SwitchLog(Mutex<VecDeque<Entry>>);

#[derive(Clone, Serialize, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Reason {
    Ignored,
    Locked,
    Unmatched,
    Current,
    Pending,
    Waiting,
    Switched,
    Failed,
    Cancelled,
    Unavailable,
}

#[derive(Clone, Serialize, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Decision {
    pub exe: String,
    pub target: Option<String>,
    rule: Option<usize>,
    pub steam_app_id: Option<u32>,
    reason: Reason,
}

impl Decision {
    pub fn select(
        s: &Settings,
        fg: &yp_autoprofile::ForegroundInfo,
        locked: bool,
        current: Option<&str>,
    ) -> Option<Self> {
        Self::for_game(s, fg, locked, current, crate::steam::foreground(s, fg))
    }

    fn for_game(
        s: &Settings,
        fg: &yp_autoprofile::ForegroundInfo,
        locked: bool,
        current: Option<&str>,
        steam_app_id: Option<u32>,
    ) -> Option<Self> {
        if !s.auto_profiles {
            return None;
        }
        let exe = fg.exe_name.clone();
        if yp_autoprofile::is_transient(fg, &s.ignore_apps) {
            return Some(Self {
                exe,
                target: None,
                rule: None,
                steam_app_id: None,
                reason: Reason::Ignored,
            });
        }
        let rule = s.rules.iter().position(|r| r.matches(fg));
        let steam_app_id = steam_app_id
            .filter(|id| rule.is_none() && s.steam_profiles.contains_key(&id.to_string()));
        let target = rule
            .map(|i| s.rules[i].profile.clone())
            .or_else(|| steam_app_id.and_then(|id| s.steam_profiles.get(&id.to_string()).cloned()))
            .or_else(|| s.default_profile.clone());
        let reason = if locked {
            Reason::Locked
        } else if target.is_none() {
            Reason::Unmatched
        } else if target.as_deref() == current {
            Reason::Current
        } else {
            Reason::Pending
        };
        Some(Self {
            exe,
            target,
            rule: rule.map(|i| i + 1),
            steam_app_id,
            reason,
        })
    }

    pub fn selection(&self) -> crate::session::Selection {
        use crate::session::Selection;
        if let Some(number) = self.rule {
            Selection::Rule { number }
        } else if self.steam_app_id.is_some() {
            Selection::Steam
        } else {
            Selection::Default
        }
    }

    pub fn pending(&self) -> bool {
        self.reason == Reason::Pending
    }
}

#[derive(Clone, Serialize)]
pub(crate) struct Entry {
    stamp: u64,
    #[serde(flatten)]
    decision: Decision,
}

impl SwitchLog {
    pub fn record(&self, decision: &Decision, reason: Reason) {
        self.push(Decision {
            reason,
            ..decision.clone()
        });
    }

    pub fn unavailable(&self) {
        self.push(Decision {
            exe: String::new(),
            target: None,
            rule: None,
            steam_app_id: None,
            reason: Reason::Unavailable,
        });
    }

    pub fn push(&self, decision: Decision) {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let mut entries = lock(&self.0);
        if entries
            .front()
            .is_some_and(|e| e.decision == decision && stamp.saturating_sub(e.stamp) < 500)
        {
            return;
        }
        entries.push_front(Entry { stamp, decision });
        entries.truncate(LIMIT);
    }

    fn snapshot(&self) -> Vec<Entry> {
        lock(&self.0).iter().cloned().collect()
    }
}

#[tauri::command]
pub(crate) fn switch_history(core: State<'_, Core>) -> Vec<Entry> {
    core.switch_log.snapshot()
}

#[tauri::command]
pub(crate) fn clear_switch_history(core: State<'_, Core>) {
    lock(&core.switch_log.0).clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use yp_autoprofile::{ForegroundInfo, Rule};

    #[test]
    fn explains_selection_and_omits_titles_and_paths() {
        let fg = ForegroundInfo::new(1, "C:/private/game.exe".into(), "Sensitive".into());
        let mut s = Settings::default();
        let select = |s: &Settings| Decision::select(s, &fg, false, None).unwrap();
        assert_eq!(select(&s).reason, Reason::Unmatched);
        s.default_profile = Some("desktop".into());
        assert_eq!(select(&s).target.as_deref(), Some("desktop"));
        assert_eq!(select(&s).rule, None);
        let mut rule = Rule {
            exe: "game.exe".into(),
            window_class: String::new(),
            exclude_title: String::new(),
            exclude_class: String::new(),
            title_contains: "sensitive".into(),
            profile: "game".into(),
            enabled: false,
        };
        s.rules.push(rule.clone());
        rule.enabled = true;
        s.rules.push(rule);
        let decision = select(&s);
        assert!(decision.pending());
        assert_eq!(decision.rule, Some(2));
        assert_eq!(
            decision.target.as_deref(),
            yp_autoprofile::pick(&s.rules, &fg, s.default_profile.as_deref())
        );
        let json = serde_json::to_string(&decision).unwrap();
        assert!(!json.contains("private") && !json.contains("Sensitive"));
        assert_eq!(
            Decision::select(&s, &fg, true, None).unwrap().reason,
            Reason::Locked
        );
        assert_eq!(
            Decision::select(&s, &fg, false, Some("game"))
                .unwrap()
                .reason,
            Reason::Current
        );
        s.ignore_apps.push("game.exe".into());
        assert_eq!(select(&s).reason, Reason::Ignored);
        s.auto_profiles = false;
        assert!(Decision::select(&s, &fg, false, None).is_none());
    }

    #[test]
    fn explicit_window_rule_precedes_steam_and_fallback_comes_last() {
        let fg = ForegroundInfo::new(1, "C:/Games/test.exe".into(), "Window".into());
        let mut settings = Settings {
            default_profile: Some("desktop".into()),
            ..Default::default()
        };
        settings.steam_profiles.insert("777".into(), "pad".into());
        let decide = |s: &Settings| Decision::for_game(s, &fg, false, None, Some(777)).unwrap();
        let d = decide(&settings);
        assert!(d.pending());
        assert_eq!(d.steam_app_id, Some(777));
        assert_eq!(d.target.as_deref(), Some("pad"));
        assert_eq!(
            Decision::for_game(&settings, &fg, true, None, Some(777))
                .unwrap()
                .reason,
            Reason::Locked
        );
        settings.rules.push(Rule {
            exe: "test.exe".into(),
            window_class: String::new(),
            exclude_title: String::new(),
            exclude_class: String::new(),
            title_contains: "Window".into(),
            enabled: true,
            profile: "specific".into(),
        });
        let d = decide(&settings);
        assert_eq!(d.steam_app_id, None);
        assert_eq!(d.target.as_deref(), Some("specific"));
        settings.rules.clear();
        settings.steam_profiles.clear();
        assert_eq!(decide(&settings).target.as_deref(), Some("desktop"));
    }

    #[test]
    fn keeps_only_the_latest_decisions_in_memory() {
        let log = SwitchLog::default();
        for n in 0..110 {
            log.push(Decision {
                exe: format!("{n}.exe"),
                target: None,
                rule: None,
                steam_app_id: None,
                reason: Reason::Unmatched,
            });
        }
        let entries = log.snapshot();
        assert_eq!(entries.len(), LIMIT);
        assert_eq!(entries[0].decision.exe, "109.exe");
        assert_eq!(entries[LIMIT - 1].decision.exe, "10.exe");
    }
}
