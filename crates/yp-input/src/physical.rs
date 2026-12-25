use crate::GamepadState;
use std::collections::BTreeMap;
use yp_model::ids::button_name;

pub const AXES: [&str; 6] = [
    "stick.left.x",
    "stick.left.y",
    "stick.right.x",
    "stick.right.y",
    "trigger.left",
    "trigger.right",
];

#[derive(Default, Debug, Clone)]
pub struct PhysicalLayout {
    pub model: String,
    pub serial_tag: Option<u64>,
    pub buttons: usize,
    pub axes: usize,
    pub hats: usize,
    pub bindings: BTreeMap<String, Vec<String>>,
}

impl PhysicalLayout {
    pub fn xinput() -> Self {
        let mut layout = Self {
            model: "xinput".into(),
            buttons: crate::xinput::BUTTON_MAP.len(),
            axes: 6,
            ..Default::default()
        };
        for (i, (_, b)) in crate::xinput::BUTTON_MAP.into_iter().enumerate() {
            layout
                .bindings
                .insert(format!("b{i}"), vec![format!("button.{}", button_name(b))]);
        }
        for (i, target) in AXES.into_iter().enumerate() {
            layout.bindings.insert(format!("a{i}"), vec![target.into()]);
        }
        layout
    }
}

#[derive(Default, Debug, Clone, PartialEq)]
pub struct PhysicalState {
    pub buttons: Vec<bool>,
    pub axes: Vec<f32>,
    pub hats: Vec<u8>,
}

impl PhysicalState {
    pub fn from_xinput(&mut self, state: &GamepadState) {
        self.buttons.clear();
        self.buttons
            .extend(crate::xinput::BUTTON_MAP.map(|(_, b)| state.buttons.is_pressed(b)));
        self.axes.clear();
        self.axes.extend([
            state.left_stick.x,
            state.left_stick.y,
            state.right_stick.x,
            state.right_stick.y,
            state.left_trigger,
            state.right_trigger,
        ]);
    }
}
