use super::*;
use crate::{AXES, PhysicalLayout, PhysicalState};
use sdl3_sys::joystick::*;
use yp_model::ids::button_name;

fn source(binding: &SDL_GamepadBinding) -> Option<String> {
    unsafe {
        match binding.input_type {
            SDL_GAMEPAD_BINDTYPE_BUTTON => Some(format!("b{}", binding.input.button)),
            SDL_GAMEPAD_BINDTYPE_AXIS => Some(format!("a{}", binding.input.axis.axis)),
            SDL_GAMEPAD_BINDTYPE_HAT => Some(format!(
                "h{}.{}",
                binding.input.hat.hat, binding.input.hat.hat_mask
            )),
            _ => None,
        }
    }
}

fn target(binding: &SDL_GamepadBinding) -> Option<String> {
    unsafe {
        match binding.output_type {
            SDL_GAMEPAD_BINDTYPE_BUTTON => BUTTONS
                .iter()
                .find(|(_, id)| *id == binding.output.button)
                .map(|(b, _)| format!("button.{}", button_name(*b))),
            SDL_GAMEPAD_BINDTYPE_AXIS => AXES
                .get(binding.output.axis.axis.0 as usize)
                .map(|v| (*v).to_owned()),
            _ => None,
        }
    }
}

pub(super) fn describe(
    id: SDL_JoystickID,
    handle: *mut SDL_Gamepad,
    serial: Option<&str>,
) -> (PhysicalLayout, Buttons) {
    let mut layout = unsafe {
        let joy = SDL_GetGamepadJoystick(handle);
        let buttons = SDL_GetNumJoystickButtons(joy).clamp(0, 512) as usize;
        let axes = SDL_GetNumJoystickAxes(joy).clamp(0, 128) as usize;
        let hats = SDL_GetNumJoystickHats(joy).clamp(0, 64) as usize;
        let guid = SDL_GetJoystickGUIDForID(id).data;
        PhysicalLayout {
            model: format!("{:032x}-{buttons}-{axes}-{hats}", u128::from_be_bytes(guid)),
            serial_tag: serial.map(str::trim).map(fingerprint),
            buttons,
            axes,
            hats,
            ..Default::default()
        }
    };
    unsafe {
        let mut count = 0;
        let raw = SDL_GetGamepadBindings(handle, &mut count);
        if !raw.is_null() {
            for i in 0..count {
                let binding = &**raw.add(i as usize);
                if let (Some(key), Some(control)) = (source(binding), target(binding)) {
                    layout.bindings.entry(key).or_default().push(control);
                }
            }
            sdl3_sys::stdinc::SDL_free(raw.cast());
        }
    }
    let mut masked = Buttons::default();
    for controls in layout.bindings.values_mut() {
        let standard = controls.iter().any(|id| {
            BUTTONS[..16]
                .iter()
                .any(|(b, _)| id.strip_prefix("button.") == Some(button_name(*b)))
        });
        if standard {
            controls.retain(|id| {
                if let Some((b, _)) = BUTTONS[16..]
                    .iter()
                    .find(|(b, _)| id.strip_prefix("button.") == Some(button_name(*b)))
                {
                    masked.set(*b, true);
                    false
                } else {
                    true
                }
            });
        }
    }
    (layout, masked)
}

pub(super) fn sample(pad: &Pad, state: &mut PhysicalState) {
    let joy = unsafe { SDL_GetGamepadJoystick(pad.handle) };
    state.buttons.clear();
    state.axes.clear();
    state.hats.clear();
    state
        .buttons
        .extend((0..pad.layout.buttons).map(|i| unsafe { SDL_GetJoystickButton(joy, i as i32) }));
    state
        .axes
        .extend((0..pad.layout.axes).map(|i| axis(unsafe { SDL_GetJoystickAxis(joy, i as i32) })));
    state
        .hats
        .extend((0..pad.layout.hats).map(|i| unsafe { SDL_GetJoystickHat(joy, i as i32) }));
}
