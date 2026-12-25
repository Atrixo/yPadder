use std::sync::LazyLock;
use yp_model::keys::by_code;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    None,
    Key,
    MouseMove,
    MouseButton,
    MouseWheel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInfo {
    pub name: &'static str,
    pub kind: KeyKind,
    pub modifier: bool,
    pub scancode: u8,
    pub extended: bool,
    pub vk: u8,
}

static KEYS: LazyLock<[KeyInfo; 134]> = LazyLock::new(|| std::array::from_fn(resolve));

fn pointer(name: &'static str, kind: KeyKind, index: usize) -> KeyInfo {
    KeyInfo {
        name,
        kind,
        scancode: index as u8,
        extended: false,
        modifier: false,
        vk: 0,
    }
}

fn keyboard(name: &'static str, code: &str, vk: u8) -> KeyInfo {
    let key = by_code(code).expect("missing native keyboard code").key;
    KeyInfo {
        name,
        kind: KeyKind::Key,
        scancode: u8::try_from(key.scancode).expect("keyboard scan code exceeds one byte"),
        extended: key.extended,
        modifier: matches!(
            code,
            "ShiftLeft"
                | "ShiftRight"
                | "ControlLeft"
                | "ControlRight"
                | "AltLeft"
                | "AltRight"
                | "MetaLeft"
                | "MetaRight"
        ),
        vk,
    }
}

fn media(name: &'static str, scancode: u8, vk: u8) -> KeyInfo {
    KeyInfo {
        name,
        kind: KeyKind::Key,
        scancode,
        extended: true,
        modifier: false,
        vk,
    }
}

fn resolve(id: usize) -> KeyInfo {
    match id {
        0 => pointer("None", KeyKind::None, 0),
        1..=4 => {
            let names = [
                "Mouse Move Up",
                "Mouse Move Right",
                "Mouse Move Down",
                "Mouse Move Left",
            ];
            pointer(names[id - 1], KeyKind::MouseMove, id - 1)
        }
        5..=9 => {
            let names = [
                "Left Mouse Button (1)",
                "Right Mouse Button (2)",
                "Middle Mouse Button (3)",
                "Extra Mouse Button (4)",
                "Extra Mouse Button (5)",
            ];
            pointer(names[id - 5], KeyKind::MouseButton, id - 5)
        }
        10..=13 => {
            let names = [
                "Mouse Wheel Up",
                "Mouse Wheel Right",
                "Mouse Wheel Down",
                "Mouse Wheel Left",
            ];
            pointer(names[id - 10], KeyKind::MouseWheel, id - 10)
        }
        14 => keyboard("Arrow Up", "ArrowUp", 0x26),
        15 => keyboard("Arrow Right", "ArrowRight", 0x27),
        16 => keyboard("Arrow Down", "ArrowDown", 0x28),
        17 => keyboard("Arrow Left", "ArrowLeft", 0x25),
        18..=43 => {
            let i = id - 18;
            let name = &"ABCDEFGHIJKLMNOPQRSTUVWXYZ"[i..=i];
            keyboard(name, &format!("Key{name}"), name.as_bytes()[0])
        }
        44..=53 => {
            let names = [
                "NumPad 0", "NumPad 1", "NumPad 2", "NumPad 3", "NumPad 4", "NumPad 5", "NumPad 6",
                "NumPad 7", "NumPad 8", "NumPad 9",
            ];
            let digit = id - 44;
            keyboard(names[digit], &format!("Numpad{digit}"), 0x60 + digit as u8)
        }
        54 => keyboard("Num Lock", "NumLock", 0x90),
        55 => keyboard("NumPad /", "NumpadDivide", 0x6F),
        56 => keyboard("NumPad *", "NumpadMultiply", 0x6A),
        57 => keyboard("NumPad -", "NumpadSubtract", 0x6D),
        58 => keyboard("NumPad +", "NumpadAdd", 0x6B),
        59 => keyboard("NumPad Enter", "NumpadEnter", 0),
        60 => keyboard("NumPad Dot", "NumpadDecimal", 0x6E),
        61..=70 => {
            let i = id - 61;
            let name = &"1234567890"[i..=i];
            keyboard(name, &format!("Digit{name}"), name.as_bytes()[0])
        }
        71..=82 => {
            let names = [
                "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
            ];
            let i = id - 71;
            keyboard(names[i], names[i], 0x70 + i as u8)
        }
        83 => keyboard("Backspace", "Backspace", 0x08),
        84 => keyboard("Caps Lock", "CapsLock", 0x14),
        85 => keyboard("Enter", "Enter", 0x0D),
        86 => keyboard("Escape", "Escape", 0x1B),
        87 => keyboard("Scroll Lock", "ScrollLock", 0x91),
        88 => keyboard("Space", "Space", 0x20),
        89 => keyboard("Tab", "Tab", 0x09),
        90 => keyboard("Apostrophe", "Quote", 0xC0),
        91 => keyboard("Back-Slash[UK] (US use #)", "IntlBackslash", 0xDC),
        92 => keyboard("Back-Slash[US]/Hash[UK]", "Backslash", 0xDE),
        93 => keyboard("Back-Tick", "Backquote", 0xDF),
        94 => keyboard("Comma", "Comma", 0xBC),
        95 => keyboard("Dot", "Period", 0xBE),
        96 => keyboard("Equals", "Equal", 0xBB),
        97 => keyboard("Forward-Slash", "Slash", 0xBF),
        98 => keyboard("Left Square Bracket", "BracketLeft", 0xDB),
        99 => keyboard("Minus", "Minus", 0xBD),
        100 => keyboard("Right Square Bracket", "BracketRight", 0xDD),
        101 => keyboard("Semi-Colon", "Semicolon", 0xBA),
        102 => keyboard("Left Shift", "ShiftLeft", 0xA0),
        103 => keyboard("Right Shift", "ShiftRight", 0xA1),
        104 => keyboard("Left Control", "ControlLeft", 0xA2),
        105 => keyboard("Right Control", "ControlRight", 0xA3),
        106 => keyboard("Alt", "AltLeft", 0xA4),
        107 => keyboard("Alt Gr", "AltRight", 0),
        108 => keyboard("Home", "Home", 0x24),
        109 => keyboard("End", "End", 0x23),
        110 => keyboard("Page Up", "PageUp", 0x21),
        111 => keyboard("Page Down", "PageDown", 0x22),
        112 => keyboard("Insert", "Insert", 0x2D),
        113 => keyboard("Delete", "Delete", 0x2E),
        114 => keyboard("Windows Logo Left", "MetaLeft", 0x5B),
        115 => keyboard("Windows Logo Right", "MetaRight", 0x5C),
        116 => keyboard("Windows Menu", "ContextMenu", 0x5D),
        117 => keyboard("Media Volume Mute", "AudioVolumeMute", 0xAD),
        118 => keyboard("Media Volume Down", "AudioVolumeDown", 0xAE),
        119 => keyboard("Media Volume Up", "AudioVolumeUp", 0xAF),
        120 => keyboard("Media Play/Pause", "MediaPlayPause", 0xB3),
        121 => keyboard("Media Stop", "MediaStop", 0xB2),
        122 => keyboard("Media Previous Track", "MediaTrackPrevious", 0xB1),
        123 => keyboard("Media Next Track", "MediaTrackNext", 0xB0),
        124 => media("Media My Computer", 0x6B, 0xB6),
        125 => media("Media Email", 0x6C, 0xB4),
        126 => media("Media Calculator", 0x21, 0xB7),
        127 => keyboard("Media Browser Back", "BrowserBack", 0xA6),
        128 => keyboard("Media Browser Forward", "BrowserForward", 0xA7),
        129 => media("Media Browser Stop", 0x68, 0xA9),
        130 => keyboard("Media Browser Refresh", "BrowserRefresh", 0xA8),
        131 => media("Media Browser Search", 0x65, 0xAA),
        132 => media("Media Browser Favorites", 0x66, 0xAB),
        133 => keyboard("Media Browser Home", "BrowserHome", 0xAC),
        _ => unreachable!(),
    }
}

