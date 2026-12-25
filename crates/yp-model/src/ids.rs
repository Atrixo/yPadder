use crate::input::Button;
use crate::keys;
use crate::mapping::{
    Action, Control, Dir4, Gesture, KeyCode, LayerMode, MAX_LAYERS, MAX_MACROS, MacroAction,
    MacroKey, MacroStep, MouseButton, Output, Side,
};

const BUTTONS: [(Button, &str); 48] = [
    (Button::South, "south"),
    (Button::East, "east"),
    (Button::West, "west"),
    (Button::North, "north"),
    (Button::LeftShoulder, "left_shoulder"),
    (Button::RightShoulder, "right_shoulder"),
    (Button::Back, "back"),
    (Button::Start, "start"),
    (Button::Guide, "guide"),
    (Button::LeftStick, "left_stick"),
    (Button::RightStick, "right_stick"),
    (Button::DPadUp, "dpad_up"),
    (Button::DPadDown, "dpad_down"),
    (Button::DPadLeft, "dpad_left"),
    (Button::DPadRight, "dpad_right"),
    (Button::Touchpad, "touchpad"),
    (Button::RightPaddle1, "right_paddle1"),
    (Button::LeftPaddle1, "left_paddle1"),
    (Button::RightPaddle2, "right_paddle2"),
    (Button::LeftPaddle2, "left_paddle2"),
    (Button::Misc1, "misc1"),
    (Button::Misc2, "misc2"),
    (Button::Misc3, "misc3"),
    (Button::Misc4, "misc4"),
    (Button::Misc5, "misc5"),
    (Button::Misc6, "misc6"),
    (Button::Extra11, "extra11"),
    (Button::Extra12, "extra12"),
    (Button::Extra13, "extra13"),
    (Button::Extra14, "extra14"),
    (Button::Extra15, "extra15"),
    (Button::Extra16, "extra16"),
    (Button::Extra17, "extra17"),
    (Button::Extra18, "extra18"),
    (Button::Extra19, "extra19"),
    (Button::Extra20, "extra20"),
    (Button::Extra21, "extra21"),
    (Button::Extra22, "extra22"),
    (Button::Extra23, "extra23"),
    (Button::Extra24, "extra24"),
    (Button::Extra25, "extra25"),
    (Button::Extra26, "extra26"),
    (Button::Extra27, "extra27"),
    (Button::Extra28, "extra28"),
    (Button::Extra29, "extra29"),
    (Button::Extra30, "extra30"),
    (Button::Extra31, "extra31"),
    (Button::Extra32, "extra32"),
];

const MOUSE: [(MouseButton, &str, &str); 5] = [
    (MouseButton::Left, "left", "Linke Maustaste"),
    (MouseButton::Right, "right", "Rechte Maustaste"),
    (MouseButton::Middle, "middle", "Mittlere Maustaste"),
    (MouseButton::X1, "x1", "Maustaste 4"),
    (MouseButton::X2, "x2", "Maustaste 5"),
];

pub fn button_name(b: Button) -> &'static str {
    BUTTONS.iter().find(|(x, _)| *x == b).map_or("", |(_, n)| n)
}

fn side_name(s: Side) -> &'static str {
    match s {
        Side::Left => "left",
        Side::Right => "right",
    }
}

fn parse_side(s: &str) -> Option<Side> {
    match s {
        "left" => Some(Side::Left),
        "right" => Some(Side::Right),
        _ => None,
    }
}

pub fn dir_name(d: Dir4) -> &'static str {
    match d {
        Dir4::Up => "up",
        Dir4::Right => "right",
        Dir4::Down => "down",
        Dir4::Left => "left",
    }
}

fn parse_dir(s: &str) -> Option<Dir4> {
    Dir4::ALL.into_iter().find(|d| dir_name(*d) == s)
}

fn arrow(d: Dir4) -> &'static str {
    match d {
        Dir4::Up => "↑",
        Dir4::Right => "→",
        Dir4::Down => "↓",
        Dir4::Left => "←",
    }
}

