mod dualsense;
mod physical;
#[cfg(windows)]
mod windows_power;

use std::collections::BTreeMap;
use std::ffi::CStr;
use std::time::Instant;

use sdl3_sys::events::{
    SDL_EVENT_GAMEPAD_ADDED, SDL_EVENT_GAMEPAD_REMAPPED, SDL_EVENT_GAMEPAD_REMOVED,
    SDL_EVENT_JOYSTICK_ADDED, SDL_Event, SDL_PollEvent,
};
use sdl3_sys::gamepad::*;
use sdl3_sys::hints::{
    SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, SDL_HINT_JOYSTICK_RAWINPUT, SDL_SetHint,
};
use sdl3_sys::init::{SDL_INIT_GAMEPAD, SDL_InitSubSystem, SDL_QuitSubSystem};
use sdl3_sys::joystick::{
    SDL_JOYSTICK_CONNECTION_WIRED, SDL_JOYSTICK_CONNECTION_WIRELESS, SDL_JoystickID,
};
use sdl3_sys::power::*;
use sdl3_sys::properties::SDL_GetBooleanProperty;
use sdl3_sys::sensor::SDL_SENSOR_GYRO;

use crate::backend::{Backend, Event, InputError};
use crate::xinput::{SystemXInput, XInputSource};
use crate::{Battery, BatteryLevel, Connection, DeviceDetails, Identity, Power};
use yp_model::input::{
    Button, Buttons, DeviceFamily, DeviceId, DeviceInfo, DeviceKind, GamepadState, Stick, Touch,
};

const BUTTONS: [(Button, SDL_GamepadButton); 26] = [
    (Button::South, SDL_GAMEPAD_BUTTON_SOUTH),
    (Button::East, SDL_GAMEPAD_BUTTON_EAST),
    (Button::West, SDL_GAMEPAD_BUTTON_WEST),
    (Button::North, SDL_GAMEPAD_BUTTON_NORTH),
    (Button::Back, SDL_GAMEPAD_BUTTON_BACK),
    (Button::Guide, SDL_GAMEPAD_BUTTON_GUIDE),
    (Button::Start, SDL_GAMEPAD_BUTTON_START),
    (Button::LeftStick, SDL_GAMEPAD_BUTTON_LEFT_STICK),
    (Button::RightStick, SDL_GAMEPAD_BUTTON_RIGHT_STICK),
    (Button::LeftShoulder, SDL_GAMEPAD_BUTTON_LEFT_SHOULDER),
    (Button::RightShoulder, SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER),
    (Button::DPadUp, SDL_GAMEPAD_BUTTON_DPAD_UP),
    (Button::DPadDown, SDL_GAMEPAD_BUTTON_DPAD_DOWN),
    (Button::DPadLeft, SDL_GAMEPAD_BUTTON_DPAD_LEFT),
    (Button::DPadRight, SDL_GAMEPAD_BUTTON_DPAD_RIGHT),
    (Button::Touchpad, SDL_GAMEPAD_BUTTON_TOUCHPAD),
    (Button::RightPaddle1, SDL_GAMEPAD_BUTTON_RIGHT_PADDLE1),
    (Button::LeftPaddle1, SDL_GAMEPAD_BUTTON_LEFT_PADDLE1),
    (Button::RightPaddle2, SDL_GAMEPAD_BUTTON_RIGHT_PADDLE2),
    (Button::LeftPaddle2, SDL_GAMEPAD_BUTTON_LEFT_PADDLE2),
    (Button::Misc1, SDL_GAMEPAD_BUTTON_MISC1),
    (Button::Misc2, SDL_GAMEPAD_BUTTON_MISC2),
    (Button::Misc3, SDL_GAMEPAD_BUTTON_MISC3),
    (Button::Misc4, SDL_GAMEPAD_BUTTON_MISC4),
    (Button::Misc5, SDL_GAMEPAD_BUTTON_MISC5),
    (Button::Misc6, SDL_GAMEPAD_BUTTON_MISC6),
];

