use std::collections::BTreeMap;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Serialize;
use yp_input::{
    Backend, BatteryLevel, Connection, DeviceDetails, DeviceId, DeviceInfo, Identity, Power,
};
use yp_model::i18n::tr;

use super::{Device, Shared};

const POWER_INTERVAL: Duration = Duration::from_secs(5);
const PULSE: Duration = Duration::from_millis(250);
const TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceView {
    pub(super) player: Option<super::players::View>,
    pub(super) setup: Option<super::controller::View>,
    pub(super) dualsense: Option<super::dualsense::View>,
    key: String,
    pub(super) name: String,
    family: &'static str,
    active: bool,
    preferred: bool,
    instance: u64,
    identity: &'static str,
    vendor_id: Option<u16>,
    product_id: Option<u16>,
    connection: &'static str,
    rumble: bool,
    battery: BatteryView,
}

#[derive(Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
struct BatteryView {
    windows_reported: bool,
    status: &'static str,
    percent: Option<u8>,
    level: Option<&'static str>,
}

pub(super) struct Hardware {
    pub(super) logical: yp_input::GamepadState,
    pub(super) pending: bool,
    details: DeviceDetails,
    next_refresh: Instant,
    pub(super) instance: u64,
    legacy: Option<String>,
}

impl Hardware {
    pub(super) fn new(
        info: &DeviceInfo,
        details: DeviceDetails,
        instance: u64,
        now: Instant,
    ) -> Self {
        let legacy = matches!(info.id, DeviceId::Sdl(_)).then(|| {
            format!(
                "{:04x}:{:04x}:{}",
                details.vendor_id.unwrap_or(0),
                details.product_id.unwrap_or(0),
                info.name
            )
        });
        let first = if matches!(info.id, DeviceId::Sdl(_))
            && (details.connection == Connection::Unknown
                || details.battery.power == Power::Unknown)
        {
            Duration::from_millis(300)
        } else {
            POWER_INTERVAL
        };
        Self {
            details,
            next_refresh: now + first,
            logical: Default::default(),
            pending: false,
            instance,
            legacy,
        }
    }

    pub(super) fn refresh(&mut self, backend: &mut dyn Backend, id: DeviceId, now: Instant) {
        if now >= self.next_refresh {
            self.details = backend.details(id);
            self.next_refresh = now + POWER_INTERVAL;
        }
    }

    pub(super) fn connection(&self) -> Connection {
        self.details.connection
    }
}

pub(super) fn preferred_id(devices: &BTreeMap<DeviceId, Device>, key: &str) -> Option<DeviceId> {
    if let Some((id, _)) = devices.iter().find(|(_, d)| d.info.key == key) {
        return Some(*id);
    }
    let mut matched = devices
        .iter()
        .filter(|(_, d)| d.hardware.legacy.as_deref() == Some(key));
    let (id, _) = matched.next()?;
    matched.next().is_none().then_some(*id)
}

impl Device {
    pub(super) fn view(&self, active: Option<DeviceId>, preferred: Option<DeviceId>) -> DeviceView {
        let details = self.hardware.details;
        DeviceView {
            player: None,
            setup: None,
            dualsense: None,
            key: self.info.key.clone(),
            name: self.info.name.clone(),
            family: self.info.family.id(),
            active: Some(self.info.id) == active,
            preferred: Some(self.info.id) == preferred,
            instance: self.hardware.instance,
            identity: match details.identity {
                Identity::Serial => "serial",
                Identity::Path => "path",
                Identity::Slot => "slot",
            },
            vendor_id: details.vendor_id,
            product_id: details.product_id,
            connection: match details.connection {
                Connection::Unknown => "unknown",
                Connection::Wired => "wired",
                Connection::Wireless => "wireless",
                Connection::Bluetooth => "bluetooth",
            },
            rumble: self.info.rumble,
            battery: BatteryView {
                windows_reported: details.windows_battery,
                status: match details.battery.power {
                    Power::Unknown => "unknown",
                    Power::Wired => "wired",
                    Power::Battery => "battery",
                    Power::Charging => "charging",
                    Power::Charged => "charged",
                },
                percent: details.battery.percent,
                level: details.battery.level.map(|level| match level {
                    BatteryLevel::Empty => "empty",
                    BatteryLevel::Low => "low",
                    BatteryLevel::Medium => "medium",
                    BatteryLevel::Full => "full",
                }),
            },
        }
    }
}

