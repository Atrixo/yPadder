pub(crate) mod controller;
mod devices;
pub(crate) mod dualsense;
mod players;
mod timing;
pub(crate) mod virtual_output;
use devices::{DeviceView, Hardware, Pulse, preferred_id};
pub use players::Assignment;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use yp_engine::{Engine, ResolvedAction};
use yp_input::{Button, DeviceFamily, DeviceId, DeviceInfo, Event, GamepadState};
use yp_model::i18n::tr;
use yp_model::ids::{control_id, output_id, parse_control, parse_output};
use yp_model::mapping::{Action, Binding, Curve, KeyCode, Mapping, Output, Side, StickMouse};
use yp_model::output::OutputEvent;
use yp_output::{OutputError, OutputSink, SendInputSink};

const TICK: Duration = Duration::from_millis(4);
const EMIT_EVERY: Duration = Duration::from_millis(16);
const KEEPALIVE: Duration = Duration::from_millis(500);

pub type PanicCombo = (Vec<Button>, Duration);

#[derive(Default)]
struct OutputChannel {
    sink: SendInputSink,
    last_error: Option<String>,
}

impl OutputChannel {
    fn snapshot(&mut self) -> (DeliveryView, Option<String>) {
        (self.sink.take_delivery().into(), self.last_error.clone())
    }

    fn apply(
        &mut self,
        send: impl FnOnce(&mut SendInputSink) -> Result<(), OutputError>,
    ) -> Result<(), String> {
        send(&mut self.sink).map_err(|error| {
            let message = match error {
                OutputError::Partial { sent, total } => yp_model::trf!(
                    "SendInput hat nur {sent} von {total} Eingaben übernommen. Prüfe die Berechtigungen des Zielprogramms.",
                    "SendInput accepted only {sent} of {total} events. Check the target application's privileges."
                ),
                OutputError::Unavailable => tr("Ausgabe ist auf diesem System nicht verfügbar", "Output is unavailable on this system").to_owned(),
                OutputError::Cursor => tr("Mauszeiger konnte nicht positioniert werden", "Could not move the mouse pointer").to_owned(),
            };
            self.last_error = Some(message.clone());
            message
        })
    }
}

#[derive(Default)]
pub struct Shared {
    virtual_output: virtual_output::Hub,
    pub(crate) couch: crate::couch::Couch,
    controllers: Mutex<controller::Setup>,
    feedback: Mutex<dualsense::Feedback>,
    players: Mutex<Arc<players::Config>>,
    rumble: Mutex<Option<devices::Request>>,
    layer_rumble: AtomicBool,
    pub(crate) calibration: Mutex<crate::calibration::Calibration>,
    output: Mutex<OutputChannel>,
    stopping: AtomicBool,
    mapping: Mutex<Option<Mapping>>,
    generation: AtomicU64,
    enabled: AtomicBool,
    panic: Mutex<Option<Arc<PanicCombo>>>,
    idle: AtomicBool,
    preferred: Mutex<Option<Arc<str>>>,
    steam: AtomicBool,
    osk: AtomicBool,
    used: Mutex<Option<Instant>>,
}

impl Shared {
    pub(crate) fn load_calibrations(&self) {
        let path = crate::settings::path().with_file_name("calibration.json");
        crate::lock(&self.calibration).load(&path);
        crate::lock(&self.controllers).load(&path.with_file_name("controllers.json"));
        crate::lock(&self.feedback).load(&path.with_file_name("dualsense.json"));
    }

    #[cfg(test)]
    pub(crate) fn published_mapping(&self) -> Option<Mapping> {
        self.mapping.lock().unwrap().clone()
    }

    pub(crate) fn set_layer_rumble(&self, enabled: bool) {
        self.layer_rumble.store(enabled, Ordering::SeqCst);
    }

    pub(crate) fn overlay_error(&self, error: String) {
        self.output().last_error = Some(format!("Overlay: {error}"));
    }

    pub fn request_stop(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        self.set_enabled(false);
        self.set_osk(false);
    }

    fn output(&self) -> std::sync::MutexGuard<'_, OutputChannel> {
        self.output.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn osk_output(
        &self,
        send: impl FnOnce(&mut SendInputSink) -> Result<(), OutputError>,
    ) -> Result<(), String> {
        let setup = crate::lock(&self.controllers);
        let calibration = crate::lock(&self.calibration);
        if setup.blocked() || calibration.blocked() {
            return Err(tr("Kalibrierung läuft", "Calibration in progress").into());
        }
        let mut output = self.output();
        if self.stopping.load(Ordering::SeqCst) {
            return Err(tr("yPadder wird beendet", "yPadder is shutting down").to_owned());
        }
        output.apply(send)
    }

    pub fn send_text(&self, text: &str) -> Result<(), String> {
        self.osk_output(|s| s.send_text(text))
    }

    pub fn tap(&self, key: KeyCode, mods: &[KeyCode]) -> Result<(), String> {
        self.osk_output(|s| s.tap(key, mods))
    }

    fn send_snippets(&self, texts: Vec<String>, current: impl Fn() -> bool) {
        for text in texts {
            if !self.enabled() || self.osk() || !current() || self.send_text(&text).is_err() {
                break;
            }
        }
    }

    fn send(&self, events: &[OutputEvent]) {
        let setup = crate::lock(&self.controllers);
        let calibration = crate::lock(&self.calibration);
        let mut output = self.output();
        if setup.blocked() || calibration.blocked() {
            let _ = output.apply(SendInputSink::release_all);
        } else if !self.stopping.load(Ordering::SeqCst) {
            let _ = output.apply(|s| s.send(events));
        }
    }

    fn shutdown(&self, engine: &mut Option<Engine>, osk_engine: &mut Option<Engine>) -> bool {
        for engine in [engine, osk_engine].into_iter().flatten() {
            engine.release_all();
        }
        self.output().apply(SendInputSink::release_all).is_ok()
    }

