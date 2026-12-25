#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connection {
    #[default]
    Unknown,
    Wired,
    Wireless,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Identity {
    Serial,
    Path,
    #[default]
    Slot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Power {
    #[default]
    Unknown,
    Wired,
    Battery,
    Charging,
    Charged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryLevel {
    Empty,
    Low,
    Medium,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Battery {
    pub power: Power,
    pub percent: Option<u8>,
    pub level: Option<BatteryLevel>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeviceDetails {
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub identity: Identity,
    pub connection: Connection,
    pub battery: Battery,
    pub windows_battery: bool,
}
