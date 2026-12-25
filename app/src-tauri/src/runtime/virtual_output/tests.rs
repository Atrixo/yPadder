use super::*;
use yp_input::{DeviceInfo, Event, InputError};

#[derive(Default)]
struct Fake(Vec<(DeviceId, f32, f32)>);
impl Backend for Fake {
    fn name(&self) -> &'static str {
        "Test"
    }
    fn poll(&mut self, _: Instant, _: &mut Vec<Event>) {}
    fn devices(&self) -> Vec<DeviceInfo> {
        vec![]
    }
    fn set_rumble(&mut self, id: DeviceId, lo: f32, hi: f32) -> Result<(), InputError> {
        self.0.push((id, lo, hi));
        Ok(())
    }
}

fn group(keys: &[&str]) -> Group {
    Group {
        keys: keys.iter().map(|k| k.to_string()).collect(),
        ..Group::default()
    }
}

fn pair() -> BTreeMap<DeviceId, Device> {
    (0..2)
        .map(|i| {
            let (_, mut d) = super::super::tests::dev(i, None, false);
            d.info.id = DeviceId::Sdl(i.into());
            d.info.rumble = true;
            (d.info.id, d)
        })
        .collect()
}

fn setup(groups: Vec<Group>) -> Shared {
    let shared = Shared::default();
    let config = VirtualConfig { groups };
    let routes = config
        .routes(&["pad0".into(), "pad1".into()].into())
        .unwrap();
    lock(&shared.virtual_output.0).session = Some(Session {
        id: 1,
        config,
        routes,
        slots: vec![3, 4],
        frame: [0; 24],
        response: [0; 4],
        received: Instant::now(),
        updated: Instant::now(),
        closing: false,
    });
    shared.set_enabled(true);
    shared
}

fn frame(shared: &Shared) -> [u8; 24] {
    lock(&shared.virtual_output.0)
        .session
        .as_ref()
        .unwrap()
        .frame
}

#[test]
fn rejects_stale_duplicate_or_invalid_targets() {
    let valid = ["pad0".into(), "pad1".into()].into();
    for groups in [
        vec![],
        vec![group(&[])],
        vec![group(&["unknown"])],
        vec![group(&["pad0"]), group(&["pad0"])],
    ] {
        assert!(VirtualConfig { groups }.routes(&valid).is_none());
    }
    let mut g = group(&["pad1"]);
    g.buttons.insert("button.south".into(), "key:Space".into());
    assert!(VirtualConfig { groups: vec![g] }.routes(&valid).is_none());
}

#[test]
fn combining_keeps_analog_range_and_cancels_opposing_dpad() {
    let mut g = group(&["pad0", "pad1"]);
    g.swap_sticks = true;
    g.invert_left_y = true;
    g.swap_triggers = true;
    g.buttons.insert("button.east".into(), "button.west".into());
    let shared = setup(vec![g]);
    let mut devices = pair();
    let mut motors = Motors::default();
    let mut fake = Fake::default();
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    let a = &mut devices.get_mut(&DeviceId::Sdl(0)).unwrap().state;
    a.buttons.set(Button::East, true);
    a.buttons.set(Button::DPadUp, true);
    a.right_stick.y = 1.;
    a.left_trigger = 0.5;
    let b = &mut devices.get_mut(&DeviceId::Sdl(1)).unwrap().state;
    b.right_stick.x = 1.;
    b.right_stick.y = 0.01;
    b.buttons.set(Button::DPadDown, true);
    b.buttons.set(Button::Start, true);
    b.right_trigger = 1.;
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    let x = frame(&shared);
    assert_eq!(&x[..8], &[16, 64, 255, 128, 255, 127, 0, 128]);
    assert_eq!(&x[8..], &[0; 16]);
}

#[test]
fn devices_stay_on_separate_slots_and_reconnect_only_at_rest() {
    let shared = setup(vec![group(&["pad1"]), group(&["pad0"])]);
    let mut devices = pair();
    let mut motors = Motors::default();
    let mut fake = Fake::default();
    let id = DeviceId::Sdl(0);
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    devices.get_mut(&id).unwrap().state.right_trigger = 0.5;
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    assert_eq!(frame(&shared)[15], 128);
    assert_eq!(frame(&shared)[3], 0);
    let mut d = devices.remove(&id).unwrap();
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    assert_eq!(frame(&shared), [0; 24]);
    d.hardware.instance = 88;
    devices.insert(id, d);
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    assert_eq!(frame(&shared), [0; 24]);
    devices.get_mut(&id).unwrap().state.right_trigger = 0.;
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    devices.get_mut(&id).unwrap().state.right_trigger = 1.;
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    assert_eq!(frame(&shared)[15], 255);
    motors.tick(&shared, &devices, &mut fake, false, Instant::now());
    assert_eq!(frame(&shared), [0; 24]);
}

