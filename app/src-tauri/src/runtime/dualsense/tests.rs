use super::*;
use yp_input::{
    DeviceInfo,
    DualSenseEffect::{Lightbar, Resistance},
    Event, InputError,
};

#[derive(Default)]
struct Simulated {
    sent: Vec<(DeviceId, DualSenseEffect)>,
    reject: usize,
}

impl Backend for Simulated {
    fn name(&self) -> &'static str {
        "Simulated"
    }
    fn poll(&mut self, _: Instant, _: &mut Vec<Event>) {}
    fn devices(&self) -> Vec<DeviceInfo> {
        Vec::new()
    }
    fn set_rumble(&mut self, _: DeviceId, _: f32, _: f32) -> Result<(), InputError> {
        unreachable!()
    }
    fn set_dualsense(&mut self, id: DeviceId, effect: DualSenseEffect) -> Result<(), InputError> {
        self.sent.push((id, effect));
        if self.reject > 0 {
            self.reject -= 1;
            return Err(InputError::Unavailable("Simulated"));
        }
        Ok(())
    }
}

const A: DeviceId = DeviceId::Sdl(1);
const B: DeviceId = DeviceId::Sdl(2);
const BLUE: DualSenseEffect = Lightbar([0, 0, 255]);
const OFF: DualSenseEffect = Lightbar([0, 0, 0]);
const FORCE: DualSenseEffect = Resistance { left: 1, right: 3 };
const RELEASE: DualSenseEffect = Resistance { left: 0, right: 0 };

fn preferences() -> Preferences {
    Preferences {
        colors: vec![Some([0, 0, 255]), Some([8, 24, 7]), None],
        left: 1,
        right: 3,
    }
}

fn init(path: &Path, now: Instant, output: &mut Simulated) -> Feedback {
    let mut feedback = Feedback::default();
    feedback.attach(A, 1, Some(DualSenseLink::Usb));
    feedback.tick(output, now, |_| Some(("first", Some(("game", 0)))));
    assert!(output.sent.is_empty());
    feedback
        .save(path, 1, "first", "game", preferences(), true)
        .unwrap();
    feedback
}

#[test]
fn layers_and_profile_switches_emit_only_changes_then_release_on_pause_and_exit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dualsense.json");
    let now = Instant::now();
    let mut output = Simulated::default();
    let mut feedback = init(&path, now, &mut output);
    for _ in 0..250 {
        feedback.tick(&mut output, now, |_| Some(("first", Some(("game", 0)))));
    }
    assert_eq!(output.sent, [(A, FORCE), (A, BLUE)]);
    assert!(feedback.view(A).unwrap().active);
    feedback.tick(&mut output, now, |_| Some(("first", Some(("game", 1)))));
    feedback.tick(&mut output, now, |_| Some(("first", Some(("game", 2)))));
    assert_eq!(output.sent[2..], [(A, Lightbar([8, 24, 7])), (A, OFF)]);
    feedback.tick(&mut output, now, |_| Some(("first", Some(("other", 0)))));
    assert_eq!(output.sent[4..], [(A, RELEASE)]);
    feedback.tick(&mut output, now, |_| Some(("first", Some(("game", 0)))));
    feedback.tick(&mut output, now, |_| Some(("first", None)));
    feedback.tick(&mut output, now, |_| Some(("first", Some(("game", 0)))));
    feedback.stop(&mut output);
    assert_eq!(
        output.sent[5..],
        [
            (A, FORCE),
            (A, BLUE),
            (A, RELEASE),
            (A, OFF),
            (A, FORCE),
            (A, BLUE),
            (A, RELEASE),
            (A, OFF)
        ]
    );
    assert!(!feedback.view(A).unwrap().armed);
}

