use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use yp_model::i18n::tr;
use yp_model::ids::{control_id, output_id, parse_control, parse_output};
use yp_model::input::Button;
use yp_model::mapping::{Action, Control, Output, Side};
use yp_model::radial::{RadialMenu, Sector};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct MenuConfig {
    pub name: String,
    pub activation: String,
    pub stick: String,
    pub sectors: Vec<SectorConfig>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct SectorConfig {
    pub label: String,
    pub outputs: Vec<String>,
}

impl From<&RadialMenu> for MenuConfig {
    fn from(menu: &RadialMenu) -> Self {
        Self {
            name: menu.name.clone(),
            activation: control_id(Control::Button(menu.activation)),
            stick: match menu.stick {
                Side::Left => "left",
                Side::Right => "right",
            }
            .into(),
            sectors: menu
                .sectors
                .iter()
                .map(|s| SectorConfig {
                    label: s.label.clone(),
                    outputs: s.outputs.iter().copied().map(output_id).collect(),
                })
                .collect(),
        }
    }
}

fn sector(s: SectorConfig, macros: usize) -> Result<Sector, String> {
    let invalid = || tr("Ungültige Sektor-Aktion", "Invalid sector action").to_owned();
    if s.label.chars().count() > 32 || s.outputs.len() > 8 {
        return Err(invalid());
    }
    let mut outputs = Vec::new();
    for id in &s.outputs {
        let output = parse_output(id).ok_or_else(invalid)?;
        match output {
            Output::Key(_) | Output::Mouse(_) | Output::Wheel(_) => {}
            Output::Macro(i) if usize::from(i) < macros && s.outputs.len() == 1 => {}
            Output::Action(Action::Keyboard) if s.outputs.len() == 1 => {}
            _ => return Err(invalid()),
        }
        if outputs.contains(&output) {
            return Err(invalid());
        }
        outputs.push(output);
    }
    Ok(Sector {
        label: s.label.trim().into(),
        outputs,
    })
}

pub fn parse(menus: Vec<MenuConfig>, macros: usize) -> Result<Vec<RadialMenu>, String> {
    let mut used = BTreeSet::new();
    menus
        .into_iter()
        .map(|menu| {
            let Some(Control::Button(activation)) = parse_control(&menu.activation) else {
                return Err(tr("Ungültige Menütaste", "Invalid menu button").into());
            };
            if matches!(activation, Button::East | Button::Guide) || !used.insert(activation) {
                return Err(tr(
                    "Diese Menütaste ist reserviert oder bereits vergeben.",
                    "This menu button is reserved or already in use.",
                )
                .into());
            }
            let stick = match menu.stick.as_str() {
                "left" => Side::Left,
                "right" => Side::Right,
                _ => return Err(tr("Ungültige Stick-Auswahl", "Invalid stick selection").into()),
            };
            if menu.name.trim().is_empty()
                || menu.name.chars().count() > 40
                || !(2..=12).contains(&menu.sectors.len())
            {
                return Err(tr(
                    "Ein Radialmenü braucht einen Namen und 2 bis 12 Sektoren.",
                    "A radial menu needs a name and 2 to 12 sectors.",
                )
                .into());
            }
            Ok(RadialMenu {
                name: menu.name.trim().into(),
                activation,
                stick,
                sectors: menu
                    .sectors
                    .into_iter()
                    .map(|s| sector(s, macros))
                    .collect::<Result<_, _>>()?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::{from_toml, to_toml};
    use yp_model::mapping::{Macro, Mapping};

    fn menu() -> MenuConfig {
        MenuConfig {
            name: "Werkzeuge".into(),
            activation: "button.left_shoulder".into(),
            stick: "right".into(),
            sectors: vec![
                SectorConfig {
                    label: "Kopieren".into(),
                    outputs: vec!["key:ControlLeft".into(), "key:KeyC".into()],
                },
                SectorConfig {
                    label: "Makro".into(),
                    outputs: vec!["macro:1".into()],
                },
            ],
        }
    }

    #[test]
    fn profile_roundtrip_and_macro_deletion_preserve_sector_positions() {
        let mut m = Mapping {
            radial: parse(vec![menu()], 2).unwrap(),
            macros: vec![
                Macro {
                    name: "a".into(),
                    ..Macro::default()
                },
                Macro {
                    name: "b".into(),
                    ..Macro::default()
                },
            ],
            ..Mapping::default()
        };
        assert_eq!(from_toml(&to_toml(&m)).unwrap().0, m);
        m.remove_macro(0);
        assert_eq!(m.radial[0].sectors[1].outputs, [Output::Macro(0)]);
        m.remove_macro(0);
        assert!(m.radial[0].sectors[1].outputs.is_empty());
        assert_eq!(m.radial[0].sectors.len(), 2);
    }

    #[test]
    fn rejects_missing_macros_duplicate_activation_and_reserved_cancel() {
        assert!(parse(vec![menu()], 1).is_err());
        assert!(parse(vec![menu(), menu()], 2).is_err());
        let mut m = menu();
        m.activation = "button.east".into();
        assert!(parse(vec![m], 2).is_err());
    }
}
