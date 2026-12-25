use super::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use tauri::State;
use yp_formats::native::{from_toml, to_toml};
use yp_model::mapping::Binding;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum Source {
    Profile { id: String },
    Backup { id: String, stamp: u64 },
    Catalog { id: String, revision: u32 },
}

#[derive(Serialize)]
pub(crate) struct Preview {
    profile: ProfileView,
    fingerprint: String,
}

#[derive(Deserialize, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum Change {
    Binding {
        before: Option<usize>,
        after: Option<usize>,
    },
    Layer {
        index: usize,
    },
    Macro {
        index: usize,
    },
    Step {
        index: usize,
        step: usize,
    },
    Stick {
        index: usize,
    },
    Gyro,
    Touchpad,
    Radial,
    Timing,
    Thresholds,
    Access,
}

fn stale() -> String {
    tr(
        "Die Quelle hat sich geändert. Starte den Vergleich erneut.",
        "The source changed. Restart the comparison.",
    )
    .into()
}

fn invalid() -> String {
    tr(
        "Auswahl unvollständig. Prüfe die zugehörigen Ebenen, Makros und Belegungen.",
        "Incomplete selection. Check the related layers, macros and bindings.",
    )
    .into()
}

fn source_mapping(core: &Core, source: &Source) -> Res<Mapping> {
    match source {
        Source::Profile { id } => {
            let (mapping, warnings) = core.store.load(id)?;
            if !warnings.is_empty() {
                return Err(tr(
                    "Das Quellprofil enthält ungültige Einträge.",
                    "The source profile contains invalid entries.",
                )
                .into());
            }
            Ok(mapping)
        }
        Source::Backup { id, stamp } => core.store.backup(id, *stamp),
        Source::Catalog { id, revision } => {
            let catalog = library::profile_catalog()?;
            catalog
                .profiles
                .iter()
                .find(|p| catalog.revision == *revision && p.id == *id)
                .ok_or_else(stale)?
                .mapping(&id.chars().take(60).collect::<String>())
        }
    }
}

fn fingerprint(m: &Mapping) -> Res<String> {
    let source = serde_json::to_vec(&view(0, "", m, vec![])).map_err(|_| invalid())?;
    Ok(format!("{:x}", Sha256::digest(source)))
}

#[tauri::command]
pub(crate) fn preview_comparison(source: Source, core: State<'_, Core>) -> Res<Preview> {
    let m = source_mapping(&core, &source)?;
    Ok(Preview {
        profile: view(0, "", &m, vec![]),
        fingerprint: fingerprint(&m)?,
    })
}

fn same_slot(a: &Binding, b: &Binding) -> bool {
    a.control == b.control
        && a.chord == b.chord
        && a.layer == b.layer
        && trigger_id(a.trigger) == trigger_id(b.trigger)
        && a.slot == b.slot
}

fn reconcile<T: Clone>(
    local: &mut Vec<T>,
    source: &[T],
    indices: &[usize],
    update: impl Fn(&mut T, &T),
) -> Res<()> {
    for &i in indices {
        if let Some(value) = source.get(i) {
            if let Some(target) = local.get_mut(i) {
                update(target, value);
            } else if local.len() == i {
                local.push(value.clone());
            } else {
                return Err(invalid());
            }
        }
    }
    for &i in indices.iter().rev().filter(|&&i| i >= source.len()) {
        if local.len().checked_sub(1) != Some(i) {
            return Err(invalid());
        }
        local.pop();
    }
    Ok(())
}

