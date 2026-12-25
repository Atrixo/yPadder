use super::image::{ControllerImage, IMAGE_HEIGHT};
use super::target::{Direction, Side, TARGET_COUNT, Target};
use super::text::{Container, Document, parse_list};
use super::{DEFAULT_VERSION, Error, Warning};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisSource {
    X,
    Y,
    Z,
    Rx,
    Ry,
    Rz,
    Slider1,
    Slider2,
}

impl AxisSource {
    pub const ALL: [Self; 8] = [
        Self::X,
        Self::Y,
        Self::Z,
        Self::Rx,
        Self::Ry,
        Self::Rz,
        Self::Slider1,
        Self::Slider2,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::X => "Axis X",
            Self::Y => "Axis Y",
            Self::Z => "Axis Z",
            Self::Rx => "Axis RX",
            Self::Ry => "Axis RY",
            Self::Rz => "Axis RZ",
            Self::Slider1 => "Slider 1",
            Self::Slider2 => "Slider 2",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.name() == text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DPadAccess {
    Axis(AxisSource),
    Button(u8),
    Pov,
}

impl DPadAccess {
    fn format(self) -> String {
        match self {
            Self::Axis(a) => a.name().to_owned(),
            Self::Button(n) => format!("Button {n}"),
            Self::Pov => "POV".to_owned(),
        }
    }

    fn parse(text: &str) -> Option<Self> {
        if text == "POV" {
            return Some(Self::Pov);
        }
        if let Some(n) = text.strip_prefix("Button ") {
            return n.trim().parse().ok().filter(|n| *n >= 1).map(Self::Button);
        }
        AxisSource::parse(text).map(Self::Axis)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StickAxisAccess {
    pub axis: AxisSource,
    pub inverted: bool,
}

impl StickAxisAccess {
    fn format(self) -> String {
        let suffix = if self.inverted { " Inverted" } else { "" };
        format!("{}{suffix}", self.axis.name())
    }

    fn parse(text: &str) -> Option<Self> {
        let (axis, inverted) = match text.strip_suffix(" Inverted") {
            Some(a) => (a, true),
            None => (text, false),
        };
        AxisSource::parse(axis).map(|axis| Self { axis, inverted })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerAccess {
    pub axis: AxisSource,
    pub negative: bool,
    pub full: bool,
}

impl TriggerAccess {
    fn format(self) -> String {
        let mut s = self.axis.name().to_owned();
        if self.negative {
            s.push_str(" -");
        }
        if self.full {
            s.push_str(" Full");
        }
        s
    }

    fn parse(text: &str) -> Option<Self> {
        let (rest, full) = match text.strip_suffix(" Full") {
            Some(r) => (r, true),
            None => (text, false),
        };
        let (axis, negative) = match rest.strip_suffix(" -") {
            Some(a) => (a, true),
            None => (rest, false),
        };
        AxisSource::parse(axis).map(|axis| Self {
            axis,
            negative,
            full,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Controller {
    pub container: Container,
    pub version: String,
    pub name: Option<String>,
    pub locations: Vec<Option<(i32, i32)>>,
    pub dpad_access: [Option<DPadAccess>; 4],
    pub stick_access: [[Option<StickAxisAccess>; 2]; 2],
    pub trigger_access: [Option<TriggerAccess>; 2],
    pub button_names: Vec<Option<String>>,
    pub dpad_name: Option<String>,
    pub dpad_direction_names: [Option<String>; 4],
    pub stick_names: [Option<String>; 2],
    pub stick_direction_names: [Option<String>; 4],
    pub trigger_names: [Option<String>; 2],
    pub image: Option<ControllerImage>,
    pub unknown: Vec<(String, String)>,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            container: Container::File,
            version: DEFAULT_VERSION.to_owned(),
            name: None,
            locations: vec![None; TARGET_COUNT],
            dpad_access: [None; 4],
            stick_access: [[None; 2]; 2],
            trigger_access: [None; 2],
            button_names: vec![None; 32],
            dpad_name: None,
            dpad_direction_names: Default::default(),
            stick_names: Default::default(),
            stick_direction_names: Default::default(),
            trigger_names: Default::default(),
            image: None,
            unknown: Vec::new(),
        }
    }
}

fn dir_index(name: &str) -> Option<usize> {
    Direction::CARDINAL.iter().position(|d| d.name() == name)
}

fn side_index(name: &str) -> Option<usize> {
    Side::ALL.iter().position(|s| s.name() == name)
}

fn stick_index(text: &str) -> Option<(usize, &str)> {
    let rest = text.strip_prefix("Stick")?;
    match rest.as_bytes().first()? {
        b'1' => Some((0, &rest[1..])),
        b'2' => Some((1, &rest[1..])),
        _ => None,
    }
}

impl Controller {
    pub fn from_bytes(bytes: &[u8]) -> Result<(Self, Vec<Warning>), Error> {
        Self::from_document(&Document::from_bytes(bytes)?)
    }

    pub fn from_document(doc: &Document) -> Result<(Self, Vec<Warning>), Error> {
        let data_type = doc.get("DataType");
        if data_type != Some("Controller") {
            return Err(Error::WrongDataType {
                expected: "Controller",
                found: data_type.map(str::to_owned),
            });
        }
        let mut c = Self {
            container: Container::detect(doc),
            ..Self::default()
        };
        let mut warnings = Vec::new();
        for (key, value) in doc.entries() {
            if !c.apply(key, value, &mut warnings) {
                c.unknown.push((key.to_owned(), value.to_owned()));
            }
        }
        Ok((c, warnings))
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
            "DPadName" => {
                self.dpad_name = Some(value.to_owned());
                return true;
            }
            _ => {}
        }
        if let Some(row) = key.strip_prefix("ImageLine") {
            let Some(y) = row
                .parse::<usize>()
                .ok()
                .filter(|y| (1..=IMAGE_HEIGHT).contains(y))
            else {
                return false;
            };
            let img = self.image.get_or_insert_with(ControllerImage::default);
            if !img.set_row_from_line(y - 1, value) {
                bad(yp_model::i18n::tr(
                    "Ungültige Bildzeile, wird transparent geladen",
                    "Invalid image row. Using transparency.",
                ));
            }
            return true;
        }
        if let Some(prefix) = key.strip_suffix("Location") {
            let Some(t) = Target::from_name(prefix).filter(|t| t.has_location()) else {
                return false;
            };
            match parse_list::<2>(value)
                .and_then(|[x, y]| Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?)))
            {
                Some(p) => self.locations[t.index()] = Some(p),
                None => bad(yp_model::i18n::tr(
                    "Position x,y erwartet",
                    "Expected an x,y position",
                )),
            }
            return true;
        }
        if let Some(prefix) = key.strip_suffix("Access") {
            if let Some(d) = prefix.strip_prefix("DPad").and_then(dir_index) {
                match DPadAccess::parse(value) {
                    Some(a) => self.dpad_access[d] = Some(a),
                    None => bad(yp_model::i18n::tr(
                        "Ungültiger DPad-Zugriff, wird als keiner geladen",
                        "Invalid D-pad assignment. Left unassigned.",
                    )),
                }
                return true;
            }
            if let Some((n, axis)) = stick_index(prefix) {
                let i = match axis {
                    "X" => 0,
                    "Y" => 1,
                    _ => return false,
                };
                match StickAxisAccess::parse(value) {
                    Some(a) => self.stick_access[n][i] = Some(a),
                    None => bad(yp_model::i18n::tr(
                        "Ungültiger Stick-Zugriff, wird als keiner geladen",
                        "Invalid stick assignment. Left unassigned.",
                    )),
                }
                return true;
            }
            if let Some(s) = prefix.strip_prefix("Trigger").and_then(side_index) {
                match TriggerAccess::parse(value) {
                    Some(a) => self.trigger_access[s] = Some(a),
                    None => bad(yp_model::i18n::tr(
                        "Ungültiger Trigger-Zugriff, wird als keiner geladen",
                        "Invalid trigger assignment. Left unassigned.",
                    )),
                }
                return true;
            }
            return false;
        }
        if let Some(prefix) = key.strip_suffix("Name") {
            let v = Some(value.to_owned());
            if let Some(n) = prefix
                .strip_prefix("Button")
                .and_then(|n| n.parse::<usize>().ok())
            {
                if (1..=32).contains(&n) {
                    self.button_names[n - 1] = v;
                    return true;
                }
                return false;
            }
            if let Some(d) = prefix.strip_prefix("DPad").and_then(dir_index) {
                self.dpad_direction_names[d] = v;
                return true;
            }
            if let Some((n, "")) = stick_index(prefix) {
                self.stick_names[n] = v;
                return true;
            }
            if let Some(d) = prefix.strip_prefix("Stick").and_then(dir_index) {
                self.stick_direction_names[d] = v;
                return true;
            }
            if let Some(s) = prefix.strip_prefix("Trigger").and_then(side_index) {
                self.trigger_names[s] = v;
                return true;
            }
        }
        false
    }

    pub fn to_document(&self) -> Document {
        let c = self.container;
        let mut doc = Document::default();
        doc.raw(c.header("Controller"));
        doc.entry("DataType", "Controller");
        doc.entry("Version", &self.version);
        if c == Container::Clipboard
            && let Some(name) = &self.name
        {
            doc.entry("Name", name);
        }
        doc.section(c, "Button Locations");
        for t in Target::all().filter(|t| t.has_location()) {
            if let Some((x, y)) = self.locations[t.index()] {
                doc.entry(format!("{t}Location"), format!("{x},{y}"));
            }
        }
        doc.section(c, "Access");
        for (d, a) in Direction::CARDINAL.iter().zip(&self.dpad_access) {
            if let Some(a) = a {
                doc.entry(format!("DPad{}Access", d.name()), a.format());
            }
        }
        for (n, axes) in self.stick_access.iter().enumerate() {
            for (axis, a) in ["X", "Y"].iter().zip(axes) {
                if let Some(a) = a {
                    doc.entry(format!("Stick{}{axis}Access", n + 1), a.format());
                }
            }
        }
        for (s, a) in Side::ALL.iter().zip(&self.trigger_access) {
            if let Some(a) = a {
                doc.entry(format!("Trigger{}Access", s.name()), a.format());
            }
        }
        doc.section(c, "Names");
        for (i, name) in self.button_names.iter().enumerate() {
            if let Some(name) = name {
                doc.entry(format!("Button{}Name", i + 1), name);
            }
        }
        if let Some(name) = &self.dpad_name {
            doc.entry("DPadName", name);
        }
        for (d, name) in Direction::CARDINAL.iter().zip(&self.dpad_direction_names) {
            if let Some(name) = name {
                doc.entry(format!("DPad{}Name", d.name()), name);
            }
        }
        for (n, name) in self.stick_names.iter().enumerate() {
            if let Some(name) = name {
                doc.entry(format!("Stick{}Name", n + 1), name);
            }
        }
        for (d, name) in Direction::CARDINAL.iter().zip(&self.stick_direction_names) {
            if let Some(name) = name {
                doc.entry(format!("Stick{}Name", d.name()), name);
            }
        }
        for (s, name) in Side::ALL.iter().zip(&self.trigger_names) {
            if let Some(name) = name {
                doc.entry(format!("Trigger{}Name", s.name()), name);
            }
        }
        doc.section(c, "Image");
        if let Some(img) = &self.image {
            for y in 0..IMAGE_HEIGHT {
                if let Some(line) = img.row_line(y) {
                    doc.entry(format!("ImageLine{}", y + 1), line);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_strings_roundtrip() {
        for text in ["POV", "Button 7", "Axis RZ"] {
            assert_eq!(DPadAccess::parse(text).unwrap().format(), text);
        }
        for text in ["Axis X", "Axis Y Inverted", "Slider 2 Inverted"] {
            assert_eq!(StickAxisAccess::parse(text).unwrap().format(), text);
        }
        for text in ["Axis Z", "Axis Z -", "Axis Z Full", "Axis Z - Full"] {
            assert_eq!(TriggerAccess::parse(text).unwrap().format(), text);
        }
        assert!(DPadAccess::parse("Button 0").is_none());
        assert!(TriggerAccess::parse("Axis Q").is_none());
    }
}