const RAD_TO_DEG: f32 = 57.295_78;
const MICROSOFT: u16 = 0x045e;

struct Pad {
    handle: *mut SDL_Gamepad,
    layout: crate::PhysicalLayout,
    masked: Buttons,
    info: DeviceInfo,
    details: DeviceDetails,
    xinput_slot: Option<u8>,
    raw_input: bool,
    fingers: usize,
    #[cfg(windows)]
    windows: windows_power::Probe,
    last: Option<GamepadState>,
}

pub struct SdlBackend {
    pads: BTreeMap<SDL_JoystickID, Pad>,
    identities: Identities,
    #[cfg(windows)]
    worker: windows_power::Worker,
}

#[derive(Default)]
struct Identities {
    by_path: BTreeMap<String, (String, Identity)>,
}

fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

impl Identities {
    fn assign(
        &mut self,
        vendor: u16,
        product: u16,
        serial: Option<&str>,
        path: &str,
        taken: impl Fn(&str) -> bool,
    ) -> (String, Identity) {
        let model = format!("{vendor:04x}:{product:04x}");
        let path = path.trim().to_ascii_lowercase();
        let serial = serial.map(str::trim).filter(|s| {
            s.chars().any(|c| c.is_alphanumeric() && c != '0') && !s.eq_ignore_ascii_case("unknown")
        });
        if serial.is_none()
            && let Some(slot) = xinput_slot(&path)
        {
            let key = format!("xinput:{slot}");
            if !taken(&key) {
                return (key, Identity::Slot);
            }
        }
        let path_id = format!("{model}:path-{:016x}", fingerprint(&path));
        let registration = format!("{path_id}:{}", serial.unwrap_or_default());
        if !path.is_empty()
            && let Some(previous) = self.by_path.get(&registration)
            && !taken(&previous.0)
        {
            return previous.clone();
        }
        let by_serial = serial.map(|serial| format!("{model}:{serial}"));
        let identity = if let Some(key) = by_serial
            && !taken(&key)
        {
            (key, Identity::Serial)
        } else if !path.is_empty() && !taken(&path_id) {
            (
                path_id,
                if path.starts_with("xinput#") {
                    Identity::Slot
                } else {
                    Identity::Path
                },
            )
        } else {
            let mut slot = 1u32;
            while taken(&format!("{model}:slot-{slot}")) {
                slot += 1;
            }
            return (format!("{model}:slot-{slot}"), Identity::Slot);
        };
        if !path.is_empty() {
            self.by_path.insert(registration, identity.clone());
        }
        identity
    }
}

fn xinput_slot(path: &str) -> Option<u8> {
    path.to_ascii_lowercase()
        .strip_prefix("xinput#")
        .and_then(|s| s.parse().ok())
        .filter(|slot| *slot < crate::xinput::SLOTS)
}

fn raw_input_power(state: SDL_PowerState, percent: i32) -> Battery {
    match state {
        SDL_POWERSTATE_CHARGING => Battery {
            power: Power::Wired,
            ..Default::default()
        },
        SDL_POWERSTATE_ON_BATTERY => Battery {
            power: Power::Battery,
            percent: None,
            level: match percent {
                10 => Some(BatteryLevel::Empty),
                40 => Some(BatteryLevel::Low),
                70 => Some(BatteryLevel::Medium),
                100 => Some(BatteryLevel::Full),
                _ => None,
            },
        },
        _ => power_info(state, percent),
    }
}

fn power_info(state: SDL_PowerState, percent: i32) -> Battery {
    let power = match state {
        SDL_POWERSTATE_NO_BATTERY => Power::Wired,
        SDL_POWERSTATE_ON_BATTERY => Power::Battery,
        SDL_POWERSTATE_CHARGING => Power::Charging,
        SDL_POWERSTATE_CHARGED => Power::Charged,
        _ => Power::Unknown,
    };
    Battery {
        power,
        percent: (!matches!(power, Power::Unknown | Power::Wired) && (0..=100).contains(&percent))
            .then_some(percent as u8),
        level: None,
    }
}

