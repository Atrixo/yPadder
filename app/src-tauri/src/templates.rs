use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use yp_model::i18n::tr;
use yp_model::ids::{parse_control, parse_output};
use yp_model::mapping::{Binding, Control, Curve, Mapping, StickMouse};

const CATALOG: &str = include_str!("../../src/lib/templates.json");

pub const EMBEDDED: &str = include_str!("../../../library/games.json");
pub const MAX_BYTES: usize = 1024 * 1024;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    version: u8,
    pub revision: u32,
    pub profiles: Vec<Template>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Text {
    de: String,
    en: String,
}

impl Text {
    fn valid(&self, max: usize) -> bool {
        [&self.de, &self.en].into_iter().all(|text| {
            !text.trim().is_empty()
                && text.chars().count() <= max
                && !text.chars().any(|c| {
                    c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
                })
        })
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct GameDetails {
    app_id: u32,
    game_version: Text,
    layout: String,
    scheme: String,
    device: Text,
    tested: bool,
    protocol: String,
    settings: Text,
}

impl GameDetails {
    fn valid(&self) -> bool {
        self.game_version.valid(80)
            && self.device.valid(100)
            && self.settings.valid(250)
            && !self.layout.trim().is_empty()
            && self.layout.len() <= 60
            && !self.layout.chars().any(char::is_control)
            && matches!(
                self.scheme.as_str(),
                "cursor" | "action" | "fps" | "classic"
            )
            && self.protocol.len() <= 400
            && !self.protocol.chars().any(char::is_control)
            && (!self.tested || !self.protocol.trim().is_empty())
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<GameDetails>,
    pub id: String,
    #[serde(default)]
    featured: bool,
    section: String,
    title: Text,
    summary: Text,
    #[serde(skip_serializing_if = "Option::is_none")]
    mouse: Option<Mouse>,
    bindings: Vec<Assignment>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Mouse {
    side: String,
    speed: u32,
    accel_ms: u16,
    curve: f32,
    precision_button: Option<String>,
    action: Text,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    control: String,
    outputs: Vec<String>,
    action: Text,
}

fn allowed(id: &str) -> bool {
    match parse_output(id) {
        Some(yp_model::mapping::Output::Key(_)) if id.starts_with("key:") => {
            id.starts_with("key:Key")
                || id.starts_with("key:Digit")
                || id.starts_with("key:Arrow")
                || matches!(
                    id,
                    "key:ShiftLeft"
                        | "key:ControlLeft"
                        | "key:Space"
                        | "key:Escape"
                        | "key:Tab"
                        | "key:F5"
                )
        }
        Some(yp_model::mapping::Output::Mouse(_) | yp_model::mapping::Output::Wheel(_)) => true,
        _ => false,
    }
}

pub fn parse_catalog(raw: &str) -> Result<Catalog, String> {
    let bad = || tr("Ungültiger Profilkatalog.", "Invalid profile catalog.").to_owned();
    if raw.len() > MAX_BYTES {
        return Err(bad());
    }
    let catalog: Catalog = serde_json::from_str(raw).map_err(|_| bad())?;
    if catalog.version != 1 || catalog.revision == 0 || !(1..=128).contains(&catalog.profiles.len())
    {
        return Err(bad());
    }
    let mut ids = BTreeSet::new();
    for p in &catalog.profiles {
        if !p.details.as_ref().is_some_and(GameDetails::valid)
            || p.section != "game"
            || !p.title.valid(60)
            || !p.summary.valid(350)
            || !(1..=64).contains(&p.id.len())
            || !p
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || !ids.insert(&p.id)
            || !(1..=48).contains(&p.bindings.len())
            || p.bindings
                .iter()
                .any(|b| !b.action.valid(90) || b.outputs.len() != 1 || !allowed(&b.outputs[0]))
        {
            return Err(bad());
        }
        if let Some(mouse) = &p.mouse {
            let prefix = format!("stick.{}.", mouse.side);
            if !mouse.action.valid(90)
                || !(50..=5000).contains(&mouse.speed)
                || !(0.5..=4.0).contains(&mouse.curve)
                || mouse.accel_ms > 1500
                || p.bindings.iter().any(|b| {
                    b.control.starts_with(&prefix)
                        || mouse.precision_button.as_ref() == Some(&b.control)
                })
            {
                return Err(bad());
            }
        }
        p.mapping(&p.title.de).map_err(|_| bad())?;
    }
    Ok(catalog)
}

fn builtins() -> Result<Vec<Template>, String> {
    let mut templates: Vec<Template> = serde_json::from_str(CATALOG).map_err(|_| invalid())?;
    templates.extend(
        parse_catalog(EMBEDDED)?
            .profiles
            .into_iter()
            .filter(|p| p.featured),
    );
    Ok(templates)
}

fn invalid() -> String {
    tr("Ungültige Profilvorlage", "Invalid profile template").into()
}

pub fn build(id: &str, name: &str) -> Result<Mapping, String> {
    builtins()?
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(invalid)?
        .mapping(name)
}

impl Template {
    pub fn mapping(&self, name: &str) -> Result<Mapping, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 60 || name.chars().any(char::is_control) {
            return Err(tr(
                "Wähle einen Profilnamen mit 1 bis 60 Zeichen.",
                "Choose a profile name with 1 to 60 characters.",
            )
            .into());
        }
        let mut m = Mapping {
            name: name.into(),
            ..Mapping::default()
        };
        if let Some(mouse) = &self.mouse {
            let index = match mouse.side.as_str() {
                "left" => 0,
                "right" => 1,
                _ => return Err(invalid()),
            };
            let precision = match &mouse.precision_button {
                None => None,
                Some(id) => match parse_control(id) {
                    Some(Control::Button(b)) => Some(b),
                    _ => return Err(invalid()),
                },
            };
            m.sticks[index].mouse = Some(StickMouse {
                speed: mouse.speed,
                accel_ms: mouse.accel_ms,
                precision,
                ..StickMouse::default()
            });
            m.sticks[index].curve = Curve::Power(mouse.curve);
            m.sticks[index].inner_deadzone = 0.15;
        }
        let mut used = BTreeSet::new();
        for assignment in &self.bindings {
            let c = parse_control(&assignment.control).ok_or_else(invalid)?;
            if !used.insert(c) || assignment.outputs.is_empty() {
                return Err(invalid());
            }
            let outputs = assignment
                .outputs
                .iter()
                .map(|id| parse_output(id).ok_or_else(invalid))
                .collect::<Result<Vec<_>, _>>()?;
            m.add(Binding::new(c, outputs));
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use yp_engine::Engine;
    use yp_formats::native::{from_toml, to_toml};
    use yp_model::{input::GamepadState, mapping::Side, output::OutputEvent};

    #[test]
    fn catalog_has_unique_ids_and_persists_every_assignment() {
        let mut ids = BTreeSet::new();
        let catalog = builtins().unwrap();
        for t in catalog {
            assert!(ids.insert(t.id.clone()));
            let mut m = build(&t.id, "  Profil 🎮  ").unwrap();
            assert_eq!(m.name, "Profil 🎮");
            assert_eq!(m.bindings.len(), t.bindings.len());
            assert!(!m.bindings.is_empty());
            let (back, warnings) = from_toml(&to_toml(&m)).unwrap();
            assert!(warnings.is_empty(), "{warnings:?}");
            m.bindings.sort_by_key(|b| b.control);
            assert_eq!(back, m, "{}", t.id);
            for b in &m.bindings {
                if let Control::Stick(side, _) = b.control {
                    assert!(m.sticks[usize::from(side == Side::Right)].mouse.is_none());
                }
            }
        }
        assert!(ids.len() >= 10);
        assert!(ids.contains("desktop"));
    }

    #[test]
    fn invalid_requests_do_not_fall_back_to_blank_profiles() {
        assert!(build("../desktop", "A").is_err());
        assert!(build("desktop", "  ").is_err());
        assert!(build("fps", &"A".repeat(61)).is_err());
        assert!(build("media", "A\nB").is_err());
    }

    #[test]
    fn desktop_template_is_complete() {
        let m = build("desktop", "Desktop").unwrap();
        assert_eq!(m.bindings.len(), 19);
        let mouse = m.sticks[0].mouse.unwrap();
        assert_eq!(mouse.speed, 1400);
        assert_eq!(
            mouse.precision,
            Some(yp_model::input::Button::RightShoulder)
        );
    }

    #[test]
    fn game_profile_moves_jumps_aims_and_releases() {
        let mut engine = Engine::new(build("minecraft-java", "Bauen").unwrap());
        let tick = Duration::from_millis(16);
        let mut state = GamepadState::default();
        state.buttons.set(yp_model::input::Button::South, true);
        state.left_stick.y = 1.0;
        state.right_stick.x = 1.0;
        state.right_trigger = 1.0;
        let events = engine.tick(&state, tick);
        assert!(
            events
                .iter()
                .any(|e| matches!(e,OutputEvent::MouseMove{dx,..} if *dx>0))
        );
        assert!(events.contains(&OutputEvent::MouseDown(
            yp_model::mapping::MouseButton::Left
        )));
        let released = engine.tick(&GamepadState::default(), tick);
        assert!(released.contains(&OutputEvent::MouseUp(yp_model::mapping::MouseButton::Left)));
        for output in ["key:Space", "key:KeyW"] {
            let Some(yp_model::mapping::Output::Key(key)) = parse_output(output) else {
                panic!()
            };
            assert!(events.contains(&OutputEvent::KeyDown(key)));
            assert!(released.contains(&OutputEvent::KeyUp(key)));
        }
    }
}
