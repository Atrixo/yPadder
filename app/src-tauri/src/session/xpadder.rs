use super::*;
use crate::{dialog, tray};
use tauri::{AppHandle, State, Window};
use yp_formats::xpadder::{
    ConvertNote, Profile, SET_COUNT, Set, Slot, Target, from_mapping, to_mapping,
};

#[derive(Serialize)]
pub(crate) struct Summary {
    sets: Vec<SetSummary>,
    notes: Vec<String>,
    original: bool,
}

#[derive(Serialize)]
struct SetSummary {
    number: usize,
    name: String,
    count: usize,
    entries: Vec<String>,
}

fn assignments(set: &Set) -> Vec<String> {
    Target::all()
        .zip(&set.assignments)
        .filter_map(|(target, a)| {
            let mut parts = Vec::new();
            if !a.slots.is_empty() {
                parts.push(Slot::format_list(&a.slots));
            }
            if let Some(dest) = a.set_select {
                parts.push(format!("Set {}", dest + 1));
            }
            if a.rumble {
                parts.push(tr("Vibration", "Rumble").into())
            }
            if parts.is_empty() {
                return None;
            }
            if a.toggle {
                parts.push(tr("Umschalten", "Toggle").into())
            }
            if a.turbo {
                parts.push("Turbo".into())
            }
            Some(format!("{target} → {}", parts.join(" · ")))
        })
        .collect()
}

fn messages(notes: Vec<ConvertNote>) -> Vec<String> {
    notes
        .into_iter()
        .map(|n| match n.target {
            Some(t) => format!("{t} · {}", n.message),
            None => n.message.to_owned(),
        })
        .collect()
}

fn parse(bytes: &[u8], set: usize) -> Res<(Mapping, Summary)> {
    if bytes.len() > 2 * 1024 * 1024 {
        return Err(tr("Das Profil ist größer als 2 MB", "Profile exceeds 2 MB").into());
    }
    if !(1..=SET_COUNT).contains(&set) {
        return Err(tr("Ungültiges Set", "Invalid set").into());
    }
    let invalid = || {
        tr(
            "Keine gültige Xpadder-Profildatei",
            "Invalid Xpadder profile file",
        )
        .to_string()
    };
    let doc = yp_formats::xpadder::Document::from_bytes(bytes).map_err(|_| invalid())?;
    if doc.lines.len() > 8192
        || doc
            .entries()
            .any(|(k, v)| k.len() > 256 || v.len() > 32_768 || v.matches(',').count() > 2048)
    {
        return Err(tr(
            "Zu viele Slots oder überlange Profilfelder",
            "Too many slots or oversized profile fields",
        )
        .into());
    }
    let (profile, warnings) = Profile::from_document(&doc).map_err(|_| invalid())?;
    let (mapping, converted) = to_mapping(&profile, set - 1);
    let mut notes = messages(converted);
    for w in warnings.into_iter().take(128) {
        notes.push(format!(
            "{} · {}",
            w.key,
            tr(w.message, "Invalid entry, check original")
        ));
    }
    let sets = std::iter::once(set)
        .chain((1..=mapping.layers.len()).filter(|&n| n != set))
        .enumerate()
        .map(|(i, number)| SetSummary {
            number,
            entries: assignments(&profile.sets[number - 1]),
            name: profile.sets[number - 1]
                .settings
                .name
                .clone()
                .unwrap_or_default(),
            count: mapping
                .bindings
                .iter()
                .filter(|b| usize::from(b.layer) == i)
                .count()
                + if i == 0 {
                    mapping.sticks.iter().filter(|s| s.mouse.is_some()).count() * 4
                } else {
                    0
                },
        })
        .collect();
    Ok((
        mapping,
        Summary {
            sets,
            notes,
            original: false,
        },
    ))
}

#[tauri::command]
pub(crate) fn preview_xpadder_profile(bytes: Vec<u8>, set: usize) -> Res<Summary> {
    parse(&bytes, set).map(|(_, summary)| summary)
}

#[tauri::command]
pub(crate) fn import_xpadder_profile(
    bytes: Vec<u8>,
    name: String,
    set: Option<usize>,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let (mut mapping, summary) = parse(&bytes, set.unwrap_or(1))?;
    mapping.name = name.trim().chars().take(60).collect();
    if mapping.name.is_empty() {
        return Err(tr(
            "Der Name darf nicht leer sein",
            "The name must not be empty",
        )
        .into());
    }
    let mut slot = lock(&core.current);
    let id = core.store.import_xpadder(&mapping, &bytes)?;
    let v = core.activate(&mut slot, id, mapping, summary.notes);
    drop(slot);
    tray::refresh(&handle);
    Ok(v)
}

#[tauri::command]
pub(crate) fn preview_xpadder_export(expected: Expected, core: State<'_, Core>) -> Res<Summary> {
    let m = checked(&mut lock(&core.current), &expected)?
        .mapping
        .clone();
    let (p, notes) = from_mapping(&m);
    let sets = p
        .sets
        .iter()
        .take(m.layers.len())
        .enumerate()
        .map(|(i, set)| SetSummary {
            number: i + 1,
            entries: assignments(set),
            name: set.settings.name.clone().unwrap_or_default(),
            count: set
                .assignments
                .iter()
                .filter(|a| !a.slots.is_empty() || a.set_select.is_some() || a.rumble)
                .count(),
        })
        .collect();
    Ok(Summary {
        sets,
        notes: messages(notes),
        original: core.store.xpadder_original(&expected.id)?.is_file(),
    })
}

#[tauri::command]
pub(crate) async fn export_xpadder_profile(
    window: Window,
    expected: Expected,
    original: bool,
    core: State<'_, Core>,
) -> Res<bool> {
    let m = checked(&mut lock(&core.current), &expected)?
        .mapping
        .clone();
    let (name, bytes) = if original {
        let path = core.store.xpadder_original(&expected.id)?;
        (
            format!("{} - Original", m.name),
            std::fs::read(path).map_err(|e| e.to_string())?,
        )
    } else {
        let bytes = from_mapping(&m).0.to_bytes();
        (m.name, bytes)
    };
    dialog::save(window, &name, "xpadderprofile", &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::Store;
    #[test]
    fn preview_then_import_and_preserve_original() {
        let bytes=b"DataType=Profile\r\nSet1Button1Slots=Q\r\nSet8Name=Arena\r\nSet8Button2Slots=E\r\nExtra=ok\r\n";
        let (mut mapping, summary) = parse(bytes, 8).unwrap();
        assert_eq!(summary.sets.len(), 8);
        assert_eq!(summary.sets[0].number, 8);
        assert_eq!(summary.notes.len(), 1);
        assert_eq!(mapping.layers[0].name, "Arena");
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().into());
        let id = store.import_xpadder(&mapping, bytes).unwrap();
        mapping.name = "Arena 2".into();
        store.save(&id, &mapping).unwrap();
        assert_eq!(store.load(&id).unwrap().0, mapping);
        assert_eq!(
            std::fs::read(store.xpadder_original(&id).unwrap()).unwrap(),
            bytes
        );
        assert!(parse(bytes, 9).is_err());
        assert!(parse(b"DataType=Controller", 1).is_err());
    }
}
