#![forbid(unsafe_code)]

mod access;
mod aim;
#[cfg(test)]
mod aim_tests;
mod gestures;
mod triggers;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use yp_model::input::{Button, GamepadState, Stick, Touch};
use yp_model::mapping::{
    Action, Control, Dir4, GyroActivation, GyroAxis, KeyCode, LayerMode, MACRO_TAP_MS, MacroAction,
    MacroKey, MacroRepeat, MacroStep, Mapping, MouseButton, Output, SPRING_UNITS, Side,
    StickSettings, Trigger,
};
use yp_model::output::OutputEvent;

pub const ACCEL_START: f32 = 0.25;
pub const TAP_MAX: Duration = Duration::from_millis(220);
pub const TAP_SLOP: f32 = 0.04;
pub const TAP_CLICK: Duration = Duration::from_millis(40);
pub const SCROLL_STEP: f32 = 0.06;
const TOUCH_ASPECT: f32 = 0.5;
const MAX_MOUSE_STEP: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Copy, Default)]
struct TouchTrack {
    prev: [Touch; 2],
    down_at: Option<Duration>,
    moved: f32,
    multi: bool,
    rest: (f32, f32),
    scroll: f32,
    click_until: Duration,
}
pub const MACRO_STEPS_PER_TICK: usize = 64;