fn family(t: SDL_GamepadType) -> DeviceFamily {
    match t {
        SDL_GAMEPAD_TYPE_XBOX360 | SDL_GAMEPAD_TYPE_XBOXONE => DeviceFamily::Xbox,
        SDL_GAMEPAD_TYPE_PS3 | SDL_GAMEPAD_TYPE_PS4 | SDL_GAMEPAD_TYPE_PS5 => {
            DeviceFamily::PlayStation
        }
        SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_PRO
        | SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_JOYCON_LEFT
        | SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_JOYCON_RIGHT
        | SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_JOYCON_PAIR
        | SDL_GAMEPAD_TYPE_GAMECUBE => DeviceFamily::Nintendo,
        SDL_GAMEPAD_TYPE_STEAM => DeviceFamily::Steam,
        _ => DeviceFamily::Generic,
    }
}

fn bluetooth(path: &str) -> bool {
    let p = path.to_ascii_uppercase();
    p.contains("{00001812-0000-1000-8000-00805F9B34FB}")
        || p.contains("BTHENUM")
        || p.contains("BTHLEDEVICE")
}

fn axis(v: i16) -> f32 {
    (f32::from(v) / 32767.0).clamp(-1.0, 1.0)
}

fn trigger(v: i16) -> f32 {
    (f32::from(v) / 32767.0).clamp(0.0, 1.0)
}

fn sensors(
    gyro: bool,
    fingers: usize,
    read_gyro: impl FnOnce(&mut [f32; 3]) -> bool,
    mut read_finger: impl FnMut(usize) -> Option<Touch>,
) -> ([f32; 3], [Touch; 2]) {
    let mut values = [0.0; 3];
    if gyro && read_gyro(&mut values) {
        values = values.map(|v| v * RAD_TO_DEG);
        if !values.iter().all(|v| v.is_finite()) {
            values = [0.0; 3];
        }
    } else {
        values = [0.0; 3];
    }
    let mut touch = [Touch::default(); 2];
    for (i, t) in touch.iter_mut().enumerate().take(fingers) {
        if let Some(sample) = read_finger(i)
            && sample.x.is_finite()
            && sample.y.is_finite()
        {
            *t = sample;
        }
    }
    (values, touch)
}