#[test]
fn reconnect_and_restart_do_not_rearm_or_share_bluetooth_and_usb() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dualsense.json");
    let now = Instant::now();
    let mut output = Simulated::default();
    let mut feedback = init(&path, now, &mut output);
    feedback.tick(&mut output, now, |_| Some(("first", Some(("game", 0)))));
    feedback.disconnect(A);
    feedback.attach(A, 2, Some(DualSenseLink::Bluetooth));
    output.sent.clear();
    feedback.tick(&mut output, now, |_| Some(("first", Some(("game", 0)))));
    assert!(feedback.session(1, "first").is_err());
    let key = feedback.session(2, "first").unwrap().key.clone();
    assert_eq!(key, "bluetooth:first");
    assert!(!feedback.saved.contains_key(&key));
    assert!(output.sent.is_empty());
    let mut restarted = Feedback::default();
    restarted.load(&path);
    restarted.attach(B, 7, Some(DualSenseLink::Usb));
    restarted.tick(&mut output, now, |_| Some(("first", Some(("game", 0)))));
    assert_eq!(restarted.saved["usb:first"]["game"], preferences());
    assert!(!restarted.view(B).unwrap().armed);
    assert!(output.sent.is_empty());
}

#[test]
fn per_player_output_never_crosses_device_or_survives_reassignment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dualsense.json");
    let now = Instant::now();
    let mut output = Simulated::default();
    let mut feedback = init(&path, now, &mut output);
    feedback.attach(B, 2, Some(DualSenseLink::Bluetooth));
    let first = |id| {
        if id == A {
            Some(("first", Some(("game", 0))))
        } else {
            Some(("second", Some(("other", 0))))
        }
    };
    feedback.tick(&mut output, now, first);
    feedback
        .save(
            &path,
            2,
            "second",
            "other",
            Preferences {
                colors: vec![Some([2, 4, 8])],
                ..Default::default()
            },
            true,
        )
        .unwrap();
    feedback.tick(&mut output, now, first);
    assert_eq!(
        output.sent,
        [(A, FORCE), (A, BLUE), (B, Lightbar([2, 4, 8]))]
    );
    feedback.tick(
        &mut output,
        now,
        |id| if id == A { None } else { first(id) },
    );
    assert!(feedback.view(A).is_none());
    assert_eq!(output.sent[3..], [(A, RELEASE), (A, OFF)]);
    feedback.tick(&mut output, now, first);
    assert!(!feedback.view(A).unwrap().armed);
    feedback.stop(&mut output);
    assert_eq!(output.sent[5..], [(B, OFF)]);
}

#[test]
fn failed_effect_is_disarmed_and_neutral_retries_are_rate_limited() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dualsense.json");
    let now = Instant::now();
    let mut output = Simulated::default();
    let mut feedback = init(&path, now, &mut output);
    output.reject = 2;
    let active = |_| Some(("first", Some(("game", 0))));
    feedback.tick(&mut output, now, active);
    let status = feedback.view(A).unwrap();
    assert!(status.failed && status.reset_pending && !status.armed);
    feedback.tick(&mut output, now + Duration::from_millis(999), active);
    assert_eq!(output.sent, [(A, FORCE), (A, RELEASE)]);
    feedback.tick(&mut output, now + Duration::from_secs(1), active);
    assert_eq!(output.sent[2..], [(A, RELEASE)]);
    assert!(!feedback.view(A).unwrap().reset_pending);
    feedback.tick(&mut output, now + Duration::from_secs(2), active);
    assert_eq!(output.sent.len(), 3);
}

#[test]
fn absent_hardware_invalid_data_and_failed_save_cannot_start_output() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dualsense.json");
    let mut output = Simulated::default();
    let mut feedback = Feedback::default();
    let now = Instant::now();
    feedback.attach(A, 1, None);
    let active = |_| Some(("first", Some(("game", 0))));
    feedback.tick(&mut output, now, active);
    assert!(
        feedback
            .save(&path, 1, "first", "game", preferences(), true)
            .is_err()
    );
    assert!(feedback.view(A).is_none());
    feedback.attach(A, 2, Some(DualSenseLink::Usb));
    feedback.tick(&mut output, now, active);
    let bad = Preferences {
        left: 9,
        ..preferences()
    };
    assert!(feedback.save(&path, 2, "first", "game", bad, true).is_err());
    assert!(
        feedback
            .save(&path, 2, "different", "game", preferences(), true)
            .is_err()
    );
    std::fs::create_dir(&path).unwrap();
    assert!(
        feedback
            .save(&path, 2, "first", "game", preferences(), true)
            .is_err()
    );
    assert!(feedback.saved.is_empty());
    feedback.tick(&mut output, now, active);
    feedback.stop(&mut output);
    assert!(output.sent.is_empty());
}
