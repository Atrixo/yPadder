use super::*;
use std::time::Duration;
use yp_formats::{native, xpadder};
use yp_model::{ids::parse_output, mapping::Mapping, output::OutputEvent};

fn layout(serial_tag: Option<u64>) -> PhysicalLayout {
    PhysicalLayout {
        model: "demo".into(),
        serial_tag,
        buttons: 32,
        axes: 6,
        hats: 1,
        bindings: [
            ("b0".into(), vec!["button.south".into()]),
            ("a0".into(), vec!["stick.left.x".into()]),
        ]
        .into(),
    }
}

fn prefs(name: &str) -> Preferences {
    Preferences {
        name: name.into(),
        icon: "★".into(),
        inputs: [
            (
                "button.left_paddle1".into(),
                Input {
                    source: "b20".into(),
                    direction: 1,
                    rest: 0.0,
                },
            ),
            (
                "button.extra32".into(),
                Input {
                    source: "b31".into(),
                    direction: 1,
                    rest: 0.0,
                },
            ),
            (
                "button.dpad_right".into(),
                Input {
                    source: "h0.2".into(),
                    direction: 1,
                    rest: 0.0,
                },
            ),
            (
                "stick.left.y".into(),
                Input {
                    source: "a0".into(),
                    direction: -1,
                    rest: 0.0,
                },
            ),
            (
                "trigger.right".into(),
                Input {
                    source: "a2".into(),
                    direction: 1,
                    rest: -1.0,
                },
            ),
        ]
        .into(),
    }
}

#[test]
fn paddle_and_xpadder_inputs_survive_setup_profile_reload_and_input_test() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("controllers.json");
    let mut setup = Setup::default();
    setup.attach(1, "a", Identity::Serial, layout(Some(1)), false);
    setup.begin(1).unwrap();
    assert!(setup.blocked());
    setup.save(1, prefs("Ocean"), None, &path).unwrap();
    let mut setup = Setup::default();
    setup.load(&path);
    setup.attach(7, "a", Identity::Serial, layout(Some(1)), false);
    assert_eq!(setup.begin(7).unwrap().preferences, prefs("Ocean"));
    setup.cancel(7);
    let mut buttons = vec![false; 32];
    buttons[20] = true;
    buttons[31] = true;
    let physical = PhysicalState {
        buttons,
        axes: vec![-0.8, 0.0, 0.0],
        hats: vec![2],
    };
    let mut base = GamepadState::default();
    base.left_stick.x = -0.8;
    let state = setup.connected[&7].plan.apply(base, &physical);
    assert_eq!(state.left_stick.x, 0.0);
    assert_eq!(state.left_stick.y, 0.8);
    assert_eq!(state.right_trigger, 0.5);
    assert_eq!(
        state.buttons.pressed().collect::<Vec<_>>(),
        [Button::DPadRight, Button::LeftPaddle1, Button::Extra32]
    );
    let mut mapping = Mapping::default();
    mapping.bind(
        Control::Button(Button::LeftPaddle1),
        [parse_output("key:Space").unwrap()],
    );
    let (loaded, warnings) = native::from_toml(&native::to_toml(&mapping)).unwrap();
    assert!(warnings.is_empty());
    let mut engine = yp_engine::Engine::new(loaded);
    let dt = Duration::from_millis(4);
    assert!(matches!(
        engine.tick(&state, dt).as_slice(),
        [OutputEvent::KeyDown(_)]
    ));
    let live = super::super::payload("Simulated", None, &state, false, Some(&engine), None, 250);
    assert!(live.buttons.contains(&"LeftPaddle1".to_owned()));
    assert_eq!(live.resolved_actions[0].control, "button.left_paddle1");
    assert!(matches!(
        engine.tick(&GamepadState::default(), dt).as_slice(),
        [OutputEvent::KeyUp(_)]
    ));
}

#[test]
fn all_xpadder_buttons_roundtrip_and_old_profile_preserves_outputs() {
    let original = r#"format = "ypadder-profile"
version = 1
name = "1.0"
[[binding]]
control = "button.south"
outputs = ["key:Space"]
"#;
    let (mut mapping, warnings) = native::from_toml(original).unwrap();
    assert!(warnings.is_empty());
    let mut engine = yp_engine::Engine::new(mapping.clone());
    let state = GamepadState {
        buttons: [Button::South].into_iter().collect(),
        ..Default::default()
    };
    let raw = PhysicalState::default();
    assert_eq!(Plan::default().apply(state, &raw), state);
    assert_eq!(
        engine.tick(&state, Duration::from_millis(4)),
        [OutputEvent::KeyDown(
            yp_model::keys::by_code("Space").unwrap().key
        )]
    );
    for n in 11..=32 {
        mapping.bind(
            parse_control(&format!("button.extra{n}")).unwrap(),
            [parse_output("key:KeyQ").unwrap()],
        );
    }
    let (profile, notes) = xpadder::from_mapping(&mapping);
    assert!(notes.is_empty(), "{notes:?}");
    let (back, notes) = xpadder::to_mapping(&profile, 0);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(back.bindings, mapping.bindings);
}

