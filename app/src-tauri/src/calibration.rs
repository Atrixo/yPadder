use crate::{Core, Res, lock};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};
use tauri::State;
use yp_model::i18n::tr;
use yp_model::input::{Buttons, DeviceId, GamepadState, Stick};

#[cfg(test)]
mod tests;

const REST_MS: u64 = 1500;
const MIN_TRAVEL: f32 = 0.65;
const MARGIN: f32 = 0.02;
const TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct StickRange {
    center: [f32; 2],
    deadzone: f32,
    outer: [f32; 4],
}

impl StickRange {
    fn valid(&self) -> bool {
        self.center[0].hypot(self.center[1]) <= 0.2
            && (MARGIN..=0.16).contains(&self.deadzone)
            && self.outer.iter().all(|v| (MIN_TRAVEL..=1.0).contains(v))
    }

    fn apply(&self, stick: Stick) -> Stick {
        let scale = |i: usize, value: f32| {
            let center = self.center[i];
            let extent = if value < center {
                self.outer[i * 2] + center
            } else {
                self.outer[i * 2 + 1] - center
            };
            (value - center) / extent
        };
        let x = scale(0, stick.x);
        let y = scale(1, stick.y);
        let r = x.hypot(y);
        if r <= self.deadzone {
            return Stick::default();
        }
        let k = ((r - self.deadzone) / (1.0 - self.deadzone)).min(1.0) / r;
        Stick { x: x * k, y: y * k }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Correction {
    #[serde(default)]
    gyro_bias: [f32; 3],
    sticks: [StickRange; 2],
    triggers: [[f32; 2]; 2],
}

impl Correction {
    fn valid(&self) -> bool {
        self.gyro_bias.iter().all(|v| v.abs() <= 5.0)
            && self.sticks.iter().all(StickRange::valid)
            && self
                .triggers
                .iter()
                .all(|[min, max]| (MARGIN..=0.15).contains(min) && (MIN_TRAVEL..=1.0).contains(max))
    }

    fn apply(&self, raw: GamepadState) -> GamepadState {
        let scale =
            |[min, max]: [f32; 2], value: f32| ((value - min) / (max - min)).clamp(0.0, 1.0);
        GamepadState {
            gyro: if raw.gyro_present && raw.gyro != [0.0; 3] {
                std::array::from_fn(|i| raw.gyro[i] - self.gyro_bias[i])
            } else {
                raw.gyro
            },
            left_stick: self.sticks[0].apply(raw.left_stick),
            right_stick: self.sticks[1].apply(raw.right_stick),
            left_trigger: scale(self.triggers[0], raw.left_trigger),
            right_trigger: scale(self.triggers[1], raw.right_trigger),
            ..raw
        }
    }

    fn extend(&mut self, raw: GamepadState) {
        for (i, stick) in [raw.left_stick, raw.right_stick].into_iter().enumerate() {
            for (bound, value) in self.sticks[i]
                .outer
                .iter_mut()
                .zip([-stick.x, stick.x, -stick.y, stick.y])
            {
                *bound = bound.max(value);
            }
        }
        for (i, trigger) in [raw.left_trigger, raw.right_trigger]
            .into_iter()
            .enumerate()
        {
            self.triggers[i][1] = self.triggers[i][1].max(trigger);
        }
    }
}

fn released(s: &GamepadState) -> bool {
    s.buttons.is_empty()
        && !s.touch.iter().any(|t| t.down)
        && s.left_stick.magnitude() < 0.3
        && s.right_stick.magnitude() < 0.3
        && s.left_trigger < 0.2
        && s.right_trigger < 0.2
}

fn plausible(s: &GamepadState) -> bool {
    [
        s.left_stick.x,
        s.left_stick.y,
        s.right_stick.x,
        s.right_stick.y,
    ]
    .iter()
    .all(|v| (-1.0..=1.0).contains(v))
        && [s.left_trigger, s.right_trigger]
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
}

#[derive(Default)]
struct Rest {
    since: Option<Instant>,
    count: usize,
    gyro_sum: [f64; 3],
    gyro_initial: [f32; 3],
    sum: [f64; 4],
    min: [f32; 4],
    max: [f32; 4],
    triggers: [f32; 2],
}

impl Rest {
    fn elapsed(&self, now: Instant) -> u64 {
        self.since
            .map_or(0, |t| now.saturating_duration_since(t).as_millis() as u64)
    }

    fn sample(&mut self, now: Instant, raw: GamepadState) -> Option<Correction> {
        if !plausible(&raw)
            || !released(&raw)
            || raw.left_stick.magnitude() > 0.2
            || raw.right_stick.magnitude() > 0.2
            || raw.left_trigger > 0.12
            || raw.right_trigger > 0.12
        {
            *self = Self::default();
            return None;
        }
        let input = [
            raw.left_stick.x,
            raw.left_stick.y,
            raw.right_stick.x,
            raw.right_stick.y,
        ];
        if self.count == 0 {
            self.since = Some(now);
            self.gyro_initial = raw.gyro;
            self.min = input;
            self.max = input;
        }
        if raw.gyro_present {
            for (i, v) in raw.gyro.into_iter().enumerate() {
                if !v.is_finite() || v.abs() > 5.0 || (v - self.gyro_initial[i]).abs() > 1.5 {
                    *self = Self::default();
                    return None;
                }
                self.gyro_sum[i] += f64::from(v);
            }
        }
        self.count += 1;
        for (i, v) in input.into_iter().enumerate() {
            self.sum[i] += f64::from(v);
            self.min[i] = self.min[i].min(v);
            self.max[i] = self.max[i].max(v);
            if self.max[i] - self.min[i] > 0.04 {
                *self = Self::default();
                return None;
            }
        }
        self.triggers[0] = self.triggers[0].max(raw.left_trigger);
        self.triggers[1] = self.triggers[1].max(raw.right_trigger);
        if self.elapsed(now) < REST_MS || self.count < 30 {
            return None;
        }
        let mean = self.sum.map(|sum| (sum / self.count as f64) as f32);
        let mut result = Correction {
            gyro_bias: self.gyro_sum.map(|sum| (sum / self.count as f64) as f32),
            ..Correction::default()
        };
        for i in 0..2 {
            let j = 2 * i;
            let drift = |k: usize| (self.max[k] - mean[k]).max(mean[k] - self.min[k]);
            result.sticks[i].center = [mean[j], mean[j + 1]];
            result.sticks[i].deadzone = drift(j).hypot(drift(j + 1)) / (MIN_TRAVEL - 0.2) + MARGIN;
            result.triggers[i][0] = self.triggers[i] + MARGIN;
        }
        Some(result)
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
enum Stage {
    #[default]
    Idle,
    Buttons,
    Rest,
    Range,
    Preview,
    Release,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Action {
    Start,
    Measure,
    Preview,
    Save,
    Cancel,
    Reset,
}

#[derive(Default)]
struct Session {
    stage: Stage,
    since: Option<Instant>,
    buttons: Buttons,
    rest: Rest,
    proposal: Correction,
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Status {
    token: u64,
    stage: Stage,
    buttons: Vec<String>,
    progress: f32,
    ready: bool,
    values: Option<Correction>,
    corrected: [f32; 6],
    error: Option<String>,
}

#[derive(Default)]
pub(crate) struct Calibration {
    active: Option<(DeviceId, String)>,
    token: u64,
    session: Session,
    saved: BTreeMap<String, Correction>,
    error: Option<String>,
}

impl Calibration {
    pub(crate) fn load(&mut self, path: &Path) {
        let text = match std::fs::read(path) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => {
                self.error = Some(e.to_string());
                return;
            }
        };
        match serde_json::from_slice::<BTreeMap<String, Correction>>(&text) {
            Ok(mut map) => {
                map.retain(|_, correction| correction.valid());
                self.saved = map;
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn persist(&mut self, path: &Path, key: &str, values: Option<Correction>) -> Res<()> {
        let mut next = self.saved.clone();
        if let Some(values) = values {
            next.insert(key.to_owned(), values);
        } else {
            next.remove(key);
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("tmp");
        let text = serde_json::to_vec_pretty(&next).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(tmp, path).map_err(|e| e.to_string())?;
        self.saved = next;
        self.error = None;
        Ok(())
    }

    pub(crate) fn blocked(&self) -> bool {
        self.session.stage != Stage::Idle
    }

    fn finish(&mut self) {
        self.session = Session {
            stage: Stage::Release,
            ..Session::default()
        };
        self.token += 1;
    }

    pub(crate) fn action(
        &mut self,
        key: &str,
        token: u64,
        action: Action,
        path: &Path,
    ) -> Res<u64> {
        if self.token != token || self.active.as_ref().is_none_or(|(_, k)| k != key) {
            return Err(tr(
                "Der Controller hat gewechselt.",
                "The controller has changed.",
            )
            .into());
        }
        match (self.session.stage, action) {
            (Stage::Idle, Action::Start) => {
                self.token += 1;
                self.session = Session {
                    stage: Stage::Buttons,
                    since: Some(Instant::now()),
                    ..Session::default()
                };
            }
            (Stage::Buttons | Stage::Range | Stage::Preview, Action::Measure) => {
                self.session.rest = Rest::default();
                self.session.proposal = Correction::default();
                self.session.stage = Stage::Rest;
            }
            (Stage::Range, Action::Preview) if self.session.proposal.valid() => {
                self.session.stage = Stage::Preview;
            }
            (Stage::Preview, Action::Save) if self.session.proposal.valid() => {
                self.persist(path, key, Some(self.session.proposal))?;
                self.finish();
            }
            (Stage::Idle, Action::Reset) => {
                self.persist(path, key, None)?;
                self.finish();
            }
            (_, Action::Cancel) if self.blocked() => self.finish(),
            _ => {
                return Err(tr(
                    "Die Messung ist noch nicht abgeschlossen.",
                    "The measurement is not complete.",
                )
                .into());
            }
        }
        Ok(self.token)
    }

    pub(crate) fn disconnect(&mut self, id: DeviceId) {
        if self
            .active
            .as_ref()
            .is_some_and(|(active, _)| id == *active)
        {
            self.active = None;
            self.token += 1;
            if self.blocked() {
                self.finish();
            }
        }
    }

    pub(crate) fn sample(
        &mut self,
        device: Option<(DeviceId, &str)>,
        raw: GamepadState,
        now: Instant,
    ) -> GamepadState {
        if self.active.as_ref().map(|(id, key)| (*id, key.as_str())) != device {
            if self.blocked() {
                self.finish();
            }
            self.active = device.map(|(id, key)| (id, key.to_owned()));
            self.token += 1;
        }
        if self
            .session
            .since
            .is_some_and(|since| now.saturating_duration_since(since) >= TIMEOUT)
        {
            self.finish();
        }
        let s = &mut self.session;
        match s.stage {
            Stage::Buttons => {
                for b in raw.buttons.pressed() {
                    s.buttons.set(b, true);
                }
            }
            Stage::Rest => {
                if let Some(values) = s.rest.sample(now, raw) {
                    s.proposal = values;
                    s.stage = Stage::Range;
                }
            }
            Stage::Range if plausible(&raw) => s.proposal.extend(raw),
            Stage::Release => {
                if device.is_some() && released(&raw) {
                    if now.saturating_duration_since(*s.since.get_or_insert(now))
                        >= Duration::from_millis(250)
                    {
                        *s = Session::default();
                    }
                } else {
                    s.since = None;
                }
            }
            _ => {}
        }
        self.saved_values().map_or(raw, |config| config.apply(raw))
    }

    pub(crate) fn corrected(&self, key: &str, raw: GamepadState) -> GamepadState {
        self.saved.get(key).map_or(raw, |config| config.apply(raw))
    }

    fn saved_values(&self) -> Option<Correction> {
        self.active
            .as_ref()
            .and_then(|(_, key)| self.saved.get(key))
            .copied()
    }

    pub(crate) fn status(&self, now: Instant, raw: GamepadState) -> Option<Status> {
        self.active.as_ref()?;
        let s = &self.session;
        let values = match s.stage {
            Stage::Preview | Stage::Range => Some(s.proposal),
            _ => self.saved_values(),
        };
        let corrected = values
            .filter(Correction::valid)
            .map_or(raw, |v| v.apply(raw));
        Some(Status {
            token: self.token,
            stage: s.stage,
            buttons: s.buttons.pressed().map(|b| format!("{b:?}")).collect(),
            progress: (s.rest.elapsed(now) as f32 / REST_MS as f32).min(1.0),
            ready: s.proposal.valid(),
            values,
            corrected: [
                corrected.left_stick.x,
                corrected.left_stick.y,
                corrected.right_stick.x,
                corrected.right_stick.y,
                corrected.left_trigger,
                corrected.right_trigger,
            ],
            error: self.error.clone(),
        })
    }
}

#[tauri::command]
pub(crate) fn calibration_action(
    core: State<'_, Core>,
    key: String,
    token: u64,
    action: Action,
) -> Res<u64> {
    if matches!(action, Action::Start)
        && (key.starts_with("pending:") || core.shared.controller_blocked())
    {
        return Err(yp_model::i18n::tr(
            "Schließe zuerst die Gerätezuordnung ab.",
            "Finish controller setup first.",
        )
        .into());
    }
    let path = core.settings_path.with_file_name("calibration.json");
    lock(&core.shared.calibration).action(&key, token, action, &path)
}
