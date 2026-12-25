use super::{Device, Shared, busy};
use crate::{Core, lock};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, State};
use yp_input::{Backend, Button, DeviceId, GamepadState};
use yp_model::{i18n::tr, ids::parse_control, mapping::Control};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Group {
    keys: Vec<String>,
    buttons: BTreeMap<String, String>,
    swap_sticks: bool,
    invert_left_y: bool,
    invert_right_y: bool,
    swap_triggers: bool,
    rumble: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VirtualConfig {
    groups: Vec<Group>,
}

const BUTTONS: [(Button, u16); 14] = [
    (Button::DPadUp, 1),
    (Button::DPadDown, 2),
    (Button::DPadLeft, 4),
    (Button::DPadRight, 8),
    (Button::Start, 16),
    (Button::Back, 32),
    (Button::LeftStick, 64),
    (Button::RightStick, 128),
    (Button::LeftShoulder, 256),
    (Button::RightShoulder, 512),
    (Button::South, 4096),
    (Button::East, 8192),
    (Button::West, 16384),
    (Button::North, 32768),
];

fn flag(id: &str) -> Option<(Button, u16)> {
    let Control::Button(b) = parse_control(id)? else {
        return None;
    };
    BUTTONS.into_iter().find(|&(source, _)| source == b)
}

struct Route {
    flags: [(Button, u16); 14],
    ready: BTreeSet<u64>,
    feedback_ready: BTreeSet<u64>,
}

impl VirtualConfig {
    fn routes(&self, available: &BTreeSet<String>) -> Option<Vec<Route>> {
        if !(1..=2).contains(&self.groups.len()) {
            return None;
        }
        let mut used = BTreeSet::new();
        self.groups
            .iter()
            .map(|g| {
                if g.keys.is_empty()
                    || g.keys
                        .iter()
                        .any(|k| !available.contains(k) || !used.insert(k))
                {
                    return None;
                }
                let mut flags = BUTTONS;
                for (from, to) in &g.buttons {
                    let b = flag(from)?.0;
                    let dst = flag(to)?.1;
                    flags.iter_mut().find(|(button, _)| *button == b)?.1 = dst;
                }
                Some(Route {
                    flags,
                    ready: BTreeSet::new(),
                    feedback_ready: BTreeSet::new(),
                })
            })
            .collect()
    }
}

#[derive(Default)]
struct Report {
    flags: u16,
    triggers: [u8; 2],
    axes: [i16; 4],
}

impl Report {
    fn add(&mut self, input: GamepadState, group: &Group, route: &Route) {
        for (button, mask) in route.flags {
            if input.buttons.is_pressed(button) {
                self.flags |= mask;
            }
        }
        let mut triggers = [input.left_trigger, input.right_trigger];
        if group.swap_triggers {
            triggers.swap(0, 1)
        }
        for (v, t) in self.triggers.iter_mut().zip(triggers) {
            *v = (*v).max((t.clamp(0., 1.) * 255.).round() as u8);
        }
        let (mut l, mut r) = (input.left_stick, input.right_stick);
        if group.swap_sticks {
            std::mem::swap(&mut l, &mut r);
        }
        if group.invert_left_y {
            l.y = -l.y;
        }
        if group.invert_right_y {
            r.y = -r.y;
        }
        for (v, a) in self.axes.iter_mut().zip([l.x, l.y, r.x, r.y]) {
            let axis = (a.clamp(-1., 1.) * if a < 0. { 32768. } else { 32767. }).round() as i16;
            if axis.unsigned_abs() > v.unsigned_abs() {
                *v = axis;
            }
        }
    }

    fn write(mut self, out: &mut [u8]) {
        for opposite in [3, 12] {
            if self.flags & opposite == opposite {
                self.flags &= !opposite;
            }
        }
        out[..2].copy_from_slice(&self.flags.to_le_bytes());
        out[2..4].copy_from_slice(&self.triggers);
        for (dest, axis) in out[4..].as_chunks_mut::<2>().0.iter_mut().zip(self.axes) {
            dest.copy_from_slice(&axis.to_le_bytes());
        }
    }
}

struct Session {
    id: u64,
    config: VirtualConfig,
    routes: Vec<Route>,
    slots: Vec<u8>,
    frame: [u8; 24],
    response: [u8; 4],
    received: Instant,
    updated: Instant,
    closing: bool,
}

#[derive(Default)]
struct StateData {
    generation: u64,
    available: BTreeSet<String>,
    session: Option<Session>,
    error: Option<String>,
}

#[derive(Default)]
pub(super) struct Hub(Mutex<StateData>);

#[derive(Default)]
pub(super) struct Motors(BTreeMap<DeviceId, ([u8; 2], Instant)>);

impl Motors {
    fn apply(
        &mut self,
        backend: &mut dyn Backend,
        mut desired: BTreeMap<DeviceId, [u8; 2]>,
        now: Instant,
    ) {
        self.0.retain(|&id, (old, since)| {
            let Some(v) = desired.remove(&id) else {
                let _ = backend.set_rumble(id, 0., 0.);
                return false;
            };
            if *old != v || now.duration_since(*since) >= Duration::from_millis(450) {
                let _ = backend.set_rumble(id, f32::from(v[0]) / 255., f32::from(v[1]) / 255.);
                *old = v;
                *since = now;
            }
            true
        });
        for (id, v) in desired {
            if backend
                .set_rumble(id, f32::from(v[0]) / 255., f32::from(v[1]) / 255.)
                .is_ok()
            {
                self.0.insert(id, (v, now));
            }
        }
    }

    pub(super) fn clear(&mut self, backend: &mut dyn Backend) {
        self.apply(backend, BTreeMap::new(), Instant::now());
    }

    pub(super) fn tick(
        &mut self,
        shared: &Shared,
        devices: &BTreeMap<DeviceId, Device>,
        backend: &mut dyn Backend,
        allowed: bool,
        now: Instant,
    ) -> bool {
        let mut data = lock(&shared.virtual_output.0);
        let Some(s) = data.session.as_mut() else {
            if data.available.len() != devices.len()
                || devices
                    .values()
                    .any(|d| !data.available.contains(&d.info.key) || d.hardware.pending)
            {
                data.available = devices
                    .values()
                    .filter(|d| matches!(d.info.id, DeviceId::Sdl(_)) && !d.hardware.pending)
                    .map(|d| d.info.key.clone())
                    .collect();
            }
            drop(data);
            if !self.0.is_empty() {
                self.clear(backend);
            }
            return false;
        };
        s.frame.fill(0);
        s.updated = now;
        let mut desired = BTreeMap::new();
        if allowed && !s.closing && !s.slots.is_empty() && shared.enabled() {
            let cal = lock(&shared.calibration);
            for (i, (g, route)) in s.config.groups.iter().zip(s.routes.iter_mut()).enumerate() {
                let mut report = Report::default();
                route.ready.retain(|inst| {
                    devices.values().any(|d| {
                        d.hardware.instance == *inst
                            && !d.hardware.pending
                            && g.keys.contains(&d.info.key)
                    })
                });
                route.feedback_ready.retain(|id| route.ready.contains(id));
                for d in devices
                    .values()
                    .filter(|d| !d.hardware.pending && g.keys.contains(&d.info.key))
                {
                    let input = cal.corrected(&d.info.key, d.state);
                    if !route.ready.contains(&d.hardware.instance) {
                        if !busy(&input) {
                            route.feedback_ready.remove(&d.hardware.instance);
                            if s.response[i * 2..i * 2 + 2] == [0, 0] {
                                route.feedback_ready.insert(d.hardware.instance);
                            }
                            route.ready.insert(d.hardware.instance);
                        }
                        continue;
                    }
                    report.add(input, g, route);
                    let feedback = [s.response[i * 2], s.response[i * 2 + 1]];
                    if feedback == [0, 0] {
                        route.feedback_ready.insert(d.hardware.instance);
                    }
                    if g.rumble
                        && d.info.rumble
                        && feedback != [0, 0]
                        && now.saturating_duration_since(s.received) < Duration::from_millis(100)
                        && route.feedback_ready.contains(&d.hardware.instance)
                    {
                        desired.insert(d.info.id, feedback);
                    }
                }
                report.write(&mut s.frame[i * 12..(i + 1) * 12]);
            }
        } else {
            for r in &mut s.routes {
                r.ready.clear();
            }
        }
        drop(data);
        self.apply(backend, desired, now);
        true
    }
}

impl Hub {
    pub(super) fn active(&self) -> bool {
        lock(&self.0).session.is_some()
    }

    pub(super) fn reserved(&self, key: &str) -> bool {
        lock(&self.0).session.as_ref().is_some_and(|s| {
            s.config
                .groups
                .iter()
                .any(|g| g.keys.iter().any(|k| k == key))
        })
    }

    pub(super) fn suspect(details: yp_input::DeviceDetails) -> bool {
        details.vendor_id == Some(0x045e) && details.product_id == Some(0x028e)
            || details.vendor_id.is_none()
            || details.product_id.is_none()
    }

    pub(super) fn close(&self) -> bool {
        if let Some(s) = lock(&self.0).session.as_mut() {
            s.frame.fill(0);
            s.closing = true;
            return true;
        }
        false
    }

    pub(super) fn enable(&self, shared: &Shared, enabled: bool, session: Option<u64>) -> bool {
        let mut data = lock(&self.0);
        if session.is_some() && data.session.as_ref().map(|s| s.id) != session {
            return false;
        }
        if let Some(s) = data.session.as_mut() {
            if enabled && (s.closing || s.slots.is_empty()) {
                shared
                    .enabled
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                return false;
            }
            if !enabled {
                s.frame.fill(0);

                for r in &mut s.routes {
                    r.ready.clear();
                }
            }
        }
        shared
            .enabled
            .store(enabled, std::sync::atomic::Ordering::SeqCst);
        true
    }
}

#[derive(Serialize)]
pub(crate) struct Status {
    session: Option<u64>,
    active: bool,
    busy: bool,
    driver: bool,
    hidhide: bool,
    slots: Vec<u8>,
    error: Option<String>,
    config: Option<VirtualConfig>,
}

fn hidhide_path() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var_os("ProgramFiles")?)
        .join(r"Nefarius Software Solutions\HidHide");
    ["HidHideClient.exe", r"x64\HidHideClient.exe"]
        .into_iter()
        .map(|name| p.join(name))
        .find(|x| x.is_file())
}

