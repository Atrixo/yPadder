#![cfg(all(windows, feature = "sdl"))]

use sdl3_sys::{gamepad::*, hints::*, joystick::*};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use yp_input::{Backend, Button, DeviceId, Event, GamepadState, sdl::SdlBackend};

fn isolated_backend() -> SdlBackend {
    for hint in [
        SDL_HINT_JOYSTICK_DIRECTINPUT,
        SDL_HINT_JOYSTICK_GAMEINPUT,
        SDL_HINT_JOYSTICK_GAMEINPUT_RAW,
        SDL_HINT_JOYSTICK_HIDAPI,
        SDL_HINT_JOYSTICK_RAWINPUT,
        SDL_HINT_JOYSTICK_WGI,
        SDL_HINT_XINPUT_ENABLED,
    ] {
        assert!(unsafe { SDL_SetHintWithPriority(hint, c"0".as_ptr(), SDL_HINT_OVERRIDE) });
    }
    assert!(unsafe {
        SDL_SetHintWithPriority(
            SDL_HINT_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT,
            c"0xF0F0/0xABCD".as_ptr(),
            SDL_HINT_OVERRIDE,
        )
    });
    let backend = SdlBackend::new().unwrap();
    assert!(!unsafe { SDL_HasJoystick() });
    backend
}

unsafe extern "C" fn rumble(data: *mut c_void, low: u16, high: u16) -> bool {
    let motors = unsafe { &*data.cast::<AtomicU32>() };
    motors.store(u32::from(low) << 16 | u32::from(high), Ordering::SeqCst);
    true
}

struct Pad {
    id: SDL_JoystickID,
    handle: *mut SDL_Joystick,
}

impl Pad {
    fn attach(motors: &'static AtomicU32) -> Self {
        let desc = SDL_VirtualJoystickDesc {
            r#type: SDL_JOYSTICK_TYPE_GAMEPAD.0 as u16,
            vendor_id: 0xf0f0,
            product_id: 0xabcd,
            name: c"yPadder Virtual".as_ptr(),
            naxes: 6,
            nbuttons: 26,
            Rumble: Some(rumble),
            userdata: std::ptr::from_ref(motors).cast_mut().cast(),
            ..Default::default()
        };
        let id = unsafe { SDL_AttachVirtualJoystick(&desc) };
        assert_ne!(id.0, 0);
        assert!(unsafe { SDL_IsJoystickVirtual(id) });
        let handle = unsafe { SDL_OpenJoystick(id) };
        assert!(!handle.is_null());
        Self { id, handle }
    }

    fn device(&self) -> DeviceId {
        DeviceId::Sdl(self.id.0)
    }

    fn axis(&self, axis: SDL_GamepadAxis, value: i16) {
        assert!(unsafe { SDL_SetJoystickVirtualAxis(self.handle, axis.0, value) });
    }

    fn button(&self, button: SDL_GamepadButton, down: bool) {
        assert!(unsafe { SDL_SetJoystickVirtualButton(self.handle, button.0, down) });
    }
}

impl Drop for Pad {
    fn drop(&mut self) {
        unsafe {
            SDL_CloseJoystick(self.handle);
            SDL_DetachVirtualJoystick(self.id);
        }
    }
}

fn poll(backend: &mut SdlBackend) -> Vec<Event> {
    let mut events = Vec::new();
    backend.poll(Instant::now(), &mut events);
    events
}

fn state(events: &[Event], pad: &Pad) -> GamepadState {
    events
        .iter()
        .find_map(|e| match e {
            Event::State(id, s) if *id == pad.device() => Some(*s),
            _ => None,
        })
        .expect("virtual controller state")
}

