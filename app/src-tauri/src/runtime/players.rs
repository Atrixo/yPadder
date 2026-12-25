use super::{Device, PanicCombo, Shared, busy, tick_preview};
use crate::{Settings, lock, profiles::Store, radial};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use yp_engine::Engine;
use yp_input::{Button, DeviceId, GamepadState};
use yp_model::mapping::{Action, Control, Mapping, Output};
use yp_model::output::OutputEvent;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Assignment {
    key: String,
    name: String,
    pub(crate) profile: String,
    layer_rumble: bool,
}

#[derive(Clone, PartialEq, Serialize)]
pub(super) struct View {
    id: String,
    profile: String,
    layer: u8,
    running: bool,
}

#[derive(Default, Clone)]
pub(super) struct Config {
    pub(super) enabled: bool,
    pub(super) devices: BTreeMap<String, Assignment>,
    profiles: BTreeMap<String, Arc<Mapping>>,
}

impl Shared {
    pub(crate) fn has_players(&self) -> bool {
        !lock(&self.players).profiles.is_empty()
    }

    pub(crate) fn configure_players(&self, settings: &Settings, store: &Store) {
        let mut config = Config {
            enabled: settings.multiplayer,
            ..Default::default()
        };
        if config.enabled {
            for a in &settings.players {
                if !config.profiles.contains_key(&a.profile)
                    && let Ok((mapping, _)) = store.load(&a.profile)
                {
                    config.profiles.insert(a.profile.clone(), Arc::new(mapping));
                }
                config.devices.insert(a.key.clone(), a.clone());
            }
        }
        *lock(&self.players) = Arc::new(config);
    }

    pub(super) fn update_players(&self, id: &str, mapping: &Mapping) {
        let mut config = lock(&self.players);
        if config.devices.values().any(|a| a.profile == id)
            && config.profiles.get(id).is_none_or(|m| **m != *mapping)
        {
            Arc::make_mut(&mut config)
                .profiles
                .insert(id.into(), Arc::new(mapping.clone()));
        }
    }
}

#[derive(Default)]
struct Panic {
    start: Option<Instant>,
    fired: bool,
}

impl Panic {
    fn check(&mut self, input: &mut GamepadState, combo: &PanicCombo, now: Instant) -> bool {
        let (buttons, hold) = combo;
        let mut fire = false;
        if buttons.iter().all(|b| input.buttons.is_pressed(*b)) {
            if !self.fired && now.duration_since(*self.start.get_or_insert(now)) >= *hold {
                self.fired = true;
                fire = true;
            }
        } else {
            self.start = None;
            if !buttons.iter().any(|b| input.buttons.is_pressed(*b)) {
                self.fired = false;
            }
        }
        if self.fired {
            for b in buttons {
                input.buttons.set(*b, false);
            }
        }
        fire
    }
}

#[derive(Default)]
struct Pad {
    instance: u64,
    key: String,
    panic: Panic,
    state: GamepadState,
    player: Option<Player>,
}

struct Player {
    profile: String,
    rumble: bool,
    engine: Engine,
    preview: Option<Engine>,
    radial: radial::Controller,
    blocked: bool,
    running: bool,
    held: Vec<OutputEvent>,
}

#[derive(Default)]
pub(super) struct Frame {
    pub snippets: Vec<String>,
    pub events: Vec<OutputEvent>,
    pub stop: Vec<DeviceId>,
    pub pulses: Vec<(DeviceId, u8, u16)>,
    pub keyboard: Option<DeviceId>,
    pub menu: Option<Option<radial::MenuView>>,
}

impl Player {
    fn new(a: &Assignment, mapping: &Mapping) -> Self {
        Self {
            profile: a.profile.clone(),
            rumble: a.layer_rumble,
            engine: Engine::new(mapping.clone()),
            preview: None,
            radial: Default::default(),
            blocked: false,
            running: false,
            held: Vec::new(),
        }
    }