#[tauri::command]
pub(crate) fn open_hidhide() -> Result<(), String> {
    let e = || {
        tr(
            "HidHide-Konfiguration nicht gefunden.",
            "HidHide configuration client not found.",
        )
        .to_owned()
    };
    std::process::Command::new(hidhide_path().ok_or_else(e)?)
        .spawn()
        .map(|_| ())
        .map_err(|_| e())
}

#[tauri::command]
pub(crate) fn virtual_status(core: State<'_, Core>) -> Status {
    let driver = std::env::var_os("SystemRoot").is_some_and(|dir| {
        PathBuf::from(dir)
            .join(r"System32\drivers\ViGEmBus.sys")
            .is_file()
    });
    let hidhide = hidhide_path().is_some();
    let data = lock(&core.shared.virtual_output.0);
    let s = data.session.as_ref();
    Status {
        session: s.map(|s| s.id),
        active: s.is_some_and(|s| !s.closing && !s.slots.is_empty()),
        busy: s.is_some_and(|s| s.closing || s.slots.is_empty()),
        driver,
        hidhide,
        slots: s.map(|s| s.slots.clone()).unwrap_or_default(),
        error: data.error.clone(),
        config: s.map(|s| s.config.clone()),
    }
}

pub(crate) fn emergency(app: &AppHandle) {
    use tauri::Manager;
    if app.state::<Core>().shared.virtual_output.close() {
        crate::set_mapping_enabled(app, false);
    } else {
        crate::toggle_mapping(app);
    }
}