fn merge(m: &mut Mapping, source: &Mapping, changes: &[Change]) -> Res<()> {
    let selected = changes.iter().copied().collect::<BTreeSet<_>>();
    if selected.is_empty() || selected.len() != changes.len() {
        return Err(invalid());
    }
    let mut layers = vec![];
    let mut macros = vec![];
    let mut remove = BTreeSet::new();
    let mut insert = vec![];
    let mut steps = std::collections::BTreeMap::<usize, Vec<usize>>::new();
    for change in selected {
        match change {
            Change::Layer { index } => layers.push(index),
            Change::Macro { index } => macros.push(index),
            Change::Step { index, step } => steps.entry(index).or_default().push(step),
            Change::Binding { before, after } => {
                let local = before
                    .map(|i| m.bindings.get(i).ok_or_else(invalid))
                    .transpose()?;
                let incoming = after
                    .map(|i| source.bindings.get(i).ok_or_else(invalid))
                    .transpose()?;
                let slot = local.or(incoming).ok_or_else(invalid)?;
                if m.bindings.iter().position(|b| same_slot(b, slot)) != before
                    || source.bindings.iter().position(|b| same_slot(b, slot)) != after
                {
                    return Err(invalid());
                }
                if let Some(i) = before {
                    remove.insert(i);
                }
                if let Some(b) = incoming {
                    insert.push(b.clone());
                }
            }
            Change::Stick { index } => {
                *m.sticks.get_mut(index).ok_or_else(invalid)? =
                    source.sticks.get(index).ok_or_else(invalid)?.clone()
            }
            Change::Gyro => m.gyro = source.gyro,
            Change::Touchpad => m.touchpad = source.touchpad,
            Change::Radial => m.radial.clone_from(&source.radial),
            Change::Timing => m.timing = source.timing,
            Change::Access => m.one_handed_ms = source.one_handed_ms,
            Change::Thresholds => m.trigger_threshold = source.trigger_threshold,
        }
    }
    for i in remove.into_iter().rev() {
        m.bindings.remove(i);
    }
    m.bindings.extend(insert);
    reconcile(&mut m.layers, &source.layers, &layers, |a, b| {
        a.clone_from(b)
    })?;
    reconcile(&mut m.macros, &source.macros, &macros, |a, b| {
        a.name.clone_from(&b.name);
        a.repeat = b.repeat;
    })?;
    for (index, selected_steps) in steps {
        let local = &mut m.macros.get_mut(index).ok_or_else(invalid)?.steps;
        let incoming = &source.macros.get(index).ok_or_else(invalid)?.steps;
        let mut removed = vec![];
        let initial = local.len();
        for step in selected_steps {
            match (step < initial, incoming.get(step)) {
                (true, Some(value)) => local[step] = *value,
                (false, Some(value)) => local.push(*value),
                (true, None) => removed.push(step),
                _ => return Err(invalid()),
            }
        }
        for i in removed.into_iter().rev() {
            local.remove(i);
        }
    }
    let text = to_toml(m);
    let (checked, warnings) = from_toml(&text).map_err(|_| invalid())?;
    if !warnings.is_empty()
        || checked.bindings.len() != m.bindings.len()
        || to_toml(&checked) != text
    {
        return Err(invalid());
    }
    Ok(())
}

fn apply(
    core: &Core,
    expected: &Expected,
    source: &Source,
    stamp: &str,
    changes: &[Change],
) -> Res<ProfileView> {
    let incoming = source_mapping(core, source)?;
    if fingerprint(&incoming)? != stamp {
        return Err(stale());
    }
    edit(core, expected, |mapping| merge(mapping, &incoming, changes))
}

