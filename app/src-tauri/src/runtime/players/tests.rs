use super::*;
use crate::runtime::{TICK, tests::dev};
use yp_model::mapping::{KeyCode, Layer, LayerMode, MouseButton};
use yp_model::output::OutputEvent::*;

const ONE: DeviceId = DeviceId::XInput(1);
const TWO: DeviceId = DeviceId::XInput(2);

fn key(code: &str) -> KeyCode {
    yp_model::keys::by_code(code).unwrap().key
}

fn mapping(name: &str, code: &str) -> Mapping {
    let mut m = Mapping {
        name: name.into(),
        ..Default::default()
    };
    m.add_layer(Layer::new("Shift"));
    m.bind(
        Control::Button(Button::South),
        [Output::Key(key("Space")), Output::Mouse(MouseButton::Left)],
    );
    m.bind(Control::Button(Button::East), [Output::Key(key(code))]);
    m.bind(
        Control::Button(Button::West),
        [Output::Layer {
            layer: 1,
            mode: LayerMode::Toggle,
        }],
    );
    m
}

struct Setup {
    shared: Shared,
    devices: BTreeMap<DeviceId, Device>,
    roster: Roster,
    settings: Settings,
    store: Store,
    _dir: tempfile::TempDir,
}

impl Setup {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().into());
        store.save("first", &mapping("First", "KeyA")).unwrap();
        store.save("second", &mapping("Second", "KeyB")).unwrap();
        let settings = Settings {
            multiplayer: true,
            players: vec![
                Assignment {
                    key: "pad1".into(),
                    name: "One".into(),
                    profile: "first".into(),
                    layer_rumble: true,
                },
                Assignment {
                    key: "pad2".into(),
                    name: "Two".into(),
                    profile: "second".into(),
                    layer_rumble: false,
                },
            ],
            ..Default::default()
        };
        let shared = Shared::default();
        shared.configure_players(&settings, &store);
        let mut s = Self {
            shared,
            devices: [dev(1, None, false), dev(2, None, false)].into(),
            roster: Roster::default(),
            settings,
            store,
            _dir: dir,
        };
        assert!(s.step().events.is_empty());
        s
    }

    fn set(&mut self, id: DeviceId, button: Button, pressed: bool) {
        self.devices
            .get_mut(&id)
            .unwrap()
            .state
            .buttons
            .set(button, pressed);
    }

    fn sample(&mut self, now: Instant) -> bool {
        let config = lock(&self.shared.players).clone();
        self.roster
            .sync(&self.shared, &self.devices, config, now, false)
    }

    fn step(&mut self) -> Frame {
        assert!(!self.sample(Instant::now()));
        self.roster.tick(true, false, TICK, || false)
    }
}

#[test]
fn shared_holds_survive_handover_and_disconnect_for_keyboard_and_mouse() {
    let mut s = Setup::new();
    s.set(ONE, Button::South, true);
    let press = s.step().events;
    assert_eq!(press.len(), 2);
    assert!(press.contains(&KeyDown(key("Space"))));
    assert!(press.contains(&MouseDown(MouseButton::Left)));
    s.set(ONE, Button::South, false);
    s.set(TWO, Button::South, true);
    assert!(s.step().events.is_empty());
    s.set(ONE, Button::South, true);
    assert!(s.step().events.is_empty());
    s.devices.remove(&TWO);
    assert!(s.step().events.is_empty());
    s.devices.remove(&ONE);
    let release = s.step().events;
    assert_eq!(release.len(), 2);
    assert!(release.contains(&KeyUp(key("Space"))));
    assert!(release.contains(&MouseUp(MouseButton::Left)));
    assert!(s.step().events.is_empty());
}

#[test]
fn layers_and_feedback_are_per_controller_even_with_same_profile() {
    let mut s = Setup::new();
    s.settings.players[1].profile = "first".into();
    s.shared.configure_players(&s.settings, &s.store);
    s.step();
    s.set(ONE, Button::West, true);
    assert_eq!(s.step().pulses, [(ONE, 30, 85)]);
    assert_eq!(s.roster.view(ONE).unwrap().layer, 1);
    assert_eq!(s.roster.view(TWO).unwrap().layer, 0);
    s.set(TWO, Button::West, true);
    assert!(s.step().pulses.is_empty());
    assert_eq!(s.roster.view(TWO).unwrap().layer, 1);
}

#[test]
fn only_edited_profile_resets_and_waits_for_neutral() {
    let mut s = Setup::new();
    s.set(ONE, Button::East, true);
    s.set(TWO, Button::East, true);
    assert_eq!(
        s.step().events,
        [KeyDown(key("KeyA")), KeyDown(key("KeyB"))]
    );
    s.shared.set_mapping("other", mapping("Other", "KeyC"));
    assert!(s.step().events.is_empty());
    s.shared.set_mapping("first", mapping("First", "KeyC"));
    assert_eq!(s.step().events, [KeyUp(key("KeyA"))]);
    assert!(s.step().events.is_empty());
    s.set(ONE, Button::East, false);
    s.step();
    s.set(ONE, Button::East, true);
    assert_eq!(s.step().events, [KeyDown(key("KeyC"))]);
    s.set(TWO, Button::East, false);
    assert_eq!(s.step().events, [KeyUp(key("KeyB"))]);
}

