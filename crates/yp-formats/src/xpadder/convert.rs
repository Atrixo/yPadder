use yp_model::input::Button;
use yp_model::mapping::{
    Action, Binding, Control, Dir4, KeyCode, Layer, LayerMode, MAX_MACRO_STEPS, Macro, MacroAction,
    MacroKey, MacroRepeat, MacroStep, Mapping, MouseButton, Output, Side, StickMouse,
    StickSettings, Trigger, Turbo,
};

use super::keys::{KeyKind, key};
use super::profile::{DirectionMode, Profile};
use super::slot::Slot;
use super::target::{Direction, Side as XSide, Target, TargetKind};
use yp_model::i18n::tr;

pub const DEFAULT_MOUSE_SPEED: u8 = 60;
pub(super) const PX_PER_SPEED: u32 = 20;
const XPADDER_BUTTONS: [Button; 32] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::LeftShoulder,
    Button::RightShoulder,
    Button::Back,
    Button::Start,
    Button::LeftStick,
    Button::RightStick,
    Button::Extra11,
    Button::Extra12,
    Button::Extra13,
    Button::Extra14,
    Button::Extra15,
    Button::Extra16,
    Button::Extra17,
    Button::Extra18,
    Button::Extra19,
    Button::Extra20,
    Button::Extra21,
    Button::Extra22,
    Button::Extra23,
    Button::Extra24,
    Button::Extra25,
    Button::Extra26,
    Button::Extra27,
    Button::Extra28,
    Button::Extra29,
    Button::Extra30,
    Button::Extra31,
    Button::Extra32,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvertNote {
    pub target: Option<String>,
    pub message: &'static str,
}

fn note(notes: &mut Vec<ConvertNote>, target: Option<Target>, message: &'static str) {
    notes.push(ConvertNote {
        target: target.map(|t| t.to_string()),
        message,
    });
}

fn dir4(d: Direction) -> Option<Dir4> {
    match d {
        Direction::Up => Some(Dir4::Up),
        Direction::Right => Some(Dir4::Right),
        Direction::Down => Some(Dir4::Down),
        Direction::Left => Some(Dir4::Left),
        _ => None,
    }
}

pub(super) fn control(target: Target) -> Option<Control> {
    match target.kind() {
        TargetKind::Button(n) => XPADDER_BUTTONS
            .get(usize::from(n) - 1)
            .map(|b| Control::Button(*b)),
        TargetKind::DPad(d) => dir4(d).map(|d| {
            Control::Button(match d {
                Dir4::Up => Button::DPadUp,
                Dir4::Right => Button::DPadRight,
                Dir4::Down => Button::DPadDown,
                Dir4::Left => Button::DPadLeft,
            })
        }),
        TargetKind::Stick(n, d) => {
            let side = if n == 1 { Side::Left } else { Side::Right };
            dir4(d).map(|d| Control::Stick(side, d))
        }
        TargetKind::Trigger(XSide::Left) => Some(Control::Trigger(Side::Left)),
        TargetKind::Trigger(XSide::Right) => Some(Control::Trigger(Side::Right)),
    }
}

pub(super) fn output(code: u8, mouse_speed: u8) -> Option<Output> {
    let k = key(code)?;
    let index = k.scancode;
    match k.kind {
        KeyKind::None => None,
        KeyKind::Key => Some(Output::Key(KeyCode {
            scancode: u16::from(k.scancode),
            extended: k.extended,
        })),
        KeyKind::MouseButton => [
            MouseButton::Left,
            MouseButton::Right,
            MouseButton::Middle,
            MouseButton::X1,
            MouseButton::X2,
        ]
        .get(usize::from(index))
        .map(|b| Output::Mouse(*b)),
        KeyKind::MouseWheel => Dir4::ALL.get(usize::from(index)).map(|d| Output::Wheel(*d)),
        KeyKind::MouseMove => Dir4::ALL.get(usize::from(index)).map(|d| Output::Move {
            dir: *d,
            speed: u32::from(mouse_speed) * PX_PER_SPEED,
        }),
    }
}

