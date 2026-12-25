use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Button {
    South,
    East,
    West,
    North,
    LeftShoulder,
    RightShoulder,
    Back,
    Start,
    Guide,
    LeftStick,
    RightStick,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    Touchpad,
    RightPaddle1,
    LeftPaddle1,
    RightPaddle2,
    LeftPaddle2,
    Misc1,
    Misc2,
    Misc3,
    Misc4,
    Misc5,
    Misc6,
    Extra11,
    Extra12,
    Extra13,
    Extra14,
    Extra15,
    Extra16,
    Extra17,
    Extra18,
    Extra19,
    Extra20,
    Extra21,
    Extra22,
    Extra23,
    Extra24,
    Extra25,
    Extra26,
    Extra27,
    Extra28,
    Extra29,
    Extra30,
    Extra31,
    Extra32,
}

impl Button {
    pub const ALL: [Self; 48] = [
        Self::South,
        Self::East,
        Self::West,
        Self::North,
        Self::LeftShoulder,
        Self::RightShoulder,
        Self::Back,
        Self::Start,
        Self::Guide,
        Self::LeftStick,
        Self::RightStick,
        Self::DPadUp,
        Self::DPadDown,
        Self::DPadLeft,
        Self::DPadRight,
        Self::Touchpad,
        Self::RightPaddle1,
        Self::LeftPaddle1,
        Self::RightPaddle2,
        Self::LeftPaddle2,
        Self::Misc1,
        Self::Misc2,
        Self::Misc3,
        Self::Misc4,
        Self::Misc5,
        Self::Misc6,
        Self::Extra11,
        Self::Extra12,
        Self::Extra13,
        Self::Extra14,
        Self::Extra15,
        Self::Extra16,
        Self::Extra17,
        Self::Extra18,
        Self::Extra19,
        Self::Extra20,
        Self::Extra21,
        Self::Extra22,
        Self::Extra23,
        Self::Extra24,
        Self::Extra25,
        Self::Extra26,
        Self::Extra27,
        Self::Extra28,
        Self::Extra29,
        Self::Extra30,
        Self::Extra31,
        Self::Extra32,
    ];

    fn bit(self) -> u64 {
        1 << self as u32
    }

    pub fn xbox_label(self) -> &'static str {
        match self {
            Self::South => "A",
            Self::East => "B",
            Self::West => "X",
            Self::North => "Y",
            Self::LeftShoulder => "LB",
            Self::RightShoulder => "RB",
            Self::Back => "View",
            Self::Start => "Menu",
            Self::Guide => "Guide",
            Self::LeftStick => "LS",
            Self::RightStick => "RS",
            Self::DPadUp => "Hoch",
            Self::DPadDown => "Runter",
            Self::DPadLeft => "Links",
            Self::DPadRight => "Rechts",
            Self::Touchpad => "Touchpad",
            Self::RightPaddle1 => "R1",
            Self::LeftPaddle1 => "L1",
            Self::RightPaddle2 => "R2",
            Self::LeftPaddle2 => "L2",
            Self::Misc1 => "Misc1",
            Self::Misc2 => "Misc2",
            Self::Misc3 => "Misc3",
            Self::Misc4 => "Misc4",
            Self::Misc5 => "Misc5",
            Self::Misc6 => "Misc6",
            Self::Extra11 => "X11",
            Self::Extra12 => "X12",
            Self::Extra13 => "X13",
            Self::Extra14 => "X14",
            Self::Extra15 => "X15",
            Self::Extra16 => "X16",
            Self::Extra17 => "X17",
            Self::Extra18 => "X18",
            Self::Extra19 => "X19",
            Self::Extra20 => "X20",
            Self::Extra21 => "X21",
            Self::Extra22 => "X22",
            Self::Extra23 => "X23",
            Self::Extra24 => "X24",
            Self::Extra25 => "X25",
            Self::Extra26 => "X26",
            Self::Extra27 => "X27",
            Self::Extra28 => "X28",
            Self::Extra29 => "X29",
            Self::Extra30 => "X30",
            Self::Extra31 => "X31",
            Self::Extra32 => "X32",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Buttons(u64);

impl Buttons {
    pub fn is_pressed(self, button: Button) -> bool {
        self.0 & button.bit() != 0
    }

    pub fn set(&mut self, button: Button, pressed: bool) {
        if pressed {
            self.0 |= button.bit();
        } else {
            self.0 &= !button.bit();
        }
    }

    pub fn pressed(self) -> impl Iterator<Item = Button> {
        Button::ALL.into_iter().filter(move |b| self.is_pressed(*b))
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl FromIterator<Button> for Buttons {
    fn from_iter<I: IntoIterator<Item = Button>>(iter: I) -> Self {
        let mut b = Self::default();
        for button in iter {
            b.set(button, true);
        }
        b
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stick {
    pub x: f32,
    pub y: f32,
}

impl Stick {
    pub fn magnitude(self) -> f32 {
        self.x.hypot(self.y).min(1.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Touch {
    pub down: bool,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GamepadState {
    pub gyro_present: bool,
    pub gyro: [f32; 3],
    pub touch: [Touch; 2],
    pub buttons: Buttons,
    pub left_stick: Stick,
    pub right_stick: Stick,
    pub left_trigger: f32,
    pub right_trigger: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DeviceId {
    XInput(u8),
    Sdl(u32),
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::XInput(slot) => write!(f, "xinput:{slot}"),
            Self::Sdl(id) => write!(f, "sdl:{id}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Gamepad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeviceFamily {
    #[default]
    Generic,
    Xbox,
    PlayStation,
    Nintendo,
    Steam,
}

impl DeviceFamily {
    pub fn id(self) -> &'static str {
        match self {
            Self::Generic => "generic",
            Self::Xbox => "xbox",
            Self::PlayStation => "playstation",
            Self::Nintendo => "nintendo",
            Self::Steam => "steam",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: DeviceId,
    pub key: String,
    pub name: String,
    pub kind: DeviceKind,
    pub family: DeviceFamily,
    pub rumble: bool,
    pub gyro: bool,
    pub touchpad: bool,
    pub bluetooth: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_bitset() {
        let mut b: Buttons = [Button::South, Button::DPadLeft].into_iter().collect();
        assert!(b.is_pressed(Button::South));
        assert!(!b.is_pressed(Button::East));
        b.set(Button::South, false);
        assert_eq!(b.pressed().collect::<Vec<_>>(), vec![Button::DPadLeft]);
    }

    #[test]
    fn stick_magnitude_is_clamped() {
        assert_eq!(Stick { x: 1.0, y: 1.0 }.magnitude(), 1.0);
        assert!((Stick { x: 0.3, y: 0.4 }.magnitude() - 0.5).abs() < 1e-6);
    }
}