pub fn control_id(c: Control) -> String {
    match c {
        Control::Button(b) => format!("button.{}", button_name(b)),
        Control::Touch(Gesture::TapLeft) => "touch.tap.left".into(),
        Control::Touch(Gesture::TapCenter) => "touch.tap.center".into(),
        Control::Touch(Gesture::TapRight) => "touch.tap.right".into(),
        Control::Touch(Gesture::Swipe(dir)) => format!("touch.swipe.{}", dir_name(dir)),
        Control::Stick(s, d) => format!("stick.{}.{}", side_name(s), dir_name(d)),
        Control::Trigger(s) => format!("trigger.{}", side_name(s)),
    }
}

pub fn parse_control(id: &str) -> Option<Control> {
    let mut parts = id.split('.');
    let control = match (parts.next()?, parts.next()?, parts.next()) {
        ("button", name, None) => BUTTONS
            .iter()
            .find(|(_, n)| *n == name)
            .map(|(b, _)| Control::Button(*b))?,
        ("touch", "tap", Some("left")) => Control::Touch(Gesture::TapLeft),
        ("touch", "tap", Some("center")) => Control::Touch(Gesture::TapCenter),
        ("touch", "tap", Some("right")) => Control::Touch(Gesture::TapRight),
        ("touch", "swipe", Some(dir)) => Control::Touch(Gesture::Swipe(parse_dir(dir)?)),
        ("stick", side, Some(dir)) => Control::Stick(parse_side(side)?, parse_dir(dir)?),
        ("trigger", side, None) => Control::Trigger(parse_side(side)?),
        _ => return None,
    };
    parts.next().is_none().then_some(control)
}

pub fn output_id(o: Output) -> String {
    match o {
        Output::Key(k) => match keys::by_key(k) {
            Some(d) => format!("key:{}", d.code),
            None => format!(
                "scancode:{:#04x}{}",
                k.scancode,
                if k.extended { "+e" } else { "" }
            ),
        },
        Output::Mouse(b) => format!(
            "mouse:{}",
            MOUSE.iter().find(|(x, ..)| *x == b).map_or("", |m| m.1)
        ),
        Output::Move { dir, speed } => format!("move:{}:{speed}", dir_name(dir)),
        Output::Wheel(d) => format!("wheel:{}", dir_name(d)),
        Output::Layer { layer, mode } => format!("layer:{layer}:{}", layer_mode_name(mode)),
        Output::Macro(m) => format!("macro:{m}"),
        Output::Text => "action:text".into(),
        Output::Action(Action::Keyboard) => "action:keyboard".into(),
        Output::Action(Action::Rumble { strength, ms }) => format!("action:rumble:{strength}:{ms}"),
    }
}

fn macro_key_id(k: MacroKey) -> String {
    match k {
        MacroKey::Key(k) => output_id(Output::Key(k)),
        MacroKey::Mouse(b) => output_id(Output::Mouse(b)),
    }
}

fn parse_macro_key(id: &str) -> Option<MacroKey> {
    match parse_output(id)? {
        Output::Key(k) => Some(MacroKey::Key(k)),
        Output::Mouse(b) => Some(MacroKey::Mouse(b)),
        _ => None,
    }
}

pub fn step_id(s: MacroStep) -> String {
    match s {
        MacroStep::Key { action, key } => {
            let a = match action {
                MacroAction::Down => "down",
                MacroAction::Up => "up",
                MacroAction::Tap => "tap",
            };
            format!("{a}:{}", macro_key_id(key))
        }
        MacroStep::Wait(ms) => format!("wait:{ms}"),
        MacroStep::Move { dx, dy } => format!("move:{dx}:{dy}"),
        MacroStep::Wheel(d) => format!("wheel:{}", dir_name(d)),
    }
}

pub fn parse_step(id: &str) -> Option<MacroStep> {
    let (kind, rest) = id.split_once(':')?;
    let action = match kind {
        "down" => Some(MacroAction::Down),
        "up" => Some(MacroAction::Up),
        "tap" => Some(MacroAction::Tap),
        _ => None,
    };
    if let Some(action) = action {
        return Some(MacroStep::Key {
            action,
            key: parse_macro_key(rest)?,
        });
    }
    match kind {
        "wait" => rest.parse().ok().map(MacroStep::Wait),
        "move" => {
            let (dx, dy) = rest.split_once(':')?;
            Some(MacroStep::Move {
                dx: dx.parse().ok()?,
                dy: dy.parse().ok()?,
            })
        }
        "wheel" => parse_dir(rest).map(MacroStep::Wheel),
        _ => None,
    }
}