pub(super) fn turbo(rate: u8) -> Turbo {
    let rate = f32::from(rate.max(2));
    let on = (rate / 2.0).floor().min(5.0);
    Turbo {
        rate_hz: (100.0 / rate).round().clamp(1.0, 50.0) as u8,
        duty_pct: (on / rate * 100.0).round().clamp(5.0, 95.0) as u8,
    }
}

fn used_sets(profile: &Profile, base: usize) -> Vec<usize> {
    let mut last = base;
    for (i, set) in profile.sets.iter().enumerate() {
        if set.settings != Default::default()
            || set
                .assignments
                .iter()
                .any(|a| a != &super::Assignment::default())
        {
            last = last.max(i);
        }
        for a in &set.assignments {
            if let Some(t) = a
                .set_select
                .map(usize::from)
                .filter(|&t| t < profile.sets.len())
            {
                last = last.max(t);
            }
        }
    }
    std::iter::once(base)
        .chain((0..=last).filter(|&i| i != base))
        .collect()
}

pub fn to_mapping(profile: &Profile, set: usize) -> (Mapping, Vec<ConvertNote>) {
    let mut notes = Vec::new();
    let mut mapping = Mapping {
        name: profile.name.clone().unwrap_or_default(),
        ..Mapping::default()
    };
    let Some(s) = profile.sets.get(set) else {
        return (mapping, notes);
    };
    let st = &s.settings;
    if let Some(name) = st.name.as_ref().filter(|n| !n.trim().is_empty()) {
        mapping.layers[0].name.clone_from(name);
    }
    for (key, _) in &profile.unknown {
        notes.push(ConvertNote {
            target: Some(key.clone()),
            message: tr(
                "Unbekanntes Feld bleibt im Original",
                "Unknown field retained in original",
            ),
        });
    }
    for i in 0..2 {
        mapping.sticks[i] = StickSettings {
            inner_deadzone: f32::from(st.stick_dead_zones[i]) / 255.0,
            diagonal_overlap: match st.stick_modes[i] {
                DirectionMode::FourWay => 0.0,
                _ => f32::from(st.stick_diagonal_sizes[i]),
            },
            ..StickSettings::default()
        };
        if !matches!(
            st.stick_modes[i],
            DirectionMode::Standard | DirectionMode::FourWay
        ) {
            note(
                &mut notes,
                None,
                tr(
                    "Stick-Modus wird noch nicht unterstützt und als Standard übernommen",
                    "Stick mode is not supported yet and was imported as the default",
                ),
            );
        }
        mapping.trigger_threshold[i] = (f32::from(st.trigger_dead_zones[i]) / 255.0).max(0.02);
    }
    if st.dpad_mode != DirectionMode::Standard {
        note(
            &mut notes,
            None,
            tr(
                "DPad-Modus wird noch nicht unterstützt und als Standard übernommen",
                "D-pad mode is not supported yet and was imported as the default",
            ),
        );
    }

    let order = used_sets(profile, set);
    let layer_of = |set: usize| order.iter().position(|s| *s == set).map(|l| l as u8);
    for &other in &order[1..] {
        let o = &profile.sets[other];
        mapping.layers.push(Layer {
            name: o
                .settings
                .name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| format!("Set {}", other + 1)),
            transparent: false,
        });
        if o.settings.stick_dead_zones != st.stick_dead_zones
            || o.settings.stick_diagonal_sizes != st.stick_diagonal_sizes
            || o.settings.stick_modes != st.stick_modes
            || o.settings.trigger_dead_zones != st.trigger_dead_zones
        {
            note(
                &mut notes,
                None,
                tr(
                    "Stick- und Trigger-Einstellungen gelten für alle Ebenen und stammen aus dem ersten Set",
                    "Stick and trigger settings apply to all layers and come from the first set",
                ),
            );
        }
    }

    for (layer, &set_index) in order.iter().enumerate() {
        let layer = layer as u8;
        let assignments = &profile.sets[set_index].assignments;
        for (target, a) in Target::all().zip(assignments) {
            let returns_here = |t: usize| {
                profile.sets[t]
                    .assignments
                    .get(target.index())
                    .is_some_and(|b| b.set_select.map(usize::from) == Some(set_index) && !b.toggle)
            };
            let switch = a.set_select.map(usize::from).and_then(|t| {
                let target_layer = layer_of(t)?;
                if !a.toggle && returns_here(t) {
                    (layer < target_layer).then_some(Output::Layer {
                        layer: target_layer,
                        mode: LayerMode::Hold,
                    })
                } else {
                    Some(Output::Layer {
                        layer: target_layer,
                        mode: LayerMode::Switch,
                    })
                }
            });
            if a.slots.is_empty() && switch.is_none() && !a.rumble {
                continue;
            }
            let Some(control) = control(target) else {
                notes.push(ConvertNote {
                    target: Some(format!("Set {} · {target}", set_index + 1)),
                    message: tr(
                        "Dieses Ziel wird noch nicht unterstützt",
                        "This target is not supported yet",
                    ),
                });
                continue;
            };
            let mut report = |message| {
                notes.push(ConvertNote {
                    target: Some(format!("Set {} · {target}", set_index + 1)),
                    message,
                })
            };
            let zones = match super::zones::split(a, control) {
                Some(zones) => zones,
                None => {
                    report(tr(
                        "Komplexe Zonen, Zyklen oder unbekannte Slots bleiben im Original",
                        "Complex zones, cycles or unknown slots retained in original",
                    ));
                    let first: Vec<_> = a
                        .slots
                        .iter()
                        .take_while(|s| matches!(s, Slot::Key(_)))
                        .copied()
                        .collect();
                    if first.is_empty()
                        || a.slots.contains(&Slot::Unknown)
                        || !matches!(a.slots.get(first.len()), Some(Slot::HoldZone(_)))
                    {
                        continue;
                    }
                    super::zones::split(
                        &super::Assignment {
                            slots: first,
                            ..Default::default()
                        },
                        control,
                    )
                    .unwrap()
                }
            };
            if a.turbo && a.turbo_rate > 100 {
                report(tr(
                    "Turbo auf mindestens 1 Hz begrenzt",
                    "Turbo limited to a minimum of 1 Hz",
                ));
            }
            if a.mouse_mode == super::MouseMode::Cursor {
                report(tr(
                    "Cursor-Beschleunigung angenähert",
                    "Cursor acceleration approximated",
                ));
            }
            let speed = a.mouse_speed.unwrap_or(DEFAULT_MOUSE_SPEED);
            for (index, zone) in zones.into_iter().enumerate() {
                if matches!(zone.trigger, Trigger::Duration { .. }) {
                    report(tr(
                        "Loslasszone bis 30 Sekunden übernommen",
                        "Release zone limited to 30 seconds",
                    ));
                }
                let mut outputs = Vec::new();
                if let Some(groups) = sequence(&zone.slots, u16::from(profile.key_tap_time) * 10) {
                    let (steps, dropped) = sequence_steps(&groups, speed);
                    if dropped || steps.len() > MAX_MACRO_STEPS {
                        report(tr(
                            "Sequenz enthält Mausbewegungen oder zu viele Schritte und wird übersprungen",
                            "Sequence contains mouse movement or too many steps and is skipped",
                        ));
                        continue;
                    }
                    let name = a.name.clone().unwrap_or_else(|| {
                        if layer == 0 {
                            target.to_string()
                        } else {
                            format!("{target} ({})", mapping.layers[usize::from(layer)].name)
                        }
                    });
                    match mapping.add_macro(Macro {
                        name,
                        repeat: MacroRepeat::Once,
                        steps,
                    }) {
                        Some(m) => outputs.push(Output::Macro(m)),
                        None => report(tr(
                            "Zu viele Makros im Profil",
                            "Too many macros in the profile",
                        )),
                    }
                } else {
                    for slot in &zone.slots {
                        if let Slot::Key(code) = *slot {
                            outputs.extend(output(code, speed));
                        }
                    }
                }
                if index == 0 {
                    outputs.extend(switch);
                    if a.rumble {
                        let amount = a.rumble_strengths[0].max(a.rumble_strengths[1]);
                        if amount != 0 {
                            outputs.push(Output::Action(Action::Rumble {
                                strength: ((u16::from(amount) * 100 + 127) / 255).max(1) as u8,
                                ms: 150,
                            }));
                            report(tr(
                                "Vibration als 150-ms-Impuls übernommen",
                                "Rumble imported as a 150 ms pulse",
                            ));
                        }
                    }
                }
                if !outputs.is_empty() {
                    mapping.add(
                        Binding::new(control, outputs)
                            .layer(layer)
                            .trigger(zone.trigger)
                            .slot(zone.slot)
                            .cycle(zone.cycle)
                            .toggle(a.toggle && a.set_select.is_none())
                            .turbo(a.turbo.then(|| turbo(a.turbo_rate))),
                    );
                }
            }
        }
    }
    for side in [Side::Left, Side::Right] {
        let spring = profile.sets.iter().any(|s| {
            Target::all().zip(&s.assignments).any(|(t, a)| {
                a.mouse_mode == super::profile::MouseMode::Spring
                    && matches!(control(t), Some(Control::Stick(sd, _)) if sd == side)
            })
        });
        stick_to_mouse(&mut mapping, side, spring);
        if spring
            && mapping.sticks[usize::from(side == Side::Right)]
                .mouse
                .is_none()
        {
            note(
                &mut notes,
                None,
                tr(
                    "Federmodus erfordert vier passende Stick-Richtungen",
                    "Spring mode requires four matching stick directions",
                ),
            );
        }
    }
    (mapping, notes)
}

