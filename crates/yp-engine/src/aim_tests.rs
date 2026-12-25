use super::*;
use yp_model::ids::parse_control;
use yp_model::mapping::{Binding, StickMouse};

const STEP: Duration = Duration::from_millis(4);

fn pad(angle: Option<f32>) -> GamepadState {
    GamepadState {
        gyro_present: true,
        right_stick: angle
            .map(|angle| Stick {
                x: angle.to_radians().sin(),
                y: angle.to_radians().cos(),
            })
            .unwrap_or_default(),
        ..Default::default()
    }
}

fn flick_profile() -> Mapping {
    let mut m = Mapping::default();
    m.gyro.aim.flick = true;
    m.gyro.aim.turn = 6000;
    m.gyro.aim.ads_turn = 9000;
    m.sticks[1].mouse = Some(StickMouse::default());
    m
}

fn dx(e: &mut Engine, state: GamepadState, ticks: usize) -> i32 {
    (0..ticks)
        .flat_map(|_| e.tick(&state, STEP))
        .map(|ev| match ev {
            OutputEvent::MouseMove { dx, dy } => {
                assert_eq!(dy, 0);
                dx
            }
            other => panic!("unexpected event {other:?}"),
        })
        .sum()
}

#[test]
fn simulated_quarter_and_half_turns_preserve_units_at_both_sensitivities() {
    for (trigger, full) in [(0.0, 6000), (0.5, 9000)] {
        for angle in [90.0f32, -90.0, 180.0] {
            let mut e = Engine::new(flick_profile());
            let mut stick = pad(Some(angle));
            stick.left_trigger = trigger;
            dx(&mut e, pad(None), 2);
            let total = dx(&mut e, stick, 35);
            assert_eq!(total.abs(), full * angle.abs() as i32 / 360);
            assert_eq!(e.turn_meter().1, i64::from(total));
            assert_eq!(dx(&mut e, stick, 30), 0);
            if angle.abs() == 90.0 {
                assert_eq!(total.signum(), angle.signum() as i32);
            }
        }
    }
}

#[test]
fn ring_rotation_uses_the_short_path_and_does_not_repeat_a_held_flick() {
    let mut e = Engine::new(flick_profile());
    dx(&mut e, pad(None), 1);
    let initial = dx(&mut e, pad(Some(179.0)), 30);
    let delta = dx(&mut e, pad(Some(-179.0)), 30);
    assert!((32..=34).contains(&delta));
    assert_eq!(initial + delta, 3017);
}

#[test]
fn flick_resets_on_pause_switch_and_menu_and_preserves_a_sensorless_stick() {
    let mut e = Engine::new(flick_profile());
    let mut right = pad(Some(90.0));
    assert_eq!(dx(&mut e, right, 30), 0);
    dx(&mut e, pad(None), 1);
    assert!(dx(&mut e, right, 2) > 0);
    let epoch = e.turn_meter().0;
    e.release_all();
    assert_ne!(e.turn_meter().0, epoch);
    assert_eq!(dx(&mut e, right, 30), 0);
    dx(&mut e, pad(None), 1);
    dx(&mut e, right, 2);
    assert!(e.tick(&right, Duration::from_secs(3)).is_empty());
    assert_eq!(dx(&mut e, right, 40), 0);
    let mut menu = pad(None);
    menu.buttons.set(Button::LeftShoulder, true);
    dx(&mut e, menu, 1);
    menu.right_stick = right.right_stick;
    assert!(dx(&mut e, menu, 30) > 0);
    assert_eq!(dx(&mut e, right, 40), 0);
    right.gyro_present = false;
    assert!(dx(&mut e, right, 30) > 0);
}