pub const WHEEL_NOTCH: i32 = 120;
pub const WHEEL_REPEAT_DELAY: Duration = Duration::from_millis(400);
pub const WHEEL_REPEAT_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Held {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl From<MacroKey> for Held {
    fn from(k: MacroKey) -> Self {
        match k {
            MacroKey::Key(k) => Held::Key(k),
            MacroKey::Mouse(b) => Held::Mouse(b),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Down(Held),
    Up(Held),
    Wait(u16),
    Move(i32, i32),
    Wheel(Dir4),
}

fn compile(steps: &[MacroStep]) -> Vec<Op> {
    let mut ops = Vec::new();
    for s in steps {
        match *s {
            MacroStep::Key { action, key } => {
                let h = Held::from(key);
                match action {
                    MacroAction::Down => ops.push(Op::Down(h)),
                    MacroAction::Up => ops.push(Op::Up(h)),
                    MacroAction::Tap => {
                        ops.extend([Op::Down(h), Op::Wait(MACRO_TAP_MS), Op::Up(h)])
                    }
                }
            }
            MacroStep::Wait(ms) => ops.push(Op::Wait(ms)),
            MacroStep::Move { dx, dy } => ops.push(Op::Move(i32::from(dx), i32::from(dy))),
            MacroStep::Wheel(d) => ops.push(Op::Wheel(d)),
        }
    }
    ops
}

#[derive(Debug, Clone)]
struct Runner {
    macro_index: usize,
    looping: bool,
    pc: usize,
    wait_until: Duration,
    held: BTreeSet<Held>,
}

#[derive(Debug, Clone, Copy)]
enum RunnerCmd {
    Start { looping: bool },
    StartIfIdle { looping: bool },
    Stop,
    Flip,
}

#[derive(Debug, Clone, Copy, Default)]
struct Activation {
    pressed: bool,
    analog: f32,
}

#[derive(Debug, Clone, Copy, Default)]
struct ControlState {
    act: Activation,
    layer: u8,
    chord: Option<Button>,
    down_at: Duration,
    released: bool,
    hold_fired: bool,
    taps: u8,
    defer_double: bool,
    tap_pending: Option<Duration>,
    fire_taps: u8,
}

#[derive(Debug, Clone, Copy, Default)]
struct BindingState {
    text_ready: bool,
    raw: bool,
    latched: bool,
    effective: bool,
    output_on: bool,
    active_since: Duration,
    pulse_until: Duration,
    next_wheel: Duration,
    selected: usize,
    next_output: usize,
}

#[derive(Debug, Clone, Copy, Default)]
struct ControlTraits {
    has_tap: bool,
    has_double: bool,
    has_triple: bool,
    min_hold: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedAction {
    Binding(usize),
    Cycle(usize, usize),
    StickMouse { side: Side, spring: bool },
    Gyro,
    TouchMove,
    TouchClick,
    TouchScroll(Dir4),
}

pub struct Engine {
    resolved_since_read: bool,
    last_resolved: Vec<ResolvedAction>,
    resolving: Vec<ResolvedAction>,
    mapping: Mapping,
    now: Duration,
    traits: BTreeMap<(Control, u8, Option<Button>), ControlTraits>,
    chords: BTreeMap<(Control, u8), Vec<Button>>,
    used: BTreeSet<Control>,
    controls: BTreeMap<Control, ControlState>,
    history: triggers::History,
    layer: u8,
    current: u8,
    layer_order: Vec<u8>,
    access: access::Access,
    snippets: Vec<String>,
    states: Vec<BindingState>,
    held: BTreeMap<Held, u32>,
    mouse_rest: (f32, f32),
    stick_since: [Option<Duration>; 2],
    spring: [(i16, i16); 2],
    programs: Vec<Vec<Op>>,
    runners: BTreeMap<(usize, usize), Runner>,
    actions: Vec<Action>,
    touch: TouchTrack,
    gesture: gestures::Reader,
    flick: aim::Flick,
    meter: aim::TurnMeter,
    gyro_ready: bool,
}

fn stick(state: &GamepadState, side: Side) -> Stick {
    match side {
        Side::Left => state.left_stick,
        Side::Right => state.right_stick,
    }
}

fn side_index(side: Side) -> usize {
    match side {
        Side::Left => 0,
        Side::Right => 1,
    }
}

fn ms(v: u16) -> Duration {
    Duration::from_millis(u64::from(v))
}

fn stick_activation(s: Stick, dir: Dir4, st: &StickSettings) -> Activation {
    let (x, y) = st.shape_vector(s.x, s.y);
    let out = x.hypot(y);
    if out <= 0.0 {
        return Activation::default();
    }
    let (dx, dy) = dir.vector();
    let cos = (x * dx + y * dy) / out;
    let half_sector = (45.0 + st.diagonal_overlap.clamp(0.0, 90.0) / 2.0).to_radians();
    Activation {
        pressed: cos >= half_sector.cos() - 1e-6,
        analog: out * cos.max(0.0),
    }
}

fn mouse_stick(control: Control, mapping: &Mapping) -> bool {
    matches!(control, Control::Stick(side, _) if mapping.sticks[side_index(side)].mouse.is_some())
}

impl Engine {
    pub fn new(mapping: Mapping) -> Self {
        let mut traits: BTreeMap<(Control, u8, Option<Button>), ControlTraits> = BTreeMap::new();
        let mut chords: BTreeMap<(Control, u8), Vec<Button>> = BTreeMap::new();
        for b in &mapping.bindings {
            if let Some(with) = b.chord {
                let list = chords.entry((b.control, b.layer)).or_default();
                if !list.contains(&with) {
                    list.push(with);
                }
            }
            let t = traits.entry((b.control, b.layer, b.chord)).or_default();
            match b.trigger {
                Trigger::Press
                | Trigger::Release
                | Trigger::Sequence { .. }
                | Trigger::Duration { .. }
                | Trigger::Axis { .. } => {}
                Trigger::TripleTap => t.has_triple = true,
                Trigger::Tap => t.has_tap = true,
                Trigger::DoubleTap => t.has_double = true,
                Trigger::Hold { ms } => t.min_hold = Some(t.min_hold.map_or(ms, |m| m.min(ms))),
            }
        }
        let states = vec![BindingState::default(); mapping.bindings.len()];
        let used = mapping.bindings.iter().map(|b| b.control).collect();
        let programs = mapping.macros.iter().map(|m| compile(&m.steps)).collect();
        Self {
            resolved_since_read: false,
            last_resolved: Vec::new(),
            resolving: Vec::new(),
            access: access::Access::new(&mapping),
            snippets: Vec::new(),
            layer_order: vec![0],
            mapping,
            now: Duration::ZERO,
            traits,
            chords,
            used,
            controls: BTreeMap::new(),
            history: triggers::History::default(),
            layer: 0,
            current: 0,
            states,
            held: BTreeMap::new(),
            mouse_rest: (0.0, 0.0),
            stick_since: [None; 2],
            spring: [(0, 0); 2],
            programs,
            runners: BTreeMap::new(),
            actions: Vec::new(),
            touch: TouchTrack::default(),
            gesture: Default::default(),
            flick: Default::default(),
            meter: Default::default(),
            gyro_ready: false,
        }
    }

    pub fn turn_meter(&self) -> (u64, i64) {
        (self.meter.epoch, self.meter.units)
    }

    fn gyro_velocity(&self, state: &GamepadState) -> (f32, f32) {
        let g = &self.mapping.gyro;
        let active = match g.activation {
            GyroActivation::Always => true,
            GyroActivation::WhileHeld(b) => state.buttons.is_pressed(b),
            GyroActivation::UnlessHeld(b) => !state.buttons.is_pressed(b),
        };
        if !g.enabled
            || !active
            || (g.aim.flick && state.buttons.is_pressed(g.aim.menu))
            || !state.gyro.iter().all(|v| v.is_finite())
        {
            return (0.0, 0.0);
        }
        let dz = |v: f32| {
            if v.abs() <= g.deadzone {
                0.0
            } else if g.aim.calibrated {
                v
            } else {
                v - v.signum() * g.deadzone
            }
        };
        let h = match g.horizontal {
            GyroAxis::Yaw => state.gyro[1],
            GyroAxis::Roll => state.gyro[2],
        };
        let scale = if g.aim.calibrated {
            g.aim.units(state.left_trigger)
        } else {
            g.speed
        };
        let x = -dz(h) * scale;
        let y = -dz(state.gyro[0]) * scale;
        (
            if g.invert_x { -x } else { x },
            if g.invert_y { -y } else { y },
        )
    }

    fn trackpad(&mut self, state: &GamepadState, now: Duration) -> ((i32, i32), i32, bool) {
        let t = self.mapping.touchpad;
        let track = &mut self.touch;
        let cur = state.touch;
        if t.enabled
            && cur
                .iter()
                .any(|f| f.down && (!(0.0..=1.0).contains(&f.x) || !(0.0..=1.0).contains(&f.y)))
        {
            *track = TouchTrack::default();
            return ((0, 0), 0, false);
        }
        let prev = track.prev;
        track.prev = cur;
        if !t.enabled || t.gestures {
            *track = TouchTrack {
                prev: cur,
                ..TouchTrack::default()
            };
            return ((0, 0), 0, false);
        }
        let fingers = cur.iter().filter(|f| f.down).count();
        let mut moved = (0i32, 0i32);
        let mut notches = 0i32;
        if cur[0].down && !prev[0].down {
            track.down_at = Some(now);
            track.moved = 0.0;
            track.multi = false;
            track.rest = (0.0, 0.0);
        }
        if fingers >= 2 {
            track.multi = true;
        }
        if fingers == 1 && cur[0].down && prev[0].down {
            let (dx, dy) = (cur[0].x - prev[0].x, cur[0].y - prev[0].y);
            track.moved += dx.hypot(dy);
            track.rest.0 += dx * t.speed;
            track.rest.1 += dy * t.speed * TOUCH_ASPECT;
            moved = (track.rest.0.trunc() as i32, track.rest.1.trunc() as i32);
            track.rest.0 -= moved.0 as f32;
            track.rest.1 -= moved.1 as f32;
        } else if fingers == 2 && t.scroll && prev[0].down && prev[1].down {
            let dy = ((cur[0].y - prev[0].y) + (cur[1].y - prev[1].y)) / 2.0;
            track.scroll += dy;
            while track.scroll.abs() >= SCROLL_STEP {
                let step = track.scroll.signum();
                notches += step as i32;
                track.scroll -= step * SCROLL_STEP;
            }
        } else if fingers == 0 {
            track.scroll = 0.0;
        }
        if !cur[0].down
            && prev[0].down
            && let Some(at) = track.down_at.take()
            && t.tap_click
            && !track.multi
            && now - at <= TAP_MAX
            && track.moved <= TAP_SLOP
        {
            track.click_until = now + TAP_CLICK;
        }
        (moved, notches, now < track.click_until)
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    pub fn last_resolved(&self) -> &[ResolvedAction] {
        &self.last_resolved
    }

    pub fn take_resolution_activity(&mut self) -> bool {
        std::mem::take(&mut self.resolved_since_read)
    }

    pub fn has_running_macros(&self) -> bool {
        !self.runners.is_empty()
    }

    pub fn mapping(&self) -> &Mapping {
        &self.mapping
    }

    pub fn layer(&self) -> u8 {
        self.layer
    }

    fn resolve(&self, control: Control, state: &GamepadState) -> (u8, Option<Button>) {
        for &layer in &self.layer_order {
            let chord = self.chords.get(&(control, layer)).and_then(|list| {
                list.iter()
                    .copied()
                    .find(|b| state.buttons.is_pressed(*b))
                    .or_else(|| list.iter().copied().find(|b| self.access.button_down(*b)))
            });
            if chord.is_some() || self.traits.contains_key(&(control, layer, None)) {
                return (layer, chord);
            }
        }
        (self.layer_order.last().copied().unwrap_or_default(), None)
    }

    fn activation(&self, control: Control, state: &GamepadState) -> Activation {
        match control {
            Control::Button(b) => {
                let pressed = state.buttons.is_pressed(b);
                Activation {
                    pressed,
                    analog: if pressed { 1.0 } else { 0.0 },
                }
            }
            Control::Touch(gesture) => {
                let pressed = self.gesture.active(gesture, self.now);
                Activation {
                    pressed,
                    analog: if pressed { 1.0 } else { 0.0 },
                }
            }
            Control::Trigger(side) => {
                let t = match side {
                    Side::Left => state.left_trigger,
                    Side::Right => state.right_trigger,
                };
                let th = self.mapping.trigger_threshold[side_index(side)];
                let pressed = t >= th && t > 0.0;
                Activation {
                    pressed,
                    analog: if pressed {
                        ((t - th) / (1.0 - th).max(f32::EPSILON)).clamp(0.0, 1.0)
                    } else {
                        0.0
                    },
                }
            }
            Control::Stick(side, dir) => stick_activation(
                stick(state, side),
                dir,
                &self.mapping.sticks[side_index(side)],
            ),
        }
    }

    fn update_controls(&mut self, state: &GamepadState) {
        let mut timing = self.mapping.timing;
        if let Some(window) = self.mapping.one_handed_ms {
            timing.double_tap_ms = timing.double_tap_ms.max(window);
            timing.tap_ms = timing.tap_ms.max(window.min(800));
            self.access.update(state, self.now, ms(window));
        }
        let now = self.now;
        let used: Vec<Control> = self.used.iter().copied().collect();
        let mut consumed: Vec<Button> = Vec::new();
        for control in used {
            if mouse_stick(control, &self.mapping) {
                continue;
            }
            let act = self.activation(control, state);
            let (layer, chord) = self.resolve(control, state);
            let cs = self.controls.entry(control).or_default();
            let was = cs.act.pressed;
            if act.pressed && !was {
                if cs.layer != layer || cs.chord != chord {
                    cs.taps = 0;
                    cs.tap_pending = None;
                }
                cs.layer = layer;
                cs.chord = chord;
                consumed.extend(chord);
            }
            let t = self
                .traits
                .get(&(control, cs.layer, cs.chord))
                .copied()
                .unwrap_or_default();
            cs.defer_double = t.has_triple;
            cs.update(act, t, timing, now);
        }
        for with in consumed {
            self.access.consume(with);
            if let Some(cs) = self.controls.get_mut(&Control::Button(with)) {
                cs.hold_fired = true;
                cs.tap_pending = None;
            }
        }
    }

    pub fn tick(&mut self, state: &GamepadState, dt: Duration) -> Vec<OutputEvent> {
        self.now += dt;
        let flick = self.flick.tick(self.mapping.gyro.aim, state, dt);
        let mut adjusted = *state;
        if flick.is_some() {
            adjusted.right_stick = Stick::default();
        }
        let state = &adjusted;
        if self.mapping.touchpad.gestures {
            self.gesture.tick(state, self.now);
        }
        self.snippets.clear();
        self.history.extra_gap = self.mapping.one_handed_ms.unwrap_or_default();
        self.history.record(state.buttons, self.now);
        self.update_controls(state);
        self.resolving.clear();
        let now = self.now;
        let pulse = ms(self.mapping.timing.pulse_ms);
        let mut wanted: BTreeMap<Held, u32> = BTreeMap::new();
        let mut velocity = (0.0f32, 0.0f32);
        let mut wheel = (0i32, 0i32);
        let mut modifiers = BTreeSet::new();
        let mut holds: Vec<(Duration, usize, u8)> = Vec::new();
        let mut edges: Vec<(u8, LayerMode)> = Vec::new();
        let mut commands: Vec<((usize, usize), usize, RunnerCmd)> = Vec::new();
        let mut nudge = (flick.unwrap_or_default(), 0i32);
        if nudge.0 != 0 {
            self.resolving.push(ResolvedAction::StickMouse {
                side: Side::Right,
                spring: false,
            });
        }

        for (i, binding) in self.mapping.bindings.iter().enumerate() {
            if mouse_stick(binding.control, &self.mapping) {
                continue;
            }
            let cs = self
                .controls
                .get(&binding.control)
                .copied()
                .unwrap_or_default();
            let axis = match (binding.control, binding.trigger) {
                (Control::Trigger(side), Trigger::Axis { .. }) => {
                    let context = if cs.act.pressed {
                        (cs.layer, cs.chord)
                    } else {
                        self.resolve(binding.control, state)
                    };
                    (context == (binding.layer, binding.chord)).then_some(match side {
                        Side::Left => state.left_trigger,
                        Side::Right => state.right_trigger,
                    })
                }
                _ => None,
            };
            let bs = &mut self.states[i];
            let rising = bs.activate(binding, cs, &self.history, now, pulse, axis);
            let output_on = bs.output_on;
            if !cs.act.pressed {
                bs.text_ready = true;
            }
            if self.mapping.one_handed_ms.is_some()
                && output_on
                && binding.trigger == Trigger::Press
                && !binding.toggle
                && binding.turbo.is_none()
                && let [Output::Key(key)] = binding.outputs.as_slice()
                && access::modifier(*key)
            {
                modifiers.insert(*key);
            }
            if binding.outputs == [Output::Text] && (!bs.text_ready || !rising) {
                continue;
            }
            if output_on && !binding.outputs.is_empty() {
                self.resolving.push(if binding.cycle {
                    ResolvedAction::Cycle(i, bs.selected)
                } else {
                    ResolvedAction::Binding(i)
                });
            }
            let fire_wheel = if rising {
                bs.next_wheel = now
                    + binding
                        .repeat_delay_ms
                        .map(ms)
                        .unwrap_or(WHEEL_REPEAT_DELAY);
                true
            } else if output_on && binding.turbo.is_none() && now >= bs.next_wheel {
                bs.next_wheel += WHEEL_REPEAT_INTERVAL;
                if bs.next_wheel <= now {
                    bs.next_wheel = now + WHEEL_REPEAT_INTERVAL;
                }
                true
            } else {
                false
            };
            let analog = if !output_on {
                0.0
            } else if binding.toggle || now < bs.pulse_until {
                1.0
            } else {
                axis.unwrap_or(cs.act.analog)
            };
            for (o, out) in binding.outputs.iter().enumerate() {
                if binding.cycle && bs.selected != o {
                    if let Output::Macro(m) = *out
                        && self
                            .mapping
                            .macros
                            .get(usize::from(m))
                            .is_some_and(|m| m.repeat == MacroRepeat::WhileHeld)
                    {
                        commands.push(((i, o), usize::from(m), RunnerCmd::Stop));
                    }
                    continue;
                }
                match *out {
                    Output::Key(k) if output_on => *wanted.entry(Held::Key(k)).or_default() += 1,
                    Output::Mouse(b) if output_on => {
                        *wanted.entry(Held::Mouse(b)).or_default() += 1
                    }
                    Output::Move { dir, speed } => {
                        let v = analog * speed as f32;
                        let (dx, dy) = dir.vector();
                        velocity.0 += v * dx;
                        velocity.1 -= v * dy;
                    }
                    Output::Layer { layer, mode } => match mode {
                        LayerMode::Hold if output_on => holds.push((bs.active_since, i, layer)),
                        LayerMode::Toggle | LayerMode::Switch if rising => {
                            edges.push((layer, mode))
                        }
                        _ => {}
                    },
                    Output::Wheel(dir) if fire_wheel => {
                        let (dx, dy) = dir.vector();
                        wheel.0 += dy as i32 * WHEEL_NOTCH;
                        wheel.1 += dx as i32 * WHEEL_NOTCH;
                    }
                    Output::Text if rising && bs.text_ready && binding.valid_snippet() => {
                        bs.text_ready = false;
                        self.snippets.push(binding.snippet.clone());
                    }
                    Output::Action(a) if rising => self.actions.push(a),
                    Output::Macro(m) => {
                        let m = usize::from(m);
                        let Some(def) = self.mapping.macros.get(m) else {
                            continue;
                        };
                        let cmd = match def.repeat {
                            MacroRepeat::Once if rising => {
                                Some(RunnerCmd::Start { looping: false })
                            }
                            MacroRepeat::WhileHeld if output_on => {
                                Some(RunnerCmd::StartIfIdle { looping: true })
                            }
                            MacroRepeat::WhileHeld => Some(RunnerCmd::Stop),
                            MacroRepeat::Toggle if rising => Some(RunnerCmd::Flip),
                            _ => None,
                        };
                        if let Some(cmd) = cmd {
                            commands.push(((i, o), m, cmd));
                        }
                    }
                    _ => {}
                }
            }
        }

        for (key, macro_index, cmd) in commands {
            let fresh = |looping| Runner {
                macro_index,
                looping,
                pc: 0,
                wait_until: now,
                held: BTreeSet::new(),
            };
            match cmd {
                RunnerCmd::Start { looping } => {
                    self.runners.insert(key, fresh(looping));
                }
                RunnerCmd::StartIfIdle { looping } => {
                    self.runners.entry(key).or_insert_with(|| fresh(looping));
                }
                RunnerCmd::Stop => {
                    self.runners.remove(&key);
                }
                RunnerCmd::Flip => {
                    if self.runners.remove(&key).is_none() {
                        self.runners.insert(key, fresh(true));
                    }
                }
            }
        }
        let mut finished = Vec::new();
        for (key, r) in &mut self.runners {
            let ops = &self.programs[r.macro_index];
            let mut downs: BTreeSet<Held> = BTreeSet::new();
            let mut wrapped = false;
            let mut steps = 0;
            while now >= r.wait_until && steps < MACRO_STEPS_PER_TICK {
                if r.pc >= ops.len() {
                    if r.looping && !ops.is_empty() && !wrapped {
                        r.pc = 0;
                        wrapped = true;
                        continue;
                    }
                    if !r.looping {
                        finished.push(*key);
                    }
                    break;
                }
                match ops[r.pc] {
                    Op::Down(h) => {
                        r.held.insert(h);
                        downs.insert(h);
                    }
                    Op::Up(h) => {
                        if downs.contains(&h) {
                            break;
                        }
                        r.held.remove(&h);
                    }
                    Op::Wait(ms) => r.wait_until = now + Duration::from_millis(u64::from(ms)),
                    Op::Move(dx, dy) => {
                        nudge.0 += dx;
                        nudge.1 += dy;
                    }
                    Op::Wheel(d) => {
                        let (dx, dy) = d.vector();
                        wheel.0 += dy as i32 * WHEEL_NOTCH;
                        wheel.1 += dx as i32 * WHEEL_NOTCH;
                    }
                }
                r.pc += 1;
                steps += 1;
            }
        }
        for key in finished {
            self.runners.remove(&key);
        }
        for r in self.runners.values() {
            for h in &r.held {
                *wanted.entry(*h).or_default() += 1;
            }
        }

        let long_gap = dt > Duration::from_millis(100);
        let gv = if state.gyro_present && (long_gap || !self.gyro_ready) {
            (0.0, 0.0)
        } else {
            self.gyro_velocity(state)
        };
        self.gyro_ready = !long_gap;
        if gv != (0.0, 0.0) {
            self.resolving.push(ResolvedAction::Gyro);
        }
        velocity.0 += gv.0;
        velocity.1 += gv.1;
        let (pad_move, pad_notches, pad_click) = self.trackpad(state, now);
        if pad_move != (0, 0) {
            self.resolving.push(ResolvedAction::TouchMove);
        }
        if pad_notches != 0 {
            self.resolving
                .push(ResolvedAction::TouchScroll(if pad_notches > 0 {
                    Dir4::Up
                } else {
                    Dir4::Down
                }));
        }
        nudge.0 += pad_move.0;
        nudge.1 += pad_move.1;
        wheel.0 += pad_notches * WHEEL_NOTCH;
        if pad_click {
            self.resolving.push(ResolvedAction::TouchClick);
            *wanted.entry(Held::Mouse(MouseButton::Left)).or_default() += 1;
        }

        let count = self.mapping.layers.len().max(1) as u8;
        for (layer, mode) in edges {
            self.current = match mode {
                LayerMode::Toggle if self.current == layer => 0,
                _ => layer,
            };
        }
        self.current = self.current.min(count - 1);
        self.rebuild_layers(&mut holds);
        if let Some(timeout) = self.mapping.one_handed_ms {
            self.access
                .outputs(&mut wanted, &modifiers, now, ms(timeout));
        }

        let mut springs: Vec<OutputEvent> = Vec::new();
        for side in [Side::Left, Side::Right] {
            let i = side_index(side);
            if side == Side::Right && flick.is_some() {
                self.stick_since[i] = None;
                self.spring[i] = (0, 0);
                continue;
            }
            let st = &self.mapping.sticks[i];
            let Some(mouse) = st.mouse else {
                self.stick_since[i] = None;
                continue;
            };
            let s = stick(state, side);
            let (x, y) = st.shape_vector(s.x, s.y);
            if mouse.spring {
                let range = mouse.spring_range.clamp(0.05, 1.0) * SPRING_UNITS;
                let target = ((x * range).round() as i16, (-y * range).round() as i16);
                if target != self.spring[i] {
                    self.resolving
                        .push(ResolvedAction::StickMouse { side, spring: true });
                    self.spring[i] = target;
                    springs.push(OutputEvent::MouseSpring {
                        x: target.0,
                        y: target.1,
                        window: mouse.spring_window,
                    });
                }
                continue;
            }
            if x == 0.0 && y == 0.0 {
                self.stick_since[i] = None;
                continue;
            }
            self.resolving.push(ResolvedAction::StickMouse {
                side,
                spring: false,
            });
            let since = *self.stick_since[i].get_or_insert(now);
            let ramp = if mouse.accel_ms == 0 {
                1.0
            } else {
                let t = (now - since).as_secs_f32() * 1000.0 / f32::from(mouse.accel_ms);
                ACCEL_START + (1.0 - ACCEL_START) * t.min(1.0)
            };
            let precise = mouse.precision.is_some_and(|b| state.buttons.is_pressed(b));
            let scale = if precise {
                mouse.precision_scale.clamp(0.05, 1.0)
            } else {
                1.0
            };
            let v = mouse.speed as f32 * ramp * scale;
            velocity.0 += x * v;
            velocity.1 -= y * v;
        }

        let mut events = Vec::new();
        for held in self.held.keys() {
            if !wanted.contains_key(held) {
                events.push(match *held {
                    Held::Key(k) => OutputEvent::KeyUp(k),
                    Held::Mouse(b) => OutputEvent::MouseUp(b),
                });
            }
        }
        for held in wanted.keys() {
            if !self.held.contains_key(held) {
                events.push(match *held {
                    Held::Key(k) => OutputEvent::KeyDown(k),
                    Held::Mouse(b) => OutputEvent::MouseDown(b),
                });
            }
        }
        self.held = wanted;

        let secs = dt.min(MAX_MOUSE_STEP).as_secs_f32();
        let fx = self.mouse_rest.0 + velocity.0 * secs;
        let fy = self.mouse_rest.1 + velocity.1 * secs;
        let (mx, my) = (fx.trunc(), fy.trunc());
        self.mouse_rest = if velocity == (0.0, 0.0) {
            (0.0, 0.0)
        } else {
            (fx - mx, fy - my)
        };
        let (mx, my) = (mx as i32 + nudge.0, my as i32 + nudge.1);
        if mx != 0 || my != 0 {
            self.meter.units = self.meter.units.saturating_add(i64::from(mx));
            events.push(OutputEvent::MouseMove { dx: mx, dy: my });
        }
        if wheel != (0, 0) {
            events.push(OutputEvent::Wheel {
                vertical: wheel.0,
                horizontal: wheel.1,
            });
        }
        if !self.resolving.is_empty() {
            self.resolved_since_read = true;
            std::mem::swap(&mut self.last_resolved, &mut self.resolving);
        }
        events.extend(springs);
        events
    }

    pub fn release_all(&mut self) -> Vec<OutputEvent> {
        let events = self
            .held
            .keys()
            .map(|h| match *h {
                Held::Key(k) => OutputEvent::KeyUp(k),
                Held::Mouse(b) => OutputEvent::MouseUp(b),
            })
            .collect();
        self.held.clear();
        self.actions.clear();
        self.snippets.clear();
        self.layer_order.clear();
        self.layer_order.push(0);
        self.access.clear();
        self.spring = [(0, 0); 2];
        self.resolved_since_read = false;
        self.last_resolved.clear();
        self.resolving.clear();
        self.states
            .iter_mut()
            .for_each(|s| *s = BindingState::default());
        self.controls.clear();
        self.history = triggers::History::default();
        self.mouse_rest = (0.0, 0.0);
        self.stick_since = [None; 2];
        self.layer = 0;
        self.current = 0;
        self.runners.clear();
        self.gesture = Default::default();
        self.flick = Default::default();
        self.meter = Default::default();
        self.gyro_ready = false;
        self.touch = TouchTrack::default();
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yp_model::input::Button;
    use yp_model::mapping::{Binding, Curve, DeadzoneShape, Layer, Macro, StickMouse, Turbo};

    const TICK: Duration = Duration::from_millis(4);
    const TEN: Duration = Duration::from_millis(10);
    const Q: KeyCode = KeyCode {
        scancode: 0x10,
        extended: false,
    };
    const W: KeyCode = KeyCode {
        scancode: 0x11,
        extended: false,
    };
    const SPACE: KeyCode = KeyCode {
        scancode: 0x39,
        extended: false,
    };

    fn pad() -> GamepadState {
        GamepadState::default()
    }

    fn with_button(b: Button) -> GamepadState {
        let mut s = pad();
        s.buttons.set(b, true);
        s
    }

    fn with_left(x: f32, y: f32) -> GamepadState {
        let mut s = pad();
        s.left_stick = Stick { x, y };
        s
    }

    fn run(e: &mut Engine, s: &GamepadState, ticks: usize) -> Vec<OutputEvent> {
        (0..ticks).flat_map(|_| e.tick(s, TEN)).collect()
    }

    fn a() -> GamepadState {
        with_button(Button::South)
    }

    #[test]
    fn button_press_and_release() {
        let mut m = Mapping::default();
        m.bind(Control::Button(Button::LeftShoulder), [Output::Key(SPACE)]);
        let mut e = Engine::new(m);
        assert!(e.tick(&pad(), TICK).is_empty());
        assert_eq!(
            e.tick(&with_button(Button::LeftShoulder), TICK),
            vec![OutputEvent::KeyDown(SPACE)]
        );
        assert!(e.tick(&with_button(Button::LeftShoulder), TICK).is_empty());
        assert_eq!(e.tick(&pad(), TICK), vec![OutputEvent::KeyUp(SPACE)]);
    }

    #[test]
    fn shared_key_is_held_until_last_release() {
        let mut m = Mapping::default();
        m.bind(Control::Button(Button::South), [Output::Key(SPACE)]);
        m.bind(Control::Button(Button::East), [Output::Key(SPACE)]);
        let mut e = Engine::new(m);
        let mut both = pad();
        both.buttons.set(Button::South, true);
        both.buttons.set(Button::East, true);
        assert_eq!(e.tick(&both, TICK), vec![OutputEvent::KeyDown(SPACE)]);
        assert!(e.tick(&with_button(Button::East), TICK).is_empty());
        assert_eq!(e.tick(&pad(), TICK), vec![OutputEvent::KeyUp(SPACE)]);
    }

    fn wasd() -> Engine {
        let mut m = Mapping::default();
        m.bind(Control::Stick(Side::Left, Dir4::Up), [Output::Key(Q)]);
        m.bind(Control::Stick(Side::Left, Dir4::Right), [Output::Key(W)]);
        Engine::new(m)
    }

    #[test]
    fn stick_deadzone_and_directions() {
        let mut e = wasd();
        assert!(e.tick(&with_left(0.0, 0.2), TICK).is_empty());
        assert_eq!(
            e.tick(&with_left(0.0, 0.9), TICK),
            vec![OutputEvent::KeyDown(Q)]
        );
        assert_eq!(
            e.tick(&with_left(0.6, 0.6), TICK),
            vec![OutputEvent::KeyDown(W)]
        );
        assert_eq!(
            e.tick(&with_left(0.9, 0.1), TICK),
            vec![OutputEvent::KeyUp(Q)]
        );
        assert_eq!(e.tick(&pad(), TICK), vec![OutputEvent::KeyUp(W)]);
    }

    #[test]
    fn zero_overlap_is_four_way() {
        let mut m = wasd().mapping().clone();
        m.sticks[0].diagonal_overlap = 0.0;
        let mut e = Engine::new(m);
        assert_eq!(
            e.tick(&with_left(0.5, 0.8), TICK),
            vec![OutputEvent::KeyDown(Q)]
        );
        assert_eq!(
            e.tick(&with_left(0.8, 0.5), TICK),
            vec![OutputEvent::KeyUp(Q), OutputEvent::KeyDown(W)]
        );
    }

    #[test]
    fn stick_mouse_accumulates_subpixels() {
        let mut m = Mapping::default();
        for dir in Dir4::ALL {
            m.bind(
                Control::Stick(Side::Right, dir),
                [Output::Move { dir, speed: 1000 }],
            );
        }
        m.sticks[1].curve = Curve::Power(1.0);
        m.sticks[1].inner_deadzone = 0.0;
        m.sticks[1].outer_deadzone = 1.0;
        let mut e = Engine::new(m);
        let mut s = pad();
        s.right_stick = Stick { x: 1.0, y: 0.0 };
        let total: i32 = (0..250)
            .flat_map(|_| e.tick(&s, TICK))
            .map(|ev| match ev {
                OutputEvent::MouseMove { dx, dy } => {
                    assert_eq!(dy, 0);
                    dx
                }
                other => panic!("{other:?}"),
            })
            .sum();
        assert!((999..=1000).contains(&total), "{total}");
        s.right_stick = Stick { x: 0.0, y: 1.0 };
        let ev = e.tick(&s, TEN);
        assert_eq!(ev, vec![OutputEvent::MouseMove { dx: 0, dy: -10 }]);
    }

    #[test]
    fn digital_mouse_move_from_button() {
        let mut m = Mapping::default();
        m.bind(
            Control::Button(Button::DPadDown),
            [Output::Move {
                dir: Dir4::Down,
                speed: 500,
            }],
        );
        let mut e = Engine::new(m);
        assert!(e.tick(&pad(), TEN).is_empty());
        assert_eq!(
            e.tick(&with_button(Button::DPadDown), TEN),
            vec![OutputEvent::MouseMove { dx: 0, dy: 5 }]
        );
    }

    #[test]
    fn delayed_ticks_do_not_replay_missing_wheel_steps_or_accumulate_mouse_distance() {
        let mut m = Mapping::default();
        m.bind(
            Control::Button(Button::North),
            [
                Output::Wheel(Dir4::Up),
                Output::Move {
                    dir: Dir4::Right,
                    speed: 1_000,
                },
            ],
        );
        let mut e = Engine::new(m);
        let s = with_button(Button::North);
        e.tick(&s, TICK);
        let events = e.tick(&s, Duration::from_secs(30));
        assert_eq!(total_move(&events), (50, 0));
        assert!(events.contains(&OutputEvent::Wheel {
            vertical: WHEEL_NOTCH,
            horizontal: 0
        }));
        for _ in 0..24 {
            assert_eq!(e.tick(&s, TICK), [OutputEvent::MouseMove { dx: 4, dy: 0 }]);
        }
    }

    #[test]
    fn cancellation_clears_queued_actions_and_spring_position() {
        let mut m = Mapping::default();
        m.bind(
            Control::Button(Button::North),
            [Output::Action(Action::Keyboard)],
        );
        m.sticks[0].mouse = Some(StickMouse {
            spring: true,
            ..Default::default()
        });
        let mut e = Engine::new(m);
        let mut state = with_button(Button::North);
        state.left_stick.x = 1.0;
        assert!(matches!(
            e.tick(&state, TICK).as_slice(),
            [OutputEvent::MouseSpring { .. }]
        ));
        e.release_all();
        assert!(e.take_actions().is_empty());
        assert!(e.tick(&pad(), TICK).is_empty());
    }

    #[test]
    fn wheel_fires_and_repeats() {
        let mut m = Mapping::default();
        m.bind(Control::Button(Button::North), [Output::Wheel(Dir4::Up)]);
        let mut e = Engine::new(m);
        let s = with_button(Button::North);
        let notches: Vec<usize> = (0..250).filter(|_| !e.tick(&s, TICK).is_empty()).collect();
        assert_eq!(notches[0], 0);
        assert_eq!(notches[1], 100);
        assert_eq!(notches[2], 125);
        assert_eq!(notches.len(), 7);
    }

    #[test]
    fn release_all_lifts_everything() {
        let mut m = Mapping::default();
        m.bind(
            Control::Button(Button::South),
            [Output::Key(SPACE), Output::Mouse(MouseButton::Left)],
        );
        let mut e = Engine::new(m);
        e.tick(&a(), TICK);
        assert_eq!(
            e.release_all(),
            vec![
                OutputEvent::KeyUp(SPACE),
                OutputEvent::MouseUp(MouseButton::Left)
            ]
        );
        assert_eq!(
            e.tick(&a(), TICK),
            vec![
                OutputEvent::KeyDown(SPACE),
                OutputEvent::MouseDown(MouseButton::Left)
            ]
        );
    }

    #[test]
    fn trigger_threshold() {
        let mut m = Mapping::default();
        m.bind(
            Control::Trigger(Side::Right),
            [Output::Mouse(MouseButton::Left)],
        );
        let mut e = Engine::new(m);
        let mut s = pad();
        s.right_trigger = 0.05;
        assert!(e.tick(&s, TICK).is_empty());
        s.right_trigger = 0.5;
        assert_eq!(
            e.tick(&s, TICK),
            vec![OutputEvent::MouseDown(MouseButton::Left)]
        );
    }

    fn tap_hold() -> Engine {
        let mut m = Mapping::default();
        let c = Control::Button(Button::South);
        m.add(Binding::new(c, [Output::Key(Q)]).trigger(Trigger::Tap));
        m.add(Binding::new(c, [Output::Key(W)]).trigger(Trigger::Hold { ms: 400 }));
        Engine::new(m)
    }

    #[test]
    fn short_press_taps() {
        let mut e = tap_hold();
        assert!(run(&mut e, &a(), 10).is_empty());
        assert_eq!(e.tick(&pad(), TEN), vec![OutputEvent::KeyDown(Q)]);
        assert!(run(&mut e, &pad(), 4).is_empty());
        assert_eq!(e.tick(&pad(), TEN), vec![OutputEvent::KeyUp(Q)]);
    }

    #[test]
    fn long_press_holds_and_suppresses_tap() {
        let mut e = tap_hold();
        assert!(run(&mut e, &a(), 40).is_empty());
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(W)]);
        assert!(run(&mut e, &a(), 20).is_empty());
        assert_eq!(e.tick(&pad(), TEN), vec![OutputEvent::KeyUp(W)]);
        assert!(run(&mut e, &pad(), 20).is_empty());
    }

    #[test]
    fn press_too_long_for_tap_but_short_of_hold_does_nothing() {
        let mut e = tap_hold();
        run(&mut e, &a(), 30);
        assert!(run(&mut e, &pad(), 20).is_empty());
    }

    fn tap_double() -> Engine {
        let mut m = Mapping::default();
        let c = Control::Button(Button::South);
        m.add(Binding::new(c, [Output::Key(Q)]).trigger(Trigger::Tap));
        m.add(Binding::new(c, [Output::Key(W)]).trigger(Trigger::DoubleTap));
        Engine::new(m)
    }

    #[test]
    fn double_tap_fires_on_second_press() {
        let mut e = tap_double();
        run(&mut e, &a(), 5);
        assert!(run(&mut e, &pad(), 10).is_empty());
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(W)]);
        assert!(run(&mut e, &a(), 30).is_empty());
        assert_eq!(e.tick(&pad(), TEN), vec![OutputEvent::KeyUp(W)]);
        assert!(run(&mut e, &pad(), 40).is_empty());
    }

    #[test]
    fn single_tap_waits_for_double_window() {
        let mut e = tap_double();
        run(&mut e, &a(), 5);
        let ev: Vec<(usize, OutputEvent)> = (0..40)
            .flat_map(|i| e.tick(&pad(), TEN).into_iter().map(move |x| (i, x)))
            .collect();
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0], (25, OutputEvent::KeyDown(Q)));
        assert_eq!(ev[1].1, OutputEvent::KeyUp(Q));
    }

    #[test]
    fn toggle_latches() {
        let mut m = Mapping::default();
        m.add(Binding::new(Control::Button(Button::South), [Output::Key(SPACE)]).toggle(true));
        let mut e = Engine::new(m);
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(SPACE)]);
        assert!(run(&mut e, &pad(), 10).is_empty());
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyUp(SPACE)]);
        assert!(run(&mut e, &a(), 5).is_empty());
        assert!(run(&mut e, &pad(), 5).is_empty());
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(SPACE)]);
    }

    #[test]
    fn turbo_pulses() {
        let mut m = Mapping::default();
        m.add(
            Binding::new(Control::Button(Button::South), [Output::Key(SPACE)]).turbo(Some(Turbo {
                rate_hz: 10,
                duty_pct: 50,
            })),
        );
        let mut e = Engine::new(m);
        let ev: Vec<(usize, OutputEvent)> = (0..30)
            .flat_map(|i| e.tick(&a(), TEN).into_iter().map(move |x| (i, x)))
            .collect();
        let downs: Vec<usize> = ev
            .iter()
            .filter(|(_, x)| *x == OutputEvent::KeyDown(SPACE))
            .map(|(i, _)| *i)
            .collect();
        let ups: Vec<usize> = ev
            .iter()
            .filter(|(_, x)| *x == OutputEvent::KeyUp(SPACE))
            .map(|(i, _)| *i)
            .collect();
        assert_eq!(downs, vec![0, 10, 20]);
        assert_eq!(ups, vec![5, 15, 25]);
    }
    fn right_mouse(mouse: StickMouse) -> Engine {
        let mut m = Mapping::default();
        m.sticks[1] = StickSettings {
            inner_deadzone: 0.0,
            outer_deadzone: 1.0,
            curve: Curve::Power(1.0),
            mouse: Some(mouse),
            ..StickSettings::default()
        };
        m.bind(Control::Stick(Side::Right, Dir4::Right), [Output::Key(W)]);
        Engine::new(m)
    }

    fn moved(events: &[OutputEvent]) -> (i32, i32) {
        events.iter().fold((0, 0), |acc, ev| match *ev {
            OutputEvent::MouseMove { dx, dy } => (acc.0 + dx, acc.1 + dy),
            ref other => panic!("{other:?}"),
        })
    }

    fn right_full(x: f32, y: f32) -> GamepadState {
        let mut s = pad();
        s.right_stick = Stick { x, y };
        s
    }

    #[test]
    fn mouse_mode_moves_by_vector_and_ignores_directions() {
        let mut e = right_mouse(StickMouse {
            speed: 1000,
            accel_ms: 0,
            ..StickMouse::default()
        });
        let ev = run(&mut e, &right_full(1.0, 0.0), 100);
        let (dx, dy) = moved(&ev);
        assert!((999..=1000).contains(&dx), "{dx}");
        assert_eq!(dy, 0);
        let (dx, dy) = moved(&run(&mut e, &right_full(0.0, 0.5), 100));
        assert_eq!(dx, 0);
        assert!((-500..=-499).contains(&dy), "{dy}");
    }

    #[test]
    fn mouse_mode_accelerates() {
        let mut e = right_mouse(StickMouse {
            speed: 1000,
            accel_ms: 200,
            ..StickMouse::default()
        });
        let first = moved(&run(&mut e, &right_full(1.0, 0.0), 10)).0;
        run(&mut e, &right_full(1.0, 0.0), 20);
        let later = moved(&run(&mut e, &right_full(1.0, 0.0), 10)).0;
        assert!(first < 70, "{first}");
        assert!((99..=100).contains(&later), "{later}");
        assert!(run(&mut e, &pad(), 1).is_empty());
        let again = moved(&run(&mut e, &right_full(1.0, 0.0), 10)).0;
        assert_eq!(again, first);
    }

    #[test]
    fn mouse_mode_precision_button() {
        let mut e = right_mouse(StickMouse {
            speed: 1000,
            accel_ms: 0,
            precision: Some(Button::RightShoulder),
            precision_scale: 0.25,
            ..StickMouse::default()
        });
        let mut s = right_full(1.0, 0.0);
        s.buttons.set(Button::RightShoulder, true);
        let (dx, _) = moved(&run(&mut e, &s, 100));
        assert!((249..=250).contains(&dx), "{dx}");
    }

    #[test]
    fn anti_deadzone_lifts_small_deflection() {
        let mut m = Mapping::default();
        m.sticks[1] = StickSettings {
            inner_deadzone: 0.2,
            outer_deadzone: 1.0,
            anti_deadzone: 0.5,
            curve: Curve::Power(1.0),
            ..StickSettings::default()
        };
        m.bind(
            Control::Stick(Side::Right, Dir4::Right),
            [Output::Move {
                dir: Dir4::Right,
                speed: 1000,
            }],
        );
        let mut e = Engine::new(m);
        let (dx, _) = moved(&run(&mut e, &right_full(0.2, 0.0), 10));
        assert!((49..=50).contains(&dx), "{dx}");
    }

    #[test]
    fn axial_deadzone_keeps_straight_line() {
        let mut m = wasd().mapping().clone();
        m.sticks[0].shape = DeadzoneShape::Axial;
        m.sticks[0].diagonal_overlap = 80.0;
        let mut e = Engine::new(m);
        assert_eq!(
            e.tick(&with_left(0.9, 0.2), TICK),
            vec![OutputEvent::KeyDown(W)]
        );
    }
    #[test]
    fn spring_stick_reports_positions_and_returns_to_centre() {
        let mut m = Mapping::default();
        m.sticks[1].mouse = Some(StickMouse {
            spring: true,
            spring_range: 0.5,
            ..StickMouse::default()
        });
        m.sticks[1].curve = Curve::Power(1.0);
        m.sticks[1].inner_deadzone = 0.0;
        m.sticks[1].outer_deadzone = 1.0;
        let mut e = Engine::new(m);
        let at = |x: f32, y: f32| {
            let mut s = pad();
            s.right_stick = Stick { x, y };
            s
        };
        assert!(e.tick(&pad(), TICK).is_empty());
        assert_eq!(
            e.tick(&at(1.0, 0.0), TICK),
            vec![OutputEvent::MouseSpring {
                x: 500,
                y: 0,
                window: false
            }]
        );
        assert!(e.tick(&at(1.0, 0.0), TICK).is_empty());
        assert_eq!(
            e.tick(&at(0.0, 0.5), TICK),
            vec![OutputEvent::MouseSpring {
                x: 0,
                y: -250,
                window: false
            }]
        );
        assert_eq!(
            e.tick(&pad(), TICK),
            vec![OutputEvent::MouseSpring {
                x: 0,
                y: 0,
                window: false
            }]
        );
    }

    fn chorded() -> Engine {
        let mut m = Mapping::default();
        let a = Control::Button(Button::South);
        m.bind(a, [Output::Key(Q)]);
        m.add(Binding::new(a, [Output::Key(W)]).chord(Some(Button::LeftShoulder)));
        Engine::new(m)
    }

    #[test]
    fn chord_replaces_the_plain_binding() {
        let mut e = chorded();
        let lb = pressed(&[Button::LeftShoulder]);
        let both = pressed(&[Button::LeftShoulder, Button::South]);
        assert!(e.tick(&lb, TICK).is_empty());
        assert_eq!(e.tick(&both, TICK), vec![OutputEvent::KeyDown(W)]);
        assert!(e.tick(&a(), TICK).is_empty());
        assert_eq!(e.tick(&pad(), TICK), vec![OutputEvent::KeyUp(W)]);
        assert_eq!(e.tick(&a(), TICK), vec![OutputEvent::KeyDown(Q)]);
        assert!(e.tick(&both, TICK).is_empty());
        assert_eq!(e.tick(&lb, TICK), vec![OutputEvent::KeyUp(Q)]);
    }

    #[test]
    fn chord_suppresses_the_partners_tap() {
        let mut m = chorded().mapping().clone();
        m.add(
            Binding::new(Control::Button(Button::LeftShoulder), [Output::Key(SPACE)])
                .trigger(Trigger::Tap),
        );
        let mut e = Engine::new(m);
        let lb = pressed(&[Button::LeftShoulder]);
        let both = pressed(&[Button::LeftShoulder, Button::South]);
        e.tick(&lb, TICK);
        assert_eq!(e.tick(&both, TICK), vec![OutputEvent::KeyDown(W)]);
        assert_eq!(e.tick(&lb, TICK), vec![OutputEvent::KeyUp(W)]);
        assert!(run(&mut e, &pad(), 40).is_empty());
        e.tick(&lb, TICK);
        assert_eq!(
            run(&mut e, &pad(), 40),
            vec![OutputEvent::KeyDown(SPACE), OutputEvent::KeyUp(SPACE)]
        );
    }

    #[test]
    fn chord_on_the_base_works_through_a_transparent_layer() {
        let mut m = chorded().mapping().clone();
        m.add_layer(Layer::new("Zwei"));
        m.bind(
            Control::Button(Button::RightShoulder),
            [Output::Layer {
                layer: 1,
                mode: LayerMode::Hold,
            }],
        );
        let mut e = Engine::new(m);
        e.tick(
            &pressed(&[Button::RightShoulder, Button::LeftShoulder]),
            TICK,
        );
        assert_eq!(
            e.tick(
                &pressed(&[Button::RightShoulder, Button::LeftShoulder, Button::South]),
                TICK
            ),
            vec![OutputEvent::KeyDown(W)]
        );
    }

    fn pressed(bs: &[Button]) -> GamepadState {
        let mut s = pad();
        for b in bs {
            s.buttons.set(*b, true);
        }
        s
    }

    fn layered(mode: LayerMode, transparent: bool) -> Engine {
        let mut m = Mapping::default();
        m.add_layer(Layer {
            name: "Kampf".into(),
            transparent,
        });
        let lb = Control::Button(Button::LeftShoulder);
        let a = Control::Button(Button::South);
        let b = Control::Button(Button::East);
        m.bind(lb, [Output::Layer { layer: 1, mode }]);
        m.bind(a, [Output::Key(Q)]);
        m.bind(b, [Output::Key(SPACE)]);
        m.add(Binding::new(a, [Output::Key(W)]).layer(1));
        Engine::new(m)
    }

    #[test]
    fn diagnostics_keep_the_latest_resolved_layer_binding_until_reset() {
        let mut e = layered(LayerMode::Toggle, true);
        e.tick(&pressed(&[Button::LeftShoulder]), TEN);
        e.tick(&pad(), TEN);
        e.tick(&a(), TEN);
        e.tick(&pad(), TEN);
        assert!(e.take_resolution_activity());
        assert!(!e.take_resolution_activity());
        let [ResolvedAction::Binding(i)] = e.last_resolved() else {
            panic!("expected exactly one resolved binding");
        };
        let binding = &e.mapping().bindings[*i];
        assert_eq!(binding.layer, 1);
        assert_eq!(binding.outputs, [Output::Key(W)]);
        e.release_all();
        assert!(e.last_resolved().is_empty());
    }

    #[test]
    fn diagnostics_respect_hold_thresholds_and_stick_deadzones() {
        let mut e = tap_hold();
        e.tick(&a(), TEN);
        assert!(e.last_resolved().is_empty());
        e.tick(&pad(), TEN);
        assert!(matches!(e.last_resolved(), [ResolvedAction::Binding(_)]));
        let mut e = right_mouse(StickMouse::default());
        e.mapping.sticks[1].inner_deadzone = 0.1;
        e.tick(&right_full(0.01, 0.0), TEN);
        assert!(e.last_resolved().is_empty());
        e.tick(&right_full(1.0, 0.0), TEN);
        assert_eq!(
            e.last_resolved(),
            &[ResolvedAction::StickMouse {
                side: Side::Right,
                spring: false
            }]
        );
    }

    #[test]
    fn hold_layer_is_momentary() {
        let mut e = layered(LayerMode::Hold, true);
        let lb = Button::LeftShoulder;
        assert!(e.tick(&pressed(&[lb]), TEN).is_empty());
        assert_eq!(e.layer(), 1);
        assert_eq!(
            e.tick(&pressed(&[lb, Button::South]), TEN),
            vec![OutputEvent::KeyDown(W)]
        );
        assert_eq!(e.tick(&pressed(&[lb]), TEN), vec![OutputEvent::KeyUp(W)]);
        assert!(e.tick(&pad(), TEN).is_empty());
        assert_eq!(e.layer(), 0);
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(Q)]);
    }

    #[test]
    fn held_key_keeps_its_layer() {
        let mut e = layered(LayerMode::Hold, true);
        let lb = Button::LeftShoulder;
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(Q)]);
        assert!(run(&mut e, &pressed(&[lb, Button::South]), 5).is_empty());
        assert_eq!(e.layer(), 1);
        assert_eq!(e.tick(&pressed(&[lb]), TEN), vec![OutputEvent::KeyUp(Q)]);
    }

    #[test]
    fn transparent_layer_falls_through() {
        let mut e = layered(LayerMode::Hold, true);
        let lb = Button::LeftShoulder;
        e.tick(&pressed(&[lb]), TEN);
        assert_eq!(
            e.tick(&pressed(&[lb, Button::East]), TEN),
            vec![OutputEvent::KeyDown(SPACE)]
        );
    }

    #[test]
    fn opaque_layer_blocks_base() {
        let mut e = layered(LayerMode::Hold, false);
        let lb = Button::LeftShoulder;
        e.tick(&pressed(&[lb]), TEN);
        assert!(e.tick(&pressed(&[lb, Button::East]), TEN).is_empty());
    }

    #[test]
    fn toggle_layer_latches_until_pressed_again() {
        let mut e = layered(LayerMode::Toggle, true);
        let lb = Button::LeftShoulder;
        e.tick(&pressed(&[lb]), TEN);
        e.tick(&pad(), TEN);
        assert_eq!(e.layer(), 1);
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(W)]);
        assert_eq!(e.tick(&pad(), TEN), vec![OutputEvent::KeyUp(W)]);
        e.tick(&pressed(&[lb]), TEN);
        e.tick(&pad(), TEN);
        assert_eq!(e.layer(), 0);
    }

    #[test]
    fn switch_layer_jumps_and_back() {
        let mut m = Mapping::default();
        m.add_layer(Layer::new("Menü"));
        let start = Control::Button(Button::Start);
        m.bind(
            start,
            [Output::Layer {
                layer: 1,
                mode: LayerMode::Switch,
            }],
        );
        m.add(
            Binding::new(
                start,
                [Output::Layer {
                    layer: 0,
                    mode: LayerMode::Switch,
                }],
            )
            .layer(1),
        );
        let mut e = Engine::new(m);
        let st = pressed(&[Button::Start]);
        e.tick(&st, TEN);
        e.tick(&pad(), TEN);
        assert_eq!(e.layer(), 1);
        e.tick(&st, TEN);
        e.tick(&pad(), TEN);
        assert_eq!(e.layer(), 0);
        assert!(e.release_all().is_empty());
    }
    fn timeline(e: &mut Engine, s: &GamepadState, ticks: usize) -> Vec<(usize, OutputEvent)> {
        (0..ticks)
            .flat_map(|i| e.tick(s, TEN).into_iter().map(move |x| (i, x)))
            .collect()
    }

    fn with_macro(repeat: MacroRepeat, steps: Vec<MacroStep>) -> Engine {
        let mut m = Mapping::default();
        let idx = m
            .add_macro(Macro {
                name: "Test".into(),
                repeat,
                steps,
            })
            .unwrap();
        m.bind(Control::Button(Button::South), [Output::Macro(idx)]);
        Engine::new(m)
    }

    fn tap(k: KeyCode) -> MacroStep {
        MacroStep::Key {
            action: MacroAction::Tap,
            key: MacroKey::Key(k),
        }
    }

    #[test]
    fn keyboard_action_fires_once_per_press() {
        let mut m = Mapping::default();
        m.bind(
            Control::Button(Button::Back),
            [Output::Action(Action::Keyboard)],
        );
        let mut e = Engine::new(m);
        let back = with_button(Button::Back);
        assert!(e.tick(&back, TEN).is_empty());
        assert_eq!(e.take_actions(), vec![Action::Keyboard]);
        run(&mut e, &back, 5);
        assert!(e.take_actions().is_empty());
        e.tick(&pad(), TEN);
        e.tick(&back, TEN);
        assert_eq!(e.take_actions(), vec![Action::Keyboard]);
    }

    #[test]
    fn macro_plays_once_with_waits() {
        let mut e = with_macro(
            MacroRepeat::Once,
            vec![tap(Q), MacroStep::Wait(100), tap(W)],
        );
        let ev = timeline(&mut e, &a(), 1);
        assert_eq!(ev, vec![(0, OutputEvent::KeyDown(Q))]);
        let ev = timeline(&mut e, &pad(), 30);
        assert_eq!(
            ev,
            vec![
                (2, OutputEvent::KeyUp(Q)),
                (12, OutputEvent::KeyDown(W)),
                (15, OutputEvent::KeyUp(W)),
            ]
        );
        assert!(e.runners.is_empty());
    }

    #[test]
    fn down_and_up_in_same_tick_are_split() {
        let key = MacroKey::Key(SPACE);
        let mut e = with_macro(
            MacroRepeat::Once,
            vec![
                MacroStep::Key {
                    action: MacroAction::Down,
                    key,
                },
                MacroStep::Key {
                    action: MacroAction::Up,
                    key,
                },
            ],
        );
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(SPACE)]);
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyUp(SPACE)]);
    }

    #[test]
    fn while_held_loops_and_stops_on_release() {
        let mut e = with_macro(MacroRepeat::WhileHeld, vec![tap(Q), MacroStep::Wait(70)]);
        let downs = timeline(&mut e, &a(), 30)
            .into_iter()
            .filter(|(_, x)| *x == OutputEvent::KeyDown(Q))
            .count();
        assert_eq!(downs, 3);
        let ev = e.tick(&pad(), TEN);
        assert!(ev.is_empty() || ev == vec![OutputEvent::KeyUp(Q)]);
        assert!(run(&mut e, &pad(), 20).is_empty());
        assert!(e.runners.is_empty());
    }

    #[test]
    fn toggle_macro_runs_until_pressed_again() {
        let mut e = with_macro(MacroRepeat::Toggle, vec![tap(Q), MacroStep::Wait(70)]);
        e.tick(&a(), TEN);
        run(&mut e, &pad(), 30);
        assert_eq!(e.runners.len(), 1);
        e.tick(&a(), TEN);
        assert!(e.runners.is_empty());
    }

    #[test]
    fn macro_moves_mouse_and_scrolls() {
        let mut e = with_macro(
            MacroRepeat::Once,
            vec![
                MacroStep::Move { dx: 15, dy: -4 },
                MacroStep::Wheel(Dir4::Down),
            ],
        );
        assert_eq!(
            e.tick(&a(), TEN),
            vec![
                OutputEvent::MouseMove { dx: 15, dy: -4 },
                OutputEvent::Wheel {
                    vertical: -WHEEL_NOTCH,
                    horizontal: 0
                }
            ]
        );
    }

    #[test]
    fn release_all_stops_macros() {
        let mut e = with_macro(
            MacroRepeat::Toggle,
            vec![
                MacroStep::Key {
                    action: MacroAction::Down,
                    key: MacroKey::Key(Q),
                },
                MacroStep::Wait(1000),
            ],
        );
        assert_eq!(e.tick(&a(), TEN), vec![OutputEvent::KeyDown(Q)]);
        assert_eq!(e.release_all(), vec![OutputEvent::KeyUp(Q)]);
        assert!(e.tick(&pad(), TEN).is_empty());
    }
    fn gyro_state(pitch: f32, yaw: f32) -> GamepadState {
        let mut s = pad();
        s.gyro = [pitch, yaw, 0.0];
        s
    }

    fn total_move(events: &[OutputEvent]) -> (i32, i32) {
        events.iter().fold((0, 0), |acc, e| match *e {
            OutputEvent::MouseMove { dx, dy } => (acc.0 + dx, acc.1 + dy),
            _ => acc,
        })
    }

    #[test]
    fn gyro_moves_mouse_with_deadzone_and_activation() {
        let mut m = Mapping::default();
        m.gyro.enabled = true;
        m.gyro.speed = 10.0;
        m.gyro.deadzone = 1.0;
        let mut e = Engine::new(m.clone());
        let ev: Vec<_> = (0..100)
            .flat_map(|_| e.tick(&gyro_state(0.0, -11.0), TEN))
            .collect();
        let (dx, dy) = total_move(&ev);
        assert!((99..=100).contains(&dx), "{dx}");
        assert_eq!(dy, 0);
        let ev: Vec<_> = (0..100)
            .flat_map(|_| e.tick(&gyro_state(0.5, 0.8), TEN))
            .collect();
        assert_eq!(total_move(&ev), (0, 0));

        m.gyro.activation = GyroActivation::WhileHeld(Button::LeftShoulder);
        let mut e = Engine::new(m);
        let ev: Vec<_> = (0..10)
            .flat_map(|_| e.tick(&gyro_state(0.0, -11.0), TEN))
            .collect();
        assert_eq!(total_move(&ev), (0, 0));
        let mut held = gyro_state(0.0, -11.0);
        held.buttons.set(Button::LeftShoulder, true);
        let ev: Vec<_> = (0..10).flat_map(|_| e.tick(&held, TEN)).collect();
        assert!(total_move(&ev).0 > 0);
    }

    fn touch(fingers: &[(f32, f32)]) -> GamepadState {
        let mut s = pad();
        for (i, (x, y)) in fingers.iter().enumerate() {
            s.touch[i] = Touch {
                down: true,
                x: *x,
                y: *y,
            };
        }
        s
    }

    fn trackpad_engine() -> Engine {
        let mut m = Mapping::default();
        m.touchpad.enabled = true;
        m.touchpad.speed = 1000.0;
        Engine::new(m)
    }

    #[test]
    fn trackpad_moves_and_taps() {
        let mut e = trackpad_engine();
        e.tick(&touch(&[(0.5, 0.5)]), TEN);
        let ev = e.tick(&touch(&[(0.6, 0.5)]), TEN);
        assert_eq!(total_move(&ev), (100, 0));
        e.tick(&pad(), TEN);

        let mut e = trackpad_engine();
        e.tick(&touch(&[(0.3, 0.3)]), TEN);
        e.tick(&touch(&[(0.3, 0.3)]), TEN);
        assert_eq!(
            e.tick(&pad(), TEN),
            vec![OutputEvent::MouseDown(MouseButton::Left)]
        );
        let ev: Vec<_> = (0..6).flat_map(|_| e.tick(&pad(), TEN)).collect();
        assert_eq!(ev, vec![OutputEvent::MouseUp(MouseButton::Left)]);
    }

    #[test]
    fn long_or_moving_touch_does_not_click() {
        let mut e = trackpad_engine();
        e.tick(&touch(&[(0.3, 0.3)]), TEN);
        for _ in 0..30 {
            e.tick(&touch(&[(0.3, 0.3)]), TEN);
        }
        assert!(e.tick(&pad(), TEN).is_empty());
    }

    #[test]
    fn out_of_range_trackpad_samples_cancel_gestures_without_clicks_or_scrolling() {
        let mut e = trackpad_engine();
        for bad in [f32::INFINITY, f32::NAN, f32::MAX, -0.5] {
            e.tick(&touch(&[(0.3, 0.5), (0.6, 0.5)]), TEN);
            assert!(e.tick(&touch(&[(0.3, bad), (0.6, bad)]), TEN).is_empty());
            assert!(e.tick(&pad(), TEN).is_empty());
        }
    }

    #[test]
    fn two_fingers_scroll() {
        let mut e = trackpad_engine();
        e.tick(&touch(&[(0.3, 0.5), (0.6, 0.5)]), TEN);
        let ev = e.tick(&touch(&[(0.3, 0.37), (0.6, 0.37)]), TEN);
        assert!(
            ev.contains(&OutputEvent::Wheel {
                vertical: -2 * WHEEL_NOTCH,
                horizontal: 0
            }),
            "{ev:?}"
        );
        assert!(e.tick(&pad(), TEN).is_empty());
    }
}
