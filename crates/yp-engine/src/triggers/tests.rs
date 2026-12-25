use super::*;
use crate::{Engine, OutputEvent, ResolvedAction};
use yp_model::input::GamepadState;
use yp_model::mapping::{Dir4, KeyCode, Mapping, Output, Side, Turbo};

const A: Control = Control::Button(Button::South);
const Q: KeyCode = KeyCode {
    scancode: 0x10,
    extended: false,
};
const W: KeyCode = KeyCode {
    scancode: 0x11,
    extended: false,
};
const E: KeyCode = KeyCode {
    scancode: 0x12,
    extended: false,
};

fn pad(buttons: &[Button]) -> GamepadState {
    GamepadState {
        buttons: buttons.iter().copied().collect(),
        ..Default::default()
    }
}

fn tick(e: &mut Engine, pressed: bool, elapsed: u16) -> Vec<OutputEvent> {
    e.tick(
        &pad(if pressed { &[Button::South] } else { &[] }),
        ms(elapsed),
    )
}

fn engine(triggers: &[(Trigger, KeyCode)]) -> Engine {
    let mut m = Mapping::default();
    for &(trigger, key) in triggers {
        m.add(Binding::new(A, [Output::Key(key)]).trigger(trigger));
    }
    Engine::new(m)
}

#[test]
fn distinguishes_one_two_and_three_taps_without_extra_pulses() {
    for (count, expected) in [(1, Q), (2, W), (3, E)] {
        let mut e = engine(&[
            (Trigger::Tap, Q),
            (Trigger::DoubleTap, W),
            (Trigger::TripleTap, E),
        ]);
        for n in 1..=count {
            let press = tick(&mut e, true, 250);
            if n == 3 {
                assert_eq!(press, [OutputEvent::KeyDown(expected)]);
                assert_eq!(tick(&mut e, false, 40), [OutputEvent::KeyUp(expected)]);
            } else {
                assert!(press.is_empty());
                assert!(tick(&mut e, false, 40).is_empty());
            }
        }
        if count < 3 {
            assert!(tick(&mut e, false, 249).is_empty());
            assert_eq!(tick(&mut e, false, 1), [OutputEvent::KeyDown(expected)]);
            assert_eq!(tick(&mut e, false, 50), [OutputEvent::KeyUp(expected)]);
        }
        assert!(tick(&mut e, false, 500).is_empty());
    }
}

#[test]
fn release_and_duration_are_edge_driven_and_do_not_fire_during_teardown() {
    for (length, expected) in [(100, Q), (299, Q), (300, W), (599, W)] {
        let mut e = engine(&[
            (
                Trigger::Duration {
                    start_ms: 100,
                    end_ms: 300,
                },
                Q,
            ),
            (
                Trigger::Duration {
                    start_ms: 300,
                    end_ms: 600,
                },
                W,
            ),
            (Trigger::Release, E),
        ]);
        assert!(tick(&mut e, false, 10).is_empty());
        assert!(tick(&mut e, true, 10).is_empty());
        assert_eq!(
            tick(&mut e, false, length),
            [OutputEvent::KeyDown(expected), OutputEvent::KeyDown(E)]
        );
        assert_eq!(
            tick(&mut e, false, 50),
            [OutputEvent::KeyUp(expected), OutputEvent::KeyUp(E)]
        );
        tick(&mut e, true, 10);
        assert!(e.release_all().is_empty());
        assert!(tick(&mut e, false, 10).is_empty());
    }
}

#[test]
fn sequence_requires_consecutive_ordered_edges_and_expires() {
    let mut e = engine(&[(
        Trigger::Sequence {
            prefix: [Some(Button::East), Some(Button::West), None],
            gap_ms: 150,
        },
        Q,
    )]);
    let east = pad(&[Button::East]);
    let west = pad(&[Button::West]);
    for invalid in [0, 1, 2, 3] {
        e.tick(&east, ms(50));
        if invalid == 0 {
            e.tick(&pad(&[Button::Start]), ms(10));
        }
        if invalid == 1 {
            e.release_all();
        }
        e.tick(&west, ms(if invalid == 2 { 151 } else { 150 }));
        if invalid == 3 {
            e.tick(&pad(&[Button::North, Button::East]), ms(10));
        }
        assert!(tick(&mut e, true, 150).is_empty());
        e.release_all();
    }
    e.tick(&east, ms(10));
    e.tick(&west, ms(150));
    assert_eq!(tick(&mut e, true, 150), [OutputEvent::KeyDown(Q)]);
    assert_eq!(tick(&mut e, true, 50), [OutputEvent::KeyUp(Q)]);
    assert!(tick(&mut e, true, 100).is_empty());
}

#[test]
fn trigger_ranges_are_independent_of_global_threshold_and_share_one_boundary() {
    let mut m = Mapping::default();
    m.trigger_threshold[1] = 0.7;
    for (min_pct, max_pct, key) in [(0, 50, Q), (50, 100, W)] {
        m.add(
            Binding::new(Control::Trigger(Side::Right), [Output::Key(key)])
                .trigger(Trigger::Axis { min_pct, max_pct }),
        );
    }
    let mut e = Engine::new(m);
    let mut at = |right_trigger| {
        e.tick(
            &GamepadState {
                right_trigger,
                ..Default::default()
            },
            ms(10),
        )
    };
    assert!(at(0.0).is_empty());
    assert_eq!(at(0.05), [OutputEvent::KeyDown(Q)]);
    assert!(at(0.49).is_empty());
    assert_eq!(at(0.5), [OutputEvent::KeyUp(Q), OutputEvent::KeyDown(W)]);
    assert!(at(1.0).is_empty());
    assert_eq!(at(0.0), [OutputEvent::KeyUp(W)]);
}

#[test]
fn cycle_advances_on_activation_only_and_restarts_after_release_all() {
    let mut m = Mapping::default();
    m.add(
        Binding::new(A, [Output::Key(Q), Output::Key(W)])
            .cycle(true)
            .turbo(Some(Turbo::default()))
            .repeat_delay(Some(350)),
    );
    let mut e = Engine::new(m);
    for (index, key) in [(0, Q), (1, W), (0, Q)] {
        assert_eq!(tick(&mut e, true, 1), [OutputEvent::KeyDown(key)]);
        assert_eq!(e.last_resolved(), [ResolvedAction::Cycle(0, index)]);
        assert_eq!(tick(&mut e, true, 50), [OutputEvent::KeyUp(key)]);
        assert!(tick(&mut e, true, 299).is_empty());
        assert_eq!(tick(&mut e, true, 1), [OutputEvent::KeyDown(key)]);
        assert_eq!(tick(&mut e, false, 1), [OutputEvent::KeyUp(key)]);
    }
    e.release_all();
    assert_eq!(tick(&mut e, true, 1), [OutputEvent::KeyDown(Q)]);
}

#[test]
fn wheel_uses_custom_initial_delay_then_regular_interval() {
    let mut m = Mapping::default();
    m.add(Binding::new(A, [Output::Wheel(Dir4::Up)]).repeat_delay(Some(600)));
    let mut e = Engine::new(m);
    assert_eq!(tick(&mut e, true, 10).len(), 1);
    assert!(tick(&mut e, true, 599).is_empty());
    assert_eq!(tick(&mut e, true, 1).len(), 1);
    assert_eq!(tick(&mut e, true, 100).len(), 1);
}
