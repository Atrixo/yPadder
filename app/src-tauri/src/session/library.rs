use super::*;
use crate::{
    dialog,
    templates::{Catalog, EMBEDDED, MAX_BYTES, parse_catalog},
    tray,
};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    sync::Mutex,
};
use tauri::{AppHandle, State, Window};
use yp_formats::native::{from_toml, to_toml};
use yp_model::mapping::{MAX_MACRO_STEPS, Output};

static ACCESS: Mutex<()> = Mutex::new(());

fn cached(dir: &Path) -> Option<Catalog> {
    let mut text = String::new();
    fs::File::open(dir.join("catalog.json"))
        .ok()?
        .take((MAX_BYTES + 1) as u64)
        .read_to_string(&mut text)
        .ok()?;
    parse_catalog(&text).ok()
}

fn catalog(dir: &Path) -> Res<Catalog> {
    let built_in = parse_catalog(EMBEDDED)?;
    Ok(cached(dir)
        .filter(|c| c.revision > built_in.revision)
        .unwrap_or(built_in))
}

fn update(dir: &Path, text: &str) -> Res<Catalog> {
    let next = parse_catalog(text)?;
    let previous = catalog(dir)?;
    if next.revision < previous.revision {
        return Err(tr(
            "Der geladene Katalog ist älter als die lokale Version.",
            "The downloaded catalog is older than the local version.",
        )
        .into());
    }
    if next.revision == previous.revision {
        return Ok(previous);
    }
    let temp = dir.join("catalog.tmp");
    let result = fs::create_dir_all(dir).and_then(|_| {
        let mut file = fs::File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, dir.join("catalog.json"))
    });
    if result.is_err() {
        let _ = fs::remove_file(temp);
        return Err(tr(
            "Katalog konnte nicht gespeichert werden.",
            "Could not save catalog.",
        )
        .into());
    }
    Ok(next)
}

#[tauri::command]
pub(crate) fn profile_catalog() -> Res<Catalog> {
    let _guard = lock(&ACCESS);
    catalog(&crate::portable::dir().join("library"))
}

#[tauri::command]
pub(crate) fn cache_catalog(text: String) -> Res<Catalog> {
    let _guard = lock(&ACCESS);
    update(&crate::portable::dir().join("library"), &text)
}

fn save_copy(core: &Core, mapping: &Mapping) -> Res<String> {
    let _guard = lock(&core.current);
    core.store.create(mapping)
}

#[tauri::command]
pub(crate) fn save_catalog_profile(
    id: String,
    revision: u32,
    name: String,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<String> {
    let source = profile_catalog()?;
    let item = source
        .profiles
        .iter()
        .find(|p| source.revision == revision && p.id == id)
        .ok_or_else(|| {
            tr(
                "Bitte öffne die Profilbibliothek erneut.",
                "Please reopen the profile library.",
            )
            .to_owned()
        })?;
    let id = save_copy(&core, &item.mapping(&name)?)?;
    tray::refresh(&handle);
    Ok(id)
}

fn invalid() -> String {
    tr(
        "Ungültiges yPadder-Profil. Format, Version und Belegungen prüfen.",
        "Invalid yPadder profile. Check the format, version and bindings.",
    )
    .to_owned()
}

fn valid_text(s: &str) -> bool {
    s.chars().count() <= 200
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}

fn valid_value(v: &toml::Value) -> bool {
    match v {
        toml::Value::String(s) => valid_text(s),
        toml::Value::Float(f) => f.is_finite(),
        toml::Value::Array(a) => a.len() <= 4096 && a.iter().all(valid_value),
        toml::Value::Table(t) => t.iter().all(|(k, v)| {
            (k != "steps" || v.as_array().is_some_and(|a| a.len() <= MAX_MACRO_STEPS))
                && valid_value(v)
        }),
        _ => true,
    }
}

fn parse(text: &str) -> Res<Mapping> {
    if text.len() > MAX_BYTES {
        return Err(tr("Das Profil ist größer als 1 MiB.", "Profile exceeds 1 MiB.").into());
    }
    let text = text.trim_start_matches('\u{feff}');
    let value = toml::from_str::<toml::Value>(text).map_err(|_| invalid())?;
    if !valid_value(&value) {
        return Err(invalid());
    }
    let (m, warnings) = from_toml(text).map_err(|_| invalid())?;
    if !warnings.is_empty()
        || m.name.trim().is_empty()
        || m.bindings.iter().any(|b| {
            b.outputs.len() > 64
                || b.outputs
                    .iter()
                    .any(|o| matches!(o,Output::Move{speed,..} if *speed>20000))
        })
        || value
            .get("binding")
            .and_then(toml::Value::as_array)
            .map_or(0, Vec::len)
            != m.bindings.len()
    {
        return Err(invalid());
    }
    Ok(m)
}

fn warnings(m: &Mapping) -> Vec<&'static str> {
    let mut warnings = Vec::new();
    if m.bindings.iter().any(|b| !b.snippet.is_empty()) {
        warnings.push(tr("Das Profil enthält Textbausteine. Prüfe ihren Inhalt. Das Drücken der belegten Taste schreibt den Text ins aktive Fenster.", "The profile contains text snippets. Review their contents. Pressing the assigned button types the text into the active window."));
    }
    if !m.macros.is_empty() {
        warnings.push(tr("Makros können Text und vertrauliche Tastenfolgen enthalten. Prüfe alle Schritte vor dem Teilen oder Verwenden.","Macros may contain text and private keystrokes. Review every step before sharing or using this profile."));
    }
    let outputs = m.bindings.iter().flat_map(|b| &b.outputs).chain(
        m.radial
            .iter()
            .flat_map(|menu| &menu.sectors)
            .flat_map(|s| &s.outputs),
    );
    if outputs.map(|o| output_id(*o)).any(|id| {
        [
            "key:Meta",
            "key:Alt",
            "key:Control",
            "key:Delete",
            "key:Enter",
            "key:ContextMenu",
            "scancode:",
            "action:keyboard",
        ]
        .iter()
        .any(|prefix| id.starts_with(prefix))
    }) {
        warnings.push(tr(
            "Systemtasten oder Tastenkürzel können Programme und Fenster steuern.",
            "System keys or shortcuts can control applications and windows.",
        ));
    }
    if m.bindings
        .iter()
        .any(|b| b.toggle || b.turbo.is_some() || b.repeat_delay_ms.is_some())
        || m.macros
            .iter()
            .any(|mac| mac.repeat != yp_model::mapping::MacroRepeat::Once)
    {
        warnings.push(tr(
            "Diese Belegung kann Tasten halten oder Eingaben wiederholen.",
            "This mapping can hold keys or repeat input.",
        ));
    }
    warnings
}

