use super::RawState;

const ERROR_SUCCESS: u32 = 0;

#[repr(C)]
#[derive(Default)]
struct XInputGamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    thumb_lx: i16,
    thumb_ly: i16,
    thumb_rx: i16,
    thumb_ry: i16,
}

#[repr(C)]
#[derive(Default)]
struct XInputState {
    packet_number: u32,
    gamepad: XInputGamepad,
}

#[repr(C)]
#[derive(Default)]
struct XInputBatteryInformation {
    kind: u8,
    level: u8,
}

#[repr(C)]
#[derive(Default)]
struct XInputCapabilities {
    kind: u8,
    subtype: u8,
    flags: u16,
    gamepad: XInputGamepad,
    vibration: XInputVibration,
}

#[repr(C)]
#[derive(Default)]
struct XInputVibration {
    left_motor_speed: u16,
    right_motor_speed: u16,
}

#[link(name = "xinput1_4", kind = "raw-dylib")]
unsafe extern "system" {
    fn XInputGetBatteryInformation(
        user_index: u32,
        device_type: u8,
        battery: *mut XInputBatteryInformation,
    ) -> u32;
    fn XInputGetCapabilities(
        user_index: u32,
        flags: u32,
        capabilities: *mut XInputCapabilities,
    ) -> u32;
    fn XInputGetState(user_index: u32, state: *mut XInputState) -> u32;
    fn XInputSetState(user_index: u32, vibration: *const XInputVibration) -> u32;
}

pub(super) fn battery(slot: u8) -> crate::Battery {
    let mut battery = XInputBatteryInformation::default();
    let rc = unsafe { XInputGetBatteryInformation(u32::from(slot), 0, &mut battery) };
    if rc == ERROR_SUCCESS {
        super::battery_info(battery.kind, battery.level)
    } else {
        crate::Battery::default()
    }
}

pub(super) fn capabilities(slot: u8) -> Option<(bool, bool)> {
    let mut caps = XInputCapabilities::default();
    let rc = unsafe { XInputGetCapabilities(u32::from(slot), 0, &mut caps) };
    (rc == ERROR_SUCCESS).then_some((caps.flags & 1 != 0, caps.flags & 2 != 0))
}

pub(super) fn get_state(slot: u8) -> Option<RawState> {
    let mut s = XInputState::default();
    let rc = unsafe { XInputGetState(u32::from(slot), &mut s) };
    (rc == ERROR_SUCCESS).then_some(RawState {
        packet: s.packet_number,
        buttons: s.gamepad.buttons,
        left_trigger: s.gamepad.left_trigger,
        right_trigger: s.gamepad.right_trigger,
        thumb_lx: s.gamepad.thumb_lx,
        thumb_ly: s.gamepad.thumb_ly,
        thumb_rx: s.gamepad.thumb_rx,
        thumb_ry: s.gamepad.thumb_ry,
    })
}

pub(super) fn set_vibration(slot: u8, low: u16, high: u16) -> bool {
    let v = XInputVibration {
        left_motor_speed: low,
        right_motor_speed: high,
    };
    unsafe { XInputSetState(u32::from(slot), &v) == ERROR_SUCCESS }
}
