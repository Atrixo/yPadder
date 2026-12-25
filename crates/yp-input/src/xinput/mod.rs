use std::time::{Duration, Instant};

#[cfg(any(test, windows))]
use crate::BatteryLevel;
use crate::backend::{Backend, Event, InputError};
use crate::{Battery, Connection, DeviceDetails, Power};
use yp_model::input::{
    Button, Buttons, DeviceFamily, DeviceId, DeviceInfo, DeviceKind, GamepadState, Stick,
};

#[cfg(windows)]
mod sys;

pub const SLOTS: u8 = 4;
pub const DEFAULT_PROBE_INTERVAL: Duration = Duration::from_millis(1000);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RawState {
    pub packet: u32,
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

#[cfg(any(test, windows))]
fn battery_info(kind: u8, level: u8) -> Battery {
    match kind {
        1 => Battery {
            power: Power::Wired,
            ..Default::default()
        },
        2 | 3 => Battery {
            power: Power::Battery,
            percent: None,
            level: match level {
                0 => Some(BatteryLevel::Empty),
                1 => Some(BatteryLevel::Low),
                2 => Some(BatteryLevel::Medium),
                3 => Some(BatteryLevel::Full),
                _ => None,
            },
        },
        _ => Battery::default(),
    }
}

pub trait XInputSource {
    fn battery(&mut self, _slot: u8) -> Battery {
        Battery::default()
    }

    fn capabilities(&mut self, _slot: u8) -> Option<(bool, bool)> {
        None
    }

    fn get_state(&mut self, slot: u8) -> Option<RawState>;
    fn set_vibration(&mut self, slot: u8, low: u16, high: u16) -> bool;
}

#[derive(Debug, Default)]
pub struct SystemXInput;

#[cfg(windows)]
impl XInputSource for SystemXInput {
    fn battery(&mut self, slot: u8) -> Battery {
        sys::battery(slot)
    }

    fn capabilities(&mut self, slot: u8) -> Option<(bool, bool)> {
        sys::capabilities(slot)
    }

    fn get_state(&mut self, slot: u8) -> Option<RawState> {
        sys::get_state(slot)
    }

    fn set_vibration(&mut self, slot: u8, low: u16, high: u16) -> bool {
        sys::set_vibration(slot, low, high)
    }
}

#[cfg(not(windows))]
impl XInputSource for SystemXInput {
    fn get_state(&mut self, _slot: u8) -> Option<RawState> {
        None
    }

    fn set_vibration(&mut self, _slot: u8, _low: u16, _high: u16) -> bool {
        false
    }
}

pub(crate) const BUTTON_MAP: [(u16, Button); 14] = [
    (0x0001, Button::DPadUp),
    (0x0002, Button::DPadDown),
    (0x0004, Button::DPadLeft),
    (0x0008, Button::DPadRight),
    (0x0010, Button::Start),
    (0x0020, Button::Back),
    (0x0040, Button::LeftStick),
    (0x0080, Button::RightStick),
    (0x0100, Button::LeftShoulder),
    (0x0200, Button::RightShoulder),
    (0x1000, Button::South),
    (0x2000, Button::East),
    (0x4000, Button::West),
    (0x8000, Button::North),
];

fn axis(v: i16) -> f32 {
    if v < 0 {
        f32::from(v) / 32768.0
    } else {
        f32::from(v) / 32767.0
    }
}

pub fn normalize(raw: &RawState) -> GamepadState {
    GamepadState {
        gyro_present: false,
        gyro: [0.0; 3],
        touch: Default::default(),
        buttons: BUTTON_MAP
            .iter()
            .filter(|(mask, _)| raw.buttons & mask != 0)
            .map(|(_, b)| *b)
            .collect::<Buttons>(),
        left_stick: Stick {
            x: axis(raw.thumb_lx),
            y: axis(raw.thumb_ly),
        },
        right_stick: Stick {
            x: axis(raw.thumb_rx),
            y: axis(raw.thumb_ry),
        },
        left_trigger: f32::from(raw.left_trigger) / 255.0,
        right_trigger: f32::from(raw.right_trigger) / 255.0,
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Slot {
    capabilities: Option<(bool, bool)>,
    connected: bool,
    packet: u32,
    next_probe: Option<Instant>,
}

pub struct XInputBackend<S: XInputSource = SystemXInput> {
    source: S,
    slots: [Slot; SLOTS as usize],
    probe_interval: Duration,
}

impl XInputBackend<SystemXInput> {
    pub fn new() -> Self {
        Self::with_source(SystemXInput)
    }
}

impl Default for XInputBackend<SystemXInput> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: XInputSource> XInputBackend<S> {
    pub fn with_source(source: S) -> Self {
        Self {
            source,
            slots: [Slot::default(); SLOTS as usize],
            probe_interval: DEFAULT_PROBE_INTERVAL,
        }
    }

    pub fn with_probe_interval(mut self, interval: Duration) -> Self {
        self.probe_interval = interval;
        self
    }

    fn info(slot: u8, state: Slot) -> DeviceInfo {
        DeviceInfo {
            id: DeviceId::XInput(slot),
            key: format!("xinput:{slot}"),
            name: format!("Xbox-Controller {}", slot + 1),
            kind: DeviceKind::Gamepad,
            family: DeviceFamily::Xbox,
            rumble: state.capabilities.is_some_and(|(rumble, _)| rumble),
            gyro: false,
            touchpad: false,
            bluetooth: false,
        }
    }
}

impl<S: XInputSource> Backend for XInputBackend<S> {
    fn name(&self) -> &'static str {
        "XInput"
    }

    fn poll(&mut self, now: Instant, events: &mut Vec<Event>) {
        for slot in 0..SLOTS {
            let s = &mut self.slots[usize::from(slot)];
            let id = DeviceId::XInput(slot);
            if s.connected {
                match self.source.get_state(slot) {
                    Some(raw) if raw.packet != s.packet => {
                        s.packet = raw.packet;
                        events.push(Event::State(id, normalize(&raw)));
                    }
                    Some(_) => {}
                    None => {
                        *s = Slot {
                            next_probe: Some(now + self.probe_interval),
                            ..Slot::default()
                        };
                        events.push(Event::Disconnected(id));
                    }
                }
            } else if s.next_probe.is_none_or(|t| now >= t) {
                match self.source.get_state(slot) {
                    Some(raw) => {
                        *s = Slot {
                            capabilities: self.source.capabilities(slot),
                            connected: true,
                            packet: raw.packet,
                            next_probe: None,
                        };
                        events.push(Event::Connected(Self::info(slot, *s)));
                        events.push(Event::State(id, normalize(&raw)));
                    }
                    None => s.next_probe = Some(now + self.probe_interval),
                }
            }
        }
    }

    fn devices(&self) -> Vec<DeviceInfo> {
        (0..SLOTS)
            .filter(|&i| self.slots[usize::from(i)].connected)
            .map(|slot| Self::info(slot, self.slots[usize::from(slot)]))
            .collect()
    }

    fn details(&mut self, id: DeviceId) -> DeviceDetails {
        let DeviceId::XInput(slot) = id else {
            return DeviceDetails::default();
        };
        if !self
            .slots
            .get(usize::from(slot))
            .is_some_and(|s| s.connected)
        {
            return DeviceDetails::default();
        }
        let battery = self.source.battery(slot);
        let connection = match battery.power {
            Power::Battery => Connection::Wireless,
            Power::Wired => Connection::Wired,
            _ => Connection::Unknown,
        };
        DeviceDetails {
            battery,
            connection,
            ..Default::default()
        }
    }

    fn set_rumble(&mut self, id: DeviceId, low: f32, high: f32) -> Result<(), InputError> {
        let DeviceId::XInput(slot) = id else {
            return Err(InputError::NotConnected(id));
        };
        let connected = self
            .slots
            .get(usize::from(slot))
            .is_some_and(|s| s.connected);
        let speed = |v: f32| (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
        if connected && self.source.set_vibration(slot, speed(low), speed(high)) {
            Ok(())
        } else {
            Err(InputError::NotConnected(id))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        states: [Option<RawState>; 4],
        reads: [u32; 4],
        vibration: Vec<(u8, u16, u16)>,
        battery: Battery,
    }

    impl XInputSource for Fake {
        fn battery(&mut self, _: u8) -> Battery {
            self.battery
        }

        fn get_state(&mut self, slot: u8) -> Option<RawState> {
            self.reads[usize::from(slot)] += 1;
            self.states[usize::from(slot)]
        }

        fn set_vibration(&mut self, slot: u8, low: u16, high: u16) -> bool {
            self.vibration.push((slot, low, high));
            self.states[usize::from(slot)].is_some()
        }
    }

    fn poll(b: &mut XInputBackend<Fake>, now: Instant) -> Vec<Event> {
        let mut ev = Vec::new();
        b.poll(now, &mut ev);
        ev
    }

    #[test]
    fn battery_levels_do_not_invent_percentages_or_charge_states() {
        for kind in [2, 3] {
            for (raw, level) in [
                BatteryLevel::Empty,
                BatteryLevel::Low,
                BatteryLevel::Medium,
                BatteryLevel::Full,
            ]
            .into_iter()
            .enumerate()
            {
                let b = battery_info(kind, raw as u8);
                assert_eq!(b.power, Power::Battery);
                assert_eq!(b.level, Some(level));
                assert_eq!(b.percent, None);
            }
        }
        assert_eq!(battery_info(2, 8).level, None);
        assert_eq!(battery_info(0xff, 3), Battery::default());
        assert_eq!(battery_info(0, 3), Battery::default());
        assert_eq!(
            battery_info(1, 3),
            Battery {
                power: Power::Wired,
                ..Default::default()
            }
        );
    }

    #[test]
    fn wireless_capability_alone_does_not_identify_the_active_connection() {
        let mut backend = XInputBackend::with_source(Fake::default());
        let id = DeviceId::XInput(0);
        backend.source.states[0] = Some(RawState::default());
        poll(&mut backend, Instant::now());
        backend.slots[0].capabilities = Some((true, true));
        assert_eq!(backend.details(id).connection, Connection::Unknown);
        backend.source.battery = battery_info(1, 0);
        assert_eq!(backend.details(id).connection, Connection::Wired);
        backend.source.battery = battery_info(2, 2);
        assert_eq!(backend.details(id).connection, Connection::Wireless);
    }

    #[test]
    fn normalization() {
        let raw = RawState {
            buttons: 0x1000 | 0x0008 | 0x0100,
            left_trigger: 255,
            right_trigger: 0,
            thumb_lx: i16::MIN,
            thumb_ly: i16::MAX,
            thumb_rx: 0,
            thumb_ry: -16384,
            ..RawState::default()
        };
        let s = normalize(&raw);
        let pressed: Vec<_> = s.buttons.pressed().collect();
        assert_eq!(
            pressed,
            vec![Button::South, Button::LeftShoulder, Button::DPadRight]
        );
        assert_eq!((s.left_stick.x, s.left_stick.y), (-1.0, 1.0));
        assert_eq!((s.right_stick.x, s.right_stick.y), (0.0, -0.5));
        assert_eq!((s.left_trigger, s.right_trigger), (1.0, 0.0));
    }

    #[test]
    fn hotplug_connect_state_disconnect() {
        let t0 = Instant::now();
        let mut b = XInputBackend::with_source(Fake::default());
        assert!(poll(&mut b, t0).is_empty());

        b.source.states[1] = Some(RawState {
            packet: 5,
            ..RawState::default()
        });
        assert!(poll(&mut b, t0 + Duration::from_millis(10)).is_empty());
        let ev = poll(&mut b, t0 + DEFAULT_PROBE_INTERVAL);
        assert!(
            matches!(&ev[..], [Event::Connected(i), Event::State(DeviceId::XInput(1), _)] if i.id == DeviceId::XInput(1))
        );
        assert_eq!(b.devices().len(), 1);

        assert!(poll(&mut b, t0 + DEFAULT_PROBE_INTERVAL * 2).is_empty());
        b.source.states[1] = Some(RawState {
            packet: 6,
            buttons: 0x2000,
            ..RawState::default()
        });
        let ev = poll(&mut b, t0 + DEFAULT_PROBE_INTERVAL * 2);
        assert!(matches!(&ev[..], [Event::State(_, s)] if s.buttons.is_pressed(Button::East)));

        b.source.states[1] = None;
        let ev = poll(&mut b, t0 + DEFAULT_PROBE_INTERVAL * 3);
        assert_eq!(ev, vec![Event::Disconnected(DeviceId::XInput(1))]);
        assert!(b.devices().is_empty());
    }

    #[test]
    fn empty_slots_are_probed_rarely() {
        let t0 = Instant::now();
        let mut b = XInputBackend::with_source(Fake::default());
        for i in 0..100 {
            poll(&mut b, t0 + Duration::from_millis(i * 4));
        }
        assert_eq!(b.source.reads, [1; 4]);
        poll(&mut b, t0 + DEFAULT_PROBE_INTERVAL);
        assert_eq!(b.source.reads, [2; 4]);
    }

    #[test]
    fn rumble_needs_connection() {
        let t0 = Instant::now();
        let mut b = XInputBackend::with_source(Fake::default());
        assert_eq!(
            b.set_rumble(DeviceId::XInput(0), 1.0, 1.0),
            Err(InputError::NotConnected(DeviceId::XInput(0)))
        );
        b.source.states[0] = Some(RawState::default());
        poll(&mut b, t0);
        assert_eq!(b.set_rumble(DeviceId::XInput(0), 0.5, 2.0), Ok(()));
        assert_eq!(b.source.vibration, vec![(0, 32768, 65535)]);
    }
}
