use super::{
    AxisSource, Container, Controller, ControllerImage, DPadAccess, Document, IMAGE_HEIGHT,
    IMAGE_WIDTH, StickAxisAccess, Target, TargetKind, TriggerAccess,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use yp_model::i18n::tr;

const MAX_SOURCE: usize = 256 * 1024;
const MAX_X: i32 = IMAGE_WIDTH as i32 - 30;
const MAX_Y: i32 = IMAGE_HEIGHT as i32 - 30;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Layout {
    pub points: BTreeMap<String, Point>,
    pub pixels: Option<Vec<u32>>,
    pub source: String,
}

#[derive(Serialize)]
pub struct LayoutImport {
    pub layout: Layout,
    pub warnings: usize,
}

fn invalid() -> String {
    tr("Ungültiges Controller-Layout", "Invalid controller layout").into()
}

fn template() -> Controller {
    let axis = |axis| {
        Some(StickAxisAccess {
            axis,
            inverted: false,
        })
    };
    let trigger = |negative| {
        Some(TriggerAccess {
            axis: AxisSource::Z,
            negative,
            full: false,
        })
    };
    Controller {
        dpad_access: [Some(DPadAccess::Pov); 4],
        stick_access: [
            [axis(AxisSource::X), axis(AxisSource::Y)],
            [axis(AxisSource::Rx), axis(AxisSource::Ry)],
        ],
        trigger_access: [trigger(false), trigger(true)],
        ..Controller::default()
    }
}

fn name(c: &mut Controller, t: Target) -> &mut Option<String> {
    match t.kind() {
        TargetKind::Button(n) => &mut c.button_names[usize::from(n) - 1],
        TargetKind::DPad(_) => &mut c.dpad_direction_names[t.index() - 32],
        TargetKind::Stick(_, _) => &mut c.stick_direction_names[t.index() % 8],
        TargetKind::Trigger(_) => &mut c.trigger_names[t.index() - 56],
    }
}

impl Layout {
    pub fn import(bytes: &[u8]) -> Result<LayoutImport, String> {
        if bytes.len() > 3 * 1024 * 1024 {
            return Err(invalid());
        }
        let (mut c, errors) = Controller::from_bytes(bytes).map_err(|_| invalid())?;
        let mut warnings = errors.len();
        let mut points = BTreeMap::new();
        for t in Target::all().filter(|t| t.has_location()) {
            if let Some((x, y)) = c.locations[t.index()].take() {
                let point = Point {
                    x: x.clamp(0, MAX_X),
                    y: y.clamp(0, MAX_Y),
                    name: name(&mut c, t).clone().unwrap_or_default(),
                };
                warnings += usize::from((x, y) != (point.x, point.y));
                points.insert(t.to_string(), point);
            }
        }
        let pixels = c.image.take().map(|img| {
            (0..IMAGE_HEIGHT)
                .flat_map(|y| img.row(y).iter().copied())
                .collect()
        });
        c.container = Container::File;
        let layout = Self {
            points,
            pixels,
            source: c.to_document().to_text(),
        };
        layout.validate()?;
        Ok(LayoutImport { layout, warnings })
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.points.len() > 48
            || self.source.len() > MAX_SOURCE
            || self.pixels.as_ref().is_some_and(|p| {
                p.len() != IMAGE_WIDTH * IMAGE_HEIGHT || p.iter().any(|&v| v > 0xFF_FFFF)
            })
        {
            return Err(invalid());
        }
        for (id, p) in &self.points {
            if (!matches!(id.as_str(), "Gyro" | "Touchpad")
                && !Target::from_name(id).is_some_and(Target::has_location))
                || !(0..=MAX_X).contains(&p.x)
                || !(0..=MAX_Y).contains(&p.y)
                || p.name.chars().any(char::is_control)
                || p.name.len() > 512
            {
                return Err(invalid());
            }
        }
        Ok(())
    }

    pub fn export(&self) -> Result<Vec<u8>, String> {
        self.validate()?;
        let mut c = if self.source.is_empty() {
            template()
        } else {
            Controller::from_document(&Document::parse(&self.source))
                .map_err(|_| invalid())?
                .0
        };
        c.container = Container::File;
        c.locations.fill(None);
        for (id, p) in &self.points {
            if let Some(t) = Target::from_name(id) {
                c.locations[t.index()] = Some((p.x, p.y));
                *name(&mut c, t) = (!p.name.is_empty()).then(|| p.name.clone());
            }
        }
        c.image = self.pixels.as_ref().map(|pixels| {
            let mut img = ControllerImage::default();
            for (i, &v) in pixels.iter().enumerate() {
                img.set_pixel(i % IMAGE_WIDTH, i / IMAGE_WIDTH, v);
            }
            img
        });
        Ok(c.to_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_roundtrip_preserves_access_image_names_and_extra_buttons() {
        let bytes = include_bytes!("../../tests/data/ble_xinput.xpaddercontroller");
        let mut imported = Layout::import(bytes).unwrap();
        assert_eq!(imported.warnings, 0);
        assert_eq!(imported.layout.export().unwrap(), bytes);
        let layout = &mut imported.layout;
        layout.points.insert(
            "Button32".into(),
            Point {
                name: "Ω".into(),
                x: 482,
                y: 226,
            },
        );
        layout.pixels = Some(vec![super::super::TRANSPARENT; IMAGE_WIDTH * IMAGE_HEIGHT]);
        layout.pixels.as_mut().unwrap()[77] = 0xFA2121;
        let (controller, errors) = Controller::from_bytes(&layout.export().unwrap()).unwrap();
        assert!(errors.is_empty());
        assert_eq!(controller.button_names[31].as_deref(), Some("Ω"));
        assert_eq!(controller.locations[31], Some((482, 226)));
        assert_eq!(controller.image.unwrap().pixel(77, 0), 0xFA2121);
        assert_eq!(controller.dpad_access[0], Some(DPadAccess::Pov));
    }

    #[test]
    fn layout_rejects_malformed_input_and_reports_adjustments() {
        assert!(Layout::import(b"DataType=Profile").is_err());
        let imported =
            Layout::import(b"DataType=Controller\nButton1Location=999,0\nImageLine1=zz").unwrap();
        assert_eq!(imported.warnings, 2);
        let mut layout = imported.layout;
        assert_eq!(layout.points["Button1"].x, 482);
        layout.pixels = Some(vec![42]);
        assert!(layout.export().is_err());
        layout.pixels = None;
        layout.points.get_mut("Button1").unwrap().name = "A\nButton2Location=1,2".into();
        assert!(layout.export().is_err());
    }
}
