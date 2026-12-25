use pretty_assertions::assert_eq;
use yp_formats::xpadder::{
    AxisSource, Container, Controller, ControllerImage, DPadAccess, DirectionMode, Error,
    MouseMode, Profile, Slot, StickAxisAccess, Target, TriggerAccess, key_code,
};

const PROFILE: &[u8] = include_bytes!("data/untitled.xpadderprofile");
const CONTROLLER: &[u8] = include_bytes!("data/ble_xinput.xpaddercontroller");

fn target(name: &str) -> Target {
    Target::from_name(name).unwrap()
}

fn key(name: &str) -> Slot {
    Slot::Key(key_code(name).unwrap())
}

#[test]
fn orbit_profile_is_parsed() {
    let (p, warnings) = Profile::from_bytes(PROFILE).unwrap();
    assert!(warnings.is_empty());
    assert!(p.unknown.is_empty());
    assert_eq!(p.container, Container::File);
    assert_eq!(p.version, "2024.05.01");
    assert_eq!(p.key_tap_time, 14);
    assert_eq!(p.sets[0].settings.name.as_deref(), Some("Orbit"));
    assert_eq!(p.sets[1].settings.name.as_deref(), Some("Map"));
    assert_eq!(
        p.assignment(0, target("Button1")).unwrap().slots,
        vec![key("Left Shift"), key("Space")]
    );
    assert_eq!(
        p.assignment(1, target("TriggerRight")).unwrap().slots,
        vec![key("Mouse Wheel Up")]
    );
    let dirs = ["Up", "Right", "Down", "Left"].map(|d| {
        p.assignment(0, target(&format!("Stick1{d}")))
            .unwrap()
            .slots
            .clone()
    });
    assert_eq!(
        dirs,
        [
            vec![key("W")],
            vec![key("D")],
            vec![key("S")],
            vec![key("A")]
        ]
    );
    let mapped = p
        .sets
        .iter()
        .flat_map(|s| &s.assignments)
        .filter(|a| !a.slots.is_empty())
        .count();
    assert_eq!(mapped, 8);
}

#[test]
fn orbit_profile_roundtrips_byte_exact() {
    let (p, _) = Profile::from_bytes(PROFILE).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&p.to_bytes()),
        String::from_utf8_lossy(PROFILE)
    );
    assert_eq!(p.to_bytes(), PROFILE);
}

#[test]
fn orbit_controller_is_parsed() {
    let (c, warnings) = Controller::from_bytes(CONTROLLER).unwrap();
    assert!(warnings.is_empty());
    assert!(c.unknown.is_empty());
    assert_eq!(c.locations[target("Button5").index()], Some((64, 36)));
    assert_eq!(c.locations[target("TriggerRight").index()], Some((456, 8)));
    assert_eq!(c.dpad_access, [Some(DPadAccess::Pov); 4]);
    assert_eq!(
        c.stick_access[0],
        [
            Some(StickAxisAccess {
                axis: AxisSource::X,
                inverted: false
            }),
            Some(StickAxisAccess {
                axis: AxisSource::Y,
                inverted: true
            }),
        ]
    );
    assert_eq!(
        c.trigger_access,
        [
            Some(TriggerAccess {
                axis: AxisSource::Z,
                negative: false,
                full: true
            }),
            None
        ]
    );
    assert_eq!(c.button_names[4].as_deref(), Some("Scan"));
    assert_eq!(c.stick_names[0].as_deref(), Some("Thrust"));
    assert_eq!(c.stick_direction_names[3].as_deref(), Some("Port"));
    assert_eq!(c.trigger_names[1].as_deref(), Some("Zoom In"));
    assert!(c.image.is_none());
}

#[test]
fn orbit_controller_roundtrips_byte_exact() {
    let (c, _) = Controller::from_bytes(CONTROLLER).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&c.to_bytes()),
        String::from_utf8_lossy(CONTROLLER)
    );
    assert_eq!(c.to_bytes(), CONTROLLER);
}