type Group = (Vec<u8>, u32);

fn sequence(slots: &[Slot], default_ms: u16) -> Option<Vec<Group>> {
    let mut tap = u32::from(default_ms);
    let mut groups = Vec::new();
    let mut current = Vec::new();
    for slot in slots {
        match *slot {
            Slot::Key(code) => current.push(code),
            Slot::Pause(t) => {
                groups.push((std::mem::take(&mut current), u32::from(t) * 10));
            }
            Slot::TapTime(t) => tap = u32::from(t) * 10,
            _ => return None,
        }
    }
    if !current.is_empty() {
        groups.push((current, tap));
    }
    (groups.len() > 1).then_some(groups)
}

fn sequence_steps(groups: &[Group], speed: u8) -> (Vec<MacroStep>, bool) {
    let mut steps = Vec::new();
    let mut dropped = false;
    for (codes, ms) in groups {
        let mut held = Vec::new();
        for &code in codes {
            match output(code, speed) {
                Some(Output::Key(k)) => held.push(MacroKey::Key(k)),
                Some(Output::Mouse(b)) => held.push(MacroKey::Mouse(b)),
                Some(Output::Wheel(d)) => steps.push(MacroStep::Wheel(d)),
                Some(_) => dropped = true,
                None => {}
            }
        }
        steps.extend(held.iter().map(|&key| MacroStep::Key {
            action: MacroAction::Down,
            key,
        }));
        let mut remaining = *ms;
        while remaining > 60_000 {
            steps.push(MacroStep::Wait(60_000));
            remaining -= 60_000;
        }
        steps.push(MacroStep::Wait(remaining as u16));
        steps.extend(held.iter().map(|&key| MacroStep::Key {
            action: MacroAction::Up,
            key,
        }));
    }
    (steps, dropped)
}

