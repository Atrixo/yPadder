use serde::{Deserialize, Serialize};
use yp_model::ids::{control_id, output_id, parse_control, parse_output, parse_step, step_id};
use yp_model::input::Button;
use yp_model::mapping::{
    AimSettings, Binding, Control, Curve, DeadzoneShape, GyroActivation, GyroAxis, GyroSettings,
    Layer, MAX_LAYERS, MAX_MACRO_STEPS, MAX_MACROS, Macro, MacroRepeat, Mapping, Output,
    StickMouse, StickSettings, Timing, TouchpadSettings, Trigger, Turbo,
};

pub const FORMAT: &str = "ypadder-profile";
pub const VERSION: u32 = 1;
pub const EXTENSION: &str = "toml";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum NativeError {
    #[error("{label}: {0}",label=yp_model::i18n::tr("Die Profildatei ist kein gültiges TOML","The profile contains invalid TOML"))]
    Toml(String),
    #[error("{label} (format = {0:?})",label=yp_model::i18n::tr("Die Datei ist kein yPadder-Profil","This file is not a yPadder profile"))]
    WrongFormat(String),
    #[error("{label}: {0}", label=yp_model::i18n::tr("Nicht unterstützte Profilversion","Unsupported profile version"))]
    UnsupportedVersion(u32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MouseConfig {
    pub speed: u32,
    #[serde(default)]
    pub accel_ms: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub precision_button: Option<String>,
    #[serde(default = "precision_scale")]
    pub precision_scale: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub spring: bool,
    #[serde(default = "spring_range")]
    pub spring_range: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub spring_window: bool,
}

fn precision_scale() -> f32 {
    StickMouse::default().precision_scale
}

fn spring_range() -> f32 {
    StickMouse::default().spring_range
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct StickConfig {
    pub inner_deadzone: f32,
    pub outer_deadzone: f32,
    pub anti_deadzone: f32,
    pub shape: String,
    pub diagonal_overlap: f32,
    #[serde(alias = "mouse_curve")]
    pub curve: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve_points: Option<Vec<[f32; 2]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mouse: Option<MouseConfig>,
}

impl Default for StickConfig {
    fn default() -> Self {
        (&StickSettings::default()).into()
    }
}

impl From<&StickSettings> for StickConfig {
    fn from(s: &StickSettings) -> Self {
        let (curve, curve_points) = match &s.curve {
            Curve::Power(e) => (*e, None),
            Curve::Points(p) => (1.0, Some(p.clone())),
        };
        Self {
            inner_deadzone: s.inner_deadzone,
            outer_deadzone: s.outer_deadzone,
            anti_deadzone: s.anti_deadzone,
            shape: match s.shape {
                DeadzoneShape::Radial => "radial",
                DeadzoneShape::Axial => "axial",
            }
            .to_owned(),
            diagonal_overlap: s.diagonal_overlap,
            curve,
            curve_points,
            mouse: s.mouse.map(|m| MouseConfig {
                speed: m.speed,
                accel_ms: m.accel_ms,
                precision_button: m.precision.map(|b| control_id(Control::Button(b))),
                precision_scale: m.precision_scale,
                spring: m.spring,
                spring_range: m.spring_range,
                spring_window: m.spring_window,
            }),
        }
    }
}

fn finite(v: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        fallback
    }
}

impl From<&StickConfig> for StickSettings {
    fn from(s: &StickConfig) -> Self {
        let d = StickSettings::default();
        let inner = finite(s.inner_deadzone, 0.0, 0.9, d.inner_deadzone);
        let curve = match &s.curve_points {
            Some(p) => Curve::Points(p.clone()),
            None => Curve::Power(s.curve),
        }
        .normalized();
        Self {
            inner_deadzone: inner,
            outer_deadzone: finite(s.outer_deadzone, 0.05, 1.0, d.outer_deadzone).max(inner + 0.05),
            anti_deadzone: finite(s.anti_deadzone, 0.0, 0.9, 0.0),
            shape: if s.shape == "axial" {
                DeadzoneShape::Axial
            } else {
                DeadzoneShape::Radial
            },
            diagonal_overlap: finite(s.diagonal_overlap, 0.0, 90.0, d.diagonal_overlap),
            curve,
            mouse: s.mouse.as_ref().map(|m| StickMouse {
                speed: m.speed.clamp(50, 20_000),
                accel_ms: m.accel_ms.min(5000),
                precision: m
                    .precision_button
                    .as_deref()
                    .and_then(parse_control)
                    .and_then(|c| match c {
                        Control::Button(b) => Some(b),
                        _ => None,
                    }),
                precision_scale: finite(m.precision_scale, 0.05, 1.0, precision_scale()),
                spring: m.spring,
                spring_range: finite(m.spring_range, 0.05, 1.0, spring_range()),
                spring_window: m.spring_window,
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct AimConfig {
    pub calibrated: bool,
    pub flick: bool,
    pub turn: u32,
    pub ads_turn: u32,
    pub menu: String,
}

impl Default for AimConfig {
    fn default() -> Self {
        AimSettings::default().into()
    }
}

impl From<AimSettings> for AimConfig {
    fn from(a: AimSettings) -> Self {
        Self {
            calibrated: a.calibrated,
            flick: a.flick,
            turn: a.turn,
            ads_turn: a.ads_turn,
            menu: control_id(Control::Button(a.menu)),
        }
    }
}

impl From<&AimConfig> for AimSettings {
    fn from(c: &AimConfig) -> Self {
        Self {
            calibrated: c.calibrated,
            flick: c.flick,
            turn: c.turn.clamp(360, 100_000),
            ads_turn: c.ads_turn.clamp(360, 100_000),
            menu: match parse_control(&c.menu) {
                Some(Control::Button(b)) => b,
                _ => AimSettings::default().menu,
            },
        }
    }
}

fn is_default_aim(c: &AimConfig) -> bool {
    *c == AimConfig::default()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct GyroConfig {
    #[serde(skip_serializing_if = "is_default_aim")]
    pub aim: AimConfig,
    pub enabled: bool,
    pub speed: f32,
    pub deadzone: f32,
    pub activation: String,
    pub horizontal: String,
    pub invert_x: bool,
    pub invert_y: bool,
}

impl Default for GyroConfig {
    fn default() -> Self {
        (&GyroSettings::default()).into()
    }
}

impl From<&GyroSettings> for GyroConfig {
    fn from(g: &GyroSettings) -> Self {
        let button = |b: Button| control_id(Control::Button(b));
        Self {
            aim: g.aim.into(),
            enabled: g.enabled,
            speed: g.speed,
            deadzone: g.deadzone,
            activation: match g.activation {
                GyroActivation::Always => "always".into(),
                GyroActivation::WhileHeld(b) => format!("hold:{}", button(b)),
                GyroActivation::UnlessHeld(b) => format!("unless:{}", button(b)),
            },
            horizontal: match g.horizontal {
                GyroAxis::Yaw => "yaw".into(),
                GyroAxis::Roll => "roll".into(),
            },
            invert_x: g.invert_x,
            invert_y: g.invert_y,
        }
    }
}

impl From<&GyroConfig> for GyroSettings {
    fn from(c: &GyroConfig) -> Self {
        let d = GyroSettings::default();
        let button = |id: &str| match parse_control(id) {
            Some(Control::Button(b)) => Some(b),
            _ => None,
        };
        let activation = match c.activation.split_once(':') {
            Some(("hold", id)) => {
                button(id).map_or(GyroActivation::Always, GyroActivation::WhileHeld)
            }
            Some(("unless", id)) => {
                button(id).map_or(GyroActivation::Always, GyroActivation::UnlessHeld)
            }
            _ => GyroActivation::Always,
        };
        Self {
            enabled: c.enabled,
            aim: (&c.aim).into(),
            speed: finite(c.speed, 0.5, 100.0, d.speed),
            deadzone: finite(c.deadzone, 0.0, 20.0, d.deadzone),
            activation,
            horizontal: if c.horizontal == "roll" {
                GyroAxis::Roll
            } else {
                GyroAxis::Yaw
            },
            invert_x: c.invert_x,
            invert_y: c.invert_y,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TouchpadConfig {
    #[serde(skip_serializing_if = "is_false")]
    pub gestures: bool,
    pub enabled: bool,
    pub speed: f32,
    pub tap_click: bool,
    pub scroll: bool,
}

impl Default for TouchpadConfig {
    fn default() -> Self {
        (&TouchpadSettings::default()).into()
    }
}

impl From<&TouchpadSettings> for TouchpadConfig {
    fn from(t: &TouchpadSettings) -> Self {
        Self {
            gestures: t.gestures,
            enabled: t.enabled,
            speed: t.speed,
            tap_click: t.tap_click,
            scroll: t.scroll,
        }
    }
}

impl From<&TouchpadConfig> for TouchpadSettings {
    fn from(c: &TouchpadConfig) -> Self {
        Self {
            enabled: c.enabled,
            gestures: c.gestures,
            speed: finite(c.speed, 100.0, 10_000.0, TouchpadSettings::default().speed),
            tap_click: c.tap_click,
            scroll: c.scroll,
        }
    }
}

fn is_default_gyro(c: &GyroConfig) -> bool {
    *c == GyroConfig::default()
}

fn is_default_touchpad(c: &TouchpadConfig) -> bool {
    *c == TouchpadConfig::default()
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Sticks {
    #[serde(default)]
    left: StickConfig,
    #[serde(default)]
    right: StickConfig,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Triggers {
    left_threshold: f32,
    right_threshold: f32,
}

impl Default for Triggers {
    fn default() -> Self {
        let m = Mapping::default();
        Self {
            left_threshold: m.trigger_threshold[0],
            right_threshold: m.trigger_threshold[1],
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BindingFile {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    snippet: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    action_name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    note: String,
    control: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    layer: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chord: Option<String>,
    #[serde(default = "press", skip_serializing_if = "is_press")]
    trigger: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hold_ms: Option<u16>,
    #[serde(default, skip_serializing_if = "TriggerOptions::is_empty")]
    options: TriggerOptions,
    #[serde(default, skip_serializing_if = "is_false")]
    toggle: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    turbo_hz: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    turbo_duty: Option<u8>,
    outputs: Vec<String>,
}

fn press() -> String {
    "press".into()
}

fn is_press(s: &str) -> bool {
    s == "press"
}

fn is_false(b: &bool) -> bool {
    !b
}

fn is_zero(v: &u8) -> bool {
    *v == 0
}

fn yes() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MacroFile {
    name: String,
    #[serde(default = "once", skip_serializing_if = "is_once")]
    repeat: String,
    #[serde(default)]
    steps: Vec<String>,
}

fn once() -> String {
    "once".into()
}

fn is_once(s: &str) -> bool {
    s == "once"
}

pub fn repeat_id(r: MacroRepeat) -> &'static str {
    match r {
        MacroRepeat::Once => "once",
        MacroRepeat::WhileHeld => "while_held",
        MacroRepeat::Toggle => "toggle",
    }
}

pub fn parse_repeat(id: &str) -> Option<MacroRepeat> {
    match id {
        "once" => Some(MacroRepeat::Once),
        "while_held" => Some(MacroRepeat::WhileHeld),
        "toggle" => Some(MacroRepeat::Toggle),
        _ => None,
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LayerFile {
    name: String,
    #[serde(default = "yes")]
    transparent: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TimingFile {
    tap_ms: u16,
    double_tap_ms: u16,
    pulse_ms: u16,
}

impl Default for TimingFile {
    fn default() -> Self {
        let t = Timing::default();
        Self {
            tap_ms: t.tap_ms,
            double_tap_ms: t.double_tap_ms,
            pulse_ms: t.pulse_ms,
        }
    }
}

mod triggers;
pub use triggers::{TriggerOptions, parse_trigger, trigger_id};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileFile {
    format: String,
    version: u32,
    name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    radial: Vec<crate::radial::MenuConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base_name: Option<String>,
    #[serde(default)]
    sticks: Sticks,
    #[serde(default, skip_serializing_if = "is_default_gyro")]
    gyro: GyroConfig,
    #[serde(default, skip_serializing_if = "is_default_touchpad")]
    touchpad: TouchpadConfig,
    #[serde(default)]
    triggers: Triggers,
    #[serde(default)]
    timing: TimingFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    one_handed_ms: Option<u16>,
    #[serde(default, rename = "layer", skip_serializing_if = "Vec::is_empty")]
    layers: Vec<LayerFile>,
    #[serde(default, rename = "macro", skip_serializing_if = "Vec::is_empty")]
    macros: Vec<MacroFile>,
    #[serde(default, rename = "binding")]
    bindings: Vec<BindingFile>,
}

#[derive(Debug, Deserialize)]
struct Header {
    #[serde(default)]
    format: String,
    #[serde(default)]
    version: u32,
}

pub fn from_toml(text: &str) -> Result<(Mapping, Vec<String>), NativeError> {
    let header: Header =
        toml::from_str(text).map_err(|e| NativeError::Toml(e.message().to_owned()))?;
    if header.format != FORMAT {
        return Err(NativeError::WrongFormat(header.format));
    }
    if header.version != VERSION {
        return Err(NativeError::UnsupportedVersion(header.version));
    }
    let file: ProfileFile = toml::from_str(text).map_err(|e| NativeError::Toml(e.to_string()))?;
    let mut warnings = Vec::new();
    let mut mapping = Mapping {
        name: file.name,
        sticks: [(&file.sticks.left).into(), (&file.sticks.right).into()],
        gyro: (&file.gyro).into(),
        touchpad: (&file.touchpad).into(),
        trigger_threshold: [
            file.triggers.left_threshold.clamp(0.0, 1.0),
            file.triggers.right_threshold.clamp(0.0, 1.0),
        ],
        one_handed_ms: file.one_handed_ms.map(|v| v.clamp(500, 5000)),
        timing: Timing {
            tap_ms: file.timing.tap_ms.clamp(50, 2000),
            double_tap_ms: file.timing.double_tap_ms.clamp(50, 2000),
            pulse_ms: file.timing.pulse_ms.clamp(10, 1000),
        },
        bindings: Vec::new(),
        ..Mapping::default()
    };
    if let Some(name) = file.base_name {
        mapping.layers[0].name = name;
    }
    for l in file.layers {
        let name = if l.name.trim().is_empty() {
            format!("Ebene {}", mapping.layers.len() + 1)
        } else {
            l.name
        };
        if mapping
            .add_layer(Layer {
                name,
                transparent: l.transparent,
            })
            .is_none()
        {
            warnings.push(yp_model::trf!(
                "Mehr als {MAX_LAYERS} Ebenen; überzählige Ebenen werden übersprungen",
                "Skipping layers beyond the limit of {MAX_LAYERS}"
            ));
            break;
        }
    }
    for (i, m) in file.macros.into_iter().enumerate() {
        let repeat = parse_repeat(&m.repeat).unwrap_or_else(|| {
            warnings.push(yp_model::trf!(
                "Makro {:?}: unbekannte Wiederholung {:?}, es läuft einmal",
                "Macro {:?} has an unknown repeat mode {:?}. Running once.",
                m.name,
                m.repeat
            ));
            MacroRepeat::Once
        });
        let mut steps = Vec::new();
        for id in m.steps.iter().take(MAX_MACRO_STEPS) {
            match parse_step(id) {
                Some(step) => steps.push(step),
                None => warnings.push(yp_model::trf!(
                    "Makro {:?}: unbekannter Schritt {id:?} wird übersprungen",
                    "Macro {:?} skips the unknown step {id:?}",
                    m.name
                )),
            }
        }
        let name = if m.name.trim().is_empty() {
            yp_model::trf!("Makro {}", "Macro {}", i + 1)
        } else {
            m.name
        };
        if mapping
            .add_macro(Macro {
                name,
                repeat,
                steps,
            })
            .is_none()
        {
            warnings.push(yp_model::trf!(
                "Mehr als {MAX_MACROS} Makros; überzählige werden übersprungen",
                "Skipping macros beyond the limit of {MAX_MACROS}"
            ));
            break;
        }
    }
    let macro_count = mapping.macros.len();
    mapping.radial = crate::radial::parse(file.radial, macro_count).map_err(NativeError::Toml)?;
    let layer_count = mapping.layers.len();
    let mut occupied = std::collections::BTreeSet::new();
    for b in file.bindings {
        if usize::from(b.layer) >= layer_count {
            warnings.push(yp_model::trf!(
                "{}: Ebene {} existiert nicht, Belegung wird übersprungen",
                "{} has no layer {}. Skipping this binding.",
                b.control,
                u32::from(b.layer) + 1
            ));
            continue;
        }
        let Some(control) = parse_control(&b.control) else {
            warnings.push(yp_model::trf!(
                "Unbekanntes Bedienelement {:?} wird übersprungen",
                "Skipping unknown control {:?}",
                b.control
            ));
            continue;
        };
        let Some(trigger) = b.options.parse(&b.trigger, b.hold_ms, control) else {
            warnings.push(yp_model::trf!(
                "{}: unbekannter oder ungültiger Auslöser {:?} wird übersprungen",
                "{} skips the invalid trigger {:?}",
                b.control,
                b.trigger
            ));
            continue;
        };
        let chord = match b.chord.as_deref().map(parse_control) {
            None => None,
            Some(Some(Control::Button(with))) if Control::Button(with) != control => Some(with),
            Some(_) => {
                warnings.push(yp_model::trf!(
                    "{}: unbekannte Kombinationstaste {:?}, Belegung wird übersprungen",
                    "{} has an unknown modifier {:?}. Skipping this binding.",
                    b.control,
                    b.chord.as_deref().unwrap_or_default()
                ));
                continue;
            }
        };
        let mut outputs = Vec::new();
        for o in &b.outputs {
            match parse_output(o) {
                Some(Output::Layer { layer, .. }) if usize::from(layer) >= layer_count => warnings
                    .push(yp_model::trf!(
                        "{}: Ebene {} existiert nicht, Ausgabe {o:?} wird übersprungen",
                        "{} has no layer {}. Skipping output {o:?}.",
                        b.control,
                        u32::from(layer) + 1
                    )),
                Some(Output::Macro(m)) if usize::from(m) >= macro_count => {
                    warnings.push(yp_model::trf!(
                        "{}: Makro {} existiert nicht, Ausgabe wird übersprungen",
                        "{} has no macro {}. Skipping this output.",
                        b.control,
                        u32::from(m) + 1
                    ))
                }
                Some(out) => outputs.push(out),
                None => warnings.push(yp_model::trf!(
                    "{}: unbekannte Ausgabe {o:?} wird übersprungen",
                    "{} skips unknown output {o:?}",
                    b.control
                )),
            }
        }
        if b.outputs.iter().any(|o| o == "action:text") && b.outputs.len() != 1 {
            return Err(NativeError::Toml("Invalid text binding".into()));
        }
        if !outputs.is_empty() {
            let mut slot = b.options.slot;
            if matches!(
                trigger,
                Trigger::Duration { .. } | Trigger::Sequence { .. } | Trigger::Axis { .. }
            ) {
                let key = |slot| (b.layer, control, chord, trigger_id(trigger), slot);
                if !occupied.insert(key(slot)) {
                    let Some(free) = (0..16).find(|n| occupied.insert(key(*n))) else {
                        warnings.push(yp_model::trf!(
                            "{}: Höchstens 16 Bereiche oder Folgen pro Auslöser.",
                            "{} supports up to 16 ranges or sequences per trigger.",
                            b.control
                        ));
                        continue;
                    };
                    slot = free;
                }
            }
            let turbo = b.turbo_hz.map(|hz| Turbo {
                rate_hz: hz.clamp(1, 50),
                duty_pct: b.turbo_duty.unwrap_or(50).clamp(5, 95),
            });
            let binding = Binding::new(control, outputs)
                .with_snippet(b.snippet)
                .describe(b.action_name, b.note)
                .layer(b.layer)
                .trigger(trigger)
                .slot(slot)
                .cycle(b.options.cycle)
                .repeat_delay(b.options.delay)
                .toggle(b.toggle)
                .turbo(turbo)
                .chord(chord);
            if !binding.valid_snippet() {
                return Err(NativeError::Toml("Invalid text binding".into()));
            }
            mapping.bindings.push(binding);
        }
    }
    Ok((mapping, warnings))
}

pub fn to_toml(mapping: &Mapping) -> String {
    let mut bindings: Vec<&Binding> = mapping
        .bindings
        .iter()
        .filter(|b| !b.outputs.is_empty())
        .collect();
    bindings.sort_by_key(|b| (b.layer, b.control, b.chord, b.trigger));
    let file = ProfileFile {
        format: FORMAT.to_owned(),
        version: VERSION,
        name: mapping.name.clone(),
        base_name: mapping
            .layers
            .first()
            .filter(|l| *l != &Layer::base())
            .map(|l| l.name.clone()),
        radial: mapping.radial.iter().map(Into::into).collect(),
        sticks: Sticks {
            left: (&mapping.sticks[0]).into(),
            right: (&mapping.sticks[1]).into(),
        },
        gyro: (&mapping.gyro).into(),
        touchpad: (&mapping.touchpad).into(),
        triggers: Triggers {
            left_threshold: mapping.trigger_threshold[0],
            right_threshold: mapping.trigger_threshold[1],
        },
        one_handed_ms: mapping.one_handed_ms,
        timing: TimingFile {
            tap_ms: mapping.timing.tap_ms,
            double_tap_ms: mapping.timing.double_tap_ms,
            pulse_ms: mapping.timing.pulse_ms,
        },
        macros: mapping
            .macros
            .iter()
            .map(|m| MacroFile {
                name: m.name.clone(),
                repeat: repeat_id(m.repeat).to_owned(),
                steps: m.steps.iter().copied().map(step_id).collect(),
            })
            .collect(),
        layers: mapping
            .layers
            .iter()
            .skip(1)
            .map(|l| LayerFile {
                name: l.name.clone(),
                transparent: l.transparent,
            })
            .collect(),
        bindings: bindings
            .into_iter()
            .map(|b| BindingFile {
                snippet: b.snippet.clone(),
                action_name: b.action_name.clone(),
                note: b.note.clone(),
                control: control_id(b.control),
                layer: b.layer,
                chord: b.chord.map(|c| control_id(Control::Button(c))),
                trigger: trigger_id(b.trigger).to_owned(),
                options: TriggerOptions::from(b),
                hold_ms: match b.trigger {
                    Trigger::Hold { ms } => Some(ms),
                    _ => None,
                },
                toggle: b.toggle,
                turbo_hz: b.turbo.map(|t| t.rate_hz),
                turbo_duty: b.turbo.map(|t| t.duty_pct),
                outputs: b.outputs.iter().copied().map(output_id).collect(),
            })
            .collect(),
    };
    toml::to_string(&file).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use yp_model::input::Button;
    use yp_model::keys::by_code;
    use yp_model::mapping::{Dir4, LayerMode, MouseButton, Side};

    fn sample() -> Mapping {
        let key = |c| Output::Key(by_code(c).unwrap().key);
        let mut m = Mapping {
            name: "Elden Ring".into(),
            ..Mapping::default()
        };
        m.sticks[1].curve = Curve::Points(vec![[0.25, 0.125], [0.75, 0.5]]);
        m.sticks[1].mouse = Some(StickMouse {
            speed: 1800,
            accel_ms: 200,
            precision: Some(Button::RightShoulder),
            precision_scale: 0.5,
            spring: true,
            spring_range: 0.25,
            spring_window: true,
        });
        m.sticks[0].shape = DeadzoneShape::Axial;
        m.sticks[0].anti_deadzone = 0.125;
        m.trigger_threshold[1] = 0.3;
        m.bind(Control::Button(Button::South), [key("Space")]);
        m.add(
            Binding::new(Control::Button(Button::South), [key("KeyE")])
                .trigger(Trigger::Hold { ms: 600 })
                .toggle(true),
        );
        m.add(
            Binding::new(Control::Button(Button::East), [key("KeyR")])
                .trigger(Trigger::DoubleTap)
                .turbo(Some(Turbo {
                    rate_hz: 15,
                    duty_pct: 40,
                })),
        );
        m.timing.tap_ms = 200;
        m.add_layer(Layer {
            name: "Kampf".into(),
            transparent: false,
        });
        m.bind(
            Control::Button(Button::LeftShoulder),
            [Output::Layer {
                layer: 1,
                mode: LayerMode::Hold,
            }],
        );
        m.add(Binding::new(Control::Button(Button::South), [key("KeyF")]).layer(1));
        let combo = m
            .add_macro(Macro {
                name: "Combo".into(),
                repeat: MacroRepeat::WhileHeld,
                steps: vec![
                    parse_step("tap:key:KeyQ").unwrap(),
                    parse_step("wait:120").unwrap(),
                    parse_step("move:5:-3").unwrap(),
                ],
            })
            .unwrap();
        m.bind(Control::Button(Button::North), [Output::Macro(combo)]);
        m.bind(Control::Stick(Side::Left, Dir4::Up), [key("KeyW")]);
        m.bind(
            Control::Stick(Side::Right, Dir4::Right),
            [Output::Move {
                dir: Dir4::Right,
                speed: 1400,
            }],
        );
        m.bind(
            Control::Trigger(Side::Right),
            [Output::Mouse(MouseButton::Left), Output::Wheel(Dir4::Up)],
        );
        m
    }

    #[test]
    fn roundtrip() {
        let m = sample();
        let text = to_toml(&m);
        let (back, warnings) = from_toml(&text).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(back.name, m.name);
        assert_eq!(back.sticks, m.sticks);
        assert_eq!(back.trigger_threshold, m.trigger_threshold);
        assert_eq!(back.timing, m.timing);
        let mut a = m.bindings.clone();
        a.sort_by_key(|b| (b.layer, b.control, b.chord, b.trigger));
        assert_eq!(back.layers, m.layers);
        assert_eq!(back.macros, m.macros);
        assert_eq!(back.bindings, a);
        assert_eq!(to_toml(&back), text);
    }

    #[test]
    fn file_is_readable() {
        let text = to_toml(&sample());
        assert!(
            text.starts_with("format = \"ypadder-profile\"\nversion = 1\nname = \"Elden Ring\"\n")
        );
        assert!(
            text.contains("[[binding]]\ncontrol = \"button.south\"\noutputs = [\"key:Space\"]")
        );
        assert!(text.contains("outputs = [\"mouse:left\", \"wheel:up\"]"));
        assert!(text.contains("[sticks.left]"));
        assert!(text.contains("[[layer]]\nname = \"Kampf\"\ntransparent = false"));
        assert!(text.contains("outputs = [\"layer:1:hold\"]"));
        assert!(text.contains("[[macro]]\nname = \"Combo\"\nrepeat = \"while_held\"\nsteps = [\"tap:key:KeyQ\", \"wait:120\", \"move:5:-3\"]"));
        assert!(text.contains("outputs = [\"macro:0\"]"));
        assert!(text.contains("control = \"button.south\"\nlayer = 1\noutputs = [\"key:KeyF\"]"));
        assert!(text.contains("shape = \"axial\""));
        assert!(text.contains("curve_points = [[0.25, 0.125], [0.75, 0.5]]"));
        assert!(text.contains(
            "[sticks.right.mouse]
speed = 1800
accel_ms = 200
precision_button = \"button.right_shoulder\""
        ));
        assert!(text.contains(
            "trigger = \"hold\"
hold_ms = 600
toggle = true
outputs = [\"key:KeyE\"]"
        ));
        assert!(text.contains(
            "trigger = \"double_tap\"
turbo_hz = 15
turbo_duty = 40"
        ));
        assert!(text.contains(
            "[timing]
tap_ms = 200"
        ));
    }

    #[test]
    fn chords_roundtrip_and_reject_bad_partners() {
        let mut m = Mapping::default();
        let a = Control::Button(Button::South);
        m.bind(
            a,
            [Output::Key(yp_model::mapping::KeyCode {
                scancode: 0x1e,
                extended: false,
            })],
        );
        m.add(
            Binding::new(
                a,
                [Output::Key(yp_model::mapping::KeyCode {
                    scancode: 0x30,
                    extended: false,
                })],
            )
            .chord(Some(Button::LeftShoulder)),
        );
        let text = to_toml(&m);
        assert!(text.contains("chord = \"button.left_shoulder\""));
        let (back, warnings) = from_toml(&text).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(back.bindings, m.bindings);
        let bad = text.replace("button.left_shoulder", "button.south");
        let (back, warnings) = from_toml(&bad).unwrap();
        assert_eq!(back.bindings.len(), 1);
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn minimal_file_uses_defaults() {
        let (m, w) =
            from_toml("format = \"ypadder-profile\"\nversion = 1\nname = \"Leer\"\n").unwrap();
        assert!(w.is_empty());
        assert_eq!(m.name, "Leer");
        assert_eq!(m.sticks, Mapping::default().sticks);
        assert!(m.bindings.is_empty());
    }

    #[test]
    fn unknown_entries_become_warnings() {
        let text = "format = \"ypadder-profile\"\nversion = 1\nname = \"x\"\n\n[[binding]]\ncontrol = \"button.nope\"\noutputs = [\"key:Space\"]\n\n[[binding]]\ncontrol = \"button.south\"\noutputs = [\"key:Space\", \"key:Nope\"]\n";
        let (m, w) = from_toml(text).unwrap();
        assert_eq!(w.len(), 2);
        assert_eq!(m.bindings.len(), 1);
        assert_eq!(m.bindings[0].outputs.len(), 1);
    }

    #[test]
    fn errors() {
        assert!(matches!(from_toml("format = "), Err(NativeError::Toml(_))));
        assert_eq!(
            from_toml("format = \"other\"\nversion = 1\nname = \"x\""),
            Err(NativeError::WrongFormat("other".into()))
        );
        assert_eq!(
            from_toml("format = \"ypadder-profile\"\nversion = 9\nname = \"x\""),
            Err(NativeError::UnsupportedVersion(9))
        );
    }

    #[test]
    fn old_stick_fields_still_load() {
        let text = "format = \"ypadder-profile\"\nversion = 1\nname = \"x\"\n\n[sticks.right]\ninner_deadzone = 0.2\nouter_deadzone = 0.9\ndiagonal_overlap = 30.0\nmouse_curve = 1.5\n";
        let (m, w) = from_toml(text).unwrap();
        assert!(w.is_empty());
        assert_eq!(m.sticks[1].curve, Curve::Power(1.5));
        assert_eq!(m.sticks[1].shape, DeadzoneShape::Radial);
        assert!(m.sticks[1].mouse.is_none());
    }

    #[test]
    fn gyro_and_touchpad_roundtrip() {
        let mut m = Mapping {
            name: "g".into(),
            ..Mapping::default()
        };
        m.gyro.enabled = true;
        m.gyro.speed = 8.5;
        m.gyro.activation = GyroActivation::WhileHeld(Button::RightShoulder);
        m.gyro.horizontal = GyroAxis::Roll;
        m.gyro.invert_y = true;
        m.touchpad.enabled = true;
        m.touchpad.tap_click = false;
        let text = to_toml(&m);
        assert!(text.contains("[gyro]"));
        assert!(text.contains("activation = \"hold:button.right_shoulder\""));
        assert!(text.contains("[touchpad]"));
        let (back, w) = from_toml(&text).unwrap();
        assert!(w.is_empty());
        assert_eq!(back.gyro, m.gyro);
        assert_eq!(back.touchpad, m.touchpad);
        assert!(!to_toml(&Mapping::default()).contains("[gyro]"));
    }

    #[test]
    fn bindings_on_missing_layers_are_skipped() {
        let text = "format = \"ypadder-profile\"\nversion = 1\nname = \"x\"\n\n[[binding]]\ncontrol = \"button.south\"\nlayer = 2\noutputs = [\"key:Space\"]\n\n[[binding]]\ncontrol = \"button.east\"\noutputs = [\"layer:1:hold\", \"key:Space\"]\n";
        let (m, w) = from_toml(text).unwrap();
        assert_eq!(w.len(), 2);
        assert_eq!(m.bindings.len(), 1);
        assert_eq!(m.bindings[0].outputs.len(), 1);
    }

    #[test]
    fn broken_macro_entries_become_warnings() {
        let text = "format = \"ypadder-profile\"\nversion = 1\nname = \"x\"\n\n[[macro]]\nname = \"M\"\nrepeat = \"forever\"\nsteps = [\"tap:key:KeyQ\", \"jump:3\"]\n\n[[binding]]\ncontrol = \"button.south\"\noutputs = [\"macro:0\", \"macro:3\"]\n";
        let (m, w) = from_toml(text).unwrap();
        assert_eq!(w.len(), 3, "{w:?}");
        assert_eq!(m.macros[0].steps.len(), 1);
        assert_eq!(m.macros[0].repeat, MacroRepeat::Once);
        assert_eq!(m.bindings[0].outputs, vec![Output::Macro(0)]);
    }
}

#[cfg(test)]
mod aiming {
    use super::*;

    #[test]
    fn persists_both_sensitivities_and_gestures_without_changing_old_profiles() {
        let mut m = Mapping::default();
        let original = to_toml(&m);
        assert!(!original.contains("aim"));
        assert!(!original.contains("gestures"));
        assert_eq!(from_toml(&original).unwrap().0, m);
        m.gyro.aim = AimSettings {
            calibrated: true,
            flick: true,
            turn: 5200,
            ads_turn: 8400,
            menu: Button::North,
        };
        m.touchpad.gestures = true;
        m.bind(
            parse_control("touch.swipe.left").unwrap(),
            [parse_output("key:Space").unwrap()],
        );
        m.bind(
            parse_control("touch.tap.center").unwrap(),
            [parse_output("key:Tab").unwrap()],
        );
        let text = to_toml(&m);
        let (back, notes) = from_toml(&text).unwrap();
        assert!(notes.is_empty());
        assert_eq!(back.gyro.aim, m.gyro.aim);
        assert!(back.touchpad.gestures);
        assert_eq!(to_toml(&back), text);
        let (bounded, _) =
            from_toml(&text.replace("5200", "1").replace("8400", "9999999")).unwrap();
        assert_eq!(bounded.gyro.aim.turn, 360);
        assert_eq!(bounded.gyro.aim.ads_turn, 100000);
    }
}