fn macro_key_label(k: MacroKey) -> String {
    match k {
        MacroKey::Key(k) => output_label(Output::Key(k)),
        MacroKey::Mouse(b) => output_label(Output::Mouse(b)),
    }
}

pub fn step_label(s: MacroStep) -> String {
    match s {
        MacroStep::Key { action, key } => {
            let k = macro_key_label(key);
            match action {
                MacroAction::Down => format!("{k} drücken"),
                MacroAction::Up => format!("{k} loslassen"),
                MacroAction::Tap => format!("{k} tippen"),
            }
        }
        MacroStep::Wait(ms) => format!("{ms} ms warten"),
        MacroStep::Move { dx, dy } => format!("Maus um {dx}, {dy} bewegen"),
        MacroStep::Wheel(d) => format!("Mausrad {}", arrow(d)),
    }
}

pub fn layer_mode_name(m: LayerMode) -> &'static str {
    match m {
        LayerMode::Hold => "hold",
        LayerMode::Toggle => "toggle",
        LayerMode::Switch => "switch",
    }
}

fn parse_layer_mode(s: &str) -> Option<LayerMode> {
    [LayerMode::Hold, LayerMode::Toggle, LayerMode::Switch]
        .into_iter()
        .find(|m| layer_mode_name(*m) == s)
}

pub fn parse_output(id: &str) -> Option<Output> {
    let (kind, rest) = id.split_once(':')?;
    match kind {
        "key" => keys::by_code(rest).map(|d| Output::Key(d.key)),
        "scancode" => {
            let (hex, extended) = match rest.strip_suffix("+e") {
                Some(h) => (h, true),
                None => (rest, false),
            };
            let scancode = u16::from_str_radix(hex.trim_start_matches("0x"), 16).ok()?;
            Some(Output::Key(KeyCode { scancode, extended }))
        }
        "mouse" => MOUSE
            .iter()
            .find(|m| m.1 == rest)
            .map(|m| Output::Mouse(m.0)),
        "move" => {
            let (dir, speed) = rest.split_once(':')?;
            Some(Output::Move {
                dir: parse_dir(dir)?,
                speed: speed.parse().ok().filter(|s| *s > 0)?,
            })
        }
        "wheel" => parse_dir(rest).map(Output::Wheel),
        "action" => match rest {
            "text" => Some(Output::Text),
            "keyboard" => Some(Output::Action(Action::Keyboard)),
            _ if rest.starts_with("rumble:") => {
                let (strength, ms) = rest.strip_prefix("rumble:")?.split_once(':')?;
                let strength = strength
                    .parse::<u8>()
                    .ok()
                    .filter(|v| (1..=100).contains(v))?;
                let ms = ms.parse::<u16>().ok().filter(|v| (20..=2000).contains(v))?;
                Some(Output::Action(Action::Rumble { strength, ms }))
            }
            _ => None,
        },
        "macro" => rest
            .parse()
            .ok()
            .filter(|m| usize::from(*m) < MAX_MACROS)
            .map(Output::Macro),
        "layer" => {
            let (layer, mode) = rest.split_once(':')?;
            Some(Output::Layer {
                layer: layer
                    .parse()
                    .ok()
                    .filter(|l| usize::from(*l) < MAX_LAYERS)?,
                mode: parse_layer_mode(mode)?,
            })
        }
        _ => None,
    }
}

