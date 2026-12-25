use serde::Serialize;
use std::time::Duration;
use yp_engine::Engine;
use yp_model::ids::output_label;
use yp_model::input::{Button, GamepadState, Stick};
use yp_model::mapping::{Action, Control, MacroRepeat, Mapping, Output, Side};
use yp_model::output::OutputEvent;
use yp_model::radial::RadialMenu;

#[derive(Clone, PartialEq, Serialize, Debug)]
pub(crate) struct MenuView {
    name: String,
    labels: Vec<String>,
    selected: Option<usize>,
}

impl MenuView {
    fn new(menu: &RadialMenu, mapping: &Mapping, selected: Option<usize>) -> Self {
        let labels = menu
            .sectors
            .iter()
            .map(|s| {
                if s.outputs.is_empty() {
                    return "–".to_owned();
                }
                if !s.label.is_empty() {
                    return s.label.clone();
                }
                s.outputs
                    .iter()
                    .map(|&o| match o {
                        Output::Macro(index) => mapping
                            .macros
                            .get(usize::from(index))
                            .map(|m| m.name.clone())
                            .unwrap_or_else(|| "–".to_owned()),
                        _ => output_label(o),
                    })
                    .collect::<Vec<_>>()
                    .join(" + ")
            })
            .collect();
        Self {
            name: menu.name.clone(),
            labels,
            selected,
        }
    }
}

fn stick(input: &GamepadState, side: Side) -> Stick {
    match side {
        Side::Left => input.left_stick,
        Side::Right => input.right_stick,
    }
}

fn sector(stick: Stick, count: usize) -> Option<usize> {
    if count < 2 || stick.magnitude() < 0.4 || !stick.x.is_finite() || !stick.y.is_finite() {
        return None;
    }
    let turns = stick.x.atan2(stick.y).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
    Some((turns * count as f32).round() as usize % count)
}

struct Pulse {
    engine: Engine,
    activation: Button,
    elapsed: Duration,
}

impl Pulse {
    fn new(source: &Mapping, activation: Button, outputs: &[Output]) -> Option<Self> {
        if outputs.is_empty() {
            return None;
        }
        let mut mapping = Mapping {
            name: source.name.clone(),
            ..Mapping::default()
        };
        if let [Output::Macro(index)] = outputs {
            let mut action = source.macros.get(usize::from(*index))?.clone();
            action.repeat = MacroRepeat::Once;
            mapping
                .macros
                .resize(usize::from(*index), Default::default());
            mapping.macros.push(action);
        }
        mapping.bind(Control::Button(activation), outputs.iter().copied());
        Some(Self {
            engine: Engine::new(mapping),
            activation,
            elapsed: Duration::ZERO,
        })
    }

    fn tick(&mut self, dt: Duration, result: &mut Step) -> bool {
        let mut state = GamepadState::default();
        let held = self.elapsed < Duration::from_millis(40);
        state.buttons.set(self.activation, held);
        self.elapsed += dt;
        result.events = self.engine.tick(&state, dt);
        result.keyboard = self.engine.take_actions().contains(&Action::Keyboard);
        held || self.engine.has_running_macros()
    }
}

#[derive(Default)]
pub(crate) struct Step {
    pub blocked: bool,
    pub changed: bool,
    pub view: Option<MenuView>,
    pub events: Vec<OutputEvent>,
    pub keyboard: bool,
}

#[derive(Default)]
pub(crate) struct Controller {
    menu: Option<usize>,
    selected: Option<usize>,
    guard: Option<(Button, Side)>,
    pulse: Option<Pulse>,
    armed: bool,
}

impl Controller {
    pub fn engine(&mut self) -> Option<&mut Engine> {
        self.pulse.as_mut().map(|p| &mut p.engine)
    }

    pub fn cancel(&mut self) -> Step {
        self.armed = false;
        self.selected = None;
        Step {
            changed: self.menu.take().is_some(),
            events: self
                .pulse
                .take()
                .map(|mut p| p.engine.release_all())
                .unwrap_or_default(),
            ..Step::default()
        }
    }

