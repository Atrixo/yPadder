mod controller;
mod convert;
mod error;
mod export;
mod image;
mod keys;
mod layout;
mod profile;
mod slot;
mod target;
mod text;
mod zones;

pub use controller::{AxisSource, Controller, DPadAccess, StickAxisAccess, TriggerAccess};
pub use convert::{ConvertNote, to_mapping};
pub use error::{Error, Warning};
pub use export::from_mapping;
pub use image::{ControllerImage, IMAGE_HEIGHT, IMAGE_WIDTH, TRANSPARENT};
pub use keys::{KeyInfo, KeyKind, key, key_code};
pub use layout::{Layout, LayoutImport, Point};
pub use profile::{Assignment, DiagonalMode, DirectionMode, MouseMode, Profile, Set, SetSettings};
pub use slot::{Slot, format_centis, parse_centis};
pub use target::{Direction, Side, TARGET_COUNT, Target, TargetKind};
pub use text::{Container, Document, Encoding, Line, decode, encode};

pub const SET_COUNT: usize = 8;
pub const DEFAULT_VERSION: &str = "2024.05.01";
