use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use yp_model::input::GamepadState;
use yp_model::mapping::AimSettings;

const DURATION: f32 = 0.08;

pub(super) struct TurnMeter {
    pub epoch: u64,
    pub units: i64,
}

impl Default for TurnMeter {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            epoch: NEXT.fetch_add(1, Ordering::Relaxed),
            units: 0,
        }
    }
}

#[derive(Default)]
pub(super) struct Flick {
    armed: bool,
    menu: bool,
    previous: Option<f32>,
    remaining: f32,
    duration: f32,
    fraction: f32,
}

impl Flick {
    pub fn tick(&mut self, aim: AimSettings, input: &GamepadState, dt: Duration) -> Option<i32> {
        if !aim.flick || !input.gyro_present {
            *self = Self::default();
            return None;
        }
        let menu = input.buttons.is_pressed(aim.menu);
        let stick = input.right_stick;
        if self.menu != menu
            || dt > Duration::from_millis(100)
            || !stick.x.is_finite()
            || !stick.y.is_finite()
        {
            *self = Self {
                menu,
                ..Self::default()
            };
        }
        let radius = stick.magnitude();
        if radius <= 0.3 {
            self.armed = true;
        }
        if !self.armed {
            return Some(0);
        }
        if menu {
            return None;
        }
        let mut units = self.fraction;
        let scale = aim.units(input.left_trigger);
        if radius < 0.65 {
            self.previous = None;
        } else if radius >= 0.8 || self.previous.is_some() {
            let angle = stick.x.atan2(stick.y).to_degrees();
            if let Some(previous) = self.previous {
                let delta = (angle - previous + 180.0).rem_euclid(360.0) - 180.0;
                units += delta * scale;
            } else {
                self.remaining += angle * scale;
                self.duration = DURATION;
            }
            self.previous = Some(angle);
        }
        if self.duration > 0.0 {
            let elapsed = dt.as_secs_f32().min(self.duration);
            let step = self.remaining * (elapsed / self.duration);
            units += step;
            self.remaining -= step;
            self.duration -= elapsed;
        }
        let whole = units.round();
        self.fraction = units - whole;
        Some(whole as i32)
    }
}