    fn track(&mut self, events: Vec<OutputEvent>, out: &mut Frame) {
        use OutputEvent::*;
        for e in events {
            match e {
                KeyDown(_) | MouseDown(_) => {
                    if !self.held.contains(&e) {
                        self.held.push(e);
                    }
                }
                KeyUp(k) => self.held.retain(|e| *e != KeyDown(k)),
                MouseUp(b) => self.held.retain(|e| *e != MouseDown(b)),
                _ => out.events.push(e),
            }
        }
    }

    fn pause(&mut self, id: DeviceId, out: &mut Frame) {
        if self.running {
            self.running = false;
            self.engine.release_all();
            self.radial = Default::default();
            self.blocked = false;
            self.held.clear();
            out.stop.push(id);
        }
    }

    fn tick(
        &mut self,
        id: DeviceId,
        input: &GamepadState,
        dt: Duration,
        out: &mut Frame,
        owner: &mut Option<DeviceId>,
        ready: &impl Fn() -> bool,
    ) {
        self.preview = None;
        if !self.running {
            if busy(input) || input.touch.iter().any(|t| t.down) {
                return;
            }
            self.running = true;
        }
        let step = if owner.is_none() || *owner == Some(id) {
            self.radial.tick(self.engine.mapping(), input, dt, ready)
        } else {
            self.radial.cancel()
        };
        if step.changed {
            *owner = step.view.as_ref().map(|_| id);
            out.menu = Some(step.view);
        }
        if step.keyboard {
            out.keyboard.get_or_insert(id);
        }
        if step.blocked && !self.blocked {
            self.engine.release_all();
            self.held.clear();
            out.stop.push(id);
        }
        self.blocked = step.blocked;
        self.track(step.events, out);
        if self.blocked {
            return;
        }
        let layer = self.engine.layer();
        let events = self.engine.tick(input, dt);
        self.track(events, out);
        out.snippets.extend(self.engine.take_snippets());
        let mut feedback = (self.rumble && layer != self.engine.layer()).then_some((30, 85));
        for action in self.engine.take_actions() {
            match action {
                Action::Keyboard => {
                    out.keyboard.get_or_insert(id);
                }
                Action::Rumble { strength, ms } => feedback = Some((strength, ms)),
            }
        }
        if let Some((strength, ms)) = feedback {
            out.pulses.push((id, strength, ms));
        }
    }
}

#[derive(Default)]
pub(super) struct Roster {
    pads: BTreeMap<DeviceId, Pad>,
    held: Vec<OutputEvent>,
    scratch: Vec<OutputEvent>,
    owner: Option<DeviceId>,
    config: Arc<Config>,
    pending: Frame,
    panic_held: bool,
}

impl Roster {
    fn remove(&mut self, id: DeviceId) {
        if self.owner == Some(id) {
            self.pending.menu = Some(None);
            self.owner = None;
        }
        self.pending.stop.push(id);
    }

    pub(super) fn sync(
        &mut self,
        shared: &Shared,
        devices: &BTreeMap<DeviceId, Device>,
        config: Arc<Config>,
        now: Instant,
        suspended: bool,
    ) -> bool {
        let changed = !Arc::ptr_eq(&self.config, &config);
        self.config = config;
        let detached: Vec<_> = self
            .pads
            .iter()
            .filter_map(|(&id, pad)| {
                (!self.config.enabled
                    || devices.get(&id).is_none_or(|d| {
                        d.hardware.instance != pad.instance || d.info.key != pad.key
                    }))
                .then_some(id)
            })
            .collect();
        for id in detached {
            self.pads.remove(&id);
            self.remove(id);
        }
        if !self.config.enabled {
            self.panic_held = false;
            return false;
        }
        let combo = shared.panic().filter(|c| !c.0.is_empty());
        let calibration = lock(&shared.calibration);
        let mut fired = false;
        let mut held = false;
        for (&id, d) in devices {
            if changed || !self.pads.contains_key(&id) {
                let target = self
                    .config
                    .devices
                    .get(&d.info.key)
                    .and_then(|a| self.config.profiles.get(&a.profile).map(|m| (a, m)));
                let pad = self.pads.entry(id).or_default();
                pad.instance = d.hardware.instance;
                pad.key = d.info.key.clone();
                match (&mut pad.player, target) {
                    (Some(p), Some((a, mapping)))
                        if p.profile == a.profile && p.engine.mapping() == mapping.as_ref() =>
                    {
                        p.rumble = a.layer_rumble;
                    }
                    (_, assignment) => {
                        pad.player = assignment.map(|(a, m)| Player::new(a, m));
                        self.remove(id);
                    }
                }
            }
            let pad = self.pads.get_mut(&id).unwrap();
            pad.state = calibration.corrected(&d.info.key, d.state);
            if let Some(combo) = combo
                .as_deref()
                .filter(|_| !suspended && !calibration.blocked())
            {
                fired |= pad.panic.check(&mut pad.state, combo, now);
                held |= pad.panic.fired;
            } else {
                pad.panic = Default::default();
            }
        }
        let toggle = fired && !self.panic_held;
        self.panic_held = held;
        toggle
    }

