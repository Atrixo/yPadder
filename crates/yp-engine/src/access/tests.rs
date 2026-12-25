use super::*;
use yp_model::input::Button::*;
use yp_model::mapping::{Binding, Layer};

fn state(buttons: &[Button]) -> GamepadState {
    GamepadState {
        buttons: buttons.iter().copied().collect(),
        ..Default::default()
    }
}

fn key(name: &str) -> KeyCode {
    yp_model::keys::by_code(name).unwrap().key
}

fn one_handed() -> Mapping {
    Mapping {
        one_handed_ms: Some(1200),
        ..Default::default()
    }
}

#[test]
fn held_map_over_latched_vehicle_inherits_per_button_then_returns_to_vehicle() {
    let mut m = Mapping::default();
    m.add_layer(Layer::new("Fahrzeug"));
    m.add_layer(Layer::new("Karte"));
    m.bind(
        Control::Button(LeftShoulder),
        [Output::Layer {
            layer: 1,
            mode: LayerMode::Toggle,
        }],
    );
    m.bind(
        Control::Button(RightShoulder),
        [Output::Layer {
            layer: 2,
            mode: LayerMode::Hold,
        }],
    );
    m.bind(Control::Button(South), [Output::Key(key("Space"))]);
    m.bind(Control::Button(East), [Output::Key(key("Space"))]);
    m.add(Binding::new(Control::Button(South), [Output::Key(key("KeyA"))]).layer(1));
    m.add(Binding::new(Control::Button(East), [Output::Key(key("KeyB"))]).layer(1));
    m.add(Binding::new(Control::Button(South), [Output::Key(key("KeyM"))]).layer(2));
    let mut e = Engine::new(m);
    e.tick(&state(&[LeftShoulder]), ms(10));
    e.tick(&state(&[]), ms(10));
    e.tick(&state(&[RightShoulder]), ms(10));
    assert_eq!(e.layer_order(), &[2, 1, 0]);
    let events = e.tick(&state(&[RightShoulder, South, East]), ms(10));
    assert!(events.contains(&OutputEvent::KeyDown(key("KeyM"))));
    assert!(events.contains(&OutputEvent::KeyDown(key("KeyB"))));
    assert_eq!(events.len(), 2);
    e.tick(&state(&[]), ms(10));
    assert_eq!(e.layer_order(), &[1, 0]);
    assert_eq!(
        e.tick(&state(&[South]), ms(10)),
        [OutputEvent::KeyDown(key("KeyA"))]
    );
    e.release_all();
    assert_eq!(e.layer_order(), &[0]);
}

#[test]
fn sequential_chord_expires_and_is_consumed_once() {
    let mut m = one_handed();
    m.add(
        Binding::new(Control::Button(South), [Output::Key(key("KeyQ"))]).chord(Some(LeftShoulder)),
    );
    let mut e = Engine::new(m);
    let idle = state(&[]);
    let modifier = state(&[LeftShoulder]);
    let action = state(&[South]);
    e.tick(&modifier, ms(10));
    e.tick(&idle, ms(10));
    assert_eq!(
        e.tick(&action, ms(800)),
        [OutputEvent::KeyDown(key("KeyQ"))]
    );
    e.tick(&idle, ms(10));
    assert!(e.tick(&action, ms(10)).is_empty());
    e.tick(&modifier, ms(10));
    e.tick(&idle, ms(10));
    assert!(e.tick(&action, ms(1300)).is_empty());
    e.tick(&modifier, ms(10));
    e.tick(&idle, ms(10));
    e.release_all();
    assert!(e.tick(&action, ms(10)).is_empty());
}

#[test]
fn panic_releases_sticky_modifiers_and_clears_their_timers() {
    let mut m = one_handed();
    let shift = key("ShiftLeft");
    let ctrl = key("ControlLeft");
    m.bind(Control::Button(LeftShoulder), [Output::Key(shift)]);
    m.bind(Control::Button(RightShoulder), [Output::Key(ctrl)]);
    m.bind(Control::Button(South), [Output::Key(key("KeyX"))]);
    let mut e = Engine::new(m);
    for (button, modifier) in [(LeftShoulder, shift), (RightShoulder, ctrl)] {
        assert_eq!(
            e.tick(&state(&[button]), ms(50)),
            [OutputEvent::KeyDown(modifier)]
        );
        assert!(e.tick(&state(&[]), ms(10)).is_empty());
    }
    let released = e.release_all();
    assert_eq!(released.len(), 2);
    assert!(released.contains(&OutputEvent::KeyUp(shift)));
    assert!(released.contains(&OutputEvent::KeyUp(ctrl)));
    assert!(e.tick(&state(&[]), ms(10)).is_empty());
    e.tick(&state(&[LeftShoulder]), ms(10));
    e.tick(&state(&[]), ms(10));
    assert_eq!(
        e.tick(&state(&[South]), ms(400)),
        [OutputEvent::KeyDown(key("KeyX"))]
    );
    assert!(e.tick(&state(&[South]), ms(120)).is_empty());
    assert!(
        e.tick(&state(&[]), ms(10))
            .contains(&OutputEvent::KeyUp(shift))
    );
    e.tick(&state(&[RightShoulder]), ms(10));
    e.tick(&state(&[]), ms(10));
    assert_eq!(e.tick(&state(&[]), ms(1300)), [OutputEvent::KeyUp(ctrl)]);
}

#[test]
fn extended_double_tap_window_is_opt_in() {
    for mut m in [Mapping::default(), one_handed()] {
        let enabled = m.one_handed_ms.is_some();
        m.add(
            Binding::new(Control::Button(South), [Output::Key(key("KeyD"))])
                .trigger(Trigger::DoubleTap),
        );
        let mut e = Engine::new(m);
        e.tick(&state(&[South]), ms(10));
        e.tick(&state(&[]), ms(10));
        assert_eq!(!e.tick(&state(&[South]), ms(700)).is_empty(), enabled);
    }
}

#[test]
fn snippet_requires_a_fresh_press_and_never_repeats_or_survives_reset() {
    let mut m = Mapping::default();
    let text = "Grüße ZY ÄÖÜ";
    m.add(Binding::new(Control::Button(South), [Output::Text]).with_snippet(text.into()));
    let mut e = Engine::new(m);
    let press = state(&[South]);
    e.tick(&press, ms(10));
    assert!(e.take_snippets().is_empty());
    e.tick(&state(&[]), ms(10));
    assert!(e.tick(&press, ms(10)).is_empty());
    assert_eq!(e.take_snippets(), [text]);
    e.tick(&press, ms(1500));
    assert!(e.take_snippets().is_empty());
    e.tick(&state(&[]), ms(10));
    e.tick(&press, ms(10));
    e.release_all();
    assert!(e.take_snippets().is_empty());
    e.tick(&press, ms(10));
    assert!(e.take_snippets().is_empty());
}