impl SdlBackend {
    pub fn new() -> Result<Self, InputError> {
        unsafe {
            SDL_SetHint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, c"1".as_ptr());
            SDL_SetHint(SDL_HINT_JOYSTICK_RAWINPUT, c"1".as_ptr());
            if !SDL_InitSubSystem(SDL_INIT_GAMEPAD) {
                return Err(InputError::Unavailable("SDL3"));
            }
        }
        Ok(Self {
            pads: BTreeMap::new(),
            identities: Identities::default(),
            #[cfg(windows)]
            worker: windows_power::Worker::new(),
        })
    }

    fn open(&mut self, id: SDL_JoystickID) -> Option<DeviceInfo> {
        if self.pads.contains_key(&id) {
            return None;
        }
        if !unsafe { SDL_IsGamepad(id) } && !unsafe { SDL_SetGamepadMapping(id, c"*,*,".as_ptr()) }
        {
            return None;
        }
        let handle = unsafe { SDL_OpenGamepad(id) };
        if handle.is_null() {
            return None;
        }
        if unsafe { SDL_GetGamepadSteamHandle(handle) } != 0 {
            unsafe { SDL_CloseGamepad(handle) };
            return None;
        }
        let name = unsafe {
            let p = SDL_GetGamepadName(handle);
            if p.is_null() {
                "Controller".to_owned()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        };
        let rumble = unsafe {
            SDL_GetBooleanProperty(
                SDL_GetGamepadProperties(handle),
                SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN,
                false,
            )
        };
        let (vendor, product, serial) = unsafe {
            let s = SDL_GetGamepadSerial(handle);
            let serial = (!s.is_null())
                .then(|| CStr::from_ptr(s).to_string_lossy().into_owned())
                .filter(|s| !s.is_empty());
            (
                SDL_GetGamepadVendor(handle),
                SDL_GetGamepadProduct(handle),
                serial,
            )
        };
        let microsoft = vendor == MICROSOFT;
        let name = match name {
            n if !n.is_empty() && !n.starts_with("0x") => n,
            _ if microsoft => "Xbox Wireless Controller".to_owned(),
            _ => format!("Controller {vendor:04x}:{product:04x}"),
        };
        let path = unsafe {
            let p = SDL_GetGamepadPath(handle);
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        };
        let (key, identity) =
            self.identities
                .assign(vendor, product, serial.as_deref(), &path, |key| {
                    self.pads.values().any(|pad| pad.info.key == key)
                });
        let xinput_slot = xinput_slot(&path);
        let raw_input = unsafe { SDL_GetGamepadGUIDForID(id).data[14] == b'r' };
        let fingers = unsafe {
            if SDL_GetNumGamepadTouchpads(handle) > 0 {
                SDL_GetNumGamepadTouchpadFingers(handle, 0).clamp(0, 2) as usize
            } else {
                0
            }
        };
        let info = DeviceInfo {
            id: DeviceId::Sdl(id.0),
            key,
            name,
            kind: DeviceKind::Gamepad,
            family: match family(unsafe { SDL_GetGamepadType(handle) }) {
                DeviceFamily::Generic => match vendor {
                    MICROSOFT => DeviceFamily::Xbox,
                    0x054c => DeviceFamily::PlayStation,
                    0x057e => DeviceFamily::Nintendo,
                    0x28de => DeviceFamily::Steam,
                    _ => DeviceFamily::Generic,
                },
                f => f,
            },
            rumble,
            gyro: unsafe {
                SDL_GamepadHasSensor(handle, SDL_SENSOR_GYRO)
                    && SDL_SetGamepadSensorEnabled(handle, SDL_SENSOR_GYRO, true)
            },
            touchpad: fingers > 0,
            bluetooth: bluetooth(&path),
        };
        let (layout, masked) = physical::describe(id, handle, serial.as_deref());
        self.pads.insert(
            id,
            Pad {
                handle,
                layout,
                masked,
                info: info.clone(),
                xinput_slot,
                raw_input,
                fingers,
                #[cfg(windows)]
                windows: windows_power::Probe::new(path),
                details: DeviceDetails {
                    vendor_id: (vendor != 0).then_some(vendor),
                    product_id: (product != 0).then_some(product),
                    identity,
                    ..Default::default()
                },
                last: None,
            },
        );
        Some(info)
    }

    fn close(&mut self, id: SDL_JoystickID) -> bool {
        match self.pads.remove(&id) {
            Some(pad) => {
                unsafe { SDL_CloseGamepad(pad.handle) };
                true
            }
            None => false,
        }
    }

    fn read(pad: &Pad) -> GamepadState {
        let handle = pad.handle;
        let mut buttons = Buttons::default();
        for (b, sdl) in BUTTONS {
            buttons.set(
                b,
                !pad.masked.is_pressed(b) && unsafe { SDL_GetGamepadButton(handle, sdl) },
            );
        }
        let ax = |a| unsafe { SDL_GetGamepadAxis(handle, a) };
        let (gyro, touch) = sensors(
            pad.info.gyro,
            pad.fingers,
            |values| unsafe {
                SDL_GetGamepadSensorData(handle, SDL_SENSOR_GYRO, values.as_mut_ptr(), 3)
            },
            |index| {
                let mut t = Touch::default();
                let mut pressure = 0.0;
                let read = unsafe {
                    SDL_GetGamepadTouchpadFinger(
                        handle,
                        0,
                        index as i32,
                        &mut t.down,
                        &mut t.x,
                        &mut t.y,
                        &mut pressure,
                    )
                };
                read.then_some(t)
            },
        );
        GamepadState {
            gyro_present: pad.info.gyro,
            gyro,
            touch,
            buttons,
            left_stick: Stick {
                x: axis(ax(SDL_GAMEPAD_AXIS_LEFTX)),
                y: -axis(ax(SDL_GAMEPAD_AXIS_LEFTY)),
            },
            right_stick: Stick {
                x: axis(ax(SDL_GAMEPAD_AXIS_RIGHTX)),
                y: -axis(ax(SDL_GAMEPAD_AXIS_RIGHTY)),
            },
            left_trigger: trigger(ax(SDL_GAMEPAD_AXIS_LEFT_TRIGGER)),
            right_trigger: trigger(ax(SDL_GAMEPAD_AXIS_RIGHT_TRIGGER)),
        }
    }
}

