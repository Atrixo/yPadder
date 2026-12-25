use super::*;
use tempfile::tempdir;
use yp_model::input::Button;

const PAD: Option<(DeviceId, &str)> = Some((DeviceId::Sdl(1), "pad"));

fn rest() -> GamepadState {
    GamepadState {
        left_stick: Stick { x: 0.1, y: -0.02 },
        right_stick: Stick { x: -0.04, y: 0.08 },
        left_trigger: 0.05,
        ..GamepadState::default()
    }
}

fn action(c: &mut Calibration, path: &Path, action: Action) {
    c.action("pad", c.token, action, path).unwrap();
}

fn measure(c: &mut Calibration, path: &Path) {
    let now = Instant::now();
    c.sample(PAD, rest(), now);
    action(c, path, Action::Start);
    let mut pressed = rest();
    pressed.buttons.set(Button::South, true);
    c.sample(PAD, pressed, now);
    c.sample(PAD, rest(), now);
    assert_eq!(c.status(now, rest()).unwrap().buttons, ["South"]);
    action(c, path, Action::Measure);
    for i in 0..=100 {
        let mut sample = rest();
        sample.left_stick.x += if i % 2 == 0 { 0.01 } else { -0.01 };
        c.sample(PAD, sample, now + Duration::from_millis(i * 15));
    }
    assert_eq!(c.session.stage, Stage::Range);
}

fn full(c: &mut Calibration, path: &Path) {
    measure(c, path);
    for (x, y) in [(-0.9, 0.0), (0.85, 0.0), (0.0, -0.81), (0.0, 0.9)] {
        let s = GamepadState {
            left_stick: Stick { x, y },
            right_stick: Stick { x: -x, y: -y },
            left_trigger: 0.9,
            right_trigger: 0.8,
            ..GamepadState::default()
        };
        c.sample(PAD, s, Instant::now());
    }
    action(c, path, Action::Preview);
}

#[test]
fn preview_save_reload_and_reset_are_device_specific() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("calibration.json");
    let mut c = Calibration::default();
    full(&mut c, &path);
    let now = Instant::now();
    assert!(c.blocked());
    assert_eq!(c.sample(PAD, rest(), now), rest());
    assert_eq!(c.status(now, rest()).unwrap().corrected, [0.0; 6]);
    assert!(!path.exists());
    action(&mut c, &path, Action::Save);
    let mut loaded = Calibration::default();
    loaded.load(&path);
    let other = Some((DeviceId::XInput(2), "other"));
    assert_eq!(loaded.sample(other, rest(), now), rest());
    let corrected = loaded.sample(PAD, rest(), now);
    assert_eq!(corrected, GamepadState::default());
    let raw = GamepadState {
        left_stick: Stick { x: 0.85, y: -0.02 },
        right_stick: Stick { x: -0.04, y: -0.9 },
        left_trigger: 0.9,
        right_trigger: 0.8,
        buttons: [Button::South].into_iter().collect(),
        ..GamepadState::default()
    };
    let adjusted = loaded.sample(PAD, raw, now);
    assert!((adjusted.left_stick.x - 1.0).abs() < 0.001);
    assert!((adjusted.right_stick.y + 1.0).abs() < 0.001);
    assert_eq!([adjusted.left_trigger, adjusted.right_trigger], [1.0; 2]);
    assert_eq!(adjusted.buttons, raw.buttons);
    assert!(loaded.status(now, rest()).unwrap().values.unwrap().sticks[0].deadzone > MARGIN);
    action(&mut loaded, &path, Action::Reset);
    loaded.load(&path);
    assert_eq!(loaded.sample(PAD, rest(), now), rest());
}

#[test]
fn incomplete_or_implausible_samples_cannot_be_saved() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("calibration.json");
    let mut c = Calibration::default();
    measure(&mut c, &path);
    for v in [-1.0, 1.0] {
        let s = GamepadState {
            left_stick: Stick { x: v, y: v },
            right_stick: Stick { x: v, y: v },
            left_trigger: 1.0,
            right_trigger: 0.64,
            ..GamepadState::default()
        };
        c.sample(PAD, s, Instant::now());
        c.sample(
            PAD,
            GamepadState {
                right_trigger: 2.0,
                ..s
            },
            Instant::now(),
        );
    }
    assert!(c.action("pad", c.token, Action::Preview, &path).is_err());
    assert!(c.action("pad", c.token, Action::Save, &path).is_err());
    action(&mut c, &path, Action::Measure);
    for i in 0..200 {
        let mut s = rest();
        s.left_stick.x = if i % 2 == 0 { -0.1 } else { 0.1 };
        c.sample(PAD, s, Instant::now() + Duration::from_millis(i * 16));
    }
    assert_eq!(c.session.stage, Stage::Rest);
    assert!(!path.exists());
}