pub fn key(code: u8) -> Option<&'static KeyInfo> {
    KEYS.get(usize::from(code))
}

pub fn key_code(name: &str) -> Option<u8> {
    KEYS.iter()
        .position(|k| k.name == name)
        .and_then(|i| u8::try_from(i).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_unique_names() {
        for (i, k) in KEYS.iter().enumerate() {
            assert_eq!(key_code(k.name), Some(i as u8), "{}", k.name);
        }
    }

    #[test]
    fn file_ids_distinguish_keyboard_rows_and_extended_keys() {
        for (id, name, scan, extended, vk) in [
            (18, "A", 0x1E, false, 0x41),
            (43, "Z", 0x2C, false, 0x5A),
            (44, "NumPad 0", 0x52, false, 0x60),
            (53, "NumPad 9", 0x49, false, 0x69),
            (59, "NumPad Enter", 0x1C, true, 0),
            (61, "1", 0x02, false, 0x31),
            (70, "0", 0x0B, false, 0x30),
            (71, "F1", 0x3B, false, 0x70),
            (82, "F12", 0x58, false, 0x7B),
            (85, "Enter", 0x1C, false, 0x0D),
            (107, "Alt Gr", 0x38, true, 0),
            (126, "Media Calculator", 0x21, true, 0xB7),
            (133, "Media Browser Home", 0x32, true, 0xAC),
        ] {
            let k = key(id).unwrap();
            assert_eq!(
                (k.name, k.scancode, k.extended, k.vk),
                (name, scan, extended, vk)
            );
        }
        let modifiers: Vec<_> = (0..=133).filter(|&id| key(id).unwrap().modifier).collect();
        assert_eq!(modifiers, [102, 103, 104, 105, 106, 107, 114, 115]);
    }

    #[test]
    fn known_entries() {
        let space = key(key_code("Space").unwrap()).unwrap();
        assert_eq!((space.scancode, space.extended), (0x39, false));
        let up = key(key_code("Arrow Up").unwrap()).unwrap();
        assert_eq!((up.scancode, up.extended, up.vk), (0x48, true, 0x26));
        assert_eq!(key(5).unwrap().kind, KeyKind::MouseButton);
        assert!(key(134).is_none());
    }
}