fn stick_to_mouse(mapping: &mut Mapping, side: Side, spring: bool) {
    if mapping
        .bindings
        .iter()
        .any(|b| b.layer != 0 && matches!(b.control, Control::Stick(s, _) if s == side))
    {
        return;
    }
    let speeds: Vec<u32> = Dir4::ALL
        .iter()
        .filter_map(|&d| {
            let found = mapping
                .bindings
                .iter()
                .filter(|b| b.control == Control::Stick(side, d))
                .collect::<Vec<_>>();
            match found.as_slice() {
                [b] if b.trigger == Trigger::Press
                    && !b.cycle
                    && !b.toggle
                    && b.turbo.is_none() =>
                {
                    match b.outputs.as_slice() {
                        [Output::Move { dir, speed }] if *dir == d => Some(*speed),
                        _ => None,
                    }
                }
                _ => None,
            }
        })
        .collect();
    if speeds.len() != Dir4::ALL.len() || !speeds.windows(2).all(|pair| pair[0] == pair[1]) {
        return;
    }
    mapping
        .bindings
        .retain(|b| !matches!(b.control, Control::Stick(s, _) if s == side));
    let i = if side == Side::Left { 0 } else { 1 };
    mapping.sticks[i].mouse = Some(StickMouse {
        speed: speeds.into_iter().max().unwrap_or(1200),
        accel_ms: 0,
        spring,
        ..StickMouse::default()
    });
}