impl Drop for SdlBackend {
    fn drop(&mut self) {
        let ids: Vec<_> = self.pads.keys().copied().collect();
        for id in ids {
            self.close(id);
        }
        unsafe { SDL_QuitSubSystem(SDL_INIT_GAMEPAD) };
    }
}

impl Backend for SdlBackend {
    #[cfg(windows)]
    fn virtual_bus(&self, id: DeviceId) -> Option<bool> {
        let DeviceId::Sdl(id) = id else { return None };
        self.pads.get(&SDL_JoystickID(id))?.windows.virtual_bus()
    }

    fn name(&self) -> &'static str {
        "SDL3"
    }

    fn poll(&mut self, _now: Instant, events: &mut Vec<Event>) {
        let mut e: SDL_Event = unsafe { std::mem::zeroed() };
        while unsafe { SDL_PollEvent(&mut e) } {
            let kind = unsafe { e.r#type };
            if kind == SDL_EVENT_JOYSTICK_ADDED.0 {
                let id = unsafe { e.jdevice.which };
                if !unsafe { SDL_IsGamepad(id) }
                    && let Some(info) = self.open(id)
                {
                    events.push(Event::Connected(info));
                }
            } else if kind == SDL_EVENT_GAMEPAD_ADDED.0 || kind == SDL_EVENT_GAMEPAD_REMAPPED.0 {
                let id = unsafe { e.gdevice.which };
                if kind == SDL_EVENT_GAMEPAD_REMAPPED.0 && self.close(id) {
                    events.push(Event::Disconnected(DeviceId::Sdl(id.0)));
                }
                if let Some(info) = self.open(id) {
                    events.push(Event::Connected(info));
                }
            } else if kind == SDL_EVENT_GAMEPAD_REMOVED.0 {
                let id = unsafe { e.gdevice.which };
                if self.close(id) {
                    events.push(Event::Disconnected(DeviceId::Sdl(id.0)));
                }
            }
        }
        for (id, pad) in &mut self.pads {
            let state = Self::read(pad);
            if pad.last != Some(state) {
                pad.last = Some(state);
                events.push(Event::State(DeviceId::Sdl(id.0), state));
            }
        }
    }

    fn devices(&self) -> Vec<DeviceInfo> {
        self.pads.values().map(|p| p.info.clone()).collect()
    }

    fn physical_layout(&self, id: DeviceId) -> crate::PhysicalLayout {
        self.pads
            .values()
            .find(|p| p.info.id == id)
            .map(|p| p.layout.clone())
            .unwrap_or_default()
    }

    fn physical_state(&self, id: DeviceId, _: &GamepadState, state: &mut crate::PhysicalState) {
        if let DeviceId::Sdl(id) = id
            && let Some(pad) = self.pads.get(&SDL_JoystickID(id))
        {
            physical::sample(pad, state);
        }
    }

    fn details(&mut self, id: DeviceId) -> DeviceDetails {
        let DeviceId::Sdl(id) = id else {
            return DeviceDetails::default();
        };
        let Some(pad) = self.pads.get_mut(&SDL_JoystickID(id)) else {
            return DeviceDetails::default();
        };
        let battery = if let Some(slot) = pad.xinput_slot {
            SystemXInput.battery(slot)
        } else {
            let mut percent = -1;
            let state = unsafe { SDL_GetGamepadPowerInfo(pad.handle, &mut percent) };
            if pad.raw_input {
                raw_input_power(state, percent)
            } else {
                power_info(state, percent)
            }
        };
        let connection = match unsafe { SDL_GetGamepadConnectionState(pad.handle) } {
            SDL_JOYSTICK_CONNECTION_WIRED => Connection::Wired,
            _ if pad.info.bluetooth => Connection::Bluetooth,
            SDL_JOYSTICK_CONNECTION_WIRELESS => Connection::Wireless,
            _ if battery.power == Power::Wired => Connection::Wired,
            _ if battery.power == Power::Battery => Connection::Wireless,
            _ => Connection::Unknown,
        };
        let details = DeviceDetails {
            battery,
            connection,
            ..pad.details
        };
        #[cfg(windows)]
        let details = pad.windows.refine(&self.worker, details, Instant::now());
        details
    }

    fn dualsense_link(&self, id: DeviceId) -> Option<crate::DualSenseLink> {
        let DeviceId::Sdl(id) = id else {
            return None;
        };
        dualsense::link(self.pads.get(&SDL_JoystickID(id))?)
    }

    fn set_dualsense(
        &mut self,
        id: DeviceId,
        effect: crate::DualSenseEffect,
    ) -> Result<(), InputError> {
        let DeviceId::Sdl(instance) = id else {
            return Err(InputError::NotConnected(id));
        };
        let pad = self
            .pads
            .get(&SDL_JoystickID(instance))
            .ok_or(InputError::NotConnected(id))?;
        dualsense::apply(pad, effect)
    }

    fn set_rumble(&mut self, id: DeviceId, low: f32, high: f32) -> Result<(), InputError> {
        self.vibrate(id, low, high, 1000)
    }

    fn rumble_for(&mut self, id: DeviceId, strength: f32, ms: u16) -> Result<(), InputError> {
        self.vibrate(id, strength, strength, ms)
    }
}

