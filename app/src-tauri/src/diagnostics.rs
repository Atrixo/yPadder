use crate::runtime::DeliveryView;
use serde::{Deserialize, Serialize};
use yp_model::i18n::tr;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum Selection {
    None,
    Unassigned,
    Player,
    Locked,
    Opened,
    Restored,
    Rule,
    Steam,
    Default,
    Keyboard,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Family {
    Generic,
    Xbox,
    Playstation,
    Nintendo,
    Steam,
}

#[derive(Deserialize, Serialize)]
enum Backend {
    SDL3,
    XInput,
    Unknown,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Report {
    version: String,
    backend: Backend,
    controllers: u32,
    active_family: Option<Family>,
    multiplayer: bool,
    selection: Selection,
    enabled: bool,
    calibrating: bool,
    layer: Option<u16>,
    binding_resolved: bool,
    overrides_base: bool,
    duplicate_output: bool,
    last_windows_batch: Option<DeliveryView>,
}

fn valid(report: &str) -> bool {
    report.len() <= 2048
        && serde_json::from_str::<Report>(report).is_ok_and(|parsed| {
            parsed.version == env!("CARGO_PKG_VERSION")
                && serde_json::to_string_pretty(&parsed).is_ok_and(|text| text == report)
        })
}

#[tauri::command]
pub(crate) async fn export_diagnostics(
    window: tauri::Window,
    report: String,
) -> Result<bool, String> {
    if !valid(&report) {
        return Err(tr("Ungültiger Diagnosebericht", "Invalid diagnostic report").into());
    }
    crate::dialog::save(window, "yPadder-Diagnostics", "json", report.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_allows_only_the_preview_schema() {
        let report = Report {
            version: env!("CARGO_PKG_VERSION").into(),
            backend: Backend::SDL3,
            controllers: 2,
            active_family: Some(Family::Xbox),
            multiplayer: true,
            selection: Selection::Player,
            enabled: true,
            calibrating: false,
            layer: Some(2),
            binding_resolved: true,
            overrides_base: true,
            duplicate_output: false,
            last_windows_batch: Some(DeliveryView::default()),
        };
        let text = serde_json::to_string_pretty(&report).unwrap();
        assert!(valid(&text));
        for key in ["path", "serial", "history", "title", "macro", "outputs"] {
            assert!(!valid(&text.replacen('{', &format!("{{\"{key}\":[], "), 1)));
        }
        assert!(!valid(&text.replace("xbox", "SECRET")));
        assert!(!valid(&text.replace("accepted", "windowTitle")));
    }
}