#[cfg(test)]
mod tests {
    use super::super::keys::key_code;
    use super::*;

    fn assign(p: &mut Profile, target: &str, slots: &[Slot]) {
        let t = Target::from_name(target).unwrap();
        p.sets[0].assignments[t.index()].slots = slots.to_vec();
    }

    fn k(name: &str) -> Slot {
        Slot::Key(key_code(name).unwrap())
    }

    #[test]
    fn converts_buttons_sticks_and_mouse() {
        let mut p = Profile::default();
        assign(&mut p, "Button5", &[k("Space")]);
        assign(&mut p, "Stick1Up", &[k("W")]);
        assign(&mut p, "Stick2Right", &[k("Mouse Move Right")]);
        assign(&mut p, "TriggerRight", &[k("Left Mouse Button (1)")]);
        assign(&mut p, "DPadUp", &[k("Mouse Wheel Up"), k("Arrow Up")]);
        p.sets[0].settings.stick_dead_zones = [51, 64];
        let (m, notes) = to_mapping(&p, 0);
        assert!(notes.is_empty(), "{notes:?}");
        let find = |c| {
            m.bindings
                .iter()
                .find(|b| b.control == c)
                .unwrap()
                .outputs
                .clone()
        };
        assert_eq!(
            find(Control::Button(Button::LeftShoulder)),
            vec![Output::Key(KeyCode {
                scancode: 0x39,
                extended: false
            })]
        );
        assert_eq!(
            find(Control::Stick(Side::Left, Dir4::Up)),
            vec![Output::Key(KeyCode {
                scancode: 0x11,
                extended: false
            })]
        );
        assert_eq!(
            find(Control::Stick(Side::Right, Dir4::Right)),
            vec![Output::Move {
                dir: Dir4::Right,
                speed: 1200
            }]
        );
        assert_eq!(
            find(Control::Trigger(Side::Right)),
            vec![Output::Mouse(MouseButton::Left)]
        );
        assert_eq!(
            find(Control::Button(Button::DPadUp)),
            vec![
                Output::Wheel(Dir4::Up),
                Output::Key(KeyCode {
                    scancode: 0x48,
                    extended: true
                })
            ]
        );
        assert!((m.sticks[0].inner_deadzone - 0.2).abs() < 1e-6);
    }