#[tauri::command]
pub(crate) fn set_virtual_enabled(
    app: AppHandle,
    core: State<'_, Core>,
    session: u64,
    enabled: bool,
) -> Result<crate::Status, String> {
    use tauri::Emitter;
    if !core
        .shared
        .virtual_output
        .enable(&core.shared, enabled, Some(session))
    {
        return Err(tr(
            "Virtuelle Sitzung ist nicht mehr verfügbar.",
            "The virtual session is no longer available.",
        )
        .into());
    }
    let status = core.status();
    let _ = app.emit("status", &status);
    crate::tray::refresh(&app);
    Ok(status)
}

#[tauri::command]
pub(crate) fn stop_virtual(app: AppHandle, core: State<'_, Core>) {
    if core.shared.virtual_output.close() {
        crate::set_mapping_enabled(&app, false);
    }
}

#[cfg(windows)]
fn run_bridge(shared: &Shared, count: u8) -> Result<(), u8> {
    let mut bridge = crate::bridge::Bridge::start(count, || {
        shared.stopping.load(std::sync::atomic::Ordering::SeqCst)
            || lock(&shared.virtual_output.0)
                .session
                .as_ref()
                .is_none_or(|s| s.closing)
    })?;
    {
        let mut data = lock(&shared.virtual_output.0);
        let Some(s) = data.session.as_mut() else {
            return Ok(());
        };
        s.slots = bridge
            .slots
            .iter()
            .copied()
            .filter(|v| *v < 4)
            .map(|v| v + 1)
            .collect();
    }
    loop {
        let frame = {
            let data = lock(&shared.virtual_output.0);
            let Some(s) = data.session.as_ref() else {
                break;
            };
            if s.closing || shared.stopping.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            if shared.enabled() && s.updated.elapsed() < Duration::from_millis(100) {
                s.frame
            } else {
                [0; 24]
            }
        };
        let response = bridge.exchange(&frame).map_err(|_| 6u8)?;
        if let Some(s) = lock(&shared.virtual_output.0).session.as_mut() {
            s.response = response;
            s.received = Instant::now();
        }
        std::thread::sleep(super::TICK);
    }
    let _ = bridge.exchange(&[0; 24]);
    Ok(())
}