#[tauri::command]
pub(crate) fn apply_comparison(
    expected: Expected,
    source: Source,
    fingerprint: String,
    changes: Vec<Change>,
    core: State<'_, Core>,
) -> Res<ProfileView> {
    apply(&core, &expected, &source, &fingerprint, &changes)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{expected, fixture};
    use super::*;
    use yp_model::ids::{parse_control, parse_output};
    use yp_model::mapping::{Layer, Macro, MacroStep};

    fn sample() -> Mapping {
        let mut m = Mapping {
            name: "local".into(),
            macros: vec![Macro {
                name: "attack".into(),
                steps: vec![MacroStep::Wait(30), MacroStep::Wait(80)],
                ..Default::default()
            }],
            ..Default::default()
        };
        m.bind(
            parse_control("button.south").unwrap(),
            [parse_output("key:Space").unwrap()],
        );
        m
    }

    #[test]
    fn comparison_detects_source_reordering_even_with_the_same_saved_contents() {
        let mut source = sample();
        source.bind(
            parse_control("button.east").unwrap(),
            [parse_output("key:KeyE").unwrap()],
        );
        let stamp = fingerprint(&source).unwrap();
        let file = to_toml(&source);
        source.bindings.reverse();
        assert_eq!(file, to_toml(&source));
        assert_ne!(stamp, fingerprint(&source).unwrap());
    }

    #[test]
    fn comparison_copies_a_binding_and_one_macro_step_as_one_edit() {
        let (_dir, core) = fixture();
        let initial = sample();
        let local = core.create(initial.clone(), vec![]).unwrap();
        let mut other = initial.clone();
        other.name = "source".into();
        other.macros[0].steps = vec![MacroStep::Wait(90), MacroStep::Wait(120)];
        other.bindings[0].action_name = "Jump".into();
        let id = core.store.create(&other).unwrap();
        let changes = [
            Change::Step { index: 0, step: 1 },
            Change::Binding {
                before: Some(0),
                after: Some(0),
            },
        ];
        let saved = apply(
            &core,
            &expected(&local),
            &Source::Profile { id },
            &fingerprint(&other).unwrap(),
            &changes,
        )
        .unwrap();
        assert_eq!(saved.name, "local");
        assert_eq!(saved.bindings[0].action_name, "Jump");
        assert_eq!(saved.macros[0].steps[0].id, "wait:30");
        assert_eq!(saved.macros[0].steps[1].id, "wait:120");
        let backup = core.store.backups().unwrap().remove(0);
        assert_eq!(
            source_mapping(
                &core,
                &Source::Backup {
                    id: backup.id,
                    stamp: backup.stamp
                }
            )
            .unwrap(),
            initial
        );
        assert!(saved.can_undo);
        let undone = step(&core, &expected(&saved), true).unwrap();
        assert!(undone.can_redo && !undone.can_undo);
        assert_eq!(core.store.load(&local.id).unwrap().0, initial);
        assert_eq!(core.shared.published_mapping().unwrap(), initial);
    }

    #[test]
    fn comparison_rejects_stale_incomplete_and_failed_writes_without_publishing() {
        let (_dir, core) = fixture();
        let initial = sample();
        let local = core.create(initial.clone(), vec![]).unwrap();
        let next = edit(&core, &expected(&local), |m| {
            m.name = "temp".into();
            Ok(())
        })
        .unwrap();
        let before = step(&core, &expected(&next), true).unwrap();
        let mut other = initial.clone();
        other.name = "source".into();
        other.layers.push(Layer::new("new"));
        other.bindings[0].layer = 1;
        let source = Source::Profile {
            id: core.store.create(&other).unwrap(),
        };
        let change = Change::Binding {
            before: None,
            after: Some(0),
        };
        let batch = [Change::Layer { index: 1 }, change];
        let stamp = fingerprint(&other).unwrap();
        let apply_to = |v: &ProfileView, token: &str, items: &[Change]| {
            apply(&core, &expected(v), &source, token, items)
        };
        let history = core.store.backups().unwrap().len();
        assert!(apply_to(&before, &stamp, &[change]).is_err());
        assert!(apply_to(&local, &stamp, &batch).is_err());
        assert!(apply_to(&before, "stale", &batch).is_err());
        assert!(apply_to(&before, &stamp, &[Change::Stick { index: 2 }]).is_err());
        let tmp = core.store.dir().join("local.tmp");
        std::fs::create_dir(&tmp).unwrap();
        assert!(apply_to(&before, &stamp, &batch).is_err());
        assert_eq!(core.store.backups().unwrap().len(), history);
        assert_eq!(core.shared.published_mapping().unwrap(), initial);
        assert_eq!(core.store.load(&local.id).unwrap().0, initial);
        let unchanged = checked(&mut lock(&core.current), &expected(&before))
            .unwrap()
            .view();
        assert!(!unchanged.can_undo && unchanged.can_redo);
        std::fs::remove_dir(&tmp).unwrap();
        let saved = apply_to(&before, &stamp, &batch).unwrap();
        assert_eq!(saved.layers.len(), 2);
        assert_eq!(saved.bindings.len(), 2);
        assert!(saved.can_undo && !saved.can_redo);
    }
}