    pub fn set_mapping(&self, id: &str, mapping: Mapping) {
        self.update_players(id, &mapping);
        *self.mapping.lock().unwrap_or_else(|e| e.into_inner()) = Some(mapping);
        let mut feedback = crate::lock(&self.feedback);
        feedback.selected = Arc::from(id);
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    pub fn has_mapping(&self) -> bool {
        self.has_players() || self.mapping.lock().map(|m| m.is_some()).unwrap_or(false)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.virtual_output.enable(self, enabled, None);
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn set_preferred(&self, key: Option<String>) {
        *self.preferred.lock().unwrap_or_else(|e| e.into_inner()) = key.map(Arc::from);
    }

    fn preferred(&self) -> Option<Arc<str>> {
        self.preferred.lock().ok().and_then(|p| p.clone())
    }

    pub fn set_osk(&self, open: bool) {
        self.osk.store(open, Ordering::SeqCst);
    }

    pub(crate) fn osk(&self) -> bool {
        self.osk.load(Ordering::SeqCst)
    }

    pub fn set_steam(&self, running: bool) {
        self.steam.store(running, Ordering::SeqCst);
    }

    pub fn used_within(&self, window: Duration) -> bool {
        self.used
            .lock()
            .ok()
            .and_then(|u| *u)
            .is_some_and(|t| t.elapsed() <= window)
    }

    pub fn idle(&self) -> bool {
        self.idle.load(Ordering::SeqCst)
    }

    pub fn set_panic(&self, combo: Option<PanicCombo>) {
        *self.panic.lock().unwrap_or_else(|e| e.into_inner()) = combo.map(Arc::new);
    }

    fn panic(&self) -> Option<Arc<PanicCombo>> {
        self.panic.lock().ok().and_then(|p| p.clone())
    }
}

#[derive(Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LivePayload {
    pub configuring: bool,
    pub calibrating: bool,
    pub(crate) calibration: Option<crate::calibration::Status>,
    pub turn_meter: Option<(u64, i64)>,
    pub mapping_name: Option<String>,
    pub layer_name: Option<String>,
    pub layer_order: Vec<u8>,
    pub resolved_now: bool,
    pub delivery: DeliveryView,
    pub last_delivery: Option<DeliveryView>,
    pub resolved_actions: Vec<ActionView>,
    pub output_error: Option<String>,
    pub backend: &'static str,
    pub device: Option<String>,
    pub family: Option<String>,
    pub devices: Vec<DeviceView>,
    pub multiplayer: bool,
    pub pinned: bool,
    pub steam: bool,
    pub osk: bool,
    pub gyro: [f32; 3],
    pub touch: [[f32; 3]; 2],
    pub has_gyro: bool,
    pub has_touchpad: bool,
    pub dual_link: bool,
    pub buttons: Vec<String>,
    pub left_stick: [f32; 2],
    pub right_stick: [f32; 2],
    pub left_trigger: f32,
    pub right_trigger: f32,
    pub enabled: bool,
    pub layer: u8,
    pub tick_rate: u32,
}

#[derive(Serialize, serde::Deserialize, Default, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryView {
    submitted: usize,
    accepted: usize,
    cursor_attempts: usize,
    cursor_moves: usize,
}

