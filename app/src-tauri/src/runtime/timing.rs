use super::{Device, EMIT_EVERY, KEEPALIVE, Shared, busy};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use yp_input::{Buttons, DeviceId};

pub(super) const STALL: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(super) struct Resume {
    paused: bool,
}

impl Resume {
    pub(super) fn update(
        &mut self,
        elapsed: Duration,
        devices: &BTreeMap<DeviceId, Device>,
        shared: &Shared,
    ) -> bool {
        if elapsed >= STALL {
            self.paused = true;
        } else if self.paused {
            let calibration = crate::lock(&shared.calibration);
            self.paused = devices.values().any(|d| {
                let state = calibration.corrected(&d.info.key, d.state);
                busy(&state) || state.touch.iter().any(|t| t.down)
            });
        }
        self.paused
    }
}

#[derive(Default)]
pub(super) struct LiveClock {
    sampled: Option<Instant>,
    emitted: Option<Instant>,
    buttons: Buttons,
}

impl LiveClock {
    pub(super) fn sample(&mut self, now: Instant, buttons: Buttons, changed: bool) -> bool {
        if !changed
            && buttons == self.buttons
            && !self.keepalive(now)
            && self.sampled.is_some_and(|last| now - last < EMIT_EVERY)
        {
            return false;
        }
        self.sampled = Some(now);
        self.buttons = buttons;
        true
    }

    pub(super) fn keepalive(&self, now: Instant) -> bool {
        self.emitted.is_none_or(|last| now - last >= KEEPALIVE)
    }

    pub(super) fn sent(&mut self, now: Instant) {
        self.emitted = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{TICK, tests::dev};
    use yp_input::{Button, GamepadState};

    #[test]
    fn one_minute_idle_at_250_hz_bounds_payload_work_and_preserves_every_keepalive() {
        let start = Instant::now();
        let mut clock = LiveClock::default();
        let mut frames = 0;
        let mut previous_frames = 0;
        let mut messages = 0;
        for i in 0..15_000 {
            let now = start + TICK * i;
            if clock.emitted.is_none_or(|last| now - last >= EMIT_EVERY) {
                previous_frames += 1;
            }
            if clock.sample(now, Buttons::default(), false) {
                frames += 1;
                if clock.keepalive(now) {
                    assert_eq!(now - start, KEEPALIVE * messages);
                    clock.sent(now);
                    messages += 1;
                }
            }
        }
        assert_eq!(previous_frames, 14_640);
        assert_eq!(frames, 3_840);
        assert_eq!(messages, 120);
    }

    #[test]
    fn consecutive_button_edges_and_mode_changes_do_not_wait_for_sampling_interval() {
        let mut clock = LiveClock::default();
        let start = Instant::now();
        let mut buttons = Buttons::default();
        for i in 0..500 {
            buttons.set(Button::South, i % 2 == 0);
            let now = start + TICK * i;
            assert!(clock.sample(now, buttons, false));
            clock.sent(now);
        }
        assert!(!clock.sample(start + TICK * 500, buttons, false));
        assert!(clock.sample(start + TICK * 501, buttons, true));
    }

    #[test]
    fn resume_checks_triggers_sticks_touch_and_disconnection_before_allowing_output() {
        let shared = Shared::default();
        let mut guard = Resume::default();
        let (one, d) = dev(1, None, false);
        let mut pads = [(one, d), dev(2, None, true)].into();
        assert!(!guard.update(TICK, &pads, &shared));
        assert!(guard.update(Duration::from_secs(60), &pads, &shared));
        assert!(guard.update(TICK, &pads, &shared));
        pads.remove(&DeviceId::XInput(2));
        pads.get_mut(&one).unwrap().state.right_trigger = 1.0;
        assert!(guard.update(TICK, &pads, &shared));
        let state = &mut pads.get_mut(&one).unwrap().state;
        state.right_trigger = 0.0;
        state.left_stick.x = 1.0;
        assert!(guard.update(TICK, &pads, &shared));
        let state = &mut pads.get_mut(&one).unwrap().state;
        state.left_stick.x = 0.0;
        state.touch[0].down = true;
        assert!(guard.update(TICK, &pads, &shared));
        pads.get_mut(&one).unwrap().state = GamepadState::default();
        assert!(!guard.update(TICK, &pads, &shared));
        assert!(guard.update(STALL, &pads, &shared));
        pads.clear();
        assert!(!guard.update(TICK, &pads, &shared));
    }
}
