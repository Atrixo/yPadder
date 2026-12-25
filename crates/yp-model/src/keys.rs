use crate::mapping::KeyCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyDef {
    pub code: &'static str,
    pub label: &'static str,
    pub key: KeyCode,
}

const fn k(code: &'static str, label: &'static str, scancode: u16, extended: bool) -> KeyDef {
    KeyDef {
        code,
        label,
        key: KeyCode { scancode, extended },
    }
}

pub const KEYS: &[KeyDef] = &[
    k("KeyA", "A", 0x1E, false),
    k("KeyB", "B", 0x30, false),
    k("KeyC", "C", 0x2E, false),
    k("KeyD", "D", 0x20, false),
    k("KeyE", "E", 0x12, false),
    k("KeyF", "F", 0x21, false),
    k("KeyG", "G", 0x22, false),
    k("KeyH", "H", 0x23, false),
    k("KeyI", "I", 0x17, false),
    k("KeyJ", "J", 0x24, false),
    k("KeyK", "K", 0x25, false),
    k("KeyL", "L", 0x26, false),
    k("KeyM", "M", 0x32, false),
    k("KeyN", "N", 0x31, false),
    k("KeyO", "O", 0x18, false),
    k("KeyP", "P", 0x19, false),
    k("KeyQ", "Q", 0x10, false),
    k("KeyR", "R", 0x13, false),
    k("KeyS", "S", 0x1F, false),
    k("KeyT", "T", 0x14, false),
    k("KeyU", "U", 0x16, false),
    k("KeyV", "V", 0x2F, false),
    k("KeyW", "W", 0x11, false),
    k("KeyX", "X", 0x2D, false),
    k("KeyY", "Y", 0x15, false),
    k("KeyZ", "Z", 0x2C, false),
    k("Digit1", "1", 0x02, false),
    k("Digit2", "2", 0x03, false),
    k("Digit3", "3", 0x04, false),
    k("Digit4", "4", 0x05, false),
    k("Digit5", "5", 0x06, false),
    k("Digit6", "6", 0x07, false),
    k("Digit7", "7", 0x08, false),
    k("Digit8", "8", 0x09, false),
    k("Digit9", "9", 0x0A, false),
    k("Digit0", "0", 0x0B, false),
    k("Escape", "Esc", 0x01, false),
    k("Minus", "-", 0x0C, false),
    k("Equal", "=", 0x0D, false),
    k("Backspace", "Rücktaste", 0x0E, false),
    k("Tab", "Tab", 0x0F, false),
    k("BracketLeft", "[", 0x1A, false),
    k("BracketRight", "]", 0x1B, false),
    k("Enter", "Enter", 0x1C, false),
    k("ControlLeft", "Strg links", 0x1D, false),
    k("Semicolon", ";", 0x27, false),
    k("Quote", "'", 0x28, false),
    k("Backquote", "^", 0x29, false),
    k("ShiftLeft", "Shift links", 0x2A, false),
    k("Backslash", "#", 0x2B, false),
    k("Comma", ",", 0x33, false),
    k("Period", ".", 0x34, false),
    k("Slash", "-/_", 0x35, false),
    k("ShiftRight", "Shift rechts", 0x36, false),
    k("AltLeft", "Alt", 0x38, false),
    k("Space", "Leertaste", 0x39, false),
    k("CapsLock", "Feststell", 0x3A, false),
    k("F1", "F1", 0x3B, false),
    k("F2", "F2", 0x3C, false),
    k("F3", "F3", 0x3D, false),
    k("F4", "F4", 0x3E, false),
    k("F5", "F5", 0x3F, false),
    k("F6", "F6", 0x40, false),
    k("F7", "F7", 0x41, false),
    k("F8", "F8", 0x42, false),
    k("F9", "F9", 0x43, false),
    k("F10", "F10", 0x44, false),
    k("F11", "F11", 0x57, false),
    k("F12", "F12", 0x58, false),
    k("F13", "F13", 0x64, false),
    k("F14", "F14", 0x65, false),
    k("F15", "F15", 0x66, false),
    k("F16", "F16", 0x67, false),
    k("F17", "F17", 0x68, false),
    k("F18", "F18", 0x69, false),
    k("F19", "F19", 0x6A, false),
    k("F20", "F20", 0x6B, false),
    k("F21", "F21", 0x6C, false),
    k("F22", "F22", 0x6D, false),
    k("F23", "F23", 0x6E, false),
    k("F24", "F24", 0x76, false),
    k("IntlBackslash", "<", 0x56, false),
    k("NumLock", "Num", 0x45, false),
    k("ScrollLock", "Rollen", 0x46, false),
    k("Numpad0", "Num 0", 0x52, false),
    k("Numpad1", "Num 1", 0x4F, false),
    k("Numpad2", "Num 2", 0x50, false),
    k("Numpad3", "Num 3", 0x51, false),
    k("Numpad4", "Num 4", 0x4B, false),
    k("Numpad5", "Num 5", 0x4C, false),
    k("Numpad6", "Num 6", 0x4D, false),
    k("Numpad7", "Num 7", 0x47, false),
    k("Numpad8", "Num 8", 0x48, false),
    k("Numpad9", "Num 9", 0x49, false),
    k("NumpadMultiply", "Num *", 0x37, false),
    k("NumpadSubtract", "Num -", 0x4A, false),
    k("NumpadAdd", "Num +", 0x4E, false),
    k("NumpadDecimal", "Num ,", 0x53, false),
    k("NumpadDivide", "Num /", 0x35, true),
    k("NumpadEnter", "Num Enter", 0x1C, true),
    k("ControlRight", "Strg rechts", 0x1D, true),
    k("AltRight", "Alt Gr", 0x38, true),
    k("PrintScreen", "Druck", 0x37, true),
    k("Home", "Pos1", 0x47, true),
    k("End", "Ende", 0x4F, true),
    k("PageUp", "Bild ↑", 0x49, true),
    k("PageDown", "Bild ↓", 0x51, true),
    k("Insert", "Einfg", 0x52, true),
    k("Delete", "Entf", 0x53, true),
    k("ArrowUp", "Pfeil ↑", 0x48, true),
    k("ArrowDown", "Pfeil ↓", 0x50, true),
    k("ArrowLeft", "Pfeil ←", 0x4B, true),
    k("ArrowRight", "Pfeil →", 0x4D, true),
    k("MetaLeft", "Win links", 0x5B, true),
    k("MetaRight", "Win rechts", 0x5C, true),
    k("ContextMenu", "Menü", 0x5D, true),
    k("AudioVolumeMute", "Lautlos", 0x20, true),
    k("AudioVolumeDown", "Leiser", 0x2E, true),
    k("AudioVolumeUp", "Lauter", 0x30, true),
    k("MediaPlayPause", "Play/Pause", 0x22, true),
    k("MediaStop", "Stopp", 0x24, true),
    k("MediaTrackPrevious", "Titel zurück", 0x10, true),
    k("MediaTrackNext", "Titel vor", 0x19, true),
    k("BrowserBack", "Browser zurück", 0x6A, true),
    k("BrowserForward", "Browser vor", 0x69, true),
    k("BrowserRefresh", "Neu laden", 0x67, true),
    k("BrowserHome", "Startseite", 0x32, true),
];

pub fn by_code(code: &str) -> Option<&'static KeyDef> {
    KEYS.iter().find(|d| d.code == code)
}

pub fn by_key(key: KeyCode) -> Option<&'static KeyDef> {
    KEYS.iter().find(|d| d.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_scancodes_are_unique() {
        for (i, a) in KEYS.iter().enumerate() {
            for b in &KEYS[i + 1..] {
                assert_ne!(a.code, b.code);
                assert_ne!(a.key, b.key, "{} / {}", a.code, b.code);
            }
        }
    }

    #[test]
    fn lookups() {
        assert_eq!(by_code("Space").unwrap().key.scancode, 0x39);
        assert_eq!(
            by_key(KeyCode {
                scancode: 0x48,
                extended: true
            })
            .unwrap()
            .code,
            "ArrowUp"
        );
        assert!(by_code("Nope").is_none());
    }
}