#[test]
fn reordered_identical_weak_pads_require_unique_confirmation_even_after_restart() {
    for identity in [Identity::Slot, Identity::Path, Identity::Serial] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("controllers.json");
        let mut setup = Setup::default();
        let tag = (identity == Identity::Serial).then_some(99);
        setup.attach(10, "a", identity, layout(tag), false);
        setup.attach(11, "b", Identity::Path, layout(tag), false);
        assert!(setup.begin(10).is_err());
        assert!(setup.connected[&11].pending);
        setup.confirm(10, "a", &path).unwrap();
        assert!(setup.confirm(11, "a", &path).is_err());
        setup.confirm(11, "b", &path).unwrap();
        setup.begin(10).unwrap();
        setup.save(10, prefs("Ocean"), None, &path).unwrap();
        setup.begin(11).unwrap();
        setup.save(11, prefs("Gold"), None, &path).unwrap();
        let mut setup = Setup::default();
        setup.load(&path);
        setup.attach(20, "a", identity, layout(tag), false);
        assert!(setup.connected[&20].pending);
        setup.attach(21, "b", Identity::Path, layout(tag), false);
        setup.confirm(20, "b", &path).unwrap();
        setup.confirm(21, "a", &path).unwrap();
        assert_eq!(setup.prefs(&setup.connected[&20]).unwrap().name, "Gold");
        assert_eq!(setup.prefs(&setup.connected[&21]).unwrap().name, "Ocean");
        setup.detach(20);
        assert!(setup.confirm(20, "b", &path).is_err());
        setup.attach(22, "a", identity, layout(tag), false);
        assert_eq!(setup.choices(&setup.connected[&22], false)[0].key, "b");
    }
}

#[test]
fn stable_serials_keep_their_own_assignments_and_only_copy_on_request() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("controllers.json");
    let mut setup = Setup::default();
    setup.attach(1, "a", Identity::Serial, layout(Some(1)), false);
    setup.begin(1).unwrap();
    setup.save(1, prefs("Ocean"), None, &path).unwrap();
    setup.detach(1);
    setup.attach(2, "b", Identity::Serial, layout(Some(2)), false);
    setup.attach(3, "a", Identity::Serial, layout(Some(1)), false);
    let draft = setup.begin(2).unwrap();
    assert_eq!(draft.preferences, Preferences::default());
    assert_eq!(draft.copies[0].name, "Ocean");
    assert!(
        setup
            .save(2, Preferences::default(), Some("missing"), &path)
            .is_err()
    );
    setup
        .save(2, Preferences::default(), Some("a"), &path)
        .unwrap();
    assert_eq!(setup.saved["b"].preferences.inputs, prefs("").inputs);
    assert!(setup.saved["b"].preferences.name.is_empty());
    setup.begin(2).unwrap();
    setup.save(2, Preferences::default(), None, &path).unwrap();
    assert!(!setup.saved.contains_key("b"));
    setup.attach(
        4,
        "other",
        Identity::Serial,
        PhysicalLayout {
            model: "other".into(),
            ..layout(Some(3))
        },
        false,
    );
    assert!(setup.begin(4).unwrap().copies.is_empty());
    assert!(
        setup
            .save(4, Preferences::default(), Some("a"), &path)
            .is_err()
    );
    setup.detach(4);
    assert!(setup.save(4, Preferences::default(), None, &path).is_err());
    assert_eq!(setup.saved["a"].preferences, prefs("Ocean"));
}

#[test]
fn mirrored_sources_cannot_create_two_actions_and_failed_saves_keep_the_old_setup() {
    let mut prefs = prefs("one");
    prefs.inputs.get_mut("button.left_paddle1").unwrap().source = "b0".into();
    let mut state = GamepadState::default();
    state.buttons.set(Button::South, true);
    let raw = PhysicalState {
        buttons: vec![true],
        ..Default::default()
    };
    let plan = Plan::build(&layout(None), &prefs).unwrap();
    let output = plan.apply(state, &raw);
    assert_eq!(
        output.buttons.pressed().collect::<Vec<_>>(),
        [Button::LeftPaddle1]
    );
    for invalid in ["b0", "b32", "b00", "h0.3", "h1.1", "a6"] {
        prefs.inputs.get_mut("button.extra32").unwrap().source = invalid.into();
        assert!(Plan::build(&layout(None), &prefs).is_err());
    }
    let dir = tempfile::tempdir().unwrap();
    let mut setup = Setup::default();
    setup.attach(1, "a", Identity::Serial, layout(Some(1)), false);
    setup.begin(1).unwrap();
    let path = dir.path().join("controllers.json");
    std::fs::create_dir(&path).unwrap();
    assert!(setup.save(1, Preferences::default(), None, &path).is_err());
    assert!(setup.saved.is_empty());
    assert!(setup.connected[&1].plan.set.is_empty());
    assert_eq!(setup.editing, Some(1));
}
