use super::*;
use crate::{profiles::ProfileInfo, templates, tray};
use tauri::{AppHandle, Emitter, State};
use yp_formats::native::parse_repeat;
use yp_model::ids::{parse_control, parse_output, parse_step};
use yp_model::mapping::{
    Binding, Layer, MAX_LAYERS, MAX_MACRO_STEPS, MAX_MACROS, Macro, Output, Turbo,
};
use yp_model::trf;
#[tauri::command]
pub(crate) fn organize_profile(
    id: String,
    folder: Option<String>,
    favorite: Option<bool>,
    core: State<'_, Core>,
) -> Res<()> {
    core.store.organize(&id, folder, favorite)
}

#[tauri::command]
pub(crate) fn list_profiles(core: State<'_, Core>) -> Vec<ProfileInfo> {
    core.store.list()
}

#[tauri::command]
pub(crate) fn open_profile(
    id: String,
    lock: Option<bool>,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let v = core.open_with_lock(&id, lock.unwrap_or_default())?;
    if lock == Some(true) {
        let _ = handle.emit("status", core.status());
    }
    tray::refresh(&handle);
    Ok(v)
}

#[tauri::command]
pub(crate) fn create_profile(
    name: String,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let name = name.trim();
    let mapping = Mapping {
        name: if name.is_empty() {
            tr("Neues Profil", "New profile").into()
        } else {
            name.to_owned()
        },
        ..Mapping::default()
    };
    let v = core.create(mapping, Vec::new())?;
    tray::refresh(&handle);
    Ok(v)
}

#[tauri::command]
pub(crate) fn rename_profile(
    expected: Expected,
    name: String,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let name: String = name.trim().chars().take(60).collect();
    if name.is_empty() {
        return Err(tr(
            "Der Name darf nicht leer sein",
            "The name must not be empty",
        )
        .into());
    }
    let v = edit(&core, &expected, |m| {
        m.name = name;
        Ok(())
    })?;
    tray::refresh(&handle);
    Ok(v)
}

