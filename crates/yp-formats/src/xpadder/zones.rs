use super::{Assignment, Slot};
use yp_model::mapping::{Control, Trigger};

pub(super) struct Zone {
    pub trigger: Trigger,
    pub slot: u8,
    pub cycle: bool,
    pub slots: Vec<Slot>,
}

impl Zone {
    fn new(trigger: Trigger, slots: &[Slot]) -> Self {
        Self {
            trigger,
            slot: 0,
            cycle: false,
            slots: slots.to_vec(),
        }
    }
}

pub(super) fn split(a: &Assignment, control: Control) -> Option<Vec<Zone>> {
    let slots = &a.slots;
    if slots.contains(&Slot::Unknown) {
        return None;
    }
    if slots.contains(&Slot::CycleStop) {
        let mut cycle = Zone::new(Trigger::Press, &[]);
        cycle.cycle = true;
        for group in slots.split(|s| *s == Slot::CycleStop) {
            let [key @ Slot::Key(_)] = group else {
                return None;
            };
            cycle.slots.push(*key);
        }
        return Some(vec![cycle]);
    }
    let mut result = Vec::new();
    let mut trigger = Trigger::Press;
    let mut start = 0;
    let mut axis = 0;
    let mut release = false;
    for (i, s) in slots.iter().enumerate() {
        let next = match *s {
            Slot::DistanceZone(0) if i == 0 && matches!(control, Control::Trigger(_)) => {
                Trigger::Axis {
                    min_pct: 0,
                    max_pct: 100,
                }
            }
            Slot::DistanceZone(p)
                if matches!(control, Control::Trigger(_))
                    && p > 0
                    && matches!(trigger, Trigger::Press | Trigger::Axis { .. }) =>
            {
                let max_pct = axis + p;
                if max_pct >= 100 || result.len() >= 15 {
                    return None;
                }
                trigger = Trigger::Axis {
                    min_pct: axis,
                    max_pct,
                };
                axis = max_pct;
                Trigger::Axis {
                    min_pct: axis,
                    max_pct: 100,
                }
            }
            Slot::HoldZone(t) if i == 0 && (5..=1000).contains(&t) => Trigger::Hold { ms: t * 10 },
            Slot::ReleaseZone(0) if !release && axis == 0 => {
                release = true;
                Trigger::Release
            }
            Slot::ReleaseZone(t) if !release && axis == 0 && t < 3000 => {
                release = true;
                Trigger::Duration {
                    start_ms: t * 10,
                    end_ms: 30_000,
                }
            }
            Slot::DistanceZone(_) | Slot::HoldZone(_) | Slot::ReleaseZone(_) => return None,
            _ => continue,
        };
        if start < i {
            result.push(Zone::new(trigger, &slots[start..i]));
        }
        start = i + 1;
        trigger = next;
    }
    if start < slots.len() || slots.is_empty() {
        result.push(Zone::new(trigger, &slots[start..]));
    }
    for (i, zone) in result.iter_mut().enumerate() {
        if matches!(zone.trigger, Trigger::Axis { .. }) {
            zone.slot = i as u8;
        }
    }
    Some(result)
}