#[test]
fn two_virtual_gamepads_route_inputs_and_motors_across_hotplug() {
    static A: AtomicU32 = AtomicU32::new(0);
    static B: AtomicU32 = AtomicU32::new(0);
    let mut backend = isolated_backend();
    let first = Pad::attach(&A);
    let second = Pad::attach(&B);
    let connected = poll(&mut backend);
    let devices = backend.devices();
    assert_eq!(devices.len(), 2);
    assert_ne!(devices[0].key, devices[1].key);
    for pad in [&first, &second] {
        assert!(connected.iter().any(
            |e| matches!(e, Event::Connected(info) if info.id == pad.device() && info.rumble)
        ));
        assert_eq!(state(&connected, pad), GamepadState::default());
    }

    first.button(SDL_GAMEPAD_BUTTON_LEFT_PADDLE1, true);
    assert!(
        state(&poll(&mut backend), &first)
            .buttons
            .is_pressed(Button::LeftPaddle1)
    );
    first.button(SDL_GAMEPAD_BUTTON_LEFT_PADDLE1, false);
    first.axis(SDL_GAMEPAD_AXIS_LEFTX, i16::MIN);
    first.axis(SDL_GAMEPAD_AXIS_LEFTY, i16::MAX);
    first.axis(SDL_GAMEPAD_AXIS_RIGHTX, i16::MAX);
    first.axis(SDL_GAMEPAD_AXIS_RIGHTY, i16::MIN);
    first.axis(SDL_GAMEPAD_AXIS_LEFT_TRIGGER, i16::MAX);
    first.button(SDL_GAMEPAD_BUTTON_SOUTH, true);
    second.axis(SDL_GAMEPAD_AXIS_RIGHT_TRIGGER, i16::MAX);
    second.button(SDL_GAMEPAD_BUTTON_EAST, true);
    let events = poll(&mut backend);
    let a = state(&events, &first);
    let b = state(&events, &second);
    assert_eq!((a.left_stick.x, a.left_stick.y), (-1.0, -1.0));
    assert_eq!((a.right_stick.x, a.right_stick.y), (1.0, 1.0));
    assert_eq!((a.left_trigger, a.right_trigger), (1.0, 0.0));
    assert_eq!((b.left_trigger, b.right_trigger), (0.0, 1.0));
    assert!(a.buttons.is_pressed(Button::South) && !a.buttons.is_pressed(Button::East));
    assert!(b.buttons.is_pressed(Button::East) && !b.buttons.is_pressed(Button::South));
    assert!(poll(&mut backend).is_empty());

    assert!(unsafe { SDL_IsJoystickVirtual(first.id) });
    backend.set_rumble(first.device(), 1.0, 0.0).unwrap();
    assert_eq!(A.load(Ordering::SeqCst), 0xffff_0000);
    assert_eq!(B.load(Ordering::SeqCst), 0);
    backend.set_rumble(first.device(), 0.0, 0.0).unwrap();
    assert_eq!(A.load(Ordering::SeqCst), 0);

    for i in 0..250 {
        let value = if i % 2 == 0 { i16::MIN } else { i16::MAX };
        first.axis(SDL_GAMEPAD_AXIS_RIGHTX, value);
        second.axis(SDL_GAMEPAD_AXIS_LEFTX, value);
        let batch = poll(&mut backend);
        assert_eq!(
            state(&batch, &first).right_stick.x,
            state(&batch, &second).left_stick.x
        );
    }
    let previous = first.device();
    let key = devices
        .iter()
        .find(|info| info.id == previous)
        .unwrap()
        .key
        .clone();
    drop(first);
    second.button(SDL_GAMEPAD_BUTTON_EAST, false);
    let removed = poll(&mut backend);
    assert!(removed.contains(&Event::Disconnected(previous)));
    assert!(state(&removed, &second).buttons.is_empty());
    assert_eq!(backend.devices().len(), 1);

    let replacement = Pad::attach(&A);
    assert_ne!(replacement.device(), previous);
    let reconnected = poll(&mut backend);
    assert!(reconnected.iter().any(
        |e| matches!(e,Event::Connected(info) if info.id == replacement.device() && info.key == key)
    ));
    assert_eq!(state(&reconnected, &replacement), GamepadState::default());
    assert_eq!(backend.devices().len(), 2);
    drop(replacement);
    drop(second);
    poll(&mut backend);
    assert!(backend.devices().is_empty());

    let desc = SDL_VirtualJoystickDesc {
        r#type: SDL_JOYSTICK_TYPE_UNKNOWN.0 as u16,
        vendor_id: 0xf0f0,
        product_id: 0xabcd,
        name: c"Unmapped stick".as_ptr(),
        naxes: 3,
        nhats: 1,
        nbuttons: 32,
        ..Default::default()
    };
    let id = unsafe { SDL_AttachVirtualJoystick(&desc) };
    assert!(!unsafe { SDL_IsGamepad(id) });
    let stick = Pad {
        id,
        handle: unsafe { SDL_OpenJoystick(id) },
    };
    assert!(!stick.handle.is_null());
    let events = poll(&mut backend);
    assert_eq!(state(&events, &stick), GamepadState::default());
    let layout = backend.physical_layout(stick.device());
    assert_eq!((layout.buttons, layout.axes, layout.hats), (32, 3, 1));
    assert!(layout.bindings.is_empty());
    assert!(unsafe { SDL_SetJoystickVirtualButton(stick.handle, 31, true) });
    assert!(unsafe { SDL_SetJoystickVirtualAxis(stick.handle, 2, i16::MIN) });
    assert!(unsafe { SDL_SetJoystickVirtualHat(stick.handle, 0, 2) });
    poll(&mut backend);
    let mut raw = yp_input::PhysicalState::default();
    backend.physical_state(stick.device(), &GamepadState::default(), &mut raw);
    assert!(raw.buttons[31]);
    assert_eq!(raw.axes[2], -1.0);
    assert_eq!(raw.hats[0], 2);
    drop(stick);
    poll(&mut backend);
    assert!(backend.devices().is_empty());
}