#[tauri::command]
pub(crate) fn delete_profile(
    expected: Expected,
    id: String,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<Vec<ProfileInfo>> {
    let mut current = lock(&core.current);
    checked(&mut current, &expected)?;
    if id != expected.id {
        return Err(tr("Falsches Profil", "Wrong profile").into());
    }
    core.store.delete(&id)?;
    core.shared.forget_dualsense(&id);
    *current = None;
    {
        let mut s = lock(&core.settings);
        core.shared.set_mapping("", Mapping::default());
        s.players.retain(|p| p.profile != id);
        core.shared.configure_players(&s, &core.store);
        s.rules.retain(|r| r.profile != id);
        s.steam_profiles.retain(|_, profile| *profile != id);
        if s.default_profile.as_deref() == Some(id.as_str()) {
            s.default_profile = None;
        }
        if s.last_profile.as_deref() == Some(id.as_str()) {
            s.last_profile = None;
        }
        let _ = settings::save_to(&core.settings_path, &s);
    }
    drop(current);
    tray::refresh(&handle);
    Ok(core.store.list())
}

#[tauri::command]
pub(crate) fn undo(
    expected: Expected,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let v = step(&core, &expected, true)?;
    tray::refresh(&handle);
    Ok(v)
}

#[tauri::command]
pub(crate) fn redo(
    expected: Expected,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let v = step(&core, &expected, false)?;
    tray::refresh(&handle);
    Ok(v)
}

fn parse_chord(chord: Option<&str>, control: Control) -> Res<Option<yp_model::input::Button>> {
    match chord.map(parse_control) {
        None => Ok(None),
        Some(Some(Control::Button(b))) if Control::Button(b) != control => Ok(Some(b)),
        Some(Some(Control::Button(_))) => Err(tr(
            "Eine Taste kann nicht mit sich selbst kombiniert werden",
            "A button cannot be combined with itself",
        )
        .into()),
        Some(_) => Err(tr(
            "Für Kombinationen sind nur Tasten möglich",
            "Only buttons can be used for combinations",
        )
        .into()),
    }
}

fn build_binding(input: &BindingInput, m: &Mapping) -> Res<Option<Binding>> {
    let c = parse_control(&input.control).ok_or_else(|| {
        trf!(
            "Unbekanntes Bedienelement {:?}",
            "Unknown control {:?}",
            input.control
        )
    })?;
    let chord = parse_chord(input.chord.as_deref(), c)?;
    let trigger = input
        .options
        .parse(&input.trigger, input.hold_ms, c)
        .ok_or_else(|| {
            trf!(
                "Ungültiger Auslöser {:?} für diese Eingabe",
                "Invalid trigger {:?} for this input",
                input.trigger
            )
        })?;
    let outs = input
        .outputs
        .iter()
        .map(|o| {
            parse_output(o).ok_or_else(|| {
                trf!(
                    "Diese Taste wird nicht unterstützt: {o}",
                    "This key is not supported: {o}"
                )
            })
        })
        .collect::<Res<Vec<_>>>()?;
    if usize::from(input.layer) >= m.layers.len() {
        return Err(trf!(
            "Ebene {} existiert nicht",
            "Layer {} does not exist",
            u32::from(input.layer) + 1
        ));
    }
    if outs
        .iter()
        .any(|o| matches!(o, Output::Layer { layer: l, .. } if usize::from(*l) >= m.layers.len()))
    {
        return Err(tr(
            "Die Ziel-Ebene existiert nicht",
            "The target layer does not exist",
        )
        .into());
    }
    if outs
        .iter()
        .any(|o| matches!(o, Output::Macro(i) if usize::from(*i) >= m.macros.len()))
    {
        return Err(tr("Dieses Makro existiert nicht", "This macro does not exist").into());
    }
    if outs.is_empty() {
        return Ok(None);
    }
    if input.action_name.chars().count() > 90
        || input.note.chars().count() > 200
        || input
            .action_name
            .chars()
            .chain(input.note.chars())
            .any(char::is_control)
    {
        return Err(tr(
            "Ungültiger Aktionsname oder ungültige Notiz.",
            "Invalid action name or note.",
        )
        .into());
    }
    let turbo = input.turbo_hz.map(|hz| Turbo {
        rate_hz: hz.clamp(1, 50),
        duty_pct: input.turbo_duty.unwrap_or(50).clamp(5, 95),
    });
    let binding = Binding::new(c, outs)
        .with_snippet(input.snippet.clone())
        .describe(
            input.action_name.trim().to_owned(),
            input.note.trim().to_owned(),
        )
        .layer(input.layer)
        .trigger(trigger)
        .slot(input.options.slot)
        .cycle(input.options.cycle)
        .repeat_delay(input.options.delay)
        .toggle(input.toggle)
        .turbo(turbo)
        .chord(chord);
    if !binding.valid_snippet() {
        return Err(tr(
            "Textbausteine benötigen eine einzelne Druckbelegung ohne Wiederholung.",
            "Text snippets require a single press binding without repeat.",
        )
        .into());
    }
    Ok(Some(binding))
}

#[tauri::command]
pub(crate) fn replace_bindings(
    expected: Expected,
    controls: Vec<String>,
    layer: u8,
    bindings: Vec<BindingInput>,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    let targets = controls
        .iter()
        .map(|c| {
            parse_control(c)
                .ok_or_else(|| trf!("Unbekanntes Bedienelement {c:?}", "Unknown control {c:?}"))
        })
        .collect::<Res<Vec<_>>>()?;
    edit(&core, &expected, |m| {
        if usize::from(layer) >= m.layers.len() {
            return Err(trf!(
                "Ebene {} existiert nicht",
                "Layer {} does not exist",
                u32::from(layer) + 1
            ));
        }
        let built = bindings
            .iter()
            .map(|b| build_binding(&BindingInput { layer, ..b.clone() }, m))
            .collect::<Res<Vec<_>>>()?;
        if built
            .iter()
            .flatten()
            .any(|b| !targets.contains(&b.control))
        {
            return Err(tr("Ungültiges Einfügeziel", "Invalid paste target").into());
        }
        let mut occupied = std::collections::BTreeSet::new();
        if built
            .iter()
            .flatten()
            .any(|b| !occupied.insert((b.control, b.chord, trigger_id(b.trigger), b.slot)))
        {
            return Err(tr("Doppelter Auslöser", "Duplicate trigger").into());
        }
        m.bindings
            .retain(|b| !(b.layer == layer && targets.contains(&b.control)));
        m.bindings.extend(built.into_iter().flatten());
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn duplicate_profile(
    expected: Expected,
    name: String,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let mut slot = lock(&core.current);
    let mut mapping = checked(&mut slot, &expected)?.mapping.clone();
    let name: String = name.trim().chars().take(60).collect();
    mapping.name = if name.is_empty() {
        trf!("{} (Kopie)", "{} (copy)", mapping.name)
    } else {
        name
    };
    let id = core.store.create(&mapping)?;
    let v = core.activate(&mut slot, id, mapping, Vec::new());
    drop(slot);
    tray::refresh(&handle);
    Ok(v)
}

#[tauri::command]
pub(crate) fn open_profiles_folder(core: State<'_, Core>) -> Res<()> {
    std::process::Command::new("explorer")
        .arg(core.store.dir())
        .spawn()
        .map(|_| ())
        .map_err(|e| {
            trf!(
                "Der Profilordner konnte nicht geöffnet werden: {e}",
                "The profile folder could not be opened: {e}"
            )
        })
}

fn layer_name(name: &str, fallback: usize) -> String {
    let name = name.trim();
    if name.is_empty() {
        trf!("Ebene {fallback}", "Layer {fallback}")
    } else {
        name.chars().take(40).collect()
    }
}

#[tauri::command]
pub(crate) fn set_radial(
    expected: Expected,
    menus: Vec<yp_formats::radial::MenuConfig>,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        m.radial = yp_formats::radial::parse(menus, m.macros.len())?;
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn save_macro(
    expected: Expected,
    index: Option<u16>,
    input: MacroInput,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    let repeat = parse_repeat(&input.repeat)
        .ok_or_else(|| format!("Unbekannte Wiederholung {:?}", input.repeat))?;
    if input.steps.len() > MAX_MACRO_STEPS {
        return Err(format!(
            "Ein Makro hat höchstens {MAX_MACRO_STEPS} Schritte"
        ));
    }
    let steps = input
        .steps
        .iter()
        .map(|id| {
            parse_step(id).ok_or_else(|| {
                trf!(
                    "Dieser Schritt wird nicht unterstützt: {id}",
                    "This step is not supported: {id}"
                )
            })
        })
        .collect::<Res<Vec<_>>>()?;
    edit(&core, &expected, |m| {
        let name = {
            let n = input.name.trim();
            if n.is_empty() {
                trf!(
                    "Makro {}",
                    "Macro {}",
                    index.map_or(m.macros.len(), usize::from) + 1
                )
            } else {
                n.chars().take(60).collect()
            }
        };
        let mac = Macro {
            name,
            repeat,
            steps,
        };
        match index {
            Some(i) => {
                *m.macros.get_mut(usize::from(i)).ok_or_else(|| {
                    tr("Dieses Makro existiert nicht", "This macro does not exist")
                })? = mac;
            }
            None => {
                m.add_macro(mac).ok_or_else(|| {
                    trf!(
                        "Mehr als {MAX_MACROS} Makros sind nicht möglich",
                        "More than {MAX_MACROS} macros are not possible"
                    )
                })?;
            }
        }
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn delete_macro(
    expected: Expected,
    index: u16,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        m.remove_macro(index)
            .then_some(())
            .ok_or_else(|| tr("Dieses Makro existiert nicht", "This macro does not exist").into())
    })
}

#[tauri::command]
pub(crate) fn add_layer(
    expected: Expected,
    name: String,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        let layer = Layer::new(layer_name(&name, m.layers.len() + 1));
        m.add_layer(layer).map(|_| ()).ok_or_else(|| {
            trf!(
                "Mehr als {MAX_LAYERS} Ebenen sind nicht möglich",
                "More than {MAX_LAYERS} layers are not possible"
            )
        })
    })
}

#[tauri::command]
pub(crate) fn update_layer(
    expected: Expected,
    index: u8,
    name: String,
    transparent: bool,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        let i = usize::from(index);
        let fallback = i + 1;
        let layer = m
            .layers
            .get_mut(i)
            .ok_or_else(|| tr("Diese Ebene existiert nicht", "This layer does not exist"))?;
        layer.name = layer_name(&name, fallback);
        if i > 0 {
            layer.transparent = transparent;
        }
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn delete_layer(
    expected: Expected,
    index: u8,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        m.remove_layer(index).then_some(()).ok_or_else(|| {
            tr(
                "Diese Ebene kann nicht gelöscht werden",
                "This layer cannot be deleted",
            )
            .into()
        })
    })
}

#[tauri::command]
pub(crate) fn set_one_handed(
    expected: Expected,
    window_ms: Option<u16>,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        m.one_handed_ms = window_ms.map(|v| v.clamp(500, 5000));
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn set_gyro(
    expected: Expected,
    gyro: GyroConfig,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        m.gyro = (&gyro).into();
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn set_touchpad(
    expected: Expected,
    touchpad: TouchpadConfig,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| {
        m.touchpad = (&touchpad).into();
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn set_stick(
    expected: Expected,
    side: String,
    stick: StickConfig,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    let i = match side.as_str() {
        "left" => 0,
        "right" => 1,
        _ => return Err(format!("Unbekannter Stick {side:?}")),
    };
    edit(&core, &expected, |m| {
        m.sticks[i] = (&stick).into();
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn set_binding(
    expected: Expected,
    binding: BindingInput,
    back: Option<BindingInput>,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    edit(&core, &expected, |m| apply_pair(m, &binding, back.as_ref()))
}

pub(super) fn apply_pair(
    m: &mut Mapping,
    binding: &BindingInput,
    back: Option<&BindingInput>,
) -> Res<()> {
    apply_binding(m, binding)?;
    if let Some(back) = back {
        apply_binding(m, back)?;
    }
    Ok(())
}

fn apply_binding(m: &mut Mapping, binding: &BindingInput) -> Res<()> {
    let c = parse_control(&binding.control).ok_or_else(|| {
        trf!(
            "Unbekanntes Bedienelement {:?}",
            "Unknown control {:?}",
            binding.control
        )
    })?;
    let trigger = binding
        .options
        .parse(&binding.trigger, binding.hold_ms, c)
        .ok_or_else(|| {
            trf!(
                "Ungültiger Auslöser {:?} für diese Eingabe",
                "Invalid trigger {:?} for this input",
                binding.trigger
            )
        })?;
    let kind = trigger_id(trigger);
    let chord = parse_chord(binding.chord.as_deref(), c)?;

    let built = build_binding(binding, m)?;
    m.bindings.retain(|b| {
        !(b.control == c
            && b.layer == binding.layer
            && b.chord == chord
            && b.slot == binding.options.slot
            && trigger_id(b.trigger) == kind)
    });
    m.bindings.extend(built);
    Ok(())
}

#[tauri::command]
pub(crate) fn current_profile(core: State<'_, Core>) -> Option<ProfileView> {
    lock(&core.current).as_ref().map(Current::view)
}

#[tauri::command]
pub(crate) fn create_desktop_profile(core: State<'_, Core>, handle: AppHandle) -> Res<ProfileView> {
    create_template_profile("desktop".into(), "Desktop".into(), core, handle)
}

#[tauri::command]
pub(crate) fn create_template_profile(
    id: String,
    name: String,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let mapping = templates::build(&id, &name)?;
    let v = core.create(mapping, Vec::new())?;
    tray::refresh(&handle);
    Ok(v)
}

#[tauri::command]
pub(crate) async fn list_backups(core: State<'_, Core>) -> Res<Vec<crate::profiles::Backup>> {
    let dir = core.store.dir().to_owned();
    tauri::async_runtime::spawn_blocking(move || crate::Store::new(dir).backups())
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(crate) fn restore_backup(
    id: String,
    stamp: u64,
    expected: Option<Expected>,
    core: State<'_, Core>,
    handle: AppHandle,
) -> Res<ProfileView> {
    let view = restore(&core, &id, stamp, expected.as_ref())?;
    tray::refresh(&handle);
    Ok(view)
}

pub(super) fn restore(
    core: &Core,
    id: &str,
    stamp: u64,
    expected: Option<&Expected>,
) -> Res<ProfileView> {
    let mut snapshot = core.store.backup(id, stamp)?;
    if let Some(expected) = expected {
        if id != expected.id {
            return Err(tr("Falsches Profil", "Wrong profile").into());
        }
        edit(core, expected, |mapping| {
            *mapping = snapshot;
            Ok(())
        })
    } else {
        snapshot.name = trf!("{} (Sicherung)", "{} (backup)", snapshot.name);
        core.create(snapshot, vec![])
    }
}
