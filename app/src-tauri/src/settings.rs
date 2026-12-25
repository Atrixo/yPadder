use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use yp_autoprofile::Rule;

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PanicSettings {
    pub enabled: bool,
    pub buttons: Vec<String>,
    pub hold_ms: u16,
    pub hotkey: Option<String>,
}

impl Default for PanicSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            buttons: vec!["button.back".into(), "button.start".into()],
            hold_ms: 1000,
            hotkey: Some("Ctrl+Alt+Pause".into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default, skip_deserializing)]
    pub portable: bool,
    #[serde(default = "yes")]
    pub close_to_tray: bool,
    #[serde(default = "yes")]
    pub enable_on_start: bool,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default)]
    pub last_profile: Option<String>,
    #[serde(default = "yes")]
    pub auto_profiles: bool,
    #[serde(default)]
    pub default_profile: Option<String>,
    #[serde(default)]
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub panic: PanicSettings,
    #[serde(default = "switch_delay")]
    pub switch_delay_ms: u16,
    #[serde(default = "yes")]
    pub wait_for_idle: bool,
    #[serde(default)]
    pub ignore_apps: Vec<String>,
    #[serde(default)]
    pub autostart_elevated: bool,
    #[serde(default)]
    pub preferred_device: Option<String>,
    #[serde(default)]
    pub steam_hint_dismissed: bool,
    #[serde(default)]
    pub steam_profiles: std::collections::BTreeMap<String, String>,
    #[serde(default = "yes")]
    pub controller_nav: bool,
    #[serde(default)]
    pub overlay_position: crate::overlay::Position,
    #[serde(default)]
    pub layer_rumble: bool,
    #[serde(default)]
    pub multiplayer: bool,
    #[serde(default)]
    pub players: Vec<crate::runtime::Assignment>,
}

fn switch_delay() -> u16 {
    700
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            portable: false,
            close_to_tray: true,
            enable_on_start: true,
            autostart: false,
            last_profile: None,
            auto_profiles: true,
            default_profile: None,
            rules: Vec::new(),
            panic: PanicSettings::default(),
            switch_delay_ms: switch_delay(),
            wait_for_idle: true,
            ignore_apps: Vec::new(),
            autostart_elevated: false,
            preferred_device: None,
            steam_hint_dismissed: false,
            steam_profiles: Default::default(),
            controller_nav: true,
            overlay_position: crate::overlay::Position::Off,
            layer_rumble: false,
            multiplayer: false,
            players: Vec::new(),
        }
    }
}

pub fn path() -> PathBuf {
    crate::portable::dir().join("settings.toml")
}

pub fn load() -> Settings {
    fs::read_to_string(path())
        .ok()
        .and_then(|t| toml::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_to(p: &std::path::Path, s: &Settings) -> Result<(), String> {
    if let Some(dir) = p.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string(s).map_err(|e| e.to_string())?;
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, p).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_file_uses_defaults() {
        let s: Settings = toml::from_str("").unwrap();
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn roundtrip() {
        let s = Settings {
            last_profile: Some("elden-ring".into()),
            rules: vec![Rule {
                exe: "eldenring.exe".into(),
                window_class: String::new(),
                exclude_title: String::new(),
                exclude_class: String::new(),
                title_contains: String::new(),
                profile: "elden-ring".into(),
                enabled: true,
            }],
            ..Settings::default()
        };
        let back: Settings = toml::from_str(&toml::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    fn default_panic_hotkey_parses() {
        let key = PanicSettings::default().hotkey.unwrap();
        assert!(
            key.parse::<tauri_plugin_global_shortcut::Shortcut>()
                .is_ok()
        );
    }

    #[test]
    fn legacy_rules_keep_their_order_and_accept_new_filters() {
        let mut settings: Settings = toml::from_str(
            r#"
[[rules]]
exe = "player.exe"
profile = "old"
[[rules]]
exe = "player.exe"
profile = "specific"
windowClass = "Media"
excludeTitle = "Options"
excludeClass = "Popup"
"#,
        )
        .unwrap();
        assert_eq!(settings.rules[0].window_class, "");
        assert!(settings.rules[0].enabled);
        settings.rules.swap(0, 1);
        let back: Settings = toml::from_str(&toml::to_string(&settings).unwrap()).unwrap();
        assert_eq!(settings, back);
        assert_eq!(back.rules[0].profile, "specific");
    }

    #[test]
    fn old_settings_get_panic_defaults() {
        let s: Settings = toml::from_str("closeToTray = false").unwrap();
        assert_eq!(s.panic, PanicSettings::default());
        assert!(!s.close_to_tray);
    }
}
