use super::*;
use crate::{DualSenseEffect, DualSenseLink};

fn supported(
    vendor: u16,
    product: u16,
    guid: [u8; 16],
    kind: SDL_GamepadType,
    rgb: bool,
) -> Option<DualSenseLink> {
    if (vendor, product) != (0x054c, 0x0ce6)
        || guid[14] != b'h'
        || kind != SDL_GAMEPAD_TYPE_PS5
        || !rgb
    {
        return None;
    }
    match u16::from_le_bytes([guid[0], guid[1]]) {
        3 => Some(DualSenseLink::Usb),
        5 => Some(DualSenseLink::Bluetooth),
        _ => None,
    }
}

pub(super) fn link(pad: &Pad) -> Option<DualSenseLink> {
    let DeviceId::Sdl(id) = pad.info.id else {
        return None;
    };
    unsafe {
        supported(
            pad.details.vendor_id?,
            pad.details.product_id?,
            SDL_GetGamepadGUIDForID(SDL_JoystickID(id)).data,
            SDL_GetRealGamepadType(pad.handle),
            SDL_GetBooleanProperty(
                SDL_GetGamepadProperties(pad.handle),
                SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN,
                false,
            ),
        )
    }
}

fn resistance(strength: u8) -> Option<[u8; 11]> {
    let mut effect = [0u8; 11];
    match strength {
        0 => effect[0] = 0x05,
        1..=8 => {
            effect[0] = 0x21;
            let mut active = 0u16;
            let mut force = 0u32;
            for zone in 2..10 {
                active |= 1 << zone;
                force |= u32::from(strength - 1) << (3 * zone);
            }
            effect[1..3].copy_from_slice(&active.to_le_bytes());
            effect[3..7].copy_from_slice(&force.to_le_bytes());
        }
        _ => return None,
    }
    Some(effect)
}

fn packet(left: u8, right: u8) -> Option<[u8; 47]> {
    let mut bytes = [0u8; 47];
    bytes[0] = 0x04 | 0x08;
    bytes[10..21].copy_from_slice(&resistance(right)?);
    bytes[21..32].copy_from_slice(&resistance(left)?);
    Some(bytes)
}

pub(super) fn apply(pad: &Pad, effect: DualSenseEffect) -> Result<(), InputError> {
    if link(pad).is_none() || !unsafe { SDL_GamepadConnected(pad.handle) } {
        return Err(InputError::Unavailable("DualSense"));
    }
    let accepted = match effect {
        DualSenseEffect::Lightbar([r, g, b]) => unsafe { SDL_SetGamepadLED(pad.handle, r, g, b) },
        DualSenseEffect::Resistance { left, right } => {
            let bytes = packet(left, right).ok_or(InputError::Unavailable("DualSense L2/R2"))?;
            unsafe { SDL_SendGamepadEffect(pad.handle, bytes.as_ptr().cast(), bytes.len() as i32) }
        }
    };
    accepted
        .then_some(())
        .ok_or(InputError::Unavailable("DualSense"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_standard_hidapi_dualsense_on_known_transports() {
        let mut guid = [0; 16];
        guid[14] = b'h';
        let detect = |g| supported(0x054c, 0x0ce6, g, SDL_GAMEPAD_TYPE_PS5, true);
        assert!(detect(guid).is_none());
        guid[0] = 3;
        assert_eq!(detect(guid), Some(DualSenseLink::Usb));
        guid[0] = 5;
        assert_eq!(detect(guid), Some(DualSenseLink::Bluetooth));
        assert!(supported(0x054c, 0x0df2, guid, SDL_GAMEPAD_TYPE_PS5, true).is_none());
        assert!(supported(0x054c, 0x0ce6, guid, SDL_GAMEPAD_TYPE_PS4, true).is_none());
        assert!(supported(0x054c, 0x0ce6, guid, SDL_GAMEPAD_TYPE_PS5, false).is_none());
        guid[14] = b'v';
        assert!(detect(guid).is_none());
    }

    #[test]
    fn independent_trigger_zones_and_explicit_release_leave_other_flags_clear() {
        let mut neutral = [0u8; 47];
        neutral[0] = 0x0c;
        neutral[10] = 0x05;
        neutral[21] = 0x05;
        assert_eq!(packet(0, 0), Some(neutral));
        let packet_data = packet(8, 1).unwrap();
        assert_eq!(&packet_data[10..17], &[0x21, 0xfc, 3, 0, 0, 0, 0]);
        assert_eq!(
            &packet_data[21..28],
            &[0x21, 0xfc, 3, 0xc0, 0xff, 0xff, 0x3f]
        );
        assert!(packet(0, 9).is_none());
        assert!(packet(255, 1).is_none());
    }
}
