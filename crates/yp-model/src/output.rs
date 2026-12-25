use crate::mapping::{KeyCode, MouseButton};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutputEvent {
    KeyDown(KeyCode),
    KeyUp(KeyCode),
    MouseDown(MouseButton),
    MouseUp(MouseButton),
    MouseMove { dx: i32, dy: i32 },
    Wheel { vertical: i32, horizontal: i32 },
    MouseSpring { x: i16, y: i16, window: bool },
}