#[derive(Serialize)]
pub(crate) struct Preview {
    profile: ProfileView,
    text: String,
    warnings: Vec<&'static str>,
}

fn preview(m: &Mapping) -> Preview {
    Preview {
        profile: view(0, "", m, Vec::new()),
        text: to_toml(m),
        warnings: warnings(m),
    }
}

#[tauri::command]
pub(crate) fn preview_shared_profile(text: String) -> Res<Preview> {
    parse(&text).map(|m| preview(&m))
}

fn import(core: &Core, text: &str, name: &str, reviewed: bool) -> Res<String> {
    let mut m = parse(text)?;
    if !reviewed && !warnings(&m).is_empty() {
        return Err(tr(
            "Bitte prüfe zuerst die Hinweise.",
            "Review the warnings first.",
        )
        .into());
    }
    let name = name.trim();
    if !valid_text(name) || name.is_empty() || name.chars().count() > 60 {
        return Err(tr(
            "Wähle einen Profilnamen mit 1 bis 60 Zeichen.",
            "Choose a profile name with 1 to 60 characters.",
        )
        .into());
    }
    m.name = name.to_owned();
    save_copy(core, &m)
}

#[tauri::command]
pub(crate) fn save_shared_profile(
    text: String,
    name: String,
    reviewed: bool,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<String> {
    let id = import(&core, &text, &name, reviewed)?;
    tray::refresh(&handle);
    Ok(id)
}

fn neutralize(m: &mut Mapping, keep_names: bool) {
    let label = |s: &mut String, fallback: String| {
        if !keep_names || !valid_text(s) || s.contains(['@', '/', '\\', ':']) || s.trim().is_empty()
        {
            *s = fallback;
        }
    };
    for binding in &mut m.bindings {
        binding.note.clear();
        label(&mut binding.action_name, String::new());
    }
    label(&mut m.name, tr("Geteiltes Profil", "Shared profile").into());
    for (i, l) in m.layers.iter_mut().enumerate() {
        label(
            &mut l.name,
            if i == 0 {
                yp_model::mapping::Layer::base().name
            } else {
                format!("{} {}", tr("Ebene", "Layer"), i + 1)
            },
        );
    }
    for (i, mac) in m.macros.iter_mut().enumerate() {
        label(&mut mac.name, format!("{} {}", tr("Makro", "Macro"), i + 1));
    }
    for (i, menu) in m.radial.iter_mut().enumerate() {
        label(&mut menu.name, format!("{} {}", tr("Menü", "Menu"), i + 1));
        for (n, sector) in menu.sectors.iter_mut().enumerate() {
            label(
                &mut sector.label,
                format!("{} {}", tr("Sektor", "Sector"), n + 1),
            );
        }
    }
}

fn outgoing(core: &Core, expected: &Expected, keep_names: bool, keep_text: bool) -> Res<Mapping> {
    let mut m = checked(&mut lock(&core.current), expected)?.mapping.clone();
    if !keep_text {
        m.bindings
            .retain(|b| b.snippet.is_empty() && !b.outputs.contains(&Output::Text));
    }
    neutralize(&mut m, keep_names);
    parse(&to_toml(&m))
}

#[tauri::command]
pub(crate) fn preview_profile_share(
    expected: Expected,
    keep_names: bool,
    keep_text: Option<bool>,
    core: State<'_, Core>,
) -> Res<Preview> {
    outgoing(&core, &expected, keep_names, keep_text.unwrap_or(false)).map(|m| preview(&m))
}

#[tauri::command]
pub(crate) async fn export_shared_profile(
    window: Window,
    expected: Expected,
    keep_names: bool,
    keep_text: Option<bool>,
    reviewed: bool,
    core: State<'_, Core>,
) -> Res<bool> {
    let m = outgoing(&core, &expected, keep_names, keep_text.unwrap_or(false))?;
    if !reviewed && !warnings(&m).is_empty() {
        return Err(tr(
            "Bitte prüfe zuerst die Hinweise.",
            "Review the warnings first.",
        )
        .into());
    }
    dialog::save(window, &m.name, "toml", to_toml(&m).as_bytes())
}

#[cfg(test)]
mod tests;