impl SdlBackend {
    fn vibrate(&self, id: DeviceId, low: f32, high: f32, ms: u16) -> Result<(), InputError> {
        let pad = self
            .pads
            .iter()
            .find(|(k, _)| DeviceId::Sdl(k.0) == id)
            .map(|(_, p)| p)
            .ok_or(InputError::NotConnected(id))?;
        let scale = |v: f32| (v.clamp(0.0, 1.0) * 65535.0) as u16;
        if unsafe { SDL_RumbleGamepad(pad.handle, scale(low), scale(high), u32::from(ms)) } {
            Ok(())
        } else {
            Err(InputError::Unavailable("SDL3 Rumble"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_absent_sensors_and_invalid_samples() {
        let empty = ([0.0; 3], [Touch::default(); 2]);
        for _ in 0..15_000 {
            assert_eq!(
                sensors(false, 0, |_| unreachable!(), |_| unreachable!()),
                empty
            );
        }
        let touch = Touch {
            down: true,
            x: 0.4,
            y: 0.8,
        };
        let result = sensors(
            true,
            1,
            |v| {
                v[0] = 1.0;
                true
            },
            |i| {
                assert_eq!(i, 0);
                Some(touch)
            },
        );
        assert_eq!(result, ([RAD_TO_DEG, 0.0, 0.0], [touch, Touch::default()]));
        assert_eq!(
            sensors(
                true,
                2,
                |v| {
                    v[0] = f32::NAN;
                    true
                },
                |_| Some(Touch {
                    x: f32::INFINITY,
                    ..touch
                })
            ),
            empty
        );
        assert_eq!(
            sensors(
                true,
                2,
                |v| {
                    v[0] = 42.0;
                    false
                },
                |_| None
            ),
            empty
        );
    }

    #[test]
    fn raw_input_reports_xinput_levels_while_other_drivers_preserve_percent() {
        let wired = raw_input_power(SDL_POWERSTATE_CHARGING, 100);
        assert_eq!(wired.power, Power::Wired);
        assert_eq!(wired.percent, None);
        let low = raw_input_power(SDL_POWERSTATE_ON_BATTERY, 40);
        assert_eq!(low.level, Some(BatteryLevel::Low));
        assert_eq!(low.percent, None);
        assert_eq!(power_info(SDL_POWERSTATE_ON_BATTERY, 40).percent, Some(40));
        assert_eq!(
            Identities::default().assign(0, 0, None, "XInput#2", |_| false),
            ("xinput:2".to_owned(), Identity::Slot)
        );
    }

    #[test]
    fn percentages_preserve_zero_and_reject_unknown_or_invalid_values() {
        assert_eq!(power_info(SDL_POWERSTATE_ON_BATTERY, 0).percent, Some(0));
        assert_eq!(power_info(SDL_POWERSTATE_CHARGING, 54).percent, Some(54));
        assert_eq!(power_info(SDL_POWERSTATE_CHARGED, -1).power, Power::Charged);
        assert_eq!(power_info(SDL_POWERSTATE_CHARGED, -1).percent, None);
        assert_eq!(power_info(SDL_POWERSTATE_NO_BATTERY, 100).percent, None);
        assert_eq!(power_info(SDL_POWERSTATE_UNKNOWN, 0), Battery::default());
        assert_eq!(power_info(SDL_POWERSTATE_ERROR, 0), Battery::default());
        assert_eq!(power_info(SDL_POWERSTATE_ON_BATTERY, 101).percent, None);
    }

    #[test]
    fn identical_models_keep_distinct_keys_across_reconnect_and_enumeration_order() {
        for serial in [None, Some("00:00:00:00")] {
            let mut ids = Identities::default();
            let a = ids.assign(1, 2, serial, "HID#Port1", |_| false);
            let b = ids.assign(1, 2, serial, "HID#Port2", |k| k == a.0);
            assert_ne!(a, b);
            assert_eq!(a.1, Identity::Path);
            let mut restarted = Identities::default();
            assert_eq!(restarted.assign(1, 2, serial, "hid#port2", |_| false), b);
            assert_eq!(restarted.assign(1, 2, serial, "hid#port1", |k| k == b.0), a);
        }
    }

    #[test]
    fn duplicate_serial_and_anonymous_devices_cannot_collide() {
        let mut ids = Identities::default();
        let a = ids.assign(1, 2, Some("S123"), "Port1", |_| false);
        assert_eq!(a, ("0001:0002:S123".to_string(), Identity::Serial));
        let b = ids.assign(1, 2, Some("S123"), "Port2", |k| k == a.0);
        assert_ne!(a, b);
        assert_eq!(ids.assign(1, 2, Some("S123"), "Port2", |_| false), b);
        assert_eq!(ids.assign(1, 2, Some("S123"), "Port3", |_| false), a);
        let x = ids.assign(1, 2, None, "", |_| false);
        let y = ids.assign(1, 2, None, "", |k| k == x.0);
        assert_ne!(x, y);
        assert_eq!(x.1, Identity::Slot);
    }

    #[test]
    fn axis_scaling() {
        assert_eq!(axis(i16::MIN), -1.0);
        assert_eq!(axis(i16::MAX), 1.0);
        assert_eq!(axis(0), 0.0);
        assert_eq!(trigger(-5), 0.0);
        assert_eq!(trigger(i16::MAX), 1.0);
    }

    #[test]
    fn bluetooth_paths() {
        assert!(bluetooth(
            r"\?\HID#{00001812-0000-1000-8000-00805f9b34fb}&Dev&VID_045e&PID_0b4f&Col01&IG_00#d&0"
        ));
        assert!(!bluetooth(
            r"\?\HID#VID_045E&PID_0B4E&Col01&IG_00#b&972e8f3&0&0000"
        ));
    }

    #[test]
    fn families() {
        assert_eq!(family(SDL_GAMEPAD_TYPE_PS5), DeviceFamily::PlayStation);
        assert_eq!(
            family(SDL_GAMEPAD_TYPE_NINTENDO_SWITCH_PRO),
            DeviceFamily::Nintendo
        );
        assert_eq!(family(SDL_GAMEPAD_TYPE_XBOXONE), DeviceFamily::Xbox);
        assert_eq!(family(SDL_GAMEPAD_TYPE_STANDARD), DeviceFamily::Generic);
    }
}
