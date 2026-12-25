use super::{Activation, BindingState, ControlState, ControlTraits, ms};
use std::time::Duration;
use yp_model::input::{Button, Buttons};
use yp_model::mapping::{Binding, Control, Timing, Trigger};

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct History {
    pub(super) extra_gap: u16,
    previous: Buttons,
    presses: [Option<(Button, Duration)>; 4],
    fresh: bool,
}

impl History {
    pub(super) fn record(&mut self, buttons: Buttons, now: Duration) {
        if buttons == self.previous {
            self.fresh = false;
            return;
        }
        let mut edges = buttons.pressed().filter(|b| !self.previous.is_pressed(*b));
        let first = edges.next();
        let ambiguous = edges.next().is_some();
        self.previous = buttons;
        self.fresh = first.is_some() && !ambiguous;
        if ambiguous {
            self.presses = [None; 4];
        } else if let Some(b) = first {
            self.presses.rotate_right(1);
            self.presses[0] = Some((b, now));
        }
    }

    fn matches(&self, control: Control, prefix: [Option<Button>; 3], gap_ms: u16) -> bool {
        let Some((last, mut at)) = self.presses[0] else {
            return false;
        };
        if !self.fresh || Control::Button(last) != control || prefix[0].is_none() {
            return false;
        }
        for (i, expected) in prefix.into_iter().flatten().rev().enumerate() {
            let Some((button, prev)) = self.presses[i + 1] else {
                return false;
            };
            if button != expected || at - prev > ms(gap_ms.max(self.extra_gap)) {
                return false;
            }
            at = prev;
        }
        true
    }
}

impl ControlState {
    pub(super) fn update(
        &mut self,
        act: Activation,
        t: ControlTraits,
        timing: Timing,
        now: Duration,
    ) {
        let was = self.act.pressed;
        self.act = act;
        self.released = was && !act.pressed;
        self.fire_taps = 0;
        if let Some(at) = self.tap_pending
            && (now - at > ms(timing.double_tap_ms)
                || (!act.pressed && now - at == ms(timing.double_tap_ms)))
        {
            self.fire_taps = self.taps;
            self.tap_pending = None;
            self.taps = 0;
        }
        if act.pressed && !was {
            self.down_at = now;
            self.hold_fired = false;
            self.taps += 1;
            self.tap_pending = None;
        }
        if self.released {
            let short = now - self.down_at < ms(timing.tap_ms) && !self.hold_fired;
            if short
                && (self.taps == 1 && (t.has_double || t.has_triple)
                    || self.taps == 2 && t.has_triple)
            {
                self.tap_pending = Some(now);
            } else {
                if short && self.taps == 1 && t.has_tap {
                    self.fire_taps = 1;
                }
                self.taps = 0;
            }
        }
        if act.pressed && t.min_hold.is_some_and(|h| now - self.down_at >= ms(h)) {
            self.hold_fired = true;
        }
    }
}

impl BindingState {
    pub(super) fn activate(
        &mut self,
        binding: &Binding,
        cs: ControlState,
        history: &History,
        now: Duration,
        pulse: Duration,
        axis: Option<f32>,
    ) -> bool {
        let here = binding.layer == cs.layer && binding.chord == cs.chord;
        let elapsed = now - cs.down_at;
        let impulse = here
            && match binding.trigger {
                Trigger::Release => cs.released,
                Trigger::Tap => cs.fire_taps == 1,
                Trigger::DoubleTap => cs.fire_taps == 2,
                Trigger::Duration { start_ms, end_ms } => {
                    cs.released && (ms(start_ms)..ms(end_ms)).contains(&elapsed)
                }
                Trigger::Sequence { prefix, gap_ms } => {
                    history.matches(binding.control, prefix, gap_ms)
                }
                _ => false,
            };
        if impulse {
            self.pulse_until = now + pulse;
        }
        let raw = match binding.trigger {
            Trigger::Axis { min_pct, max_pct } => axis.is_some_and(|v| {
                v > 0.0
                    && v >= f32::from(min_pct) / 100.0
                    && (v < f32::from(max_pct) / 100.0 || max_pct == 100)
            }),
            Trigger::Press => here && cs.act.pressed,
            Trigger::Hold { ms: h } => here && cs.act.pressed && elapsed >= ms(h),
            Trigger::DoubleTap if !cs.defer_double => here && cs.act.pressed && cs.taps == 2,
            Trigger::TripleTap => here && cs.act.pressed && cs.taps == 3,
            _ => now < self.pulse_until,
        };
        if binding.toggle && (impulse || raw && !self.raw) {
            self.latched = !self.latched;
        }
        self.raw = raw;
        let effective = if binding.toggle { self.latched } else { raw };
        let start = effective && (!self.effective || impulse);
        if start {
            self.active_since = now;
            if binding.cycle && !binding.outputs.is_empty() {
                self.selected = self.next_output;
                self.next_output = (self.selected + 1) % binding.outputs.len();
            }
        }
        self.effective = effective;
        let output_on = match (effective, binding.turbo) {
            (true, Some(t)) if t.rate_hz > 0 => {
                let elapsed = (now - self.active_since).as_secs_f32() * 1000.0;
                let period = 1000.0 / f32::from(t.rate_hz);
                let on = period * f32::from(t.duty_pct.clamp(1, 99)) / 100.0;
                let delay = f32::from(binding.repeat_delay_ms.unwrap_or(0)).max(period);
                elapsed < on || (elapsed >= delay && (elapsed - delay) % period < on)
            }
            (on, _) => on,
        };
        let rising = output_on && (!self.output_on || start);
        self.output_on = output_on;
        rising
    }
}