pub(super) struct Request {
    key: String,
    instance: u64,
    expires: Instant,
    reply: mpsc::Sender<Result<(), String>>,
}

fn unavailable() -> String {
    tr(
        "Vibration für diesen Controller nicht verfügbar",
        "Vibration unavailable for this controller",
    )
    .to_owned()
}

fn busy() -> String {
    tr(
        "Vibrationstest läuft bereits",
        "Vibration test already in progress",
    )
    .to_owned()
}

impl Shared {
    pub(super) fn identify(&self, key: String, instance: u64) -> Result<(), String> {
        let (reply, result) = mpsc::channel();
        {
            let mut pending = crate::lock(&self.rumble);
            if pending.is_some() {
                return Err(busy());
            }
            if self.stopping.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(unavailable());
            }
            *pending = Some(Request {
                key,
                instance,
                expires: Instant::now() + TIMEOUT,
                reply,
            });
        }
        result.recv_timeout(TIMEOUT).map_err(|_| unavailable())?
    }
}

#[derive(Default)]
pub(super) struct Pulse {
    running: BTreeMap<DeviceId, Instant>,
    identifying: Option<DeviceId>,
}

impl Pulse {
    pub(super) fn feedback(
        &mut self,
        backend: &mut dyn Backend,
        target: Option<&Device>,
        now: Instant,
        strength: u8,
        ms: u16,
    ) {
        let Some(device) = target.filter(|d| d.info.rumble) else {
            return;
        };
        let id = device.info.id;
        if self.identifying == Some(id) {
            return;
        }
        let strength = f32::from(strength.clamp(1, 100)) / 100.0;
        let ms = ms.clamp(20, 2000);
        if backend.rumble_for(id, strength, ms).is_ok() {
            self.running
                .insert(id, now + Duration::from_millis(ms.into()));
        }
    }

    pub(super) fn cancel_mapping(&mut self, backend: &mut dyn Backend) {
        let manual = self.identifying;
        self.stop_matching(backend, |id, _| Some(id) != manual);
    }

    pub(super) fn cancel_player(&mut self, backend: &mut dyn Backend, id: DeviceId) {
        if self.identifying != Some(id) {
            self.stop_matching(backend, |other, _| other == id);
        }
    }

    pub(super) fn suspend(&mut self, backend: &mut dyn Backend, shared: &Shared) {
        self.stop(backend);
        if let Some(request) = crate::lock(&shared.rumble).take() {
            let _ = request.reply.send(Err(unavailable()));
        }
    }

    pub(super) fn stop(&mut self, backend: &mut dyn Backend) {
        self.stop_matching(backend, |_, _| true);
    }

    fn stop_matching(
        &mut self,
        backend: &mut dyn Backend,
        matches: impl Fn(DeviceId, Instant) -> bool,
    ) {
        self.running.retain(|&id, until| {
            if !matches(id, *until) {
                return true;
            }
            if backend.set_rumble(id, 0.0, 0.0).is_err() {
                *until = Instant::now();
                return true;
            }
            if self.identifying == Some(id) {
                self.identifying = None;
            }
            false
        });
    }

    pub(super) fn disconnect(&mut self, id: DeviceId) {
        self.running.remove(&id);
        if self.identifying == Some(id) {
            self.identifying = None;
        }
    }