    pub(super) fn idle(&self) -> bool {
        self.pads.values().all(|pad| !busy(&pad.state))
    }

    pub(super) fn mapping(&self, id: Option<DeviceId>) -> Option<&Mapping> {
        Some(self.pads.get(&id?)?.player.as_ref()?.engine.mapping())
    }

    pub(super) fn engine(&mut self, id: Option<DeviceId>) -> Option<&mut Engine> {
        let p = self.pads.get_mut(&id?)?.player.as_mut()?;
        p.preview
            .as_mut()
            .or_else(|| p.radial.engine())
            .or(Some(&mut p.engine))
    }

    pub(super) fn feedback_target(&self, id: DeviceId) -> Option<(&str, u8)> {
        let p = self.pads.get(&id)?.player.as_ref()?;
        (p.running && !p.blocked).then(|| (p.profile.as_str(), p.engine.layer()))
    }

    pub(super) fn view(&self, id: DeviceId) -> Option<View> {
        let p = self.pads.get(&id)?.player.as_ref()?;
        Some(View {
            id: p.profile.clone(),
            profile: p.engine.mapping().name.clone(),
            layer: p.engine.layer(),
            running: p.running,
        })
    }

    pub(super) fn tick(
        &mut self,
        enabled: bool,
        blocked: bool,
        dt: Duration,
        ready: impl Fn() -> bool,
    ) -> Frame {
        let mut out = std::mem::take(&mut self.pending);
        if (!enabled || blocked) && self.owner.take().is_some() {
            out.menu = Some(None);
        }
        let mut held = std::mem::take(&mut self.scratch);
        held.clear();
        for (&id, pad) in &mut self.pads {
            let Some(p) = pad.player.as_mut() else {
                continue;
            };
            if !enabled || blocked || pad.panic.fired {
                p.pause(id, &mut out);
                if self.owner == Some(id) {
                    self.owner = None;
                    out.menu = Some(None);
                }
                if !enabled && !blocked {
                    tick_preview(&mut p.preview, &p.engine, &pad.state, dt);
                } else {
                    p.preview = None;
                }
            } else {
                p.tick(id, &pad.state, dt, &mut out, &mut self.owner, &ready);
            }
            for e in &p.held {
                if !held.contains(e) {
                    held.push(*e);
                }
            }
        }
        let movements = std::mem::take(&mut out.events);
        for e in self.held.iter().filter(|e| !held.contains(e)) {
            match *e {
                OutputEvent::KeyDown(k) => out.events.push(OutputEvent::KeyUp(k)),
                OutputEvent::MouseDown(b) => out.events.push(OutputEvent::MouseUp(b)),
                _ => unreachable!(),
            }
        }
        out.events
            .extend(held.iter().filter(|e| !self.held.contains(e)));
        out.events.extend(movements);
        self.scratch = std::mem::replace(&mut self.held, held);
        out
    }
}

pub(super) fn close_buttons(base: Option<&Mapping>) -> Vec<Button> {
    base.into_iter()
        .flat_map(|m| &m.bindings)
        .filter(|b| b.outputs.contains(&Output::Action(Action::Keyboard)))
        .filter_map(|b| match b.control {
            Control::Button(btn) => Some(btn),
            _ => None,
        })
        .collect()
}
