use super::{AutoSwitch, Core, Res, lock, settings};
use serde::{Deserialize, Serialize};
use yp_formats::native::{
    GyroConfig, StickConfig, TouchpadConfig, TriggerOptions, repeat_id, trigger_id,
};
use yp_model::i18n::tr;
use yp_model::ids::{control_id, output_id, output_label, step_id, step_label};
use yp_model::mapping::{Control, Mapping, Trigger};

pub(super) mod commands;
pub(super) mod comparison;
pub(super) mod library;
pub(super) mod xpadder;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct OutputView {
    id: String,
    label: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct BindingView {
    snippet: String,
    action_name: String,
    note: String,
    control: String,
    layer: u8,
    chord: Option<String>,
    trigger: &'static str,
    hold_ms: Option<u16>,
    options: TriggerOptions,
    toggle: bool,
    turbo_hz: Option<u8>,
    turbo_duty: Option<u8>,
    outputs: Vec<OutputView>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(super) struct BindingInput {
    #[serde(default)]
    snippet: String,
    #[serde(default)]
    action_name: String,
    #[serde(default)]
    note: String,
    control: String,
    #[serde(default)]
    layer: u8,
    #[serde(default)]
    chord: Option<String>,
    trigger: String,
    hold_ms: Option<u16>,
    #[serde(default)]
    options: TriggerOptions,
    toggle: bool,
    turbo_hz: Option<u8>,
    turbo_duty: Option<u8>,
    outputs: Vec<String>,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(tag = "source", rename_all = "camelCase")]
pub(crate) enum Selection {
    Opened,
    Restored,
    Rule { number: usize },
    Steam,
    Default,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    selection: Selection,
    pub(crate) revision: u64,
    pub(crate) id: String,
    pub(crate) name: String,
    radial: Vec<yp_formats::radial::MenuConfig>,
    layers: Vec<LayerView>,
    macros: Vec<MacroView>,
    bindings: Vec<BindingView>,
    one_handed_ms: Option<u16>,
    timing: [u16; 3],
    thresholds: [f32; 2],
    sticks: [StickConfig; 2],
    gyro: GyroConfig,
    touchpad: TouchpadConfig,
    notes: Vec<String>,
    can_undo: bool,
    can_redo: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct StepView {
    id: String,
    label: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct MacroView {
    name: String,
    repeat: &'static str,
    duration_ms: u32,
    steps: Vec<StepView>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MacroInput {
    name: String,
    repeat: String,
    steps: Vec<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LayerView {
    name: String,
    transparent: bool,
}

const HISTORY: usize = 100;

#[derive(Deserialize, Clone)]
pub(super) struct Expected {
    id: String,
    revision: u64,
}

fn next_revision() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub(super) struct Current {
    selection: Selection,
    revision: u64,
    id: String,
    mapping: Mapping,
    undo: Vec<Mapping>,
    redo: Vec<Mapping>,
}

impl Current {
    fn view(&self) -> ProfileView {
        let mut v = view(self.revision, &self.id, &self.mapping, Vec::new());
        v.selection = self.selection;
        v.can_undo = !self.undo.is_empty();
        v.can_redo = !self.redo.is_empty();
        v
    }
}

fn view(revision: u64, id: &str, m: &Mapping, notes: Vec<String>) -> ProfileView {
    ProfileView {
        selection: Selection::Opened,
        revision,
        id: id.to_owned(),
        name: m.name.clone(),
        radial: m.radial.iter().map(Into::into).collect(),
        layers: m
            .layers
            .iter()
            .map(|l| LayerView {
                name: l.name.clone(),
                transparent: l.transparent,
            })
            .collect(),
        macros: m
            .macros
            .iter()
            .map(|mac| MacroView {
                name: mac.name.clone(),
                repeat: repeat_id(mac.repeat),
                duration_ms: mac.duration_ms(),
                steps: mac
                    .steps
                    .iter()
                    .map(|s| StepView {
                        id: step_id(*s),
                        label: step_label(*s),
                    })
                    .collect(),
            })
            .collect(),
        bindings: m
            .bindings
            .iter()
            .map(|b| BindingView {
                snippet: b.snippet.clone(),
                action_name: b.action_name.clone(),
                note: b.note.clone(),
                control: control_id(b.control),
                layer: b.layer,
                chord: b.chord.map(|c| control_id(Control::Button(c))),
                trigger: trigger_id(b.trigger),
                options: TriggerOptions::from(b),
                hold_ms: match b.trigger {
                    Trigger::Hold { ms } => Some(ms),
                    _ => None,
                },
                toggle: b.toggle,
                turbo_hz: b.turbo.map(|t| t.rate_hz),
                turbo_duty: b.turbo.map(|t| t.duty_pct),
                outputs: b
                    .outputs
                    .iter()
                    .map(|o| OutputView {
                        id: output_id(*o),
                        label: output_label(*o),
                    })
                    .collect(),
            })
            .collect(),
        one_handed_ms: m.one_handed_ms,
        timing: [m.timing.tap_ms, m.timing.double_tap_ms, m.timing.pulse_ms],
        thresholds: m.trigger_threshold,
        sticks: [(&m.sticks[0]).into(), (&m.sticks[1]).into()],
        gyro: (&m.gyro).into(),
        touchpad: (&m.touchpad).into(),
        notes,
        can_undo: false,
        can_redo: false,
    }
}

fn checked<'a>(slot: &'a mut Option<Current>, expected: &Expected) -> Res<&'a mut Current> {
    slot.as_mut()
        .filter(|c| c.id == expected.id && c.revision == expected.revision)
        .ok_or_else(|| {
            tr(
                "Das Profil hat sich geändert. Bitte versuche es erneut.",
                "The profile changed. Please try again.",
            )
            .into()
        })
}

impl Core {
    fn activate(
        &self,
        slot: &mut Option<Current>,
        id: String,
        mapping: Mapping,
        notes: Vec<String>,
    ) -> ProfileView {
        let current = Current {
            selection: Selection::Opened,
            id,
            mapping,
            revision: next_revision(),
            undo: Vec::new(),
            redo: Vec::new(),
        };
        let mut v = current.view();
        v.notes = notes;
        *slot = Some(current);
        let active = slot.as_ref().unwrap();
        let mut settings = lock(&self.settings);
        self.shared.set_mapping(&active.id, active.mapping.clone());
        if settings.last_profile.as_deref() != Some(&active.id) {
            settings.last_profile = Some(active.id.clone());
            let _ = settings::save_to(&self.settings_path, &settings);
        }
        v
    }

    fn create(&self, mapping: Mapping, notes: Vec<String>) -> Res<ProfileView> {
        let mut slot = lock(&self.current);
        let id = self.store.create(&mapping)?;
        Ok(self.activate(&mut slot, id, mapping, notes))
    }

    pub fn open(&self, id: &str) -> Res<ProfileView> {
        self.open_with_lock(id, false)
    }

    fn open_with_lock(&self, id: &str, pin: bool) -> Res<ProfileView> {
        let mut slot = lock(&self.current);
        let (mapping, notes) = self.store.load(id)?;
        if pin {
            self.locked.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        Ok(self.activate(&mut slot, id.to_owned(), mapping, notes))
    }

    pub(super) fn restore_last(&self, id: &str) -> Res<()> {
        let mut slot = lock(&self.current);
        let (mapping, notes) = self.store.load(id)?;
        self.activate(&mut slot, id.to_owned(), mapping, notes);
        slot.as_mut().unwrap().selection = Selection::Restored;
        Ok(())
    }

    pub(super) fn auto_switch(
        &self,
        id: &str,
        exe: String,
        selection: Selection,
    ) -> Res<Option<(ProfileView, AutoSwitch)>> {
        let mut slot = lock(&self.current);
        if self.locked()
            || slot.as_ref().is_some_and(|c| c.id == id)
            || !lock(&self.settings).auto_profiles
        {
            return Ok(None);
        }
        let (mapping, notes) = self.store.load(id)?;
        let from = slot.as_ref().map(|c| c.id.clone());
        let from_name = slot.as_ref().map(|c| c.mapping.name.clone());
        let mut v = self.activate(&mut slot, id.to_owned(), mapping, notes);
        slot.as_mut().unwrap().selection = selection;
        v.selection = selection;
        let info = AutoSwitch {
            from,
            from_name,
            to_name: v.name.clone(),
            exe,
            revision: v.revision,
        };
        Ok(Some((v, info)))
    }

    pub fn current_id(&self) -> Option<String> {
        lock(&self.current).as_ref().map(|c| c.id.clone())
    }

    pub fn current_name(&self) -> Option<String> {
        lock(&self.current).as_ref().map(|c| c.mapping.name.clone())
    }
}
fn edit(
    core: &Core,
    expected: &Expected,
    f: impl FnOnce(&mut Mapping) -> Res<()>,
) -> Res<ProfileView> {
    let mut guard = lock(&core.current);
    let current = checked(&mut guard, expected)?;
    let mut mapping = current.mapping.clone();
    f(&mut mapping)?;
    if mapping == current.mapping {
        return Ok(current.view());
    }
    core.store.save(&current.id, &mapping)?;
    let before = std::mem::replace(&mut current.mapping, mapping);
    current.undo.push(before);
    if current.undo.len() > HISTORY {
        current.undo.remove(0);
    }
    current.redo.clear();
    current.revision = next_revision();
    let _settings = lock(&core.settings);
    core.shared
        .set_mapping(&current.id, current.mapping.clone());
    Ok(current.view())
}

fn step(core: &Core, expected: &Expected, back: bool) -> Res<ProfileView> {
    let mut guard = lock(&core.current);
    let current = checked(&mut guard, expected)?;
    let Current {
        id,
        mapping,
        undo,
        redo,
        revision,
        ..
    } = current;
    let (from, to) = if back { (undo, redo) } else { (redo, undo) };
    let Some(next) = from.last() else {
        return Err(if back {
            tr(
                "Es gibt nichts rückgängig zu machen",
                "There is nothing to undo",
            )
            .into()
        } else {
            tr(
                "Es gibt nichts wiederherzustellen",
                "There is nothing to redo",
            )
            .into()
        });
    };
    core.store.save(id, next)?;
    let next = from.pop().unwrap();
    *revision = next_revision();
    to.push(std::mem::replace(mapping, next));
    let _settings = lock(&core.settings);
    core.shared.set_mapping(id, mapping.clone());
    Ok(current.view())
}

#[cfg(test)]
mod tests;