    pub(super) fn tick(
        &mut self,
        backend: &mut dyn Backend,
        devices: &BTreeMap<DeviceId, Device>,
        shared: &Shared,
        now: Instant,
    ) {
        self.stop_matching(backend, |_, until| now >= until);
        let Some(request) = crate::lock(&shared.rumble).take() else {
            return;
        };
        let matching = devices.values().find(|d| {
            d.info.key == request.key && d.hardware.instance == request.instance && d.info.rumble
        });
        let result = if self.identifying.is_some()
            || matching.is_some_and(|d| self.running.contains_key(&d.info.id))
        {
            Err(busy())
        } else if let Some(d) = matching
            && now < request.expires
            && !shared.stopping.load(std::sync::atomic::Ordering::SeqCst)
            && backend
                .rumble_for(d.info.id, 0.36, PULSE.as_millis() as u16)
                .is_ok()
        {
            self.identifying = Some(d.info.id);
            self.running.insert(d.info.id, now + PULSE);
            Ok(())
        } else {
            Err(unavailable())
        };
        let _ = request.reply.send(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yp_input::{Battery, DeviceFamily, DeviceKind, Event, GamepadState, InputError};

    #[derive(Default)]
    struct Fake {
        probes: usize,
        pulses: Vec<(DeviceId, f32, f32)>,
    }

    impl Backend for Fake {
        fn name(&self) -> &'static str {
            "Test"
        }
        fn poll(&mut self, _: Instant, _: &mut Vec<Event>) {}
        fn devices(&self) -> Vec<DeviceInfo> {
            Vec::new()
        }
        fn details(&mut self, _: DeviceId) -> DeviceDetails {
            self.probes += 1;
            DeviceDetails {
                connection: Connection::Bluetooth,
                vendor_id: Some(0x054c),
                product_id: Some(0x0ce6),
                identity: Identity::Path,
                windows_battery: false,
                battery: Battery {
                    power: Power::Charging,
                    percent: Some(87),
                    level: None,
                },
            }
        }
        fn set_rumble(&mut self, id: DeviceId, low: f32, high: f32) -> Result<(), InputError> {
            self.pulses.push((id, low, high));
            Ok(())
        }
    }

    fn device(index: u32, now: Instant) -> (DeviceId, Device) {
        let id = DeviceId::Sdl(index);
        let info = DeviceInfo {
            id,
            key: format!("054c:0ce6:path-{index}"),
            name: "DualSense".into(),
            kind: DeviceKind::Gamepad,
            family: DeviceFamily::PlayStation,
            rumble: true,
            gyro: true,
            touchpad: true,
            bluetooth: true,
        };
        let details = DeviceDetails {
            vendor_id: Some(0x054c),
            product_id: Some(0x0ce6),
            ..Default::default()
        };
        (
            id,
            Device {
                hardware: Hardware::new(&info, details, index.into(), now),
                info,
                state: GamepadState::default(),
                last_input: None,
            },
        )
    }

    #[test]
    fn legacy_preference_needs_a_unique_match_and_stable_key_wins_on_reconnect() {
        let now = Instant::now();
        let mut devices: BTreeMap<_, _> = [device(1, now)].into();
        let legacy = "054c:0ce6:DualSense";
        assert_eq!(preferred_id(&devices, legacy), Some(DeviceId::Sdl(1)));
        devices.extend([device(2, now)]);
        assert_eq!(preferred_id(&devices, legacy), None);
        let key = "054c:0ce6:path-1";
        let mut reconnected = devices.remove(&DeviceId::Sdl(1)).unwrap();
        assert_eq!(preferred_id(&devices, key), None);
        reconnected.info.id = DeviceId::Sdl(9);
        devices.insert(reconnected.info.id, reconnected);
        assert_eq!(preferred_id(&devices, key), Some(DeviceId::Sdl(9)));
    }

    #[test]
    fn refreshes_battery_without_input_at_a_bounded_rate() {
        let now = Instant::now();
        let (id, mut d) = device(1, now);
        let mut backend = Fake::default();
        for n in 0..1000 {
            d.hardware
                .refresh(&mut backend, id, now + Duration::from_millis(n * 4));
        }
        assert_eq!(backend.probes, 1);
        let next = now + POWER_INTERVAL + Duration::from_millis(300);
        d.hardware.refresh(&mut backend, id, next);
        d.hardware.refresh(&mut backend, id, next);
        assert_eq!(backend.probes, 2);
        let view = serde_json::to_value(d.view(Some(id), None)).unwrap();
        assert_eq!(
            view["battery"],
            serde_json::json!({"status":"charging", "percent":87, "level":null, "windowsReported":false})
        );
        assert_eq!(view["connection"], "bluetooth");
        assert_eq!(view["identity"], "path");
        assert_eq!(view["vendorId"], 0x054c);
        assert_eq!(view["productId"], 0x0ce6);
        assert_eq!(view["active"], true);
    }

    #[test]
    fn feedback_honors_capabilities_strength_and_early_cancellation() {
        let now = Instant::now();
        let (id, mut d) = device(1, now);
        let mut backend = Fake::default();
        let mut pulse = Pulse::default();
        d.info.rumble = false;
        pulse.feedback(&mut backend, Some(&d), now, 45, 600);
        pulse.feedback(&mut backend, None, now, 45, 600);
        assert!(backend.pulses.is_empty());
        d.info.rumble = true;
        pulse.feedback(&mut backend, Some(&d), now, 45, 600);
        assert_eq!(
            pulse.running.get(&id),
            Some(&(now + Duration::from_millis(600)))
        );
        pulse.cancel_mapping(&mut backend);
        assert_eq!(backend.pulses, [(id, 0.45, 0.45), (id, 0.0, 0.0)]);
        assert!(pulse.running.is_empty());
    }

    #[test]
    fn canceling_one_player_leaves_other_motor_running_until_deadline() {
        let now = Instant::now();
        let mut backend = Fake::default();
        let mut pulse = Pulse::default();
        let (one, a) = device(1, now);
        let (two, b) = device(2, now);
        pulse.feedback(&mut backend, Some(&a), now, 20, 200);
        pulse.feedback(&mut backend, Some(&b), now, 80, 300);
        pulse.cancel_player(&mut backend, one);
        assert!(pulse.running.contains_key(&two));
        pulse.tick(
            &mut backend,
            &BTreeMap::new(),
            &Shared::default(),
            now + Duration::from_millis(300),
        );
        assert_eq!(
            backend.pulses,
            [
                (one, 0.2, 0.2),
                (two, 0.8, 0.8),
                (one, 0.0, 0.0),
                (two, 0.0, 0.0)
            ]
        );
    }

    #[test]
    fn pulse_targets_one_current_connection_and_stops() {
        let now = Instant::now();
        let devices = [device(1, now), device(2, now)].into();
        let shared = Shared::default();
        let mut backend = Fake::default();
        let mut pulse = Pulse::default();
        let submit = |instance, expires| {
            let (reply, result) = mpsc::channel();
            *crate::lock(&shared.rumble) = Some(Request {
                key: "054c:0ce6:path-2".into(),
                instance,
                expires,
                reply,
            });
            result
        };
        let stale = submit(1, now + TIMEOUT);
        pulse.tick(&mut backend, &devices, &shared, now);
        assert!(stale.recv().unwrap().is_err());
        let expired = submit(2, now);
        pulse.tick(&mut backend, &devices, &shared, now);
        assert!(expired.recv().unwrap().is_err());
        assert!(backend.pulses.is_empty());
        let suspended = submit(2, now + TIMEOUT);
        pulse.suspend(&mut backend, &shared);
        assert!(suspended.recv().unwrap().is_err());
        assert!(backend.pulses.is_empty());
        let current = submit(2, now + TIMEOUT);
        pulse.tick(&mut backend, &devices, &shared, now);
        assert!(current.recv().unwrap().is_ok());
        pulse.tick(&mut backend, &devices, &shared, now + PULSE);
        assert_eq!(
            backend.pulses,
            vec![(DeviceId::Sdl(2), 0.36, 0.36), (DeviceId::Sdl(2), 0.0, 0.0)]
        );
    }
}
