use crate::input::Button;
use crate::mapping::{Output, Side};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadialMenu {
    pub name: String,
    pub activation: Button,
    pub stick: Side,
    pub sectors: Vec<Sector>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sector {
    pub label: String,
    pub outputs: Vec<Output>,
}