pub fn output_label(o: Output) -> String {
    match o {
        Output::Key(k) => keys::by_key(k).map_or_else(
            || format!("Scancode {:#04X}", k.scancode),
            |d| d.label.to_owned(),
        ),
        Output::Mouse(b) => MOUSE
            .iter()
            .find(|m| m.0 == b)
            .map_or("", |m| m.2)
            .to_owned(),
        Output::Move { dir, speed } => format!("Maus {} {speed} px/s", arrow(dir)),
        Output::Wheel(d) => format!("Mausrad {}", arrow(d)),
        Output::Layer { layer, mode } => {
            let n = u32::from(layer) + 1;
            match mode {
                LayerMode::Hold => format!("Ebene {n} halten"),
                LayerMode::Toggle => format!("Ebene {n} umschalten"),
                LayerMode::Switch => format!("Zu Ebene {n}"),
            }
        }
        Output::Macro(m) => format!("Makro {}", u32::from(m) + 1),
        Output::Text => "Textbaustein".into(),
        Output::Action(Action::Keyboard) => "Bildschirmtastatur".into(),
        Output::Action(Action::Rumble { strength, ms }) => {
            format!("Vibration {strength} % · {ms} ms")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_ids_roundtrip() {
        let mut all: Vec<Control> = BUTTONS.iter().map(|(b, _)| Control::Button(*b)).collect();
        for s in [Side::Left, Side::Right] {
            all.push(Control::Trigger(s));
            all.extend(Dir4::ALL.map(|d| Control::Stick(s, d)));
        }
        for c in all {
            assert_eq!(parse_control(&control_id(c)), Some(c), "{}", control_id(c));
        }
        assert_eq!(
            control_id(Control::Stick(Side::Left, Dir4::Up)),
            "stick.left.up"
        );
        assert_eq!(parse_control("button.nope"), None);
        assert_eq!(parse_control("stick.left"), None);
        assert_eq!(parse_control("trigger.left.up"), None);
    }

    #[test]
    fn output_ids_roundtrip() {
        let samples = [
            Output::Key(keys::by_code("ShiftLeft").unwrap().key),
            Output::Key(KeyCode {
                scancode: 0x7F,
                extended: true,
            }),
            Output::Mouse(MouseButton::X2),
            Output::Move {
                dir: Dir4::Left,
                speed: 900,
            },
            Output::Wheel(Dir4::Down),
            Output::Layer {
                layer: 3,
                mode: LayerMode::Toggle,
            },
        ];
        for o in samples {
            assert_eq!(parse_output(&output_id(o)), Some(o), "{}", output_id(o));
        }
        assert_eq!(output_id(samples[0]), "key:ShiftLeft");
        assert_eq!(output_id(samples[1]), "scancode:0x7f+e");
        assert_eq!(parse_output("move:up:0"), None);
        assert_eq!(parse_output("layer:9:hold"), None);
        assert_eq!(output_id(samples[5]), "layer:3:toggle");
        assert_eq!(parse_output("macro:4"), Some(Output::Macro(4)));
        assert_eq!(output_id(Output::Macro(7)), "macro:7");
        for value in [
            "action:rumble:1:20",
            "action:rumble:100:2000",
            "action:rumble:45:180",
        ] {
            assert_eq!(output_id(parse_output(value).unwrap()), value);
        }
        for value in ["0:500", "101:500", "30:0", "30:2001", "30", "30:500:extra"] {
            assert_eq!(parse_output(&format!("action:rumble:{value}")), None);
        }
        let kb = Output::Action(Action::Keyboard);
        assert_eq!(parse_output(&output_id(kb)), Some(kb));
        assert_eq!(parse_output("action:nope"), None);
    }

    #[test]
    fn step_ids_roundtrip() {
        let samples = [
            MacroStep::Key {
                action: MacroAction::Tap,
                key: MacroKey::Key(keys::by_code("KeyQ").unwrap().key),
            },
            MacroStep::Key {
                action: MacroAction::Down,
                key: MacroKey::Mouse(MouseButton::Right),
            },
            MacroStep::Wait(250),
            MacroStep::Move { dx: -12, dy: 40 },
            MacroStep::Wheel(Dir4::Up),
        ];
        for s in samples {
            assert_eq!(parse_step(&step_id(s)), Some(s), "{}", step_id(s));
        }
        assert_eq!(step_id(samples[0]), "tap:key:KeyQ");
        assert_eq!(step_id(samples[1]), "down:mouse:right");
        assert_eq!(parse_step("down:wheel:up"), None);
        assert_eq!(parse_step("wait:-1"), None);
        assert_eq!(step_label(samples[2]), "250 ms warten");
        assert_eq!(
            output_label(Output::Move {
                dir: Dir4::Left,
                speed: 900
            }),
            "Maus ← 900 px/s"
        );
    }
}
