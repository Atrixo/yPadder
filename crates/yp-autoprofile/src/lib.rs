#![deny(unsafe_op_in_unsafe_fn)]

use serde::{Deserialize, Serialize};

#[cfg(windows)]
mod elevation;
#[cfg(windows)]
mod watcher;

#[cfg(windows)]
pub use elevation::{is_elevated, process_elevated};
#[cfg(windows)]
pub use watcher::{watch, windows};

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForegroundInfo {
    pub pid: u32,
    pub exe_path: String,
    pub exe_name: String,
    pub title: String,
    pub class: String,
    pub elevated: bool,
}

impl ForegroundInfo {
    pub fn new(pid: u32, exe_path: String, title: String) -> Self {
        let exe_name = exe_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or_default()
            .to_owned();
        Self {
            pid,
            exe_path,
            exe_name,
            title,
            class: String::new(),
            elevated: false,
        }
    }

    pub fn with_class(mut self, class: String) -> Self {
        self.class = class;
        self
    }

    pub fn with_elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }
}

const SYSTEM_EXES: &[&str] = &[
    "ShellExperienceHost.exe",
    "StartMenuExperienceHost.exe",
    "SearchHost.exe",
    "SearchApp.exe",
    "LockApp.exe",
    "TextInputHost.exe",
    "GameOverlayUI.exe",
    "steam.exe",
    "steamwebhelper.exe",
    "steamservice.exe",
    "steamerrorreporter.exe",
    "steamerrorreporter64.exe",
    "ShellHost.exe",
    "Widgets.exe",
];

const SYSTEM_CLASSES: &[&str] = &[
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "MultitaskingViewFrame",
    "XamlExplorerHostIslandWindow",
    "ForegroundStaging",
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "TaskListThumbnailWnd",
    "#32768",
    "#32770",
];

