use super::{TAP_CLICK, TAP_MAX, TAP_SLOP};
use std::time::Duration;
use yp_model::input::{Button, GamepadState, Touch};
use yp_model::mapping::{Dir4, Gesture};

#[derive(Default)]
pub(super) struct Reader {
    start: Option<(Touch, Duration)>,
    last: Touch,
    distance: f32,
    cancelled: bool,
    ready: bool,
    pulse: Option<(Gesture, Duration)>,
}

impl Reader {
    pub fn tick(&mut self, input: &GamepadState, now: Duration) {
        let [finger, second] = input.touch;
        let click = input.buttons.is_pressed(Button::Touchpad);
        if !self.ready {
            self.ready = !finger.down && !second.down && !click;
            return;
        }
        if second.down
            || click
            || (finger.down
                && (!(0.0..=1.0).contains(&finger.x) || !(0.0..=1.0).contains(&finger.y)))
        {
            self.cancelled = true;
        }
        if finger.down {
            if self.start.is_none() {
                self.start = Some((finger, now));
                self.distance = 0.0;
            } else {
                self.distance += (finger.x - self.last.x).hypot(finger.y - self.last.y);
            }
            self.last = finger;
            return;
        }
        if let Some((origin, since)) = self.start.take()
            && !self.cancelled
            && let Some(gesture) = self.classify(origin, now - since)
        {
            self.pulse = Some((gesture, now + TAP_CLICK));
        }
        self.cancelled = second.down || click;
    }

    pub fn active(&self, gesture: Gesture, now: Duration) -> bool {
        self.pulse
            .is_some_and(|(g, until)| g == gesture && now < until)
    }

    fn classify(&self, origin: Touch, elapsed: Duration) -> Option<Gesture> {
        if self.distance <= TAP_SLOP && elapsed <= TAP_MAX {
            return Some(if origin.x < 1.0 / 3.0 {
                Gesture::TapLeft
            } else if origin.x < 2.0 / 3.0 {
                Gesture::TapCenter
            } else {
                Gesture::TapRight
            });
        }
        let dx = self.last.x - origin.x;
        let dy = self.last.y - origin.y;
        if elapsed > Duration::from_millis(500)
            || dx.abs().max(dy.abs()) < 0.22
            || dx.abs().max(dy.abs()) < 1.3 * dx.abs().min(dy.abs())
            || self.distance > dx.hypot(dy) * 1.5
        {
            return None;
        }
        Some(Gesture::Swipe(if dx.abs() > dy.abs() {
            if dx > 0.0 { Dir4::Right } else { Dir4::Left }
        } else if dy > 0.0 {
            Dir4::Down
        } else {
            Dir4::Up
        }))
    }
}
