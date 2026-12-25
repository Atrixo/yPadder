use super::{Device, Shared};
use crate::{Core, Res, lock};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;
use yp_input::{
    AXES, Backend, Button, DeviceId, GamepadState, Identity, PhysicalLayout, PhysicalState,
};
use yp_model::{i18n::tr, ids::parse_control, mapping::Control};

#[cfg(test)]
mod tests;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Preferences {
    name: String,
    icon: String,
    inputs: BTreeMap<String, Input>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    source: String,
    direction: i8,
    rest: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Record {
    model: String,
    weak: bool,
    preferences: Preferences,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Target {
    Button(Button),
    Axis(usize),
}

impl Target {
    fn parse(name: &str) -> Option<Self> {
        if let Some(Control::Button(b)) = parse_control(name) {
            Some(Self::Button(b))
        } else {
            AXES.iter().position(|v| *v == name).map(Self::Axis)
        }
    }

    fn set(self, state: &mut GamepadState, value: f32) {
        match self {
            Self::Button(b) => state.buttons.set(b, value > 0.5),
            Self::Axis(0) => state.left_stick.x = value,
            Self::Axis(1) => state.left_stick.y = value,
            Self::Axis(2) => state.right_stick.x = value,
            Self::Axis(3) => state.right_stick.y = value,
            Self::Axis(4) => state.left_trigger = value.max(0.0),
            Self::Axis(_) => state.right_trigger = value.max(0.0),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Source {
    Button(usize),
    Axis(usize),
    Hat(usize, u8),
}

impl Source {
    fn parse(layout: &PhysicalLayout, name: &str) -> Option<Self> {
        let index = |s: &str, max: usize| {
            s.parse::<usize>()
                .ok()
                .filter(|i| *i < max && i.to_string() == s)
        };
        if let Some(s) = name.strip_prefix('b') {
            Some(Self::Button(index(s, layout.buttons)?))
        } else if let Some(s) = name.strip_prefix('a') {
            Some(Self::Axis(index(s, layout.axes)?))
        } else {
            let (n, mask) = name.strip_prefix('h')?.split_once('.')?;
            let mask = match mask {
                "1" => 1,
                "2" => 2,
                "4" => 4,
                "8" => 8,
                _ => return None,
            };
            Some(Self::Hat(index(n, layout.hats)?, mask))
        }
    }
}

#[derive(Default, Debug)]
struct Plan {
    clear: Vec<Target>,
    set: Vec<(Target, Source, Input)>,
}

fn invalid() -> String {
    tr(
        "Ungültige oder doppelte Eingabe. Überprüfe die Gerätezuordnung.",
        "Invalid or duplicate input. Check your controller setup.",
    )
    .into()
}

impl Plan {
    fn build(layout: &PhysicalLayout, prefs: &Preferences) -> Res<Self> {
        let mut plan = Self::default();
        for (text, max) in [(&prefs.name, 48), (&prefs.icon, 8)] {
            if text.chars().count() > max || text.chars().any(char::is_control) {
                return Err(invalid());
            }
        }
        let mut used = BTreeSet::new();
        for (name, input) in &prefs.inputs {
            let target = Target::parse(name).ok_or_else(invalid)?;
            let source = Source::parse(layout, &input.source).ok_or_else(invalid)?;
            if !matches!(input.direction, 1 | -1)
                || !(-1.0..=1.0).contains(&input.rest)
                || !used.insert(&input.source)
                || matches!(target, Target::Axis(0..=3))
                    && (!matches!(source, Source::Axis(_)) || input.rest.abs() > 0.35)
                || !matches!(source, Source::Axis(_)) && (input.direction != 1 || input.rest != 0.0)
                || input.rest * f32::from(input.direction) > 0.6
            {
                return Err(invalid());
            }
            if let Some(original) = layout.bindings.get(&input.source) {
                plan.clear
                    .extend(original.iter().filter_map(|s| Target::parse(s)));
            }
            plan.set.push((target, source, input.clone()));
        }
        Ok(plan)
    }

    fn apply(&self, mut state: GamepadState, raw: &PhysicalState) -> GamepadState {
        for target in &self.clear {
            target.set(&mut state, 0.0);
        }
        for (target, source, input) in &self.set {
            let value = match *source {
                Source::Button(i) => f32::from(raw.buttons.get(i).copied().unwrap_or(false)),
                Source::Hat(i, mask) => f32::from(raw.hats.get(i).is_some_and(|v| v & mask != 0)),
                Source::Axis(i) => {
                    let value = raw.axes.get(i).copied().unwrap_or(input.rest);
                    let scale = if value >= input.rest {
                        1.0 - input.rest
                    } else {
                        1.0 + input.rest
                    };
                    ((value - input.rest) / scale.max(0.001) * f32::from(input.direction))
                        .clamp(-1.0, 1.0)
                }
            };
            target.set(&mut state, value);
        }
        state
    }
}

struct Connection {
    layout: PhysicalLayout,
    initial: String,
    key: String,
    weak: bool,
    pending: bool,
    confirmed: bool,
    plan: Plan,
    raw: PhysicalState,
}

#[derive(Clone, PartialEq, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub(super) struct Choice {
    key: String,
    name: String,
    icon: String,
    number: usize,
}

#[derive(Clone, PartialEq, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub(super) struct View {
    needs_setup: bool,
    choices: Vec<Choice>,
    pressed: bool,
    extras: Vec<String>,
    capture: Option<Capture>,
}

#[derive(Clone, PartialEq, Serialize, Debug)]
struct Capture {
    buttons: Vec<bool>,
    axes: Vec<f32>,
    hats: Vec<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Draft {
    preferences: Preferences,
    defaults: BTreeMap<String, Vec<String>>,
    copies: Vec<Choice>,
}

#[derive(Default)]
pub(super) struct Setup {
    saved: BTreeMap<String, Record>,
    connected: BTreeMap<u64, Connection>,
    editing: Option<u64>,
    recovering: bool,
    error: Option<String>,
}

fn disconnected() -> String {
    tr(
        "Controller getrennt oder Zuordnung geändert. Bitte erneut auswählen.",
        "Controller disconnected or assignment changed. Please select it again.",
    )
    .into()
}

impl Setup {
    pub(super) fn load(&mut self, path: &Path) {
        match std::fs::read(path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(data) => self.saved = data,
                Err(e) => self.error = Some(e.to_string()),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    pub(super) fn attach(
        &mut self,
        instance: u64,
        initial: &str,
        identity: Identity,
        layout: PhysicalLayout,
        reserved: bool,
    ) {
        let model = &layout.model;
        let mut weak =
            identity != Identity::Serial || self.saved.get(initial).is_some_and(|r| r.weak);
        let mut pending = false;
        for other in self
            .connected
            .values_mut()
            .filter(|p| p.layout.model == *model)
        {
            let duplicate =
                layout.serial_tag.is_some() && layout.serial_tag == other.layout.serial_tag;
            if duplicate {
                weak = true;
                other.weak = true;
            }
            if weak && other.weak {
                pending = true;
                if !other.confirmed {
                    other.pending = true;
                }
            }
        }
        let record = self.saved.get(initial);
        pending |= weak && (reserved || self.saved.values().any(|r| r.model == *model && r.weak));
        pending |= self.connected.values().any(|p| p.key == initial);
        let mut plan = Plan::default();
        if let Some(r) = record {
            if r.model == *model
                && let Ok(v) = Plan::build(&layout, &r.preferences)
            {
                plan = v;
            } else {
                pending = true;
            }
        }
        self.connected.insert(
            instance,
            Connection {
                layout,
                initial: initial.into(),
                key: initial.into(),
                weak,
                pending,
                confirmed: false,
                plan,
                raw: PhysicalState::default(),
            },
        );
        if self.editing.is_some_and(|i| self.connected[&i].pending) {
            self.editing = None;
            self.recovering = true;
        }
    }

    pub(super) fn detach(&mut self, instance: u64) {
        self.connected.remove(&instance);
        self.cancel(instance);
    }

    fn choices(&self, c: &Connection, copy: bool) -> Vec<Choice> {
        let same = |p: &&Connection| p.layout.model == c.layout.model;
        let mut keys = BTreeSet::new();
        for (key, record) in &self.saved {
            if record.model == c.layout.model
                && (if copy {
                    !record.preferences.inputs.is_empty()
                } else {
                    record.weak
                })
            {
                keys.insert(key);
            }
        }
        if !copy {
            for other in self
                .connected
                .values()
                .filter(same)
                .filter(|p| p.weak || p.initial == c.initial)
            {
                keys.insert(&other.initial);
            }
        }
        keys.into_iter()
            .enumerate()
            .filter_map(|(i, key)| {
                if copy {
                    if c.key == *key || c.layout.model == "xinput" {
                        return None;
                    }
                } else if self.connected.values().any(|p| !p.pending && p.key == *key) {
                    return None;
                }
                let prefs = self
                    .saved
                    .get(key)
                    .filter(|r| r.model == c.layout.model)
                    .map(|r| r.preferences.clone())
                    .unwrap_or_default();
                Some(Choice {
                    key: key.clone(),
                    name: prefs.name,
                    icon: prefs.icon,
                    number: i + 1,
                })
            })
            .collect()
    }

    fn confirm(&mut self, instance: u64, key: &str, path: &Path) -> Res<()> {
        let c = self
            .connected
            .get(&instance)
            .filter(|p| p.pending)
            .ok_or_else(disconnected)?;
        if !self.choices(c, false).iter().any(|v| v.key == key) {
            return Err(disconnected());
        }
        let prefs = self
            .saved
            .get(key)
            .filter(|r| r.model == c.layout.model)
            .map(|r| r.preferences.clone())
            .unwrap_or_default();
        let plan = Plan::build(&c.layout, &prefs)?;
        if c.weak {
            let mut next = self.saved.clone();
            for peer in self
                .connected
                .values()
                .filter(|p| p.weak && p.layout.model == c.layout.model)
            {
                let r = next.entry(peer.initial.clone()).or_insert_with(|| Record {
                    model: peer.layout.model.clone(),
                    weak: true,
                    preferences: Default::default(),
                });
                r.weak = true;
            }
            self.persist(next, path)?;
        }
        let c = self.connected.get_mut(&instance).unwrap();
        c.plan = plan;
        c.key = key.to_owned();
        c.pending = false;
        c.confirmed = true;
        self.recovering = true;
        Ok(())
    }

    fn prefs(&self, c: &Connection) -> Option<&Preferences> {
        self.saved
            .get(&c.key)
            .filter(|r| !c.pending && r.model == c.layout.model)
            .map(|r| &r.preferences)
    }

    fn begin(&mut self, instance: u64) -> Res<Draft> {
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        if self.editing.is_some_and(|v| v != instance) {
            return Err(disconnected());
        }
        let c = self
            .connected
            .get(&instance)
            .filter(|c| !c.pending)
            .ok_or_else(disconnected)?;
        self.editing = Some(instance);
        Ok(Draft {
            preferences: self.prefs(c).cloned().unwrap_or_default(),
            defaults: c.layout.bindings.clone(),
            copies: self.choices(c, true),
        })
    }

    fn cancel(&mut self, instance: u64) {
        if self.editing == Some(instance) {
            self.editing = None;
            self.recovering = true;
        }
    }

    fn save(
        &mut self,
        instance: u64,
        mut preferences: Preferences,
        copy_from: Option<&str>,
        path: &Path,
    ) -> Res<()> {
        let c = self
            .connected
            .get(&instance)
            .filter(|c| !c.pending && self.editing == Some(instance))
            .ok_or_else(disconnected)?;
        if let Some(key) = copy_from {
            if !self.choices(c, true).iter().any(|v| v.key == key) {
                return Err(disconnected());
            }
            preferences.inputs = self.saved[key].preferences.inputs.clone();
        }
        let plan = Plan::build(&c.layout, &preferences)?;
        let mut next = self.saved.clone();
        if preferences == Preferences::default() && !c.weak {
            next.remove(&c.key);
        } else {
            next.insert(
                c.key.clone(),
                Record {
                    model: c.layout.model.clone(),
                    weak: c.weak,
                    preferences,
                },
            );
        }
        self.persist(next, path)?;
        self.connected.get_mut(&instance).unwrap().plan = plan;
        self.cancel(instance);
        Ok(())
    }

    fn persist(&mut self, next: BTreeMap<String, Record>, path: &Path) -> Res<()> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("tmp");
        let text = serde_json::to_vec_pretty(&next).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(tmp, path).map_err(|e| e.to_string())?;
        self.saved = next;
        Ok(())
    }

    pub(super) fn blocked(&self) -> bool {
        self.editing.is_some() || self.recovering
    }

    pub(super) fn update(
        &mut self,
        devices: &mut BTreeMap<DeviceId, Device>,
        backend: &dyn Backend,
        now: Instant,
    ) -> bool {
        let mut changed = false;
        for (id, d) in devices.iter_mut() {
            let instance = d.hardware.instance;
            let Some(c) = self.connected.get_mut(&instance) else {
                continue;
            };
            let logical = d.hardware.logical;
            if self.editing == Some(instance) || c.pending || !c.plan.set.is_empty() {
                backend.physical_state(*id, &logical, &mut c.raw);
            }
            let state = if c.pending {
                GamepadState::default()
            } else {
                c.plan.apply(logical, &c.raw)
            };
            if c.pending != d.hardware.pending || !c.pending && d.info.key != c.key {
                d.info.key = if c.pending {
                    format!("pending:{instance}")
                } else {
                    c.key.clone()
                };
                d.hardware.pending = c.pending;
                d.last_input = None;
                changed = true;
            }
            if super::busy(&state) && !super::busy(&d.state) {
                d.last_input = Some(now);
            }
            d.state = state;
        }
        if self.recovering
            && devices
                .values()
                .all(|d| !super::busy(&d.state) && !d.state.touch.iter().any(|t| t.down))
        {
            self.recovering = false;
        }
        changed
    }

    pub(super) fn decorate(&self, instance: u64, view: &mut super::DeviceView) {
        let Some(c) = self.connected.get(&instance) else {
            return;
        };
        let prefs = self.prefs(c);
        if let Some(prefs) = prefs {
            if !prefs.name.is_empty() {
                view.name = prefs.name.clone();
            }
            if !prefs.icon.is_empty() {
                view.name = format!("{} {}", prefs.icon, view.name);
            }
        }
        let mut extras = BTreeSet::new();
        for (source, targets) in &c.layout.bindings {
            if !prefs.is_some_and(|p| p.inputs.values().any(|v| v.source == *source)) {
                extras.extend(targets.iter());
            }
        }
        if let Some(p) = prefs {
            extras.extend(p.inputs.keys());
        }
        view.setup = Some(View {
            needs_setup: c.layout.bindings.is_empty() && c.plan.set.is_empty(),
            choices: if c.pending {
                self.choices(c, false)
            } else {
                Vec::new()
            },
            pressed: c.pending
                && (c.raw.buttons.iter().any(|v| *v) || c.raw.hats.iter().any(|v| *v != 0)),
            extras: extras
                .into_iter()
                .filter(|s| {
                    s.contains("paddle")
                        || s.starts_with("button.misc")
                        || s.starts_with("button.extra")
                })
                .cloned()
                .collect(),
            capture: (self.editing == Some(instance)).then(|| Capture {
                buttons: c.raw.buttons.clone(),
                axes: c.raw.axes.clone(),
                hats: c.raw.hats.clone(),
            }),
        });
    }
}

impl Shared {
    pub(crate) fn controller_blocked(&self) -> bool {
        lock(&self.controllers).blocked()
    }
}

#[tauri::command]
pub(crate) fn controller_begin(core: tauri::State<'_, Core>, instance: u64) -> Res<Draft> {
    let mut setup = lock(&core.shared.controllers);
    if lock(&core.shared.calibration).blocked() || core.shared.osk() {
        return Err(tr(
            "Beende zuerst die Kalibrierung oder Bildschirmtastatur.",
            "First close calibration or the on-screen keyboard.",
        )
        .into());
    }
    setup.begin(instance)
}

#[tauri::command]
pub(crate) fn controller_cancel(core: tauri::State<'_, Core>, instance: u64) {
    lock(&core.shared.controllers).cancel(instance);
}

#[tauri::command]
pub(crate) fn controller_confirm(
    core: tauri::State<'_, Core>,
    instance: u64,
    key: String,
) -> Res<()> {
    let path = core.settings_path.with_file_name("controllers.json");
    lock(&core.shared.controllers).confirm(instance, &key, &path)
}

#[tauri::command]
pub(crate) fn controller_save(
    core: tauri::State<'_, Core>,
    instance: u64,
    preferences: Preferences,
    copy_from: Option<String>,
) -> Res<()> {
    let path = core.settings_path.with_file_name("controllers.json");
    lock(&core.shared.controllers).save(instance, preferences, copy_from.as_deref(), &path)
}