pub fn is_transient(fg: &ForegroundInfo, extra: &[String]) -> bool {
    let exe = fg.exe_name.as_str();
    SYSTEM_EXES.iter().any(|e| e.eq_ignore_ascii_case(exe))
        || SYSTEM_CLASSES.iter().any(|c| *c == fg.class)
        || extra.iter().any(|e| e.trim().eq_ignore_ascii_case(exe))
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rule {
    pub exe: String,
    #[serde(default)]
    pub title_contains: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub window_class: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub exclude_title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub exclude_class: String,
    pub profile: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Rule {
    pub fn matches(&self, fg: &ForegroundInfo) -> bool {
        if !self.enabled || self.exe.trim().is_empty() {
            return false;
        }
        let exe = self.exe.trim();
        let exe_ok = fg.exe_name.eq_ignore_ascii_case(exe) || fg.exe_path.eq_ignore_ascii_case(exe);
        let class = self.window_class.trim();
        let exclude = self.exclude_class.trim();
        if !exe_ok
            || (!class.is_empty() && !class.eq_ignore_ascii_case(&fg.class))
            || (!exclude.is_empty() && exclude.eq_ignore_ascii_case(&fg.class))
        {
            return false;
        }
        let title = fg.title.to_lowercase();
        let except = self.exclude_title.trim();
        title.contains(&self.title_contains.trim().to_lowercase())
            && (except.is_empty() || !title.contains(&except.to_lowercase()))
    }
}

pub fn pick<'a>(
    rules: &'a [Rule],
    fg: &ForegroundInfo,
    default: Option<&'a str>,
) -> Option<&'a str> {
    rules
        .iter()
        .find(|r| r.matches(fg))
        .map(|r| r.profile.as_str())
        .or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fg(path: &str, title: &str) -> ForegroundInfo {
        ForegroundInfo::new(1, path.into(), title.into())
    }

    #[test]
    fn transient_windows_are_detected() {
        let tray = fg("C:\\Windows\\explorer.exe", "").with_class("Shell_TrayWnd".into());
        assert!(is_transient(&tray, &[]));
        let switcher = fg("C:\\Windows\\explorer.exe", "Aufgabenwechsel")
            .with_class("XamlExplorerHostIslandWindow".into());
        assert!(is_transient(&switcher, &[]));
        let start = fg(
            "C:\\Windows\\SystemApps\\StartMenuExperienceHost.exe",
            "Start",
        );
        assert!(is_transient(&start, &[]));
        let folder =
            fg("C:\\Windows\\explorer.exe", "Downloads").with_class("CabinetWClass".into());
        assert!(!is_transient(&folder, &[]));
        for name in ["Steam.exe", "steamwebhelper.exe", "SteamService.exe"] {
            assert!(is_transient(&fg(name, ""), &[]));
        }
        let discord = fg("C:\\Apps\\Discord.exe", "Discord");
        assert!(!is_transient(&discord, &[]));
        assert!(is_transient(&discord, &["discord.exe".into()]));
    }

    fn rule(exe: &str, title: &str, profile: &str) -> Rule {
        Rule {
            exe: exe.into(),
            title_contains: title.into(),
            window_class: String::new(),
            exclude_class: String::new(),
            exclude_title: String::new(),
            profile: profile.into(),
            enabled: true,
        }
    }

    #[test]
    fn same_executable_is_disambiguated_by_class_and_exclusions_in_priority_order() {
        let player = fg(r"C:\Game\shared.exe", "Play").with_class("Game".into());
        let launcher = fg(r"C:\Game\shared.exe", "Play").with_class("Launcher".into());
        let options = fg(r"C:\Game\shared.exe", "Play | OPTIONS").with_class("Game".into());
        let mut game = rule("SHARED.EXE", "play", "game");
        game.window_class = "game".into();
        game.exclude_title = "Options".into();
        let mut fallback = rule("shared.exe", "", "launcher");
        fallback.exclude_class = "game".into();
        let mut rules = [game, fallback, rule("shared.exe", "", "other")];
        assert_eq!(pick(&rules, &player, None), Some("game"));
        assert_eq!(pick(&rules, &launcher, None), Some("launcher"));
        assert_eq!(pick(&rules, &options, None), Some("other"));
        rules.swap(0, 2);
        assert_eq!(pick(&rules, &player, None), Some("other"));
    }

    #[test]
    fn exe_name_is_extracted() {
        assert_eq!(
            fg(r"C:\Games\ER\eldenring.exe", "").exe_name,
            "eldenring.exe"
        );
        assert_eq!(fg("notepad.exe", "").exe_name, "notepad.exe");
    }

    #[test]
    fn matching_rules() {
        let rules = vec![
            rule("eldenring.exe", "", "elden"),
            rule("firefox.exe", "youtube", "video"),
            rule("FIREFOX.EXE", "", "browser"),
        ];
        let p = |path, title| pick(&rules, &fg(path, title), Some("default"));
        assert_eq!(p(r"C:\x\EldenRing.exe", "ELDEN RING"), Some("elden"));
        assert_eq!(p(r"C:\ff\firefox.exe", "Video - YouTube"), Some("video"));
        assert_eq!(p(r"C:\ff\firefox.exe", "Docs"), Some("browser"));
        assert_eq!(p(r"C:\w\notepad.exe", ""), Some("default"));
        assert_eq!(pick(&rules, &fg("notepad.exe", ""), None), None);
    }

    #[test]
    fn disabled_and_empty_rules_never_match() {
        let mut r = rule("game.exe", "", "p");
        r.enabled = false;
        assert!(!r.matches(&fg("game.exe", "")));
        assert!(!rule(" ", "", "p").matches(&fg("game.exe", "")));
    }

    #[test]
    fn full_path_rule() {
        let r = rule(r"C:\Games\game.exe", "", "p");
        assert!(r.matches(&fg(r"c:\games\GAME.exe", "")));
        assert!(!r.matches(&fg(r"D:\Other\game.exe", "")));
    }
}
