use crate::input::Button;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir4 {
    Up,
    Right,
    Down,
    Left,
}

impl Dir4 {
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    pub fn vector(self) -> (f32, f32) {
        match self {
            Self::Up => (0.0, 1.0),
            Self::Right => (1.0, 0.0),
            Self::Down => (0.0, -1.0),
            Self::Left => (-1.0, 0.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Control {
    Button(Button),
    Stick(Side, Dir4),
    Trigger(Side),
    Touch(Gesture),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Gesture {
    TapLeft,
    TapCenter,
    TapRight,
    Swipe(Dir4),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyCode {
    pub scancode: u16,
    pub extended: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LayerMode {
    Hold,
    Toggle,
    Switch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Output {
    Key(KeyCode),
    Mouse(MouseButton),
    Move { dir: Dir4, speed: u32 },
    Wheel(Dir4),
    Layer { layer: u8, mode: LayerMode },
    Macro(u16),
    Action(Action),
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    Keyboard,
    Rumble { strength: u8, ms: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MacroKey {
    Key(KeyCode),
    Mouse(MouseButton),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MacroAction {
    Down,
    Up,
    Tap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MacroStep {
    Key { action: MacroAction, key: MacroKey },
    Wait(u16),
    Move { dx: i16, dy: i16 },
    Wheel(Dir4),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MacroRepeat {
    #[default]
    Once,
    WhileHeld,
    Toggle,
}

pub const MAX_MACROS: usize = 256;
pub const MAX_MACRO_STEPS: usize = 512;
pub const MACRO_TAP_MS: u16 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Macro {
    pub name: String,
    pub repeat: MacroRepeat,
    pub steps: Vec<MacroStep>,
}

impl Macro {
    pub fn duration_ms(&self) -> u32 {
        self.steps
            .iter()
            .map(|s| match s {
                MacroStep::Wait(ms) => u32::from(*ms),
                MacroStep::Key {
                    action: MacroAction::Tap,
                    ..
                } => u32::from(MACRO_TAP_MS),
                _ => 0,
            })
            .sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Trigger {
    #[default]
    Press,
    Tap,
    Hold {
        ms: u16,
    },
    DoubleTap,
    Release,
    TripleTap,
    Duration {
        start_ms: u16,
        end_ms: u16,
    },
    Axis {
        min_pct: u8,
        max_pct: u8,
    },
    Sequence {
        prefix: [Option<Button>; 3],
        gap_ms: u16,
    },
}

pub const DEFAULT_HOLD_MS: u16 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Turbo {
    pub rate_hz: u8,
    pub duty_pct: u8,
}

impl Default for Turbo {
    fn default() -> Self {
        Self {
            rate_hz: 10,
            duty_pct: 50,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub snippet: String,
    pub action_name: String,
    pub note: String,
    pub control: Control,
    pub layer: u8,
    pub trigger: Trigger,
    pub slot: u8,
    pub cycle: bool,
    pub repeat_delay_ms: Option<u16>,
    pub outputs: Vec<Output>,
    pub toggle: bool,
    pub turbo: Option<Turbo>,
    pub chord: Option<Button>,
}

impl Binding {
    pub fn new(control: Control, outputs: impl IntoIterator<Item = Output>) -> Self {
        Self {
            control,
            snippet: String::new(),
            action_name: String::new(),
            note: String::new(),
            layer: 0,
            trigger: Trigger::Press,
            slot: 0,
            cycle: false,
            repeat_delay_ms: None,
            outputs: outputs.into_iter().collect(),
            toggle: false,
            turbo: None,
            chord: None,
        }
    }

    pub fn with_snippet(mut self, text: String) -> Self {
        self.snippet = text;
        self
    }

    pub fn valid_snippet(&self) -> bool {
        if !self.outputs.contains(&Output::Text) {
            return self.snippet.is_empty();
        }
        self.outputs.len() == 1
            && matches!(self.control, Control::Button(_))
            && self.trigger == Trigger::Press
            && !self.toggle
            && !self.cycle
            && self.turbo.is_none()
            && self.repeat_delay_ms.is_none()
            && !self.snippet.trim().is_empty()
            && self.snippet.chars().count() <= 200
            && !self.snippet.chars().any(|c| {
                c.is_control() || matches!(c, '\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
    }

    pub fn describe(mut self, action_name: String, note: String) -> Self {
        self.action_name = action_name;
        self.note = note;
        self
    }

    pub fn chord(mut self, chord: Option<Button>) -> Self {
        self.chord = chord;
        self
    }

    pub fn layer(mut self, layer: u8) -> Self {
        self.layer = layer;
        self
    }

    pub fn trigger(mut self, trigger: Trigger) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn slot(mut self, slot: u8) -> Self {
        self.slot = slot;
        self
    }

    pub fn cycle(mut self, cycle: bool) -> Self {
        self.cycle = cycle;
        self
    }

    pub fn repeat_delay(mut self, delay_ms: Option<u16>) -> Self {
        self.repeat_delay_ms = delay_ms;
        self
    }

    pub fn toggle(mut self, toggle: bool) -> Self {
        self.toggle = toggle;
        self
    }

    pub fn turbo(mut self, turbo: Option<Turbo>) -> Self {
        self.turbo = turbo;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    pub tap_ms: u16,
    pub double_tap_ms: u16,
    pub pulse_ms: u16,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            tap_ms: 250,
            double_tap_ms: 250,
            pulse_ms: 50,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GyroActivation {
    #[default]
    Always,
    WhileHeld(Button),
    UnlessHeld(Button),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GyroAxis {
    #[default]
    Yaw,
    Roll,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimSettings {
    pub calibrated: bool,
    pub flick: bool,
    pub turn: u32,
    pub ads_turn: u32,
    pub menu: Button,
}

impl Default for AimSettings {
    fn default() -> Self {
        Self {
            calibrated: false,
            flick: false,
            turn: 4320,
            ads_turn: 4320,
            menu: Button::LeftShoulder,
        }
    }
}

impl AimSettings {
    pub fn units(self, left_trigger: f32) -> f32 {
        let turn = if left_trigger >= 0.5 {
            self.ads_turn
        } else {
            self.turn
        };
        turn.clamp(360, 100_000) as f32 / 360.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GyroSettings {
    pub aim: AimSettings,
    pub enabled: bool,
    pub speed: f32,
    pub deadzone: f32,
    pub activation: GyroActivation,
    pub horizontal: GyroAxis,
    pub invert_x: bool,
    pub invert_y: bool,
}

impl Default for GyroSettings {
    fn default() -> Self {
        Self {
            aim: AimSettings::default(),
            enabled: false,
            speed: 12.0,
            deadzone: 1.0,
            activation: GyroActivation::Always,
            horizontal: GyroAxis::Yaw,
            invert_x: false,
            invert_y: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchpadSettings {
    pub gestures: bool,
    pub enabled: bool,
    pub speed: f32,
    pub tap_click: bool,
    pub scroll: bool,
}

impl Default for TouchpadSettings {
    fn default() -> Self {
        Self {
            gestures: false,
            enabled: false,
            speed: 1600.0,
            tap_click: true,
            scroll: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeadzoneShape {
    #[default]
    Radial,
    Axial,
}

pub const MAX_CURVE_POINTS: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub enum Curve {
    Power(f32),
    Points(Vec<[f32; 2]>),
}

impl Default for Curve {
    fn default() -> Self {
        Self::Power(2.0)
    }
}

impl Curve {
    pub fn apply(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        match self {
            Self::Power(e) => x.powf(e.max(0.01)),
            Self::Points(points) => {
                let mut prev = [0.0f32, 0.0];
                for &p in points.iter().chain(std::iter::once(&[1.0, 1.0])) {
                    if x <= p[0] {
                        let span = p[0] - prev[0];
                        if span <= f32::EPSILON {
                            return p[1];
                        }
                        return prev[1] + (p[1] - prev[1]) * (x - prev[0]) / span;
                    }
                    prev = p;
                }
                1.0
            }
        }
    }

    pub fn normalized(self) -> Self {
        match self {
            Self::Power(e) => Self::Power(if e.is_finite() {
                e.clamp(0.2, 5.0)
            } else {
                1.0
            }),
            Self::Points(mut points) => {
                points.retain(|p| p[0].is_finite() && p[1].is_finite());
                for p in &mut points {
                    p[0] = p[0].clamp(0.0, 1.0);
                    p[1] = p[1].clamp(0.0, 1.0);
                }
                points.sort_by(|a, b| a[0].total_cmp(&b[0]));
                points.truncate(MAX_CURVE_POINTS);
                Self::Points(points)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StickMouse {
    pub speed: u32,
    pub accel_ms: u16,
    pub precision: Option<Button>,
    pub precision_scale: f32,
    pub spring: bool,
    pub spring_range: f32,
    pub spring_window: bool,
}

pub const SPRING_UNITS: f32 = 1000.0;

impl Default for StickMouse {
    fn default() -> Self {
        Self {
            speed: 1200,
            accel_ms: 150,
            precision: None,
            precision_scale: 0.35,
            spring: false,
            spring_range: 0.5,
            spring_window: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StickSettings {
    pub inner_deadzone: f32,
    pub outer_deadzone: f32,
    pub anti_deadzone: f32,
    pub shape: DeadzoneShape,
    pub diagonal_overlap: f32,
    pub curve: Curve,
    pub mouse: Option<StickMouse>,
}

impl Default for StickSettings {
    fn default() -> Self {
        Self {
            inner_deadzone: 0.25,
            outer_deadzone: 0.98,
            anti_deadzone: 0.0,
            shape: DeadzoneShape::Radial,
            diagonal_overlap: 45.0,
            curve: Curve::default(),
            mouse: None,
        }
    }
}

impl StickSettings {
    pub fn response(&self, magnitude: f32) -> f32 {
        if magnitude <= 0.0 || magnitude < self.inner_deadzone {
            return 0.0;
        }
        let span = (self.outer_deadzone - self.inner_deadzone).max(f32::EPSILON);
        let norm = ((magnitude - self.inner_deadzone) / span).clamp(0.0, 1.0);
        let anti = self.anti_deadzone.clamp(0.0, 0.9);
        anti + (1.0 - anti) * self.curve.apply(norm)
    }

    pub fn shape_vector(&self, x: f32, y: f32) -> (f32, f32) {
        match self.shape {
            DeadzoneShape::Radial => {
                let mag = x.hypot(y);
                if mag <= 0.0 {
                    return (0.0, 0.0);
                }
                let out = self.response(mag.min(1.0));
                (x / mag * out, y / mag * out)
            }
            DeadzoneShape::Axial => {
                let ox = self.response(x.abs()).copysign(x);
                let oy = self.response(y.abs()).copysign(y);
                let mag = ox.hypot(oy);
                if mag > 1.0 {
                    (ox / mag, oy / mag)
                } else {
                    (ox, oy)
                }
            }
        }
    }
}

pub const MAX_LAYERS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub name: String,
    pub transparent: bool,
}

impl Layer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            transparent: true,
        }
    }

    pub fn base() -> Self {
        Self {
            name: "Basis".into(),
            transparent: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mapping {
    pub name: String,
    pub radial: Vec<crate::radial::RadialMenu>,
    pub layers: Vec<Layer>,
    pub macros: Vec<Macro>,
    pub bindings: Vec<Binding>,
    pub sticks: [StickSettings; 2],
    pub gyro: GyroSettings,
    pub touchpad: TouchpadSettings,
    pub trigger_threshold: [f32; 2],
    pub one_handed_ms: Option<u16>,
    pub timing: Timing,
}

impl Default for Mapping {
    fn default() -> Self {
        Self {
            name: String::new(),
            radial: Vec::new(),
            layers: vec![Layer::base()],
            macros: Vec::new(),
            bindings: Vec::new(),
            sticks: [StickSettings::default(), StickSettings::default()],
            gyro: GyroSettings::default(),
            touchpad: TouchpadSettings::default(),
            trigger_threshold: [0.1; 2],
            one_handed_ms: None,
            timing: Timing::default(),
        }
    }
}

impl Mapping {
    pub fn bind(
        &mut self,
        control: Control,
        outputs: impl IntoIterator<Item = Output>,
    ) -> &mut Self {
        self.bindings.push(Binding::new(control, outputs));
        self
    }

    pub fn add(&mut self, binding: Binding) -> &mut Self {
        self.bindings.push(binding);
        self
    }

    pub fn add_layer(&mut self, layer: Layer) -> Option<u8> {
        if self.layers.len() >= MAX_LAYERS {
            return None;
        }
        self.layers.push(layer);
        Some((self.layers.len() - 1) as u8)
    }

    pub fn add_macro(&mut self, m: Macro) -> Option<u16> {
        if self.macros.len() >= MAX_MACROS {
            return None;
        }
        self.macros.push(m);
        Some((self.macros.len() - 1) as u16)
    }

    pub fn remove_macro(&mut self, index: u16) -> bool {
        let i = usize::from(index);
        if i >= self.macros.len() {
            return false;
        }
        self.macros.remove(i);
        let sectors = self.radial.iter_mut().flat_map(|m| m.sectors.iter_mut());
        for outputs in self
            .bindings
            .iter_mut()
            .map(|b| &mut b.outputs)
            .chain(sectors.map(|s| &mut s.outputs))
        {
            outputs.retain(|o| *o != Output::Macro(index));
            for o in outputs {
                if let Output::Macro(m) = o
                    && *m > index
                {
                    *m -= 1;
                }
            }
        }
        self.bindings.retain(|b| !b.outputs.is_empty());
        true
    }

    pub fn remove_layer(&mut self, index: u8) -> bool {
        let i = usize::from(index);
        if i == 0 || i >= self.layers.len() {
            return false;
        }
        self.layers.remove(i);
        self.bindings.retain(|b| b.layer != index);
        for b in &mut self.bindings {
            if b.layer > index {
                b.layer -= 1;
            }
            b.outputs
                .retain(|o| !matches!(o, Output::Layer { layer, .. } if *layer == index));
            for o in &mut b.outputs {
                if let Output::Layer { layer, .. } = o
                    && *layer > index
                {
                    *layer -= 1;
                }
            }
        }
        self.bindings.retain(|b| !b.outputs.is_empty());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn removing_a_layer_shifts_references() {
        let mut m = Mapping::default();
        m.add_layer(Layer::new("A"));
        m.add_layer(Layer::new("B"));
        let c = Control::Button(Button::South);
        let to = |layer| Output::Layer {
            layer,
            mode: LayerMode::Hold,
        };
        m.bind(Control::Button(Button::LeftShoulder), [to(1)]);
        m.bind(Control::Button(Button::RightShoulder), [to(2)]);
        m.add(Binding::new(c, [to(0)]).layer(1));
        m.add(Binding::new(c, [to(0)]).layer(2));
        assert!(m.remove_layer(1));
        assert!(!m.remove_layer(0));
        assert_eq!(m.layers.len(), 2);
        assert_eq!(m.bindings.len(), 2);
        assert_eq!(m.bindings[0].outputs, vec![to(1)]);
        assert_eq!(m.bindings[1].layer, 1);
    }

    #[test]
    fn removing_a_macro_shifts_references() {
        let mut m = Mapping::default();
        m.add_macro(Macro::default());
        m.add_macro(Macro::default());
        m.add_macro(Macro::default());
        m.bind(Control::Button(Button::South), [Output::Macro(1)]);
        m.bind(
            Control::Button(Button::East),
            [Output::Macro(2), Output::Macro(0)],
        );
        assert!(m.remove_macro(1));
        assert!(!m.remove_macro(5));
        assert_eq!(m.macros.len(), 2);
        assert_eq!(m.bindings.len(), 1);
        assert_eq!(
            m.bindings[0].outputs,
            vec![Output::Macro(1), Output::Macro(0)]
        );
    }

    #[test]
    fn macro_duration() {
        let key = MacroKey::Mouse(MouseButton::Left);
        let m = Macro {
            steps: vec![
                MacroStep::Key {
                    action: MacroAction::Tap,
                    key,
                },
                MacroStep::Wait(100),
                MacroStep::Key {
                    action: MacroAction::Down,
                    key,
                },
            ],
            ..Macro::default()
        };
        assert_eq!(m.duration_ms(), 130);
    }

    #[test]
    fn power_curve() {
        assert!(close(Curve::Power(2.0).apply(0.5), 0.25));
        assert!(close(Curve::Power(1.0).apply(0.3), 0.3));
        assert!(close(Curve::Power(2.0).apply(1.5), 1.0));
    }

    #[test]
    fn point_curve_interpolates() {
        let c = Curve::Points(vec![[0.5, 0.2]]);
        assert!(close(c.apply(0.25), 0.1));
        assert!(close(c.apply(0.5), 0.2));
        assert!(close(c.apply(0.75), 0.6));
        assert!(close(c.apply(1.0), 1.0));
    }

    #[test]
    fn normalized_sorts_and_clamps() {
        let c = Curve::Points(vec![[0.8, 2.0], [0.2, -1.0], [f32::NAN, 0.5]]).normalized();
        assert_eq!(c, Curve::Points(vec![[0.2, 0.0], [0.8, 1.0]]));
    }

    #[test]
    fn response_with_anti_deadzone() {
        let s = StickSettings {
            inner_deadzone: 0.2,
            outer_deadzone: 1.0,
            anti_deadzone: 0.3,
            curve: Curve::Power(1.0),
            ..StickSettings::default()
        };
        assert_eq!(s.response(0.1), 0.0);
        assert!(close(s.response(0.2), 0.3));
        assert!(close(s.response(0.6), 0.65));
        assert!(close(s.response(1.0), 1.0));
    }

    #[test]
    fn axial_shape_removes_small_axis() {
        let s = StickSettings {
            shape: DeadzoneShape::Axial,
            curve: Curve::Power(1.0),
            ..StickSettings::default()
        };
        let (x, y) = s.shape_vector(0.9, 0.15);
        assert!(x > 0.8 && y == 0.0);
        let (x, y) = StickSettings::default().shape_vector(0.9, 0.15);
        assert!(x > 0.0 && y > 0.0);
    }
}