    #[test]
    fn unsupported_features_produce_notes() {
        let mut p = Profile::default();
        assign(&mut p, "Button1", &[k("Q"), Slot::HoldZone(10), k("E")]);
        assign(&mut p, "Button20", &[k("Q")]);
        assign(&mut p, "Stick1UpRight", &[k("Q")]);
        p.sets[0].assignments[0].turbo = true;
        p.sets[0].assignments[0].toggle = true;
        let (m, notes) = to_mapping(&p, 0);
        assert_eq!(m.bindings.len(), 2);
        assert_eq!(m.bindings[1].control, Control::Button(Button::Extra20));
        assert_eq!(m.bindings[0].outputs.len(), 1);
        assert!(m.bindings[0].toggle);
        assert_eq!(
            m.bindings[0].turbo,
            Some(Turbo {
                rate_hz: 10,
                duty_pct: 50
            })
        );
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn full_mouse_stick_becomes_mouse_mode() {
        let mut p = Profile::default();
        for d in ["Up", "Right", "Down", "Left"] {
            assign(
                &mut p,
                &format!("Stick2{d}"),
                &[k(&format!("Mouse Move {d}"))],
            );
        }
        assign(&mut p, "Stick1Up", &[k("Mouse Move Up")]);
        let (m, _) = to_mapping(&p, 0);
        assert_eq!(m.sticks[1].mouse.map(|x| x.speed), Some(1200));
        assert!(m.sticks[0].mouse.is_none());
        assert!(
            !m.bindings
                .iter()
                .any(|b| matches!(b.control, Control::Stick(Side::Right, _)))
        );
        assert_eq!(m.bindings.len(), 1);
    }
    #[test]
    fn sets_become_layers() {
        let mut p = Profile::default();
        assign(&mut p, "Button1", &[k("Q")]);
        let lb = Target::from_name("Button5").unwrap().index();
        let start = Target::from_name("Button8").unwrap().index();
        p.sets[0].assignments[lb].set_select = Some(1);
        p.sets[1].assignments[lb].set_select = Some(0);
        p.sets[0].assignments[start].set_select = Some(2);
        p.sets[2].assignments[start].set_select = Some(0);
        p.sets[2].assignments[start].toggle = true;
        p.sets[1].assignments[0].slots = vec![k("W")];
        p.sets[1].settings.name = Some("Kampf".into());
        let (m, notes) = to_mapping(&p, 0);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(m.layers.len(), 3);
        assert_eq!(m.layers[1].name, "Kampf");
        assert_eq!(m.layers[2].name, "Set 3");
        assert!(!m.layers[1].transparent);
        let find = |c: Button, layer: u8| {
            m.bindings
                .iter()
                .find(|b| b.control == Control::Button(c) && b.layer == layer)
                .map(|b| b.outputs.clone())
        };
        let to = |layer, mode| vec![Output::Layer { layer, mode }];
        assert_eq!(find(Button::LeftShoulder, 0), Some(to(1, LayerMode::Hold)));
        assert_eq!(find(Button::LeftShoulder, 1), None);
        assert_eq!(find(Button::Start, 0), Some(to(2, LayerMode::Switch)));
        assert_eq!(find(Button::Start, 2), Some(to(0, LayerMode::Switch)));
        assert_eq!(
            find(Button::South, 1),
            Some(vec![Output::Key(KeyCode {
                scancode: 0x11,
                extended: false
            })])
        );
    }

    #[test]
    fn pause_sequences_become_macros() {
        let mut p = Profile::default();
        assign(
            &mut p,
            "Button1",
            &[k("Q"), Slot::Pause(20), k("W"), k("E"), Slot::TapTime(5)],
        );
        assign(&mut p, "Button2", &[k("R"), Slot::Pause(50)]);
        let (m, notes) = to_mapping(&p, 0);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(m.macros.len(), 1);
        let mac = &m.macros[0];
        assert_eq!(mac.name, "Button1");
        let ids: Vec<String> = mac
            .steps
            .iter()
            .copied()
            .map(yp_model::ids::step_id)
            .collect();
        assert_eq!(
            ids,
            [
                "down:key:KeyQ",
                "wait:200",
                "up:key:KeyQ",
                "down:key:KeyW",
                "down:key:KeyE",
                "wait:50",
                "up:key:KeyW",
                "up:key:KeyE"
            ]
        );
        let south = m
            .bindings
            .iter()
            .find(|b| b.control == Control::Button(Button::South))
            .unwrap();
        assert_eq!(south.outputs, vec![Output::Macro(0)]);
    }
}
