use super::slot::Slot;
use super::target::{TARGET_COUNT, Target};
use super::text::{Container, Document, join, parse_bool, parse_list};
use super::{DEFAULT_VERSION, Error, SET_COUNT, Warning};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DirectionMode {
    #[default]
    Standard,
    FourWay,
    Diagonal,
    EightWay,
    Horizontal,
    Vertical,
}

impl DirectionMode {
    const NAMES: [(Self, &'static str); 6] = [
        (Self::Standard, "Standard"),
        (Self::FourWay, "FourWay"),
        (Self::Diagonal, "Diagonal"),
        (Self::EightWay, "EightWay"),
        (Self::Horizontal, "Horizontal"),
        (Self::Vertical, "Vertical"),
    ];

    pub fn name(self) -> &'static str {
        Self::NAMES
            .iter()
            .find(|(m, _)| *m == self)
            .map_or("", |(_, n)| n)
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::NAMES
            .iter()
            .find(|(_, n)| *n == text)
            .map(|(m, _)| *m)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiagonalMode {
    #[default]
    Allow,
    PrioritizeLeftRight,
    PrioritizeUpDown,
    Ignore,
}

impl DiagonalMode {
    const NAMES: [(Self, &'static str); 4] = [
        (Self::Allow, "Allow"),
        (Self::PrioritizeLeftRight, "Prioritize Left/Right"),
        (Self::PrioritizeUpDown, "Prioritize Up/Down"),
        (Self::Ignore, "Ignore"),
    ];

    pub fn name(self) -> &'static str {
        Self::NAMES
            .iter()
            .find(|(m, _)| *m == self)
            .map_or("", |(_, n)| n)
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::NAMES
            .iter()
            .find(|(_, n)| *n == text)
            .map(|(m, _)| *m)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MouseMode {
    #[default]
    LookCamera,
    Cursor,
    Spring,
}

impl MouseMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::LookCamera => "Look/Camera",
            Self::Cursor => "Cursor",
            Self::Spring => "Spring",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::LookCamera, Self::Cursor, Self::Spring]
            .into_iter()
            .find(|m| m.name() == text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetSettings {
    pub name: Option<String>,
    pub stick_dead_zones: [u8; 2],
    pub stick_diagonal_sizes: [u8; 2],
    pub trigger_dead_zones: [u8; 2],
    pub dpad_mode: DirectionMode,
    pub dpad_diagonal_mode: DiagonalMode,
    pub stick_modes: [DirectionMode; 2],
    pub stick_diagonal_modes: [DiagonalMode; 2],
}

impl Default for SetSettings {
    fn default() -> Self {
        Self {
            name: None,
            stick_dead_zones: [64, 64],
            stick_diagonal_sizes: [45, 45],
            trigger_dead_zones: [1, 1],
            dpad_mode: DirectionMode::Standard,
            dpad_diagonal_mode: DiagonalMode::Allow,
            stick_modes: [DirectionMode::Standard; 2],
            stick_diagonal_modes: [DiagonalMode::Allow; 2],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub name: Option<String>,
    pub slots: Vec<Slot>,
    pub toggle: bool,
    pub turbo: bool,
    pub turbo_rate: u8,
    pub rumble: bool,
    pub rumble_strengths: [u8; 2],
    pub set_select: Option<u8>,
    pub mouse_speed: Option<u8>,
    pub mouse_mode: MouseMode,
}

impl Default for Assignment {
    fn default() -> Self {
        Self {
            name: None,
            slots: Vec::new(),
            toggle: false,
            turbo: false,
            turbo_rate: 10,
            rumble: false,
            rumble_strengths: [128, 128],
            set_select: None,
            mouse_speed: None,
            mouse_mode: MouseMode::LookCamera,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Set {
    pub settings: SetSettings,
    pub assignments: Vec<Assignment>,
}

impl Default for Set {
    fn default() -> Self {
        Self {
            settings: SetSettings::default(),
            assignments: vec![Assignment::default(); TARGET_COUNT],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub container: Container,
    pub version: String,
    pub name: Option<String>,
    pub key_tap_time: u8,
    pub sets: Vec<Set>,
    pub unknown: Vec<(String, String)>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            container: Container::File,
            version: DEFAULT_VERSION.to_owned(),
            name: None,
            key_tap_time: 10,
            sets: vec![Set::default(); SET_COUNT],
            unknown: Vec::new(),
        }
    }
}

fn byte(value: &str) -> Option<u8> {
    value.trim().parse().ok()
}

fn byte_pair(value: &str) -> Option<[u8; 2]> {
    let [a, b] = parse_list::<2>(value)?;
    Some([u8::try_from(a).ok()?, u8::try_from(b).ok()?])
}

fn split_set(key: &str) -> Option<(usize, &str)> {
    let rest = key.strip_prefix("Set")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let n: usize = rest[..digits].parse().ok()?;
    (1..=SET_COUNT)
        .contains(&n)
        .then(|| (n - 1, &rest[digits..]))
}

impl Profile {
    pub fn from_bytes(bytes: &[u8]) -> Result<(Self, Vec<Warning>), Error> {
        Self::from_document(&Document::from_bytes(bytes)?)
    }

    pub fn from_document(doc: &Document) -> Result<(Self, Vec<Warning>), Error> {
        let data_type = doc.get("DataType");
        if data_type != Some("Profile") {
            return Err(Error::WrongDataType {
                expected: "Profile",
                found: data_type.map(str::to_owned),
            });
        }
        let mut profile = Self {
            container: Container::detect(doc),
            ..Self::default()
        };
        let mut warnings = Vec::new();
        for (key, value) in doc.entries() {
            if !profile.apply(key, value, &mut warnings) {
                profile.unknown.push((key.to_owned(), value.to_owned()));
            }
        }
        for (s, set) in profile.sets.iter_mut().enumerate() {
            for a in &mut set.assignments {
                if a.set_select
                    .is_some_and(|t| usize::from(t) >= SET_COUNT || usize::from(t) == s)
                {
                    a.set_select = None;
                }
            }
        }
        Ok((profile, warnings))
    }

    fn apply(&mut self, key: &str, value: &str, warnings: &mut Vec<Warning>) -> bool {
        let mut bad = |msg| warnings.push(Warning::new(key, value, msg));
        match key {
            "DataType" => return true,
            "Version" => {
                self.version = value.to_owned();
                return true;
            }
            "Name" => {
                self.name = Some(value.to_owned());
                return true;
            }
            "KeyTapTime" => {
                match byte(value) {
                    Some(v) => self.key_tap_time = v,
                    None => bad(yp_model::i18n::tr(
                        "KeyTapTime ist keine Zahl von 0 bis 255",
                        "KeyTapTime must be a number from 0 to 255",
                    )),
                }
                return true;
            }
            _ => {}
        }
        let Some((s, rest)) = split_set(key) else {
            return false;
        };
        let set = &mut self.sets[s];
        let st = &mut set.settings;
        match rest {
            "Name" => st.name = Some(value.to_owned()),
            "StickDeadZones" => match byte_pair(value) {
                Some(v) => st.stick_dead_zones = v,
                None => bad(yp_model::i18n::tr(
                    "Zwei Zahlen von 0 bis 255 erwartet",
                    "Expected two numbers from 0 to 255",
                )),
            },
            "StickDiagonalSizes" => match byte_pair(value) {
                Some(v) => st.stick_diagonal_sizes = v,
                None => bad(yp_model::i18n::tr(
                    "Zwei Zahlen von 0 bis 255 erwartet",
                    "Expected two numbers from 0 to 255",
                )),
            },
            "TriggerDeadZones" => match byte_pair(value) {
                Some(v) => st.trigger_dead_zones = v,
                None => bad(yp_model::i18n::tr(
                    "Zwei Zahlen von 0 bis 255 erwartet",
                    "Expected two numbers from 0 to 255",
                )),
            },
            "DPadMode" => match DirectionMode::parse(value) {
                Some(m) => st.dpad_mode = m,
                None => bad(yp_model::i18n::tr(
                    "Unbekannter DPad-Modus, Standard wird verwendet",
                    "Unknown D-pad mode. Using the default.",
                )),
            },
            "DPadDiagonalMode" => match DiagonalMode::parse(value) {
                Some(m) => st.dpad_diagonal_mode = m,
                None => bad(yp_model::i18n::tr(
                    "Unbekannter Diagonal-Modus, Allow wird verwendet",
                    "Unknown diagonal mode. Using Allow.",
                )),
            },
            "Stick1Mode" | "Stick2Mode" => {
                let i = usize::from(rest.as_bytes()[5] - b'1');
                match DirectionMode::parse(value) {
                    Some(m) => st.stick_modes[i] = m,
                    None => bad(yp_model::i18n::tr(
                        "Unbekannter Stick-Modus, Standard wird verwendet",
                        "Unknown stick mode. Using the default.",
                    )),
                }
            }
            "Stick1DiagonalMode" | "Stick2DiagonalMode" => {
                let i = usize::from(rest.as_bytes()[5] - b'1');
                match DiagonalMode::parse(value) {
                    Some(m) => st.stick_diagonal_modes[i] = m,
                    None => bad(yp_model::i18n::tr(
                        "Unbekannter Diagonal-Modus, Allow wird verwendet",
                        "Unknown diagonal mode. Using Allow.",
                    )),
                }
            }
            _ => {
                let Some((target, field)) = Target::split_prefix(rest) else {
                    return false;
                };
                let a = &mut set.assignments[target.index()];
                match field {
                    "Name" => a.name = Some(value.to_owned()),
                    "Slots" => {
                        a.slots = Slot::parse_list(value)
                            .into_iter()
                            .map(|s| {
                                s.unwrap_or_else(|| {
                                    bad(yp_model::i18n::tr(
                                        "Unbekannter Slot-Code, wird als UNKNOWN geladen",
                                        "Unrecognized slot code. Loaded as UNKNOWN.",
                                    ));
                                    Slot::Unknown
                                })
                            })
                            .collect();
                    }
                    "Toggle" | "Turbo" | "Rumble" => match parse_bool(value) {
                        Some(v) if field == "Toggle" => a.toggle = v,
                        Some(v) if field == "Turbo" => a.turbo = v,
                        Some(v) => a.rumble = v,
                        None => bad(yp_model::i18n::tr("0 oder 1 erwartet", "Expected 0 or 1")),
                    },
                    "TurboRate" => match byte(value).filter(|v| (2..=250).contains(v)) {
                        Some(v) => a.turbo_rate = v,
                        None => bad(yp_model::i18n::tr(
                            "TurboRate muss zwischen 2 und 250 liegen",
                            "TurboRate must be between 2 and 250",
                        )),
                    },
                    "RumbleStrengths" => match byte_pair(value) {
                        Some(v) => a.rumble_strengths = v,
                        None => bad(yp_model::i18n::tr(
                            "Zwei Zahlen von 0 bis 255 erwartet",
                            "Expected two numbers from 0 to 255",
                        )),
                    },
                    "SetSelect" => match byte(value) {
                        Some(255) => a.set_select = None,
                        Some(v) => a.set_select = Some(v),
                        None => bad(yp_model::i18n::tr(
                            "SetSelect ist keine Zahl von 0 bis 255",
                            "SetSelect must be a number from 0 to 255",
                        )),
                    },
                    "MouseSpeed" => match byte(value).filter(|v| *v >= 1) {
                        Some(v) => a.mouse_speed = Some(v),
                        None => bad(yp_model::i18n::tr(
                            "MouseSpeed muss zwischen 1 und 255 liegen",
                            "MouseSpeed must be between 1 and 255",
                        )),
                    },
                    "MouseMode" => match MouseMode::parse(value) {
                        Some(m) => a.mouse_mode = m,
                        None => bad(yp_model::i18n::tr(
                            "Unbekannter Mausmodus, Look/Camera wird verwendet",
                            "Unknown mouse mode. Using Look/Camera.",
                        )),
                    },
                    _ => return false,
                }
            }
        }
        true
    }

    pub fn to_document(&self) -> Document {
        let c = self.container;
        let mut doc = Document::default();
        doc.raw(c.header("Profile"));
        doc.entry("DataType", "Profile");
        doc.entry("Version", &self.version);
        if c == Container::Clipboard
            && let Some(name) = &self.name
        {
            doc.entry("Name", name);
        }
        doc.section(c, "Profile Settings");
        if self.key_tap_time != 10 {
            doc.entry("KeyTapTime", self.key_tap_time.to_string());
        }
        doc.section(c, "Set Settings");
        let defaults = SetSettings::default();
        for (i, set) in self.sets.iter().enumerate() {
            let p = format!("Set{}", i + 1);
            let st = &set.settings;
            if let Some(name) = &st.name {
                doc.entry(format!("{p}Name"), name);
            }
            if st.stick_dead_zones != defaults.stick_dead_zones {
                doc.entry(format!("{p}StickDeadZones"), join(&st.stick_dead_zones));
            }
            if st.stick_diagonal_sizes != defaults.stick_diagonal_sizes {
                doc.entry(
                    format!("{p}StickDiagonalSizes"),
                    join(&st.stick_diagonal_sizes),
                );
            }
            if st.trigger_dead_zones != defaults.trigger_dead_zones {
                doc.entry(format!("{p}TriggerDeadZones"), join(&st.trigger_dead_zones));
            }
            if st.dpad_mode != DirectionMode::Standard {
                doc.entry(format!("{p}DPadMode"), st.dpad_mode.name());
            }
            if st.dpad_diagonal_mode != DiagonalMode::Allow {
                doc.entry(format!("{p}DPadDiagonalMode"), st.dpad_diagonal_mode.name());
            }
            for n in 0..2 {
                if st.stick_modes[n] != DirectionMode::Standard {
                    doc.entry(format!("{p}Stick{}Mode", n + 1), st.stick_modes[n].name());
                }
                if st.stick_diagonal_modes[n] != DiagonalMode::Allow {
                    doc.entry(
                        format!("{p}Stick{}DiagonalMode", n + 1),
                        st.stick_diagonal_modes[n].name(),
                    );
                }
            }
        }
        doc.section(c, "Assignments");
        let base = Assignment::default();
        for (i, set) in self.sets.iter().enumerate() {
            for (target, a) in Target::all().zip(&set.assignments) {
                let p = format!("Set{}{target}", i + 1);
                if let Some(name) = &a.name {
                    doc.entry(format!("{p}Name"), name);
                }
                if !a.slots.is_empty() {
                    doc.entry(format!("{p}Slots"), Slot::format_list(&a.slots));
                }
                if a.toggle {
                    doc.entry(format!("{p}Toggle"), "1");
                }
                if a.turbo {
                    doc.entry(format!("{p}Turbo"), "1");
                }
                if a.turbo_rate != base.turbo_rate {
                    doc.entry(format!("{p}TurboRate"), a.turbo_rate.to_string());
                }
                if a.rumble {
                    doc.entry(format!("{p}Rumble"), "1");
                }
                if a.rumble_strengths != base.rumble_strengths {
                    doc.entry(format!("{p}RumbleStrengths"), join(&a.rumble_strengths));
                }
                if let Some(t) = a.set_select {
                    doc.entry(format!("{p}SetSelect"), t.to_string());
                }
                if let Some(speed) = a.mouse_speed {
                    doc.entry(format!("{p}MouseSpeed"), speed.to_string());
                }
                if a.mouse_mode != MouseMode::LookCamera {
                    doc.entry(format!("{p}MouseMode"), a.mouse_mode.name());
                }
            }
        }
        for (k, v) in &self.unknown {
            doc.entry(k, v);
        }
        doc
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.to_document().to_bytes()
    }

    pub fn assignment(&self, set: usize, target: Target) -> Option<&Assignment> {
        self.sets.get(set).map(|s| &s.assignments[target.index()])
    }
}
