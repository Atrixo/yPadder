use yp_formats::xpadder::{Profile, Slot, Target, from_mapping, to_mapping};
use yp_model::{ids::parse_output, input::Button, mapping::*};

fn key(name: &str) -> Output {
    parse_output(&format!("key:{name}")).unwrap()
}

fn roundtrip(m: &Mapping) -> Mapping {
    let (p, notes) = from_mapping(m);
    assert!(notes.is_empty(), "{notes:?}");
    let (back, warnings) = Profile::from_bytes(&p.to_bytes()).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(p, back);
    let (mapping, notes) = to_mapping(&back, 0);
    assert!(notes.is_empty(), "{notes:?}");
    let (native, warnings) =
        yp_formats::native::from_toml(&yp_formats::native::to_toml(&mapping)).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(mapping, native);
    mapping
}

#[test]
fn all_sets_keys_mouse_and_switches() {
    let mut m = Mapping::default();
    for i in 1..8 {
        m.layers.push(Layer {
            name: format!("Spiel {i} ゲーム"),
            transparent: false,
        });
    }
    m.add(
        Binding::new(
            Control::Button(Button::South),
            [key("ControlLeft"), key("KeyQ")],
        )
        .toggle(true),
    );
    m.add(
        Binding::new(
            Control::Button(Button::East),
            [Output::Mouse(MouseButton::X2)],
        )
        .turbo(Some(Turbo::default())),
    );
    m.add(Binding::new(
        Control::Button(Button::LeftShoulder),
        [Output::Layer {
            layer: 2,
            mode: LayerMode::Hold,
        }],
    ));
    m.add(Binding::new(
        Control::Button(Button::Back),
        [Output::Layer {
            layer: 4,
            mode: LayerMode::Switch,
        }],
    ));
    m.add(
        Binding::new(
            Control::Button(Button::DPadRight),
            [Output::Wheel(Dir4::Right)],
        )
        .layer(4),
    );
    m.add(
        Binding::new(
            Control::Stick(Side::Right, Dir4::Down),
            [Output::Move {
                dir: Dir4::Up,
                speed: 820,
            }],
        )
        .layer(7),
    );
    let back = roundtrip(&m);
    assert_eq!(m.layers, back.layers);
    assert_eq!(m.bindings, back.bindings);
}

#[test]
fn cycles_release_hold_and_analog_ranges() {
    let mut m = Mapping::default();
    m.add(Binding::new(Control::Button(Button::South), [key("KeyQ"), key("KeyW")]).cycle(true));
    m.add(Binding::new(Control::Button(Button::East), [key("KeyA")]).trigger(Trigger::Release));
    m.add(
        Binding::new(Control::Button(Button::West), [key("Space")])
            .trigger(Trigger::Hold { ms: 350 }),
    );
    for (i, (min_pct, max_pct)) in [(5, 30), (30, 70), (80, 100)].into_iter().enumerate() {
        m.add(
            Binding::new(Control::Trigger(Side::Left), [key("KeyL")])
                .trigger(Trigger::Axis { min_pct, max_pct })
                .slot(i as u8),
        );
    }
    assert_eq!(m.bindings, roundtrip(&m).bindings);
}

#[test]
fn sequences_survive_import_edit_export() {
    let raw=b"DataType=Profile\r\nSet2Button1Slots=Q,PAUSE 0.30s,W,E,PAUSE 0.05s\r\nSet2Button1Name=Test\r\n";
    let p = Profile::from_bytes(raw).unwrap().0;
    let (mut m, notes) = to_mapping(&p, 0);
    assert!(notes.is_empty());
    m.layers[1].name = "Menu".into();
    let back = roundtrip(&m);
    assert_eq!(m.macros, back.macros);
    assert_eq!(m.bindings, back.bindings);
}

#[test]
fn unsupported_combinations_do_not_leave_partial_shortcuts() {
    let mut m = Mapping::default();
    m.add(Binding::new(
        Control::Button(Button::South),
        [key("ControlLeft"), Output::Action(Action::Keyboard)],
    ));
    m.add(Binding::new(Control::Button(Button::East), [key("KeyE")]).trigger(Trigger::TripleTap));
    m.add(Binding::new(Control::Button(Button::West), [key("Space")]));
    let (p, notes) = from_mapping(&m);
    assert_eq!(notes.len(), 2);
    assert!(notes.iter().all(|n| n.target.is_some()));
    let (back, _) = to_mapping(&p, 0);
    assert_eq!(back.bindings, m.bindings[2..]);
}

#[test]
fn avoid_injection_and_unrecognized_slots() {
    let mut m = Mapping::default();
    m.layers.push(Layer {
        name: "name\r\nSet1Button1Slots=Q".into(),
        transparent: false,
    });
    let (mut p, _) = Profile::from_bytes(&from_mapping(&m).0.to_bytes()).unwrap();
    let i = Target::from_name("Button1").unwrap().index();
    assert!(p.sets[0].assignments[i].slots.is_empty());
    p.sets[0].assignments[i].slots = vec![Slot::Key(5), Slot::Unknown];
    let (back, notes) = to_mapping(&p, 0);
    assert!(back.bindings.is_empty());
    assert!(!notes.is_empty());
}

#[test]
fn snippets_never_reach_xpadder_files_or_warnings() {
    let mut m = Mapping::default();
    m.add(
        Binding::new(Control::Button(Button::South), [Output::Text])
            .with_snippet("private-123".into()),
    );
    m.bind(Control::Button(Button::East), [key("Space")]);
    let (p, notes) = from_mapping(&m);
    assert!(!notes.is_empty());
    assert!(!format!("{p:?}{notes:?}").contains("private-123"));
    let (roundtrip, _) = to_mapping(&p, 0);
    assert_eq!(roundtrip.bindings.len(), 1);
    assert_eq!(roundtrip.bindings[0].outputs, [key("Space")]);
}