#[test]
fn full_profile_roundtrips() {
    let mut p = Profile {
        key_tap_time: 15,
        ..Profile::default()
    };
    let s = &mut p.sets[1].settings;
    s.name = Some("Fahrzeug".into());
    s.stick_dead_zones = [40, 70];
    s.stick_diagonal_sizes = [30, 60];
    s.trigger_dead_zones = [5, 9];
    s.dpad_mode = DirectionMode::EightWay;
    s.stick_modes = [DirectionMode::FourWay, DirectionMode::Vertical];
    let a = &mut p.sets[1].assignments[target("Stick2UpLeft").index()];
    a.name = Some("Schräg".into());
    a.slots = vec![
        key("Left Shift"),
        Slot::Pause(25),
        Slot::HoldZone(6500),
        Slot::DistanceZone(40),
        key("Mouse Move Up"),
        Slot::CycleStop,
        Slot::TapTime(5),
        Slot::ReleaseZone(100),
    ];
    a.toggle = true;
    a.turbo = true;
    a.turbo_rate = 20;
    a.rumble = true;
    a.rumble_strengths = [10, 200];
    a.set_select = Some(0);
    a.mouse_speed = Some(80);
    a.mouse_mode = MouseMode::Spring;
    let bytes = p.to_bytes();
    let (back, warnings) = Profile::from_bytes(&bytes).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(back, p);
    assert_eq!(back.to_bytes(), bytes);
}

#[test]
fn unicode_profile_uses_utf16() {
    let mut p = Profile::default();
    p.sets[0].settings.name = Some("ゲーム".into());
    let bytes = p.to_bytes();
    assert_eq!(&bytes[..2], &[0xFF, 0xFE]);
    let (back, _) = Profile::from_bytes(&bytes).unwrap();
    assert_eq!(back.sets[0].settings.name.as_deref(), Some("ゲーム"));
}

#[test]
fn clipboard_profile_has_name_and_no_sections() {
    let p = Profile {
        container: Container::Clipboard,
        name: Some("Kopie".into()),
        ..Profile::default()
    };
    let text = String::from_utf8(p.to_bytes()).unwrap();
    assert_eq!(
        text,
        ";--- Xpadder Profile Data ---\r\nDataType=Profile\r\nVersion=2024.05.01\r\nName=Kopie\r\n"
    );
    let (back, _) = Profile::from_bytes(text.as_bytes()).unwrap();
    assert_eq!(back, p);
}

#[test]
fn bad_values_fall_back_with_warnings() {
    let text = ";--- Xpadder Profile File ---\r\nDataType=Profile\r\nSet1DPadMode=Sideways\r\nSet1Button1Slots=Q,Nope\r\nSet1Button1TurboRate=1\r\nSet1Button2SetSelect=0\r\nSet9Button1Slots=Q\r\nFoo=Bar\r\n";
    let (p, warnings) = Profile::from_bytes(text.as_bytes()).unwrap();
    assert_eq!(warnings.len(), 3);
    assert_eq!(p.sets[0].settings.dpad_mode, DirectionMode::Standard);
    let a = p.assignment(0, target("Button1")).unwrap();
    assert_eq!(a.slots, vec![key("Q"), Slot::Unknown]);
    assert_eq!(a.turbo_rate, 10);
    assert_eq!(p.assignment(0, target("Button2")).unwrap().set_select, None);
    assert_eq!(
        p.unknown,
        vec![
            ("Set9Button1Slots".into(), "Q".into()),
            ("Foo".into(), "Bar".into())
        ]
    );
}

#[test]
fn wrong_data_type_is_rejected() {
    assert_eq!(
        Profile::from_bytes(CONTROLLER).unwrap_err(),
        Error::WrongDataType {
            expected: "Profile",
            found: Some("Controller".into())
        }
    );
    assert!(matches!(
        Controller::from_bytes(PROFILE),
        Err(Error::WrongDataType {
            expected: "Controller",
            ..
        })
    ));
}

#[test]
fn controller_with_image_roundtrips() {
    let (mut c, _) = Controller::from_bytes(CONTROLLER).unwrap();
    let mut img = ControllerImage::default();
    for y in 10..20 {
        for x in 100..300 {
            img.set_pixel(x, y, if (x + y) % 9 == 0 { 0x202020 } else { 0xC0C0C0 });
        }
    }
    c.image = Some(img);
    c.trigger_access[1] = Some(TriggerAccess {
        axis: AxisSource::Z,
        negative: true,
        full: true,
    });
    c.dpad_access[0] = Some(DPadAccess::Button(3));
    let bytes = c.to_bytes();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("ImageLine11="));
    assert!(!text.contains("ImageLine10="));
    let (back, warnings) = Controller::from_bytes(&bytes).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(back, c);
}