#[cfg(not(windows))]
fn run_bridge(_: &Shared, _: u8) -> Result<(), u8> {
    Err(1)
}

fn service(app: AppHandle, shared: Arc<Shared>, count: u8) {
    let result = run_bridge(&shared, count);
    let mut data = lock(&shared.virtual_output.0);
    data.error = result.err().filter(|e| *e != 7).map(|e| {
        match e {
            1 => tr("ViGEmBus ist nicht verfügbar.", "ViGEmBus is unavailable."),
            2 => tr(
                "Zu wenige freie XInput-Plätze.",
                "Not enough free XInput slots.",
            ),
            4 => tr(
                "XInput-Platz nicht eindeutig. Bitte erneut verbinden.",
                "Ambiguous XInput slot. Please reconnect.",
            ),
            _ => tr(
                "Die virtuelle Verbindung ist fehlgeschlagen.",
                "The virtual connection failed.",
            ),
        }
        .to_owned()
    });
    shared
        .enabled
        .store(false, std::sync::atomic::Ordering::SeqCst);
    data.session = None;
    data.available.clear();
    drop(data);
    crate::set_mapping_enabled(&app, false);
}

#[tauri::command]
pub(crate) fn start_virtual(
    app: AppHandle,
    core: State<'_, Core>,
    config: VirtualConfig,
) -> Result<(), String> {
    let shared = core.shared.clone();
    if shared.osk() || shared.controller_blocked() || lock(&shared.calibration).blocked() {
        return Err(tr(
            "Bitte zuerst Einrichtung und Bildschirmtastatur schließen.",
            "Close setup and the on-screen keyboard first.",
        )
        .into());
    }
    let count = config.groups.len() as u8;
    {
        let mut data = lock(&shared.virtual_output.0);
        if shared.enabled() || data.session.is_some() {
            return Err(tr(
                "Zuerst Mapping ausschalten und die Verbindung trennen.",
                "Turn off mapping and disconnect first.",
            )
            .into());
        }
        let routes = config.routes(&data.available).ok_or_else(|| {
            tr(
                "SDL-Geräte und Tasten prüfen. Jedes Gerät darf nur einmal zugeordnet sein.",
                "Check SDL devices and buttons. Only assign each device once.",
            )
            .to_owned()
        })?;
        data.error = None;
        data.generation = data.generation.wrapping_add(1);
        data.session = Some(Session {
            id: data.generation,
            config,
            routes,
            slots: vec![],
            frame: [0; 24],
            response: [0; 4],
            received: Instant::now(),
            updated: Instant::now(),
            closing: false,
        });
    }
    if std::thread::Builder::new()
        .name("ypad-x360".into())
        .spawn(move || service(app, shared, count))
        .is_err()
    {
        lock(&core.shared.virtual_output.0).session = None;
        return Err(tr(
            "Ausgabedienst nicht verfügbar.",
            "Output service unavailable.",
        )
        .into());
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Emergency {
    held: BTreeMap<u64, Instant>,
    fired: bool,
}
impl Emergency {
    pub(super) fn check(
        &mut self,
        devices: &BTreeMap<DeviceId, Device>,
        combo: Option<&super::PanicCombo>,
        active: bool,
        now: Instant,
    ) -> bool {
        let Some((buttons, delay)) = combo.filter(|c| !c.0.is_empty()) else {
            *self = Self::default();
            return false;
        };
        if !active && !self.fired {
            self.held.clear();
            return false;
        }
        if self.fired {
            if !devices
                .values()
                .any(|d| buttons.iter().any(|&b| d.state.buttons.is_pressed(b)))
            {
                *self = Self::default();
            }
            return false;
        }
        let pressed = |d: &Device| buttons.iter().all(|&b| d.state.buttons.is_pressed(b));
        self.held.retain(|id, _| {
            devices
                .values()
                .any(|d| d.hardware.instance == *id && pressed(d))
        });
        for d in devices.values().filter(|d| pressed(d)) {
            if now.duration_since(*self.held.entry(d.hardware.instance).or_insert(now)) >= *delay {
                self.fired = true;
                return true;
            }
        }
        false
    }
    pub(super) fn latched(&self) -> bool {
        self.fired
    }
}

#[cfg(test)]
mod tests;