    pub fn tick(
        &mut self,
        mapping: &Mapping,
        input: &GamepadState,
        dt: Duration,
        ready: impl FnOnce() -> bool,
    ) -> Step {
        let mut result = Step {
            blocked: true,
            ..Step::default()
        };
        let pressed = |b| input.buttons.is_pressed(b);
        let cancel = pressed(Button::East);
        if let Some(pulse) = &mut self.pulse {
            if cancel {
                result.events = pulse.engine.release_all();
                self.pulse = None;
            } else if !pulse.tick(dt, &mut result) {
                self.pulse = None;
            }
            return result;
        }
        if let Some(i) = self.menu {
            let Some(menu) = mapping.radial.get(i) else {
                return self.cancel();
            };
            let selected = sector(stick(input, menu.stick), menu.sectors.len());
            if cancel || !pressed(menu.activation) {
                self.menu = None;
                result.changed = true;
                if !cancel
                    && let Some(s) = selected
                    && self.selected == selected
                    && ready()
                    && let Some(mut pulse) =
                        Pulse::new(mapping, menu.activation, &menu.sectors[s].outputs)
                {
                    pulse.tick(dt, &mut result);
                    self.pulse = Some(pulse);
                }
                self.selected = None;
            } else if self.selected != selected {
                self.selected = selected;
                result.changed = true;
                result.view = Some(MenuView::new(menu, mapping, selected));
            }
            return result;
        }
        if let Some((button, side)) = self.guard {
            if pressed(button) || cancel || stick(input, side).magnitude() >= 0.25 {
                return result;
            }
            self.guard = None;
        }
        let Some(i) = mapping.radial.iter().position(|m| pressed(m.activation)) else {
            self.armed = true;
            return Step::default();
        };
        if !self.armed || cancel {
            self.armed = false;
            return result;
        }
        let menu = &mapping.radial[i];
        self.menu = Some(i);
        self.armed = false;
        self.guard = Some((menu.activation, menu.stick));
        self.selected = sector(stick(input, menu.stick), menu.sectors.len());
        result.changed = true;
        result.view = Some(MenuView::new(menu, mapping, self.selected));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yp_model::mapping::{Macro, MacroAction, MacroKey, MacroStep, MouseButton};
    use yp_model::radial::Sector;

    const TICK: Duration = Duration::from_millis(4);
    fn setup() -> (Mapping, Controller, GamepadState) {
        let mut mapping = Mapping::default();
        mapping.radial.push(RadialMenu {
            name: "Cargo".into(),
            activation: Button::LeftShoulder,
            stick: Side::Right,
            sectors: vec![
                Sector {
                    label: String::new(),
                    outputs: vec![Output::Mouse(MouseButton::Left)]
                };
                4
            ],
        });
        let mut controller = Controller::default();
        let mut state = GamepadState::default();
        assert!(!controller.tick(&mapping, &state, TICK, || true).blocked);
        state.buttons.set(Button::LeftShoulder, true);
        state.right_stick.x = 1.0;
        let step = controller.tick(&mapping, &state, TICK, || true);
        assert_eq!(step.view.unwrap().selected, Some(1));
        assert!(step.events.is_empty());
        (mapping, controller, state)
    }

    #[test]
    fn release_pulses_once_and_suppresses_stick_until_centered() {
        let (mapping, mut controller, mut state) = setup();
        state.buttons.set(Button::LeftShoulder, false);
        let mut events = Vec::new();
        for _ in 0..50 {
            let step = controller.tick(&mapping, &state, TICK, || true);
            assert!(step.blocked);
            events.extend(step.events);
        }
        assert_eq!(
            events,
            vec![
                OutputEvent::MouseDown(MouseButton::Left),
                OutputEvent::MouseUp(MouseButton::Left)
            ]
        );
        state.right_stick.x = 0.0;
        assert!(!controller.tick(&mapping, &state, TICK, || true).blocked);
    }

    #[test]
    fn no_action_when_hidden_cancelled_neutral_or_after_switch() {
        for case in 0..4 {
            let (mapping, mut controller, mut state) = setup();
            match case {
                1 => state.buttons.set(Button::East, true),
                2 => state.right_stick.x = 0.0,
                3 => assert!(controller.cancel().changed),
                _ => {}
            }
            state.buttons.set(Button::LeftShoulder, false);
            let step = controller.tick(&mapping, &state, TICK, || case != 0);
            assert!(step.events.is_empty());
            assert!(controller.engine().is_none());
        }
    }

    #[test]
    fn missing_macro_is_inert_even_if_the_profile_was_not_validated() {
        let (mut mapping, mut controller, mut state) = setup();
        mapping.radial[0].sectors[1].outputs = vec![Output::Macro(42)];
        assert_eq!(
            MenuView::new(&mapping.radial[0], &mapping, Some(1)).labels[1],
            "–"
        );
        state.buttons.set(Button::LeftShoulder, false);
        assert!(
            controller
                .tick(&mapping, &state, TICK, || true)
                .events
                .is_empty()
        );
        assert!(controller.engine().is_none());
    }

    #[test]
    fn cancelling_a_running_macro_releases_its_held_button() {
        let (mut mapping, mut controller, mut state) = setup();
        mapping.macros.push(Macro {
            name: "Drag".into(),
            repeat: MacroRepeat::Toggle,
            steps: vec![
                MacroStep::Key {
                    key: MacroKey::Mouse(MouseButton::Left),
                    action: MacroAction::Down,
                },
                MacroStep::Wait(500),
            ],
        });
        mapping.radial[0].sectors[1].outputs = vec![Output::Macro(0)];
        state.buttons.set(Button::LeftShoulder, false);
        assert_eq!(
            controller.tick(&mapping, &state, TICK, || true).events,
            [OutputEvent::MouseDown(MouseButton::Left)]
        );
        assert_eq!(
            controller.cancel().events,
            [OutputEvent::MouseUp(MouseButton::Left)]
        );
        assert!(controller.cancel().events.is_empty());
    }
}