#[test]
fn motor_feedback_is_opt_in_and_stops_on_emergency() {
    let mut g = group(&["pad0"]);
    g.rumble = true;
    let shared = setup(vec![g, group(&["pad1"])]);
    let devices = pair();
    let mut motors = Motors::default();
    let mut fake = Fake::default();
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    lock(&shared.virtual_output.0)
        .session
        .as_mut()
        .unwrap()
        .response = [255, 0, 255, 255];
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    assert_eq!(fake.0, vec![(DeviceId::Sdl(0), 1., 0.)]);
    assert!(shared.virtual_output.close());
    shared.set_enabled(true);
    assert!(!shared.enabled());
    motors.tick(&shared, &devices, &mut fake, true, Instant::now());
    assert_eq!(fake.0[1], (DeviceId::Sdl(0), 0., 0.));
}

#[test]
fn new_x360_is_never_an_input_during_session() {
    let shared = setup(vec![group(&["pad0"])]);
    let mut details = yp_input::DeviceDetails {
        vendor_id: Some(0x045e),
        product_id: Some(0x028e),
        ..Default::default()
    };
    assert!(Hub::suspect(details));
    details.product_id = Some(0x0b13);
    assert!(!Hub::suspect(details));
    assert!(shared.virtual_output.reserved("pad0"));
    assert!(!shared.virtual_output.reserved("pad1"));
    assert!(Hub::suspect(Default::default()));
}

#[test]
fn emergency_observes_second_pad_and_waits_for_release_after_disconnect() {
    let mut emergency = Emergency::default();
    let mut devices = pair();
    let combo = (vec![Button::Back, Button::Start], Duration::from_secs(1));
    let now = Instant::now();
    for &b in &combo.0 {
        devices
            .get_mut(&DeviceId::Sdl(1))
            .unwrap()
            .state
            .buttons
            .set(b, true);
    }
    assert!(!emergency.check(&devices, Some(&combo), true, now));
    assert!(emergency.check(&devices, Some(&combo), true, now + Duration::from_secs(1)));
    assert!(!emergency.check(&devices, Some(&combo), false, now + Duration::from_secs(2)));
    assert!(emergency.latched());
    devices.get_mut(&DeviceId::Sdl(1)).unwrap().state = GamepadState::default();
    assert!(!emergency.check(&devices, Some(&combo), false, now + Duration::from_secs(3)));
    assert!(!emergency.latched());
}

#[test]
fn stale_session_cannot_enable_keyboard_or_another_player() {
    let shared = setup(vec![group(&["pad0"])]);
    shared.set_enabled(false);
    assert!(!shared.virtual_output.enable(&shared, true, Some(2)));
    assert!(!shared.enabled());
    lock(&shared.virtual_output.0).session = None;
    assert!(!shared.virtual_output.enable(&shared, true, Some(1)));
    assert!(!shared.enabled());
}

#[test]
fn old_motor_commands_do_not_restart_after_a_pause() {
    let mut g = group(&["pad0"]);
    g.rumble = true;
    let shared = setup(vec![g]);
    let devices = pair();
    let mut motors = Motors::default();
    let mut fake = Fake::default();
    let now = Instant::now();
    motors.tick(&shared, &devices, &mut fake, true, now);
    lock(&shared.virtual_output.0)
        .session
        .as_mut()
        .unwrap()
        .response = [0, 255, 0, 0];
    motors.tick(&shared, &devices, &mut fake, true, now);
    motors.tick(&shared, &devices, &mut fake, false, now);
    for _ in 0..3 {
        motors.tick(&shared, &devices, &mut fake, true, now);
    }
    assert_eq!(
        fake.0,
        vec![(DeviceId::Sdl(0), 0., 1.), (DeviceId::Sdl(0), 0., 0.)]
    );
    lock(&shared.virtual_output.0)
        .session
        .as_mut()
        .unwrap()
        .response = [0; 4];
    motors.tick(&shared, &devices, &mut fake, true, now);
    lock(&shared.virtual_output.0)
        .session
        .as_mut()
        .unwrap()
        .response = [255, 0, 0, 0];
    motors.tick(&shared, &devices, &mut fake, true, now);
    motors.tick(
        &shared,
        &devices,
        &mut fake,
        true,
        now + Duration::from_secs(1),
    );
    assert_eq!(fake.0.len(), 4);
    assert_eq!(fake.0[3], (DeviceId::Sdl(0), 0., 0.));
}