impl From<yp_output::Delivery> for DeliveryView {
    fn from(d: yp_output::Delivery) -> Self {
        Self {
            submitted: d.submitted,
            accepted: d.accepted,
            cursor_attempts: d.cursor_attempts,
            cursor_moves: d.cursor_moves,
        }
    }
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ActionView {
    layer: Option<u8>,
    chord: Option<String>,
    overrides_base: bool,
    control: String,
    outputs: Vec<String>,
}

fn resolved_actions(engine: &Engine) -> Vec<ActionView> {
    let single = |control: &str, output: &str| ActionView {
        layer: None,
        chord: None,
        overrides_base: false,
        control: control.into(),
        outputs: vec![output.into()],
    };
    engine
        .last_resolved()
        .iter()
        .map(|action| match *action {
            ResolvedAction::Cycle(index, _) | ResolvedAction::Binding(index) => {
                let b = &engine.mapping().bindings[index];
                let outputs = match *action {
                    ResolvedAction::Cycle(_, selected) => vec![output_id(b.outputs[selected])],
                    _ => b.outputs.iter().copied().map(output_id).collect(),
                };
                ActionView {
                    layer: Some(b.layer),
                    chord: b
                        .chord
                        .map(|c| control_id(yp_model::mapping::Control::Button(c))),
                    overrides_base: b.layer != 0
                        && engine.mapping().bindings.iter().any(|base| {
                            base.layer == 0
                                && base.control == b.control
                                && (base.chord.is_none() || base.chord == b.chord)
                                && !base.outputs.is_empty()
                        }),
                    control: control_id(b.control),
                    outputs,
                }
            }
            ResolvedAction::StickMouse { side, spring } => single(
                if side == Side::Left {
                    "stick.left"
                } else {
                    "stick.right"
                },
                if spring { "mouse:spring" } else { "mouse:move" },
            ),
            ResolvedAction::Gyro => single("gyro", "mouse:move"),
            ResolvedAction::TouchMove => single("touchpad", "mouse:move"),
            ResolvedAction::TouchClick => single("touchpad", "mouse:left"),
            ResolvedAction::TouchScroll(dir) => single("touchpad", &output_id(Output::Wheel(dir))),
        })
        .collect()
}

#[tauri::command]
pub(crate) async fn rumble_test(
    key: String,
    instance: u64,
    core: tauri::State<'_, crate::Core>,
) -> Result<(), String> {
    let shared = core.shared.clone();
    tauri::async_runtime::spawn_blocking(move || shared.identify(key, instance))
        .await
        .map_err(|e| e.to_string())?
}

struct Device {
    hardware: Hardware,
    info: DeviceInfo,
    state: GamepadState,
    last_input: Option<Instant>,
}

fn busy(s: &GamepadState) -> bool {
    !s.buttons.is_empty()
        || s.left_trigger >= 0.1
        || s.right_trigger >= 0.1
        || s.left_stick.magnitude() >= 0.3
        || s.right_stick.magnitude() >= 0.3
}

fn choose(
    devices: &BTreeMap<DeviceId, Device>,
    current: Option<DeviceId>,
    preferred: Option<&str>,
) -> Option<DeviceId> {
    if let Some(id) = preferred.and_then(|key| preferred_id(devices, key)) {
        return Some(id);
    }
    let current = current.filter(|c| devices.contains_key(c));
    if let Some(c) = current
        && devices[&c]
            .last_input
            .is_some_and(|_| busy(&devices[&c].state))
    {
        return Some(c);
    }
    devices
        .iter()
        .filter_map(|(id, d)| d.last_input.map(|t| (t, *id)))
        .max()
        .map(|(_, id)| id)
        .or(current)
        .or_else(|| devices.keys().next().copied())
}

fn dual_link(devices: &BTreeMap<DeviceId, Device>) -> bool {
    let xbox = |bt: bool| {
        devices.values().any(|d| {
            d.info.family == DeviceFamily::Xbox
                && if bt {
                    d.info.bluetooth || d.hardware.connection() == yp_input::Connection::Bluetooth
                } else {
                    !d.info.bluetooth && d.hardware.connection() == yp_input::Connection::Wired
                }
        })
    };
    xbox(true) && xbox(false) && devices.values().all(|d| d.last_input.is_none())
}

fn osk_mapping(base: Option<&Mapping>) -> Mapping {
    let mut m = Mapping::default();
    m.sticks[1].mouse = Some(StickMouse {
        speed: 1400,
        accel_ms: 180,
        precision: None,
        precision_scale: 0.35,
        ..StickMouse::default()
    });
    m.sticks[1].curve = Curve::Power(1.8);
    m.sticks[1].inner_deadzone = 0.15;
    if let (Some(c), Some(o)) = (parse_control("trigger.right"), parse_output("mouse:left")) {
        m.add(Binding::new(c, [o]));
    }
    if let Some(b) = base {
        m.gyro = b.gyro;
        m.gyro.aim.flick = false;
        m.touchpad = b.touchpad;
    }
    m
}

fn payload(
    backend: &'static str,
    device: Option<(&str, &str)>,
    s: &GamepadState,
    enabled: bool,
    engine: Option<&Engine>,
    output_error: Option<String>,
    tick_rate: u32,
) -> LivePayload {
    LivePayload {
        configuring: false,
        calibrating: false,
        calibration: None,
        backend,
        delivery: DeliveryView::default(),
        last_delivery: None,
        resolved_now: false,
        turn_meter: engine.map(Engine::turn_meter),
        mapping_name: engine
            .map(|e| e.mapping().name.clone())
            .filter(|name| !name.is_empty()),
        layer_order: engine.map(|e| e.layer_order().to_vec()).unwrap_or_default(),
        layer_name: engine
            .and_then(|e| e.mapping().layers.get(usize::from(e.layer())))
            .map(|l| l.name.clone()),
        resolved_actions: engine.map(resolved_actions).unwrap_or_default(),
        output_error,
        device: device.map(|(n, _)| n.to_owned()),
        family: device.map(|(_, f)| f.to_owned()),
        devices: Vec::new(),
        multiplayer: false,
        pinned: false,
        steam: false,
        osk: false,
        gyro: s.gyro,
        touch: s.touch.map(|t| [if t.down { 1.0 } else { 0.0 }, t.x, t.y]),
        has_gyro: false,
        has_touchpad: false,
        dual_link: false,
        buttons: Button::ALL
            .into_iter()
            .filter(|b| s.buttons.is_pressed(*b))
            .map(|b| format!("{b:?}"))
            .collect(),
        left_stick: [s.left_stick.x, s.left_stick.y],
        right_stick: [s.right_stick.x, s.right_stick.y],
        left_trigger: s.left_trigger,
        right_trigger: s.right_trigger,
        enabled,
        layer: engine.map_or(0, Engine::layer),
        tick_rate,
    }
}

fn tick_preview(preview: &mut Option<Engine>, source: &Engine, input: &GamepadState, dt: Duration) {
    let e = preview.get_or_insert_with(|| Engine::new(source.mapping().clone()));
    e.tick(input, dt);
    e.take_actions();
    e.take_snippets();
}

pub fn spawn(app: AppHandle, shared: Arc<Shared>) {
    std::thread::Builder::new()
        .name("yp-runtime".into())
        .spawn(move || {
            run(&app, shared);
            app.exit(0);
        })
        .expect("Laufzeit-Thread konnte nicht gestartet werden");
}

fn run(app: &AppHandle, shared: Arc<Shared>) {
    let mut backend = yp_input::default_backend();
    let mut engine: Option<Engine> = None;
    let mut roster = players::Roster::default();
    let mut multiplayer = false;
    let mut osk_owner: Option<(DeviceId, Instant)> = None;
    let mut radial = crate::radial::Controller::default();
    let mut radial_was_active = false;
    let mut preview = None;
    let mut clock = timing::LiveClock::default();
    let mut resume = timing::Resume::default();
    let mut generation = u64::MAX;
    let mut events = Vec::new();
    let mut devices: BTreeMap<DeviceId, Device> = BTreeMap::new();
    let mut pulse = Pulse::default();
    let mut motors = virtual_output::Motors::default();
    let mut quarantine = BTreeMap::new();
    let mut virtual_last = None;
    let mut emergency = virtual_output::Emergency::default();
    let mut instance = 0u64;
    let mut active: Option<DeviceId> = None;
    let mut was_enabled = false;
    let mut last = Instant::now();
    let mut last_payload: Option<LivePayload> = None;
    let mut ticks = 0u32;
    let mut rate_start = Instant::now();
    let mut tick_rate = 0;
    let mut nav = crate::osk::Nav::default();
    let mut osk_engine: Option<Engine> = None;
    let mut close_buttons: Vec<Button> = Vec::new();
    let mut was_osk = false;
    let mut osk_suppress = false;
    let mut combo_since: Option<Instant> = None;
    let mut combo_fired = false;
    let mut suppress = false;

    loop {
        if shared.stopping.load(Ordering::SeqCst) {
            crate::lock(&shared.feedback).stop(backend.as_mut());
            motors.clear(backend.as_mut());
            pulse.stop(backend.as_mut());
            let mut first_attempt = true;
            while !shared.shutdown(&mut engine, &mut osk_engine) {
                if first_attempt {
                    crate::tray::show_main(app);
                    first_attempt = false;
                }
                let mut p = last_payload.clone().unwrap_or_else(|| {
                    payload(
                        backend.name(),
                        None,
                        &GamepadState::default(),
                        false,
                        None,
                        None,
                        0,
                    )
                });
                let (delivery, error) = shared.output().snapshot();
                p.delivery = delivery;
                p.output_error = error.map(|message| {
                    yp_model::trf!(
                        "yPadder wartet vor dem Beenden auf die Freigabe der Tasten. {message}",
                        "yPadder is waiting for all keys and buttons to be released before exiting. {message}"
                    )
                });
                p.enabled = false;
                p.osk = false;
                p.layer = 0;
                p.layer_name = None;
                p.resolved_now = false;
                p.resolved_actions.clear();
                let _ = app.emit("live", &p);
                std::thread::sleep(Duration::from_millis(100));
            }
            return;
        }
        let started = Instant::now();
        backend.poll(started, &mut events);
        let now = Instant::now();
        let dt = now - last;
        last = now;
        ticks += 1;
        if now - rate_start >= Duration::from_secs(1) {
            tick_rate = (f64::from(ticks) / (now - rate_start).as_secs_f64()).round() as u32;
            ticks = 0;
            rate_start = now;
        }

        let mut active_disconnected = false;
        if shared.virtual_output.active() {
            virtual_last = Some(now);
        } else if virtual_last.is_some_and(|t| now.duration_since(t) > Duration::from_millis(600)) {
            virtual_last = None;
            let current = backend.devices();
            for (_, info) in std::mem::take(&mut quarantine) {
                if current.contains(&info) && backend.virtual_bus(info.id) != Some(true) {
                    events.push(Event::Connected(info));
                }
            }
        }
        for e in events.drain(..) {
            match e {
                Event::Connected(info) => {
                    instance += 1;
                    let details = backend.details(info.id);
                    if (virtual_last.is_some() || shared.virtual_output.active())
                        && virtual_output::Hub::suspect(details)
                        && backend.virtual_bus(info.id) != Some(false)
                    {
                        quarantine.insert(info.id, info);
                        continue;
                    }
                    crate::lock(&shared.feedback).attach(
                        info.id,
                        instance,
                        backend.dualsense_link(info.id),
                    );
                    let reserved = shared.virtual_output.reserved(&info.key)
                        || shared.preferred().as_deref() == Some(&info.key)
                        || crate::lock(&shared.players).devices.contains_key(&info.key);
                    crate::lock(&shared.controllers).attach(
                        instance,
                        &info.key,
                        details.identity,
                        backend.physical_layout(info.id),
                        reserved,
                    );
                    devices.insert(
                        info.id,
                        Device {
                            hardware: Hardware::new(&info, details, instance, now),
                            info,
                            state: GamepadState::default(),
                            last_input: None,
                        },
                    );
                }
                Event::Disconnected(id) => {
                    quarantine.remove(&id);
                    crate::lock(&shared.calibration).disconnect(id);
                    if let Some(d) = devices.remove(&id) {
                        crate::lock(&shared.controllers).detach(d.hardware.instance);
                    }
                    active_disconnected |= active == Some(id);
                    pulse.disconnect(id);
                    crate::lock(&shared.feedback).disconnect(id);
                    if osk_owner.is_some_and(|(owner, _)| owner == id) {
                        osk_owner = None;
                        if shared.osk() {
                            crate::osk::close(app);
                        }
                    }
                }
                Event::State(id, s) => {
                    if let Some(d) = devices.get_mut(&id) {
                        d.hardware.logical = s;
                    }
                }
            }
        }
        let (reassigned, configuring) = {
            let mut setup = crate::lock(&shared.controllers);
            (
                setup.update(&mut devices, backend.as_ref(), now),
                setup.blocked(),
            )
        };
        let suspended = resume.update(dt, &devices, &shared) || configuring;
        if suspended {
            pulse.suspend(backend.as_mut(), &shared);
        } else {
            pulse.tick(backend.as_mut(), &devices, &shared, now);
        }
        let config = crate::lock(&shared.players).clone();
        let switching = multiplayer != config.enabled;
        multiplayer = config.enabled;
        let keyboard_open = shared.osk();
        if !multiplayer
            || !keyboard_open && (was_osk || osk_owner.is_some_and(|(_, until)| now >= until))
        {
            osk_owner = None;
        }
        let fixed = osk_owner
            .filter(|_| keyboard_open)
            .map(|(id, _)| id)
            .or_else(|| {
                active.filter(|id| {
                    crate::lock(&shared.calibration).blocked() && devices.contains_key(id)
                })
            });
        let next = fixed.or_else(|| choose(&devices, active, shared.preferred().as_deref()));
        let device_changed = switching || next != active || active_disconnected || reassigned;
        if device_changed {
            nav.reset();
            combo_since = None;
            combo_fired = false;
            suppress = false;
            osk_suppress = false;
            preview = None;
            active = next;
            for e in [&mut engine, &mut osk_engine].into_iter().flatten() {
                shared.send(&e.release_all());
            }
        }
        let device = active.and_then(|id| devices.get(&id));
        let raw_state = device.map_or_else(GamepadState::default, |d| d.state);
        let (state, calibrating) = {
            let mut monitor = crate::lock(&shared.calibration);
            let key = device.map(|d| (d.info.id, d.info.key.as_str()));
            (monitor.sample(key, raw_state, now), monitor.blocked())
        };

        let current = shared.generation.load(Ordering::SeqCst);
        if switching || !multiplayer && (device_changed || current != generation) {
            pulse.cancel_mapping(backend.as_mut());
            let reset = radial.cancel();
            if reset.changed {
                crate::overlay::radial(app, None);
            }
            if !reset.events.is_empty() {
                shared.send(&reset.events);
            }
        }
        if switching || !multiplayer && current != generation {
            preview = None;
            generation = current;
            if let Some(old) = engine.as_mut() {
                shared.send(&old.release_all());
            }
            let mapping = if multiplayer {
                None
            } else {
                crate::lock(&shared.mapping).clone()
            };
            close_buttons = players::close_buttons(mapping.as_ref());
            engine = mapping.map(Engine::new);
        }

        let connected = shared.virtual_output.active();
        if emergency.check(&devices, shared.panic().as_deref(), connected, now) {
            shared.virtual_output.close();
            crate::set_mapping_enabled(app, false);
        }
        if (multiplayer || switching)
            && roster.sync(&shared, &devices, config.clone(), now, suspended)
            && !connected
            && !emergency.latched()
        {
            virtual_output::emergency(app);
        }
        let resting = if multiplayer {
            roster.idle()
        } else {
            !busy(&state)
        };
        shared.idle.store(resting, Ordering::SeqCst);
        if !resting && let Ok(mut used) = shared.used.lock() {
            *used = Some(now);
        }

        let mut input = state;
        if suspended || calibrating || multiplayer || connected || emergency.latched() {
            combo_since = None;
            combo_fired = false;
            suppress = false;
        } else if let Some((buttons, hold)) =
            shared.panic().as_deref().filter(|(b, _)| !b.is_empty())
        {
            if buttons.iter().all(|b| state.buttons.is_pressed(*b)) {
                let since = *combo_since.get_or_insert(now);
                if !combo_fired && now - since >= *hold {
                    combo_fired = true;
                    suppress = true;
                    virtual_output::emergency(app);
                }
            } else {
                combo_since = None;
                combo_fired = false;
            }
            if suppress {
                if buttons.iter().any(|b| state.buttons.is_pressed(*b)) {
                    for b in buttons {
                        input.buttons.set(*b, false);
                    }
                } else {
                    suppress = false;
                }
            }
        }

        let blocked = suspended
            || calibrating
            || !multiplayer && device.is_some_and(|d| d.hardware.pending)
            || shared.couch.blocked(resting);
        let virtual_mode = motors.tick(
            &shared,
            &devices,
            backend.as_mut(),
            !blocked && !shared.osk() && !suppress,
            now,
        );
        let enabled = shared.enabled() && !blocked && !virtual_mode;
        let osk_open = shared.osk() && !blocked;
        if was_osk && !osk_open {
            osk_suppress = true;
        }
        if osk_suppress {
            let held = |b: &Button| state.buttons.is_pressed(*b);
            if close_buttons.iter().any(held) || held(&Button::Back) {
                for b in close_buttons.iter().chain([Button::Back].iter()) {
                    input.buttons.set(*b, false);
                }
            } else {
                osk_suppress = false;
            }
        }
        let step = if let Some(e) = engine
            .as_ref()
            .filter(|_| enabled && !osk_open && !suppress)
        {
            radial.tick(e.mapping(), &input, dt, || {
                crate::overlay::radial_ready(app)
                    && shared.enabled()
                    && shared.generation.load(Ordering::SeqCst) == generation
                    && !shared.osk()
                    && !shared.stopping.load(Ordering::SeqCst)
            })
        } else {
            radial.cancel()
        };
        let radial_active = step.blocked;
        if !enabled || osk_open || radial_active {
            pulse.cancel_mapping(backend.as_mut());
        }
        if radial_active
            && !radial_was_active
            && let Some(e) = engine.as_mut()
        {
            shared.send(&e.release_all());
        }
        radial_was_active = radial_active;
        if step.changed {
            crate::overlay::radial(app, step.view);
        }
        if radial_active || !step.events.is_empty() {
            shared.send(&step.events);
        }
        if step.keyboard {
            crate::osk::toggle(app);
        }
        if multiplayer || switching {
            let frame = roster.tick(enabled, blocked || osk_open, dt, || {
                crate::overlay::radial_ready(app)
            });
            for id in frame.stop {
                pulse.cancel_player(backend.as_mut(), id);
            }
            if let Some(menu) = frame.menu {
                crate::overlay::radial(app, menu);
            }
            let valid = Arc::ptr_eq(&config, &crate::lock(&shared.players))
                && !shared.stopping.load(Ordering::SeqCst)
                && (!enabled || shared.enabled())
                && (blocked || osk_open || !shared.osk())
                && (calibrating || !crate::lock(&shared.calibration).blocked());
            if valid {
                shared.send(&frame.events);
                if enabled && frame.keyboard.is_none() {
                    shared.send_snippets(frame.snippets, || {
                        Arc::ptr_eq(&config, &crate::lock(&shared.players))
                    });
                }
                for (id, strength, ms) in frame.pulses {
                    pulse.feedback(backend.as_mut(), devices.get(&id), now, strength, ms);
                }
                if let Some(id) = frame.keyboard {
                    osk_owner = Some((id, now + Duration::from_secs(2)));
                    crate::osk::toggle(app);
                }
            } else {
                roster = Default::default();
                crate::overlay::radial(app, None);
                pulse.cancel_mapping(backend.as_mut());
                let _ = shared.output().apply(SendInputSink::release_all);
            }
        }
        if osk_open {
            if !was_osk || device_changed {
                nav.reset();
                if let Some(engine) = engine.as_mut() {
                    shared.send(&engine.release_all());
                }
                let base = if multiplayer {
                    roster.mapping(active)
                } else {
                    engine.as_ref().map(Engine::mapping)
                };
                close_buttons = players::close_buttons(base);
                osk_engine = Some(Engine::new(osk_mapping(base)));
            }
            let inputs = nav.update(&state, now, &close_buttons);
            if !inputs.is_empty() {
                crate::osk::emit(app, inputs);
            }
            if let Some(e) = osk_engine.as_mut() {
                shared.send(&e.tick(&input, dt));
            }
        } else if let Some(mut e) = osk_engine.take() {
            shared.send(&e.release_all());
        } else if let Some(engine) = engine.as_mut().filter(|_| !radial_active) {
            if enabled {
                let previous_layer = engine.layer();
                shared.send(&engine.tick(&input, dt));
                let mut feedback = (engine.layer() != previous_layer
                    && shared.layer_rumble.load(Ordering::SeqCst))
                .then_some((30, 85));
                let actions = engine.take_actions();
                let texts = engine.take_snippets();
                if !actions.contains(&Action::Keyboard) && !suppress {
                    shared.send_snippets(texts, || {
                        shared.generation.load(Ordering::SeqCst) == generation
                    });
                }
                for action in actions {
                    match action {
                        Action::Keyboard => crate::osk::toggle(app),
                        Action::Rumble { strength, ms } => feedback = Some((strength, ms)),
                    }
                }
                if let Some((strength, ms)) = feedback
                    && shared.enabled()
                    && shared.generation.load(Ordering::SeqCst) == generation
                    && !shared.stopping.load(Ordering::SeqCst)
                    && !crate::lock(&shared.calibration).blocked()
                {
                    pulse.feedback(backend.as_mut(), device, now, strength, ms);
                }
            } else if was_enabled {
                shared.send(&engine.release_all());
            }
        }
        if !multiplayer && !osk_open && (!enabled || engine.is_none()) {
            shared.send(&[]);
        }
        if let Some(source) = engine
            .as_ref()
            .filter(|_| !enabled && !osk_open && !blocked && !virtual_mode)
        {
            tick_preview(&mut preview, source, &input, dt);
        } else {
            preview = None;
        }
        {
            let mut feedback = crate::lock(&shared.feedback);
            let selected = feedback.selected.clone();
            let running = feedback.available()
                && enabled
                && shared.enabled()
                && !shared.stopping.load(Ordering::SeqCst)
                && !osk_open
                && !shared.osk()
                && !radial_active
                && !shared.controller_blocked()
                && !crate::lock(&shared.calibration).blocked()
                && Arc::ptr_eq(&config, &crate::lock(&shared.players));
            feedback.tick(backend.as_mut(), now, |id| {
                let d = devices.get(&id).filter(|d| !d.hardware.pending)?;
                let target = if !running {
                    None
                } else if multiplayer {
                    roster.feedback_target(id)
                } else if active == Some(id)
                    && generation == shared.generation.load(Ordering::SeqCst)
                {
                    engine.as_ref().map(|e| (selected.as_ref(), e.layer()))
                } else {
                    None
                };
                Some((&d.info.key, target))
            });
        }
        let mode_changed = was_osk != osk_open || was_enabled != enabled;
        was_osk = osk_open;
        was_enabled = enabled;

        if clock.sample(now, raw_state.buttons, device_changed || mode_changed) {
            let active_engine = if virtual_mode {
                None
            } else if osk_open {
                osk_engine.as_mut()
            } else if multiplayer {
                roster.engine(active)
            } else if radial_active {
                radial.engine().or(engine.as_mut())
            } else if enabled {
                engine.as_mut()
            } else {
                preview.as_mut()
            };
            let (delivery, output_error) = shared.output().snapshot();
            let p = payload(
                backend.name(),
                active
                    .and_then(|id| devices.get(&id))
                    .map(|d| (d.info.name.as_str(), d.info.family.id())),
                &raw_state,
                enabled || (virtual_mode && shared.enabled() && !blocked && !osk_open),
                active_engine.as_deref(),
                output_error,
                tick_rate,
            );
            for d in devices.values_mut() {
                d.hardware.refresh(backend.as_mut(), d.info.id, now);
            }
            let pinned = shared.preferred().and_then(|k| preferred_id(&devices, &k));
            let last_delivery = if delivery.submitted > 0 || delivery.cursor_attempts > 0 {
                Some(delivery)
            } else {
                last_payload.as_ref().and_then(|p| p.last_delivery)
            };
            let p = LivePayload {
                last_delivery,
                configuring,
                calibrating,
                calibration: crate::lock(&shared.calibration).status(now, raw_state),
                resolved_now: active_engine.is_some_and(Engine::take_resolution_activity),
                delivery,
                multiplayer,
                devices: devices
                    .values()
                    .map(|d| {
                        let mut view = d.view(active, pinned);
                        view.player = roster.view(d.info.id);
                        view.dualsense = crate::lock(&shared.feedback).view(d.info.id);
                        crate::lock(&shared.controllers).decorate(d.hardware.instance, &mut view);
                        view
                    })
                    .collect(),
                pinned: pinned.is_some(),
                steam: shared.steam.load(Ordering::SeqCst),
                osk: osk_open,
                has_gyro: active
                    .and_then(|id| devices.get(&id))
                    .is_some_and(|d| d.info.gyro),
                has_touchpad: active
                    .and_then(|id| devices.get(&id))
                    .is_some_and(|d| d.info.touchpad),
                dual_link: dual_link(&devices),
                ..p
            };
            crate::overlay::status(app, &p);
            if delivery.submitted > 0
                || delivery.cursor_attempts > 0
                || last_payload.as_ref() != Some(&p)
                || clock.keepalive(now)
            {
                let _ = app.emit("live", &p);
                last_payload = Some(p);
                clock.sent(now);
            }
        }

        let spent = started.elapsed();
        if spent < TICK {
            std::thread::sleep(TICK - spent);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yp_input::DeviceKind;
    use yp_model::mapping::Control;

    pub(super) fn dev(slot: u8, last: Option<Instant>, busy_now: bool) -> (DeviceId, Device) {
        let mut state = GamepadState::default();
        if busy_now {
            state.buttons.set(Button::South, true);
        }
        let id = DeviceId::XInput(slot);
        let info = DeviceInfo {
            id,
            key: format!("pad{slot}"),
            name: format!("Pad {slot}"),
            kind: DeviceKind::Gamepad,
            family: DeviceFamily::Xbox,
            rumble: false,
            gyro: false,
            touchpad: false,
            bluetooth: false,
        };
        (
            id,
            Device {
                hardware: Hardware::new(
                    &info,
                    yp_input::DeviceDetails {
                        connection: yp_input::Connection::Wired,
                        ..Default::default()
                    },
                    u64::from(slot),
                    Instant::now(),
                ),
                info,
                state,
                last_input: last,
            },
        )
    }

    #[test]
    fn calibration_releases_held_outputs_and_rejects_new_input_until_neutral() {
        use crate::calibration::Action;
        use std::sync::mpsc;
        use yp_output::to_raw;

        let (sent, received) = mpsc::channel();
        let shared = Shared::default();
        shared.output().sink = SendInputSink::with_sender(move |raw| {
            sent.send(raw.to_vec()).unwrap();
            Ok(())
        });
        let key = yp_model::keys::by_code("Space").unwrap().key;
        let down = [OutputEvent::KeyDown(key)];
        shared.send(&down);
        assert_eq!(received.try_recv().unwrap(), to_raw(down[0]));

        let device = Some((DeviceId::Sdl(1), "pad"));
        let rest = GamepadState::default();
        let now = Instant::now();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("calibration.json");
        let mut c = crate::lock(&shared.calibration);
        c.sample(device, rest, now);
        let token = c.action("pad", 1, Action::Start, &path).unwrap();
        drop(c);
        shared.send(&down);
        assert_eq!(
            received.try_recv().unwrap(),
            to_raw(OutputEvent::KeyUp(key))
        );
        assert!(shared.tap(key, &[]).is_err());
        let mut c = crate::lock(&shared.calibration);
        c.action("pad", token, Action::Cancel, &path).unwrap();
        c.sample(
            device,
            GamepadState {
                right_trigger: 1.0,
                ..rest
            },
            now,
        );
        drop(c);
        shared.send(&down);
        assert!(received.try_recv().is_err());

        let mut c = crate::lock(&shared.calibration);
        c.sample(device, rest, now + Duration::from_secs(1));
        c.sample(device, rest, now + Duration::from_secs(2));
        drop(c);
        shared.send(&down);
        assert_eq!(received.try_recv().unwrap(), to_raw(down[0]));
        shared.send(&[OutputEvent::KeyUp(key)]);
    }

    #[test]
    fn rumble_only_fires_on_press_and_preview_consumes_it_silently() {
        let mut mapping = Mapping::default();
        let action = Action::Rumble {
            strength: 60,
            ms: 310,
        };
        mapping.bind(Control::Button(Button::South), [Output::Action(action)]);
        let text = yp_formats::native::to_toml(&mapping);
        let (mapping, warnings) = yp_formats::native::from_toml(&text).unwrap();
        assert!(warnings.is_empty());
        let mut engine = Engine::new(mapping);
        let mut preview = None;
        let mut pad = GamepadState::default();
        pad.buttons.set(Button::South, true);
        tick_preview(&mut preview, &engine, &pad, TICK);
        assert!(preview.as_mut().unwrap().take_actions().is_empty());
        assert_eq!(
            resolved_actions(preview.as_ref().unwrap())[0].outputs,
            ["action:rumble:60:310"]
        );
        assert!(engine.tick(&pad, TICK).is_empty());
        assert_eq!(engine.take_actions(), vec![action]);
        engine.tick(&pad, TICK);
        assert!(engine.take_actions().is_empty());
    }

    #[test]
    fn shutdown_waits_for_delayed_rt_and_both_confirmed_releases() {
        use std::sync::mpsc;
        use yp_model::mapping::MouseButton;
        use yp_output::to_raw;

        let shared = Arc::new(Shared::default());
        let (calls, batches) = mpsc::channel();
        let (ack, replies) = mpsc::channel();
        let timeout = Duration::from_secs(5);
        shared.output().sink = SendInputSink::with_sender(move |raw| {
            calls.send(raw.to_vec()).unwrap();
            let sent = replies.recv_timeout(timeout).unwrap();
            if sent == raw.len() {
                Ok(())
            } else {
                Err(OutputError::Partial {
                    sent,
                    total: raw.len(),
                })
            }
        });
        let key = yp_model::keys::by_code("Space").unwrap().key;
        let worker = shared.clone();
        let thread = std::thread::spawn(move || {
            let mut profile = Mapping::default();
            profile.bind(Control::Button(Button::South), [Output::Key(key)]);
            let mut normal = Some(Engine::new(profile));
            let mut keyboard = Some(Engine::new(osk_mapping(None)));
            let mut pad = GamepadState::default();
            pad.buttons.set(Button::South, true);
            worker.send(&normal.as_mut().unwrap().tick(&pad, TICK));
            worker.set_osk(true);
            pad.right_trigger = 1.0;
            worker.send(&keyboard.as_mut().unwrap().tick(&pad, TICK));
            assert!(worker.stopping.load(Ordering::SeqCst));
            worker.send(&[OutputEvent::KeyDown(key)]);
            assert!(!worker.shutdown(&mut normal, &mut keyboard));
            assert!(normal.as_mut().unwrap().release_all().is_empty());
            assert!(keyboard.as_mut().unwrap().release_all().is_empty());
            assert!(worker.shutdown(&mut normal, &mut keyboard));
        });
        let next = || batches.recv_timeout(timeout).unwrap();
        assert_eq!(next(), to_raw(OutputEvent::KeyDown(key)));
        ack.send(1).unwrap();
        assert_eq!(next(), to_raw(OutputEvent::MouseDown(MouseButton::Left)));
        assert!(shared.osk());
        shared.request_stop();
        assert!(!shared.osk());
        assert!(!thread.is_finished());
        ack.send(1).unwrap();
        let key_up = to_raw(OutputEvent::KeyUp(key));
        let mouse_up = to_raw(OutputEvent::MouseUp(MouseButton::Left));
        assert_eq!(next(), [key_up, mouse_up.clone()].concat());
        ack.send(1).unwrap();
        assert_eq!(next(), mouse_up);
        assert!(!thread.is_finished());
        ack.send(1).unwrap();
        thread.join().unwrap();
        assert!(shared.output().last_error.is_some());
        assert!(shared.send_text("x").is_err());
        assert!(shared.tap(key, &[]).is_err());
        assert!(batches.try_recv().is_err());
    }

    #[test]
    fn preview_resolves_the_active_mapping_without_dispatching_or_mutating_it() {
        let mut mapping = Mapping {
            name: "Desktop".into(),
            ..Mapping::default()
        };
        mapping.bind(
            Control::Button(Button::South),
            [Output::Action(Action::Keyboard)],
        );
        let mut source = Engine::new(mapping);
        let mut preview = None;
        let mut state = GamepadState::default();
        state.buttons.set(Button::South, true);
        tick_preview(&mut preview, &source, &state, TICK);
        let display = payload("SDL3", None, &state, false, preview.as_ref(), None, 250);
        assert_eq!(display.mapping_name.as_deref(), Some("Desktop"));
        assert_eq!(display.resolved_actions[0].outputs, ["action:keyboard"]);
        assert_eq!(display.delivery, DeliveryView::default());
        assert!(source.last_resolved().is_empty());
        assert!(source.take_actions().is_empty());
        assert!(preview.unwrap().take_actions().is_empty());
    }

    #[test]
    fn live_payload_distinguishes_osk_resolution_from_raw_input_and_send_failure() {
        let mut keyboard = Engine::new(osk_mapping(None));
        let mut pad = GamepadState {
            right_trigger: 0.94,
            gyro: [0.012, -0.02, 0.17],
            ..Default::default()
        };
        pad.buttons.set(Button::South, true);
        let shared = Shared::default();
        shared.output().sink = SendInputSink::with_sender(|raw| {
            Err(OutputError::Partial {
                sent: 0,
                total: raw.len(),
            })
        });
        shared.send(&keyboard.tick(&pad, TICK));
        let (delivery, error) = shared.output().snapshot();
        let mut payload = payload(
            "SDL3",
            Some(("Pad 1", "xbox")),
            &pad,
            false,
            Some(&keyboard),
            error,
            250,
        );
        payload.delivery = delivery;
        payload.resolved_now = keyboard.take_resolution_activity();
        let value = serde_json::to_value(payload).unwrap();
        assert_eq!(value["delivery"]["submitted"], 1);
        assert_eq!(value["delivery"]["accepted"], 0);
        assert_eq!(value["delivery"]["cursorAttempts"], 0);
        assert_eq!(value["resolvedNow"], true);
        assert_eq!(value["backend"], "SDL3");
        assert_eq!(value["device"], "Pad 1");
        assert_eq!(value["buttons"][0], "South");
        assert_eq!(value["rightTrigger"], serde_json::json!(pad.right_trigger));
        assert_eq!(value["gyro"], serde_json::json!(pad.gyro));
        assert_eq!(value["layer"], 0);
        assert_eq!(
            value["resolvedActions"][0],
            serde_json::json!({
                "control": "trigger.right", "outputs": ["mouse:left"],
                "layer": 0, "chord": null, "overridesBase": false
            })
        );
        assert!(value["outputError"].as_str().unwrap().contains("SendInput"));
    }

    #[test]
    fn resolved_binding_distinguishes_shadowed_base_from_inheritance() {
        use yp_model::mapping::{Layer, LayerMode};
        let mut m = Mapping::default();
        m.add_layer(Layer {
            name: "Game".into(),
            transparent: true,
        });
        m.bind(
            Control::Button(Button::LeftShoulder),
            [Output::Layer {
                layer: 1,
                mode: LayerMode::Toggle,
            }],
        );
        let key = |id| Output::Key(yp_model::keys::by_code(id).unwrap().key);
        let a = Control::Button(Button::South);
        m.bind(a, [key("Space")]);
        m.add(Binding::new(a, [key("Tab")]).layer(1));
        m.bind(Control::Button(Button::West), [key("Enter")]);
        let mut e = Engine::new(m);
        for button in [Button::LeftShoulder, Button::South, Button::West] {
            let mut pad = GamepadState::default();
            pad.buttons.set(button, true);
            e.tick(&pad, TICK);
            e.tick(&GamepadState::default(), TICK);
            let resolved = resolved_actions(&e);
            assert_eq!(resolved.len(), 1);
            assert_eq!(resolved[0].overrides_base, button == Button::South);
            if button == Button::South {
                assert_eq!(resolved[0].layer, Some(1));
                assert_eq!(resolved[0].outputs, ["key:Tab"]);
            } else {
                assert_eq!(resolved[0].layer, Some(0));
            }
        }
    }

    #[test]
    fn dual_link_hint() {
        let pair = |usb_used: bool| -> BTreeMap<_, _> {
            let usb = dev(0, usb_used.then(Instant::now), false);
            let mut bt = dev(1, None, false);
            bt.1.info.bluetooth = true;
            [usb, bt].into()
        };
        assert!(dual_link(&pair(false)));
        assert!(!dual_link(&pair(true)));
        let mut bt = dev(1, None, false);
        bt.1.info.bluetooth = true;
        assert!(!dual_link(&[bt].into()));
    }

    #[test]
    fn device_choice() {
        let t0 = Instant::now();
        let t1 = t0 + Duration::from_secs(1);
        let devices: BTreeMap<_, _> = [dev(0, Some(t0), false), dev(1, Some(t1), false)].into();
        assert_eq!(choose(&devices, None, None), Some(DeviceId::XInput(1)));
        assert_eq!(
            choose(&devices, None, Some("pad0")),
            Some(DeviceId::XInput(0))
        );
        assert_eq!(
            choose(&devices, None, Some("weg")),
            Some(DeviceId::XInput(1))
        );
        let busy: BTreeMap<_, _> = [dev(0, Some(t0), true), dev(1, Some(t1), false)].into();
        assert_eq!(
            choose(&busy, Some(DeviceId::XInput(0)), None),
            Some(DeviceId::XInput(0))
        );
        let fresh: BTreeMap<_, _> = [dev(3, None, false)].into();
        assert_eq!(choose(&fresh, None, None), Some(DeviceId::XInput(3)));
        assert_eq!(
            choose(&BTreeMap::new(), Some(DeviceId::XInput(0)), None),
            None
        );
    }
}