#[test]
fn reused_slot_requires_neutral_and_matches_stable_key() {
    let mut s = Setup::new();
    s.set(ONE, Button::East, true);
    s.step();
    let d = s.devices.get_mut(&ONE).unwrap();
    d.hardware.instance += 10;
    d.info.key = "unknown".into();
    assert_eq!(s.step().events, [KeyUp(key("KeyA"))]);
    assert!(s.roster.view(ONE).is_none());
    let d = s.devices.get_mut(&ONE).unwrap();
    d.hardware.instance += 1;
    d.info.key = "pad1".into();
    assert!(s.step().events.is_empty());
    assert!(!s.roster.view(ONE).unwrap().running);
    s.set(ONE, Button::East, false);
    s.step();
    s.set(ONE, Button::East, true);
    assert_eq!(s.step().events, [KeyDown(key("KeyA"))]);
}

#[test]
fn simultaneous_panic_fires_once_and_blocked_preview_emits_nothing() {
    let mut s = Setup::new();
    s.set(TWO, Button::East, true);
    s.step();
    let now = Instant::now();
    s.shared
        .set_panic(Some((vec![Button::Start, Button::Back], TICK)));
    for id in [ONE, TWO] {
        s.set(id, Button::Back, true);
        s.set(id, Button::Start, true);
    }
    assert!(!s.sample(now));
    assert!(s.sample(now + TICK));
    assert!(!s.sample(now + TICK * 2));
    assert_eq!(
        s.roster.tick(false, false, TICK, || false).events,
        [KeyUp(key("KeyB"))]
    );
    assert!(
        s.roster
            .tick(false, false, TICK, || false)
            .events
            .is_empty()
    );
    assert!(s.roster.tick(true, true, TICK, || false).events.is_empty());
}

#[test]
fn calibration_and_mode_change_release_all_and_missing_profile_is_silent() {
    let mut s = Setup::new();
    s.set(ONE, Button::East, true);
    s.set(TWO, Button::East, true);
    s.step();
    assert_eq!(s.roster.tick(true, true, TICK, || false).events.len(), 2);
    assert!(s.step().events.is_empty());
    s.set(ONE, Button::East, false);
    s.step();
    s.set(ONE, Button::East, true);
    s.step();
    s.settings.multiplayer = false;
    s.shared.configure_players(&s.settings, &s.store);
    assert_eq!(s.step().events, [KeyUp(key("KeyA"))]);
    assert_eq!(
        toml::from_str::<Settings>(&toml::to_string(&s.settings).unwrap()).unwrap(),
        s.settings
    );
    s.settings.multiplayer = true;
    s.store.delete("first").unwrap();
    s.shared.configure_players(&s.settings, &s.store);
    assert!(s.step().events.is_empty());
    assert!(s.roster.view(ONE).is_none());
    assert!(s.roster.view(TWO).is_some());
}

#[test]
fn suspend_releases_shared_keys_once_and_cancels_pending_panic_until_neutral() {
    use crate::runtime::timing::Resume;
    let mut setup = Setup::new();
    let mut resume = Resume::default();
    let mut now = Instant::now();
    setup.shared.set_panic(Some((
        vec![Button::Back, Button::Start],
        Duration::from_secs(1),
    )));
    let mut advance = |s: &mut Setup, dt: Duration| {
        now += dt;
        let suspended = resume.update(dt, &s.devices, &s.shared);
        let config = lock(&s.shared.players).clone();
        assert!(!s.roster.sync(&s.shared, &s.devices, config, now, suspended));
        s.roster.tick(!suspended, suspended, dt, || false)
    };
    for id in [ONE, TWO] {
        setup.set(id, Button::South, true);
        setup.set(id, Button::Start, true);
        setup.set(id, Button::Back, true);
    }
    assert_eq!(advance(&mut setup, TICK).events.len(), 2);
    let release = advance(&mut setup, Duration::from_secs(600));
    assert_eq!(release.events.len(), 2);
    assert!(release.events.contains(&KeyUp(key("Space"))));
    assert!(release.events.contains(&MouseUp(MouseButton::Left)));
    assert_eq!(release.stop, [ONE, TWO]);
    setup.devices.remove(&ONE);
    for _ in 0..500 {
        let frame = advance(&mut setup, TICK);
        assert!(frame.events.is_empty() && frame.pulses.is_empty() && frame.keyboard.is_none());
    }
    setup.devices.get_mut(&TWO).unwrap().state = GamepadState::default();
    assert!(advance(&mut setup, TICK).events.is_empty());
    setup.set(TWO, Button::East, true);
    assert_eq!(advance(&mut setup, TICK).events, [KeyDown(key("KeyB"))]);
}

#[test]
fn simultaneous_holds_reuse_both_buffers_over_fifteen_thousand_ticks() {
    let mut setup = Setup::new();
    for id in [ONE, TWO] {
        setup.set(id, Button::South, true);
        setup.set(id, Button::East, true);
    }
    assert_eq!(setup.step().events.len(), 4);
    assert!(setup.step().events.is_empty());
    let first = setup.roster.held.as_ptr();
    let second = setup.roster.scratch.as_ptr();
    assert_ne!(first, second);
    for i in 0..15_000 {
        assert!(setup.step().events.is_empty());
        assert_eq!(
            setup.roster.held.as_ptr(),
            if i % 2 == 0 { second } else { first }
        );
    }
    setup.devices.clear();
    assert_eq!(setup.step().events.len(), 4);
}
