use serde::{Deserialize, Serialize};
use yp_model::ids::{control_id, parse_control};
use yp_model::mapping::{Binding, Control, DEFAULT_HOLD_MS, Trigger};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TriggerOptions {
    #[serde(skip_serializing_if = "super::is_zero")]
    pub slot: u8,
    #[serde(skip_serializing_if = "super::is_false")]
    pub cycle: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<u16>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prefix: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<u16>,
}

impl TriggerOptions {
    pub(super) fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    pub fn parse(&self, id: &str, hold_ms: Option<u16>, control: Control) -> Option<Trigger> {
        if self.slot > 15 || self.delay.is_some_and(|delay| delay > 10_000) {
            return None;
        }
        match id {
            "duration" if self.min? < self.max? && self.max? <= 30_000 => Some(Trigger::Duration {
                start_ms: self.min?,
                end_ms: self.max?,
            }),
            "axis"
                if matches!(control, Control::Trigger(_))
                    && self.min? < self.max?
                    && self.max? <= 100 =>
            {
                Some(Trigger::Axis {
                    min_pct: self.min? as u8,
                    max_pct: self.max? as u8,
                })
            }
            "sequence"
                if matches!(control, Control::Button(_))
                    && (1..=3).contains(&self.prefix.len())
                    && (50..=5000).contains(&self.gap?) =>
            {
                let mut prefix = [None; 3];
                for (i, id) in self.prefix.iter().enumerate() {
                    let Control::Button(button) = parse_control(id)? else {
                        return None;
                    };
                    prefix[i] = Some(button);
                }
                Some(Trigger::Sequence {
                    prefix,
                    gap_ms: self.gap?,
                })
            }
            _ if self.slot == 0 => parse_trigger(id, hold_ms),
            _ => None,
        }
    }
}

impl From<&Binding> for TriggerOptions {
    fn from(b: &Binding) -> Self {
        let mut options = Self {
            slot: b.slot,
            cycle: b.cycle,
            delay: b.repeat_delay_ms,
            ..Self::default()
        };
        match b.trigger {
            Trigger::Duration { start_ms, end_ms } => {
                options.min = Some(start_ms);
                options.max = Some(end_ms);
            }
            Trigger::Axis { min_pct, max_pct } => {
                options.min = Some(min_pct.into());
                options.max = Some(max_pct.into());
            }
            Trigger::Sequence { prefix, gap_ms } => {
                options.prefix = prefix
                    .into_iter()
                    .flatten()
                    .map(|b| control_id(Control::Button(b)))
                    .collect();
                options.gap = Some(gap_ms);
            }
            _ => {}
        }
        options
    }
}

pub fn trigger_id(t: Trigger) -> &'static str {
    match t {
        Trigger::Press => "press",
        Trigger::Tap => "tap",
        Trigger::Hold { .. } => "hold",
        Trigger::DoubleTap => "double_tap",
        Trigger::TripleTap => "triple_tap",
        Trigger::Release => "release",
        Trigger::Duration { .. } => "duration",
        Trigger::Axis { .. } => "axis",
        Trigger::Sequence { .. } => "sequence",
    }
}

pub fn parse_trigger(id: &str, hold_ms: Option<u16>) -> Option<Trigger> {
    match id {
        "press" => Some(Trigger::Press),
        "tap" => Some(Trigger::Tap),
        "double_tap" => Some(Trigger::DoubleTap),
        "triple_tap" => Some(Trigger::TripleTap),
        "release" => Some(Trigger::Release),
        "hold" => Some(Trigger::Hold {
            ms: hold_ms.unwrap_or(DEFAULT_HOLD_MS).clamp(50, 10_000),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::{from_toml, to_toml};
    use yp_model::input::Button;
    use yp_model::mapping::{Mapping, Output, Side};

    #[test]
    fn extended_triggers_roundtrip_without_changing_legacy_defaults() {
        let mut m = Mapping::default();
        for (i, trigger) in [
            Trigger::Release,
            Trigger::TripleTap,
            Trigger::Sequence {
                prefix: [Some(Button::East), Some(Button::North), None],
                gap_ms: 380,
            },
            Trigger::Duration {
                start_ms: 100,
                end_ms: 310,
            },
            Trigger::Axis {
                min_pct: 35,
                max_pct: 100,
            },
        ]
        .into_iter()
        .enumerate()
        {
            let target = if matches!(trigger, Trigger::Axis { .. }) {
                Control::Trigger(Side::Left)
            } else {
                Control::Button(Button::South)
            };
            m.add(
                Binding::new(target, [Output::Wheel(yp_model::mapping::Dir4::Right)])
                    .trigger(trigger)
                    .cycle(true)
                    .repeat_delay(Some(320))
                    .slot(if i < 2 { 0 } else { 2 }),
            );
        }
        let text = to_toml(&m);
        let (actual, warnings) = from_toml(&text).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(to_toml(&actual), text);
        assert_eq!(actual.bindings.len(), 5);
        for b in m.bindings {
            assert!(actual.bindings.contains(&b));
        }
        assert!(TriggerOptions::from(&Binding::new(Control::Button(Button::East), [])).is_empty());
    }

    #[test]
    fn handwritten_ranges_get_distinct_stable_slots() {
        let text = r#"
format = "ypadder-profile"
version = 1
name = "Ranges"

[[binding]]
control = "trigger.left"
trigger = "axis"
options = { min = 5, max = 60 }
outputs = ["key:KeyQ"]

[[binding]]
control = "trigger.left"
trigger = "axis"
options = { min = 60, max = 100 }
outputs = ["key:KeyW"]
"#;
        let (mapping, warnings) = from_toml(text).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(mapping.bindings[0].slot, 0);
        assert_eq!(mapping.bindings[1].slot, 1);
        assert_eq!(from_toml(&to_toml(&mapping)).unwrap().0, mapping);
    }

    #[test]
    fn invalid_ranges_and_sequences_are_rejected() {
        let button = Control::Button(Button::South);
        let axis = Control::Trigger(Side::Right);
        let opts = TriggerOptions {
            min: Some(20),
            max: Some(80),
            ..Default::default()
        };
        assert!(opts.parse("axis", None, button).is_none());
        assert!(opts.parse("axis", None, axis).is_some());
        assert!(
            TriggerOptions {
                min: Some(80),
                ..opts.clone()
            }
            .parse("duration", None, button)
            .is_none()
        );
        assert!(
            TriggerOptions {
                max: Some(101),
                ..opts
            }
            .parse("axis", None, axis)
            .is_none()
        );
        let seq = TriggerOptions {
            prefix: vec!["trigger.left".into()],
            gap: Some(250),
            ..Default::default()
        };
        assert!(seq.parse("sequence", None, button).is_none());
    }
}
