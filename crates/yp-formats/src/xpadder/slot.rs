use std::fmt;

use super::keys::{key, key_code};

pub const MAX_CENTIS: u16 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Key(u8),
    CycleStop,
    Unknown,
    Pause(u16),
    HoldZone(u16),
    ReleaseZone(u16),
    DistanceZone(u8),
    TapTime(u16),
}

impl Slot {
    pub fn code(self) -> u32 {
        match self {
            Self::Key(c) => u32::from(c),
            Self::CycleStop => 64_000,
            Self::Unknown => 65_000,
            Self::Pause(t) => 100_000 + u32::from(t),
            Self::HoldZone(t) => 200_000 + u32::from(t),
            Self::ReleaseZone(t) => 300_000 + u32::from(t),
            Self::DistanceZone(p) => 400_000 + u32::from(p),
            Self::TapTime(t) => 500_000 + u32::from(t),
        }
    }

    pub fn from_code(code: u32) -> Option<Self> {
        let centis = |base: u32| u16::try_from(code - base).ok().filter(|t| *t <= MAX_CENTIS);
        match code {
            0..=133 => Some(Self::Key(code as u8)),
            64_000 => Some(Self::CycleStop),
            65_000 => Some(Self::Unknown),
            100_000..=160_000 => centis(100_000).map(Self::Pause),
            200_000..=260_000 => centis(200_000).map(Self::HoldZone),
            300_000..=360_000 => centis(300_000).map(Self::ReleaseZone),
            400_000..=400_100 => Some(Self::DistanceZone((code - 400_000) as u8)),
            500_000..=560_000 => centis(500_000).map(Self::TapTime),
            _ => None,
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        match text {
            "CYCLE STOP" => return Some(Self::CycleStop),
            "UNKNOWN" => return Some(Self::Unknown),
            _ => {}
        }
        type Make = fn(u16) -> Slot;
        let timed: [(&str, Make); 4] = [
            ("PAUSE ", Self::Pause),
            ("HOLD ZONE ", Self::HoldZone),
            ("RELEASE ZONE ", Self::ReleaseZone),
            ("TAP TIME ", Self::TapTime),
        ];
        for (prefix, make) in timed {
            if let Some(rest) = text.strip_prefix(prefix) {
                return parse_centis(rest).map(make);
            }
        }
        if let Some(rest) = text.strip_prefix("DISTANCE ZONE ") {
            let pct: u8 = rest.strip_suffix('%')?.trim().parse().ok()?;
            return (pct <= 100).then_some(Self::DistanceZone(pct));
        }
        key_code(text).map(Self::Key)
    }

    pub fn parse_list(value: &str) -> Vec<Option<Self>> {
        if value.trim().is_empty() {
            return Vec::new();
        }
        value.split(',').map(Self::parse).collect()
    }

    pub fn format_list(slots: &[Self]) -> String {
        slots
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Key(c) => f.write_str(key(c).map_or("UNKNOWN", |k| k.name)),
            Self::CycleStop => f.write_str("CYCLE STOP"),
            Self::Unknown => f.write_str("UNKNOWN"),
            Self::Pause(t) => write!(f, "PAUSE {}", format_centis(t)),
            Self::HoldZone(t) => write!(f, "HOLD ZONE {}", format_centis(t)),
            Self::ReleaseZone(t) => write!(f, "RELEASE ZONE {}", format_centis(t)),
            Self::DistanceZone(p) => write!(f, "DISTANCE ZONE {p}%"),
            Self::TapTime(t) => write!(f, "TAP TIME {}", format_centis(t)),
        }
    }
}

pub fn format_centis(t: u16) -> String {
    if t < 6000 {
        format!("{}.{:02}s", t / 100, t % 100)
    } else {
        format!("{}m{:02}.{:02}s", t / 6000, (t % 6000) / 100, t % 100)
    }
}

pub fn parse_centis(text: &str) -> Option<u16> {
    let body = text.trim().strip_suffix('s')?;
    let (minutes, rest) = match body.split_once('m') {
        Some((m, r)) => (m.parse::<u32>().ok()?, r),
        None => (0, body),
    };
    let (secs, frac) = rest.split_once('.').unwrap_or((rest, "0"));
    let secs: u32 = secs.parse().ok()?;
    if frac.is_empty() || frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let centis: u32 = format!("{frac:0<2}").parse().ok()?;
    let total = minutes * 6000 + secs * 100 + centis;
    u16::try_from(total).ok().filter(|t| *t <= MAX_CENTIS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_format_matches_original() {
        assert_eq!(format_centis(0), "0.00s");
        assert_eq!(format_centis(50), "0.50s");
        assert_eq!(format_centis(5999), "59.99s");
        assert_eq!(format_centis(6500), "1m05.00s");
        assert_eq!(format_centis(60_000), "10m00.00s");
    }

    #[test]
    fn time_roundtrip() {
        for t in (0..=MAX_CENTIS).step_by(7) {
            assert_eq!(parse_centis(&format_centis(t)), Some(t));
        }
        assert_eq!(parse_centis("1.5s"), Some(150));
        assert_eq!(parse_centis("11m00.00s"), None);
        assert_eq!(parse_centis("1.234s"), None);
    }

    #[test]
    fn codes_roundtrip() {
        let samples = [
            Slot::Key(0),
            Slot::Key(133),
            Slot::CycleStop,
            Slot::Unknown,
            Slot::Pause(150),
            Slot::HoldZone(60_000),
            Slot::ReleaseZone(1),
            Slot::DistanceZone(100),
            Slot::TapTime(25),
        ];
        for s in samples {
            assert_eq!(Slot::from_code(s.code()), Some(s));
            assert_eq!(Slot::parse(&s.to_string()), Some(s), "{s}");
        }
        assert_eq!(Slot::from_code(134), None);
        assert_eq!(Slot::from_code(400_101), None);
    }

    #[test]
    fn slot_lists() {
        let list = Slot::parse_list("Left Shift,Q,PAUSE 0.10s,CYCLE STOP,DISTANCE ZONE 50%");
        assert!(list.iter().all(Option::is_some));
        let slots: Vec<Slot> = list.into_iter().flatten().collect();
        assert_eq!(
            Slot::format_list(&slots),
            "Left Shift,Q,PAUSE 0.10s,CYCLE STOP,DISTANCE ZONE 50%"
        );
        assert_eq!(
            Slot::parse_list("Q,Nope"),
            vec![key_code("Q").map(Slot::Key), None]
        );
        assert!(Slot::parse_list("").is_empty());
    }
}