#[test]
fn disconnect_switch_and_same_slot_reconnect_invalidate_pending_save() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("calibration.json");
    for other in [PAD, None, Some((DeviceId::Sdl(3), "other"))] {
        let mut c = Calibration::default();
        full(&mut c, &path);
        let token = c.token;
        if other == PAD {
            c.disconnect(DeviceId::Sdl(1));
        }
        let now = Instant::now();
        c.sample(other, rest(), now);
        assert!(c.action("pad", token, Action::Save, &path).is_err());
        assert!(!path.exists());
        assert!(c.blocked());
        c.sample(other, rest(), now + Duration::from_secs(1));
        if other.is_none() {
            assert!(c.blocked());
            let held = GamepadState {
                right_trigger: 1.0,
                ..rest()
            };
            c.sample(PAD, held, now + Duration::from_secs(2));
            assert!(c.blocked());
            c.sample(PAD, rest(), now + Duration::from_secs(3));
            c.sample(PAD, rest(), now + Duration::from_secs(4));
        }
        assert!(!c.blocked());
    }
}

#[test]
fn failed_write_keeps_preview_and_cancel_waits_for_neutral() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("calibration.json");
    let mut c = Calibration::default();
    full(&mut c, &path);
    std::fs::create_dir(&path).unwrap();
    assert!(c.action("pad", c.token, Action::Save, &path).is_err());
    assert_eq!(c.session.stage, Stage::Preview);
    assert!(c.saved_values().is_none());
    action(&mut c, &path, Action::Cancel);
    let now = Instant::now();
    let held = GamepadState {
        right_trigger: 1.0,
        ..rest()
    };
    c.sample(PAD, held, now);
    c.sample(PAD, held, now + Duration::from_secs(10));
    assert!(c.blocked());
    c.sample(PAD, rest(), now + Duration::from_secs(11));
    c.sample(PAD, rest(), now + Duration::from_secs(12));
    assert!(!c.blocked());
    assert_eq!(c.sample(PAD, rest(), now), rest());
}

#[test]
fn osk_output_is_blocked_during_button_test() {
    let dir = tempdir().unwrap();
    let shared = crate::runtime::Shared::default();
    let mut c = lock(&shared.calibration);
    c.sample(PAD, rest(), Instant::now());
    action(&mut c, &dir.path().join("test.json"), Action::Start);
    drop(c);
    assert!(shared.send_text("").is_err());
}

#[test]
fn resting_gyro_bias_is_measured_per_device_and_unstable_samples_restart() {
    let now = Instant::now();
    let mut meter = Rest::default();
    let mut pad = GamepadState {
        gyro_present: true,
        gyro: [0.2, -0.5, 1.2],
        ..rest()
    };
    assert!(meter.sample(now, pad).is_none());
    pad.gyro[0] = 3.0;
    assert!(meter.sample(now, pad).is_none());
    assert_eq!(meter.count, 0);
    pad.gyro[0] = 0.2;
    let mut result = None;
    for i in 0..=100 {
        result = meter.sample(now + Duration::from_millis(i * 15), pad);
    }
    let mut values = result.unwrap();
    for stick in &mut values.sticks {
        stick.outer = [1.0; 4];
    }
    for trigger in &mut values.triggers {
        trigger[1] = 1.0;
    }
    assert!(values.valid());
    let mut c = Calibration::default();
    let dir = tempdir().unwrap();
    let path = dir.path().join("calibration.json");
    c.persist(&path, "gyro", Some(values)).unwrap();
    let mut loaded = Calibration::default();
    loaded.load(&path);
    assert_eq!(loaded.corrected("gyro", pad).gyro, [0.0; 3]);
    assert_eq!(loaded.corrected("other", pad).gyro, pad.gyro);
    pad.gyro[1] += 10.0;
    assert_eq!(loaded.corrected("gyro", pad).gyro, [0.0, 10.0, 0.0]);
    pad.gyro = [0.0; 3];
    assert_eq!(loaded.corrected("gyro", pad).gyro, [0.0; 3]);
}
