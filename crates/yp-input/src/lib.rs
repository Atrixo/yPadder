#![deny(unsafe_op_in_unsafe_fn)]

mod backend;
mod device;
mod physical;
pub use physical::{AXES, PhysicalLayout, PhysicalState};
#[cfg(feature = "sdl")]
pub mod sdl;
pub mod xinput;

pub use backend::{Backend, DualSenseEffect, DualSenseLink, Event, InputError};
pub use device::{Battery, BatteryLevel, Connection, DeviceDetails, Identity, Power};
pub use yp_model::input::{
    Button, Buttons, DeviceFamily, DeviceId, DeviceInfo, DeviceKind, GamepadState, Stick, Touch,
};

pub fn default_backend() -> Box<dyn Backend> {
    #[cfg(feature = "sdl")]
    if let Ok(b) = sdl::SdlBackend::new() {
        return Box::new(b);
    }
    Box::new(xinput::XInputBackend::new())
}
