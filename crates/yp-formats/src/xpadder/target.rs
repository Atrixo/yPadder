use std::fmt;

pub const TARGET_COUNT: usize = 58;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
    UpRight,
    DownRight,
    DownLeft,
    UpLeft,
}

impl Direction {
    pub const CARDINAL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];
    pub const DIAGONAL: [Self; 4] = [Self::UpRight, Self::DownRight, Self::DownLeft, Self::UpLeft];

    pub fn name(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Right => "Right",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::UpRight => "UpRight",
            Self::DownRight => "DownRight",
            Self::DownLeft => "DownLeft",
            Self::UpLeft => "UpLeft",
        }
    }

    pub fn is_diagonal(self) -> bool {
        Self::DIAGONAL.contains(&self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];

    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetKind {
    Button(u8),
    DPad(Direction),
    Stick(u8, Direction),
    Trigger(Side),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Target(u8);

impl Target {
    pub fn new(index: usize) -> Option<Self> {
        (index < TARGET_COUNT).then_some(Self(index as u8))
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (0..TARGET_COUNT as u8).map(Self)
    }

    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    pub fn kind(self) -> TargetKind {
        let i = self.0;
        let dir = |offset: u8| {
            let d = usize::from(i - offset);
            if d < 4 {
                Direction::CARDINAL[d]
            } else {
                Direction::DIAGONAL[d - 4]
            }
        };
        match i {
            0..=31 => TargetKind::Button(i + 1),
            32..=39 => TargetKind::DPad(dir(32)),
            40..=47 => TargetKind::Stick(1, dir(40)),
            48..=55 => TargetKind::Stick(2, dir(48)),
            56 => TargetKind::Trigger(Side::Left),
            _ => TargetKind::Trigger(Side::Right),
        }
    }

    pub fn has_location(self) -> bool {
        match self.kind() {
            TargetKind::Button(_) | TargetKind::Trigger(_) => true,
            TargetKind::DPad(d) | TargetKind::Stick(_, d) => !d.is_diagonal(),
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::all().find(|t| t.to_string() == name)
    }

    pub(crate) fn split_prefix(text: &str) -> Option<(Self, &str)> {
        Self::all()
            .map(|t| (t, t.to_string()))
            .filter(|(_, n)| text.starts_with(n.as_str()))
            .max_by_key(|(_, n)| n.len())
            .map(|(t, n)| (t, &text[n.len()..]))
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind() {
            TargetKind::Button(n) => write!(f, "Button{n}"),
            TargetKind::DPad(d) => write!(f, "DPad{}", d.name()),
            TargetKind::Stick(n, d) => write!(f, "Stick{n}{}", d.name()),
            TargetKind::Trigger(s) => write!(f, "Trigger{}", s.name()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_spec() {
        let names: Vec<String> = Target::all().map(|t| t.to_string()).collect();
        assert_eq!(names[0], "Button1");
        assert_eq!(names[31], "Button32");
        assert_eq!(names[32], "DPadUp");
        assert_eq!(names[39], "DPadUpLeft");
        assert_eq!(names[40], "Stick1Up");
        assert_eq!(names[45], "Stick1DownRight");
        assert_eq!(names[51], "Stick2Left");
        assert_eq!(names[56], "TriggerLeft");
        assert_eq!(names[57], "TriggerRight");
    }

    #[test]
    fn prefix_prefers_longest_match() {
        let (t, rest) = Target::split_prefix("Button12Slots").unwrap();
        assert_eq!((t.to_string().as_str(), rest), ("Button12", "Slots"));
        let (t, rest) = Target::split_prefix("Stick1UpRightName").unwrap();
        assert_eq!((t.to_string().as_str(), rest), ("Stick1UpRight", "Name"));
    }

    #[test]
    fn locations_skip_diagonals() {
        assert_eq!(
            Target::all().filter(|t| t.has_location()).count(),
            32 + 4 + 8 + 2
        );
    }
}