#[test]
fn gyro_uses_the_correct_sensitivity_and_respects_the_pause_button() {
    let mut m = flick_profile();
    m.gyro.enabled = true;
    m.gyro.deadzone = 0.0;
    m.gyro.aim.calibrated = true;
    m.gyro.activation = GyroActivation::UnlessHeld(Button::East);
    let mut e = Engine::new(m);
    let mut state = pad(None);
    dx(&mut e, state, 1);
    state.gyro[1] = -90.0;
    assert!((dx(&mut e, state, 250) - 1500).abs() <= 1);
    state.left_trigger = 1.0;
    assert!((dx(&mut e, state, 250) - 2250).abs() <= 1);
    state.buttons.set(Button::East, true);
    assert_eq!(dx(&mut e, state, 100), 0);
}

fn finger(x: f32, y: f32) -> GamepadState {
    let mut state = pad(None);
    state.touch[0] = Touch { down: true, x, y };
    state
}

fn gestures() -> Engine {
    let mut m = Mapping::default();
    m.touchpad.gestures = true;
    m.touchpad.enabled = true;
    for (i, id) in [
        "tap.left",
        "tap.center",
        "tap.right",
        "swipe.up",
        "swipe.right",
        "swipe.down",
        "swipe.left",
    ]
    .into_iter()
    .enumerate()
    {
        let control = parse_control(&format!("touch.{id}")).unwrap();
        m.add(Binding::new(control, [Output::Key(key(i))]));
    }
    let mut engine = Engine::new(m);
    engine.tick(&pad(None), STEP);
    engine
}

fn key(i: usize) -> KeyCode {
    KeyCode {
        scancode: 16 + i as u16,
        extended: false,
    }
}

#[test]
fn touch_zones_and_swipes_are_separate_one_shot_bindings_without_mouse_motion() {
    for (i, (x, y)) in [
        (0.1, 0.5),
        (0.5, 0.5),
        (0.9, 0.5),
        (0.5, 0.0),
        (0.9, 0.5),
        (0.5, 1.0),
        (0.1, 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = gestures();
        let start = if i < 3 { x } else { 0.5 };
        assert!(e.tick(&finger(start, 0.5), STEP).is_empty());
        assert!(e.tick(&finger(x, y), STEP).is_empty());
        assert_eq!(e.tick(&pad(None), STEP), [OutputEvent::KeyDown(key(i))]);
        assert_eq!(e.tick(&pad(None), TAP_CLICK), [OutputEvent::KeyUp(key(i))]);
    }
}

#[test]
fn click_second_finger_invalid_position_and_long_contact_cancel_a_gesture() {
    for kind in 0..5 {
        let mut e = gestures();
        let mut f = finger(0.5, 0.5);
        assert!(e.tick(&f, STEP).is_empty());
        match kind {
            0 => f.buttons.set(Button::Touchpad, true),
            1 => f.touch[1] = f.touch[0],
            2 => f.touch[0].x = f32::NAN,
            3 => f = finger(0.9, 0.9),
            _ => {}
        }
        assert!(
            e.tick(
                &f,
                if kind == 4 {
                    Duration::from_secs(1)
                } else {
                    STEP
                }
            )
            .is_empty()
        );
        assert!(e.tick(&pad(None), STEP).is_empty());
    }
}

#[test]
fn calibrated_gyro_ignores_stale_motion_after_restart_without_reducing_slow_turns() {
    let mut m = flick_profile();
    m.gyro.enabled = true;
    m.gyro.aim.calibrated = true;
    let mut e = Engine::new(m);
    let mut state = pad(None);
    state.gyro[1] = -10.0;
    assert!(e.tick(&state, STEP).is_empty());
    assert!((dx(&mut e, state, 2250) - 1500).abs() <= 1);
    assert!(e.tick(&state, Duration::from_secs(60)).is_empty());
    assert!(e.tick(&state, STEP).is_empty());
    e.release_all();
    state.gyro[1] = -360.0;
    assert!(e.tick(&state, STEP).is_empty());
    assert!(e.tick(&pad(None), STEP).is_empty());
}
