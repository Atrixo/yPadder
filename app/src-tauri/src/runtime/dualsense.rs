use super::Shared;
use crate::{Core, Res, lock};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};
use yp_input::{Backend, DeviceId, DualSenseEffect, DualSenseLink};
use yp_model::{i18n::tr, mapping::MAX_LAYERS};

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Preferences {
    colors: Vec<Option<[u8; 3]>>,
    left: u8,
    right: u8,
}

impl Preferences {
    fn valid(&self) -> bool {
        self.colors.len() <= MAX_LAYERS && self.left <= 8 && self.right <= 8
    }

    fn empty(&self) -> bool {
        self.left == 0 && self.right == 0 && self.colors.iter().all(Option::is_none)
    }

    fn output(&self, layer: u8) -> Output {
        Output {
            light: self.colors.get(usize::from(layer)).copied().flatten(),
            resistance: (self.left != 0 || self.right != 0).then_some((self.left, self.right)),
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
struct Output {
    light: Option<[u8; 3]>,
    resistance: Option<(u8, u8)>,
}

impl Output {
    fn change(&mut self, next: Self, mut send: impl FnMut(DualSenseEffect) -> bool) -> bool {
        let mut ok = true;
        if self.resistance != next.resistance {
            let (left, right) = next.resistance.unwrap_or_default();
            if send(DualSenseEffect::Resistance { left, right }) {
                self.resistance = next.resistance;
            } else {
                self.resistance = self.resistance.or(next.resistance);
                ok = false;
            }
        }
        if self.light != next.light && (ok || next.light.is_none()) {
            if send(DualSenseEffect::Lightbar(next.light.unwrap_or_default())) {
                self.light = next.light;
            } else {
                self.light = self.light.or(next.light);
                ok = false;
            }
        }
        ok
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct View {
    link: &'static str,
    active: bool,
    failed: bool,
    reset_pending: bool,
    armed: bool,
}

#[derive(Serialize)]
pub(crate) struct Snapshot {
    name: String,
    layers: Vec<String>,
    preferences: Preferences,
    armed: bool,
}

struct Session {
    instance: u64,
    link: &'static str,
    key: String,
    armed: BTreeSet<String>,
    output: Output,
    failed: bool,
    retry: Option<Instant>,
}

impl Session {
    fn view(&self) -> View {
        View {
            link: self.link,
            active: !self.failed && self.output != Output::default(),
            failed: self.failed,
            reset_pending: self.retry.is_some(),
            armed: !self.armed.is_empty(),
        }
    }

    fn apply(&mut self, next: Output, now: Instant, mut send: impl FnMut(DualSenseEffect) -> bool) {
        if self.retry.is_some_and(|until| now < until) {
            return;
        }
        if self.failed || !self.output.change(next, &mut send) {
            self.armed.clear();
            self.failed = true;
            self.retry = (!self.output.change(Output::default(), send))
                .then_some(now + Duration::from_secs(1));
        }
    }
}

type Target<'a> = (&'a str, Option<(&'a str, u8)>);
type Saved = BTreeMap<String, BTreeMap<String, Preferences>>;

#[derive(Default)]
pub(super) struct Feedback {
    saved: Saved,
    error: Option<String>,
    connected: BTreeMap<DeviceId, Session>,
    pub(super) selected: std::sync::Arc<str>,
}

fn stale() -> String {
    tr(
        "DualSense oder Profil geändert. Bitte öffne die Einstellungen erneut.",
        "The DualSense or profile changed. Please reopen these settings.",
    )
    .into()
}

impl Feedback {
    pub(super) fn load(&mut self, path: &Path) {
        match std::fs::read(path) {
            Ok(bytes) => match serde_json::from_slice::<Saved>(&bytes) {
                Ok(data)
                    if data
                        .values()
                        .flat_map(|profiles| profiles.values())
                        .all(Preferences::valid) =>
                {
                    self.saved = data
                }
                _ => {
                    self.error = Some(
                        tr(
                            "Ungültige DualSense-Einstellungen.",
                            "Invalid DualSense settings.",
                        )
                        .into(),
                    )
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    pub(super) fn attach(&mut self, id: DeviceId, instance: u64, link: Option<DualSenseLink>) {
        self.connected.remove(&id);
        let Some(link) = link else {
            return;
        };
        let link = match link {
            DualSenseLink::Usb => "usb",
            DualSenseLink::Bluetooth => "bluetooth",
        };
        self.connected.insert(
            id,
            Session {
                instance,
                link,
                key: String::new(),
                armed: BTreeSet::new(),
                output: Output::default(),
                failed: false,
                retry: None,
            },
        );
    }

    pub(super) fn disconnect(&mut self, id: DeviceId) {
        self.connected.remove(&id);
    }

    pub(super) fn available(&self) -> bool {
        !self.connected.is_empty()
    }

    pub(super) fn view(&self, id: DeviceId) -> Option<View> {
        self.connected
            .get(&id)
            .filter(|s| !s.key.is_empty())
            .map(Session::view)
    }

    fn session(&self, instance: u64, key: &str) -> Res<&Session> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        self.connected
            .values()
            .find(|s| {
                s.instance == instance && !s.key.is_empty() && s.key == format!("{}:{key}", s.link)
            })
            .ok_or_else(stale)
    }

    fn save(
        &mut self,
        path: &Path,
        instance: u64,
        key: &str,
        profile: &str,
        preferences: Preferences,
        armed: bool,
    ) -> Res<()> {
        let session = self.session(instance, key)?;
        if !preferences.valid() || armed && (preferences.empty() || session.retry.is_some()) {
            return Err(tr(
                "Wähle mindestens eine gültige Farbe oder einen Widerstand und warte auf das Zurücksetzen.",
                "Choose a valid color or resistance and wait for any pending reset.",
            ).into());
        }
        let mut next = self.saved.clone();
        let profiles = next.entry(session.key.clone()).or_default();
        if preferences.empty() {
            profiles.remove(profile);
            if profiles.is_empty() {
                next.remove(&session.key);
            }
        } else {
            profiles.insert(profile.into(), preferences);
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("tmp");
        let text = serde_json::to_vec_pretty(&next).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(tmp, path).map_err(|e| e.to_string())?;
        self.saved = next;
        let s = self
            .connected
            .values_mut()
            .find(|s| s.instance == instance)
            .ok_or_else(stale)?;
        if armed {
            s.failed = false;
            s.armed.insert(profile.into());
        } else {
            s.armed.remove(profile);
        }
        Ok(())
    }

    pub(super) fn tick<'a>(
        &mut self,
        backend: &mut dyn Backend,
        now: Instant,
        mut target: impl FnMut(DeviceId) -> Option<Target<'a>>,
    ) {
        for (&id, s) in &mut self.connected {
            let mut next = Output::default();
            if let Some((key, active)) = target(id) {
                if s.key.split_once(':').map(|(_, k)| k) != Some(key) {
                    s.armed.clear();
                    s.key = format!("{}:{key}", s.link);
                }
                if let Some((profile, layer)) = active
                    && s.armed.contains(profile)
                    && let Some(p) = self
                        .saved
                        .get(&s.key)
                        .and_then(|profiles| profiles.get(profile))
                {
                    next = p.output(layer);
                }
            } else {
                s.armed.clear();
                s.key.clear();
            }
            s.apply(next, now, |effect| {
                backend.set_dualsense(id, effect).is_ok()
            });
        }
    }

    pub(super) fn stop(&mut self, backend: &mut dyn Backend) {
        for (&id, s) in &mut self.connected {
            s.armed.clear();
            for attempt in 0..3 {
                if s.output.change(Output::default(), |effect| {
                    backend.set_dualsense(id, effect).is_ok()
                }) {
                    break;
                }
                if attempt < 2 {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
    }
}

impl Shared {
    pub(crate) fn forget_dualsense(&self, id: &str) {
        for s in lock(&self.feedback).connected.values_mut() {
            s.armed.remove(id);
        }
    }
}

#[tauri::command]
pub(crate) fn dualsense_load(
    core: tauri::State<'_, Core>,
    instance: u64,
    key: String,
    profile: String,
) -> Res<Snapshot> {
    let (mapping, _) = core.store.load(&profile)?;
    let feedback = lock(&core.shared.feedback);
    let s = feedback.session(instance, &key)?;
    let mut preferences = feedback
        .saved
        .get(&s.key)
        .and_then(|profiles| profiles.get(&profile))
        .cloned()
        .unwrap_or_default();
    preferences.colors.resize(mapping.layers.len(), None);
    Ok(Snapshot {
        name: mapping.name,
        layers: mapping.layers.into_iter().map(|l| l.name).collect(),
        preferences,
        armed: s.armed.contains(&profile),
    })
}

#[tauri::command]
pub(crate) fn dualsense_save(
    core: tauri::State<'_, Core>,
    instance: u64,
    key: String,
    profile: String,
    preferences: Preferences,
    armed: bool,
) -> Res<()> {
    let _guard = lock(&core.current);
    let (mapping, _) = core.store.load(&profile)?;
    if preferences.colors.len() != mapping.layers.len() {
        return Err(stale());
    }
    let path = core.settings_path.with_file_name("dualsense.json");
    lock(&core.shared.feedback).save(&path, instance, &key, &profile, preferences, armed)
}

#[tauri::command]
pub(crate) fn dualsense_stop(core: tauri::State<'_, Core>, instance: u64) -> Res<()> {
    let mut feedback = lock(&core.shared.feedback);
    let s = feedback
        .connected
        .values_mut()
        .find(|s| s.instance == instance)
        .ok_or_else(stale)?;
    s.armed.clear();
    Ok(())
}
