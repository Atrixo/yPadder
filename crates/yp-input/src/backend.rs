use std::time::Instant;

use yp_model::input::{DeviceId, DeviceInfo, GamepadState};

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Connected(DeviceInfo),
    Disconnected(DeviceId),
    State(DeviceId, GamepadState),
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum InputError {
    #[error("Device {0} is not connected")]
    NotConnected(DeviceId),
    #[error("The {0} backend is unavailable on this system")]
    Unavailable(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DualSenseLink {
    Usb,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DualSenseEffect {
    Lightbar([u8; 3]),
    Resistance { left: u8, right: u8 },
}

pub trait Backend {
    fn name(&self) -> &'static str;

    fn poll(&mut self, now: Instant, events: &mut Vec<Event>);

    fn devices(&self) -> Vec<DeviceInfo>;

    fn virtual_bus(&self, _id: DeviceId) -> Option<bool> {
        None
    }

    fn physical_layout(&self, _id: DeviceId) -> crate::PhysicalLayout {
        crate::PhysicalLayout::xinput()
    }

    fn physical_state(
        &self,
        _id: DeviceId,
        logical: &GamepadState,
        state: &mut crate::PhysicalState,
    ) {
        state.from_xinput(logical);
    }

    fn details(&mut self, _id: DeviceId) -> crate::DeviceDetails {
        crate::DeviceDetails::default()
    }

    fn dualsense_link(&self, _id: DeviceId) -> Option<DualSenseLink> {
        None
    }

    fn set_dualsense(&mut self, _id: DeviceId, _effect: DualSenseEffect) -> Result<(), InputError> {
        Err(InputError::Unavailable("DualSense"))
    }

    fn set_rumble(&mut self, id: DeviceId, low: f32, high: f32) -> Result<(), InputError>;

    fn rumble_for(&mut self, id: DeviceId, strength: f32, _ms: u16) -> Result<(), InputError> {
        self.set_rumble(id, strength, strength)
    }
}
