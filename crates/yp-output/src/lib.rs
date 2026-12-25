#![deny(unsafe_op_in_unsafe_fn)]

use std::collections::BTreeSet;

use yp_model::mapping::{KeyCode, MouseButton};
use yp_model::output::OutputEvent;

#[cfg(windows)]
mod sys;

pub const EXTRA_INFO_MARKER: usize = 0x5950_4144;
pub const WHEEL_DELTA: i32 = 120;

pub mod flags {
    pub const KEY_EXTENDED: u32 = 0x0001;
    pub const KEY_UP: u32 = 0x0002;
    pub const KEY_UNICODE: u32 = 0x0004;
    pub const KEY_SCANCODE: u32 = 0x0008;
    pub const MOUSE_MOVE: u32 = 0x0001;
    pub const LEFT_DOWN: u32 = 0x0002;
    pub const LEFT_UP: u32 = 0x0004;
    pub const RIGHT_DOWN: u32 = 0x0008;
    pub const RIGHT_UP: u32 = 0x0010;
    pub const MIDDLE_DOWN: u32 = 0x0020;
    pub const MIDDLE_UP: u32 = 0x0040;
    pub const X_DOWN: u32 = 0x0080;
    pub const X_UP: u32 = 0x0100;
    pub const WHEEL: u32 = 0x0800;
    pub const HWHEEL: u32 = 0x1000;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RawInput {
    Key {
        scancode: u16,
        flags: u32,
    },
    Mouse {
        dx: i32,
        dy: i32,
        data: i32,
        flags: u32,
    },
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum OutputError {
    #[error("SendInput accepted only {sent} of {total} inputs (possibly blocked by UIPI)")]
    Partial { sent: usize, total: usize },
    #[error("Output is unavailable on this system")]
    Unavailable,
    #[error("Could not position the mouse pointer")]
    Cursor,
}

pub fn to_raw(event: OutputEvent) -> Vec<RawInput> {
    use flags::*;
    let key = |k: KeyCode, up: bool| RawInput::Key {
        scancode: k.scancode,
        flags: KEY_SCANCODE
            | if k.extended { KEY_EXTENDED } else { 0 }
            | if up { KEY_UP } else { 0 },
    };
    let button = |b: MouseButton, up: bool| {
        let (down_flag, up_flag, data) = match b {
            MouseButton::Left => (LEFT_DOWN, LEFT_UP, 0),
            MouseButton::Right => (RIGHT_DOWN, RIGHT_UP, 0),
            MouseButton::Middle => (MIDDLE_DOWN, MIDDLE_UP, 0),
            MouseButton::X1 => (X_DOWN, X_UP, 1),
            MouseButton::X2 => (X_DOWN, X_UP, 2),
        };
        RawInput::Mouse {
            dx: 0,
            dy: 0,
            data,
            flags: if up { up_flag } else { down_flag },
        }
    };
    match event {
        OutputEvent::KeyDown(k) => vec![key(k, false)],
        OutputEvent::KeyUp(k) => vec![key(k, true)],
        OutputEvent::MouseDown(b) => vec![button(b, false)],
        OutputEvent::MouseUp(b) => vec![button(b, true)],
        OutputEvent::MouseMove { dx, dy } => vec![RawInput::Mouse {
            dx,
            dy,
            data: 0,
            flags: MOUSE_MOVE,
        }],
        OutputEvent::Wheel {
            vertical,
            horizontal,
        } => {
            let mut v = Vec::new();
            if vertical != 0 {
                v.push(RawInput::Mouse {
                    dx: 0,
                    dy: 0,
                    data: vertical,
                    flags: WHEEL,
                });
            }
            if horizontal != 0 {
                v.push(RawInput::Mouse {
                    dx: 0,
                    dy: 0,
                    data: horizontal,
                    flags: HWHEEL,
                });
            }
            v
        }
        OutputEvent::MouseSpring { .. } => Vec::new(),
    }
}

pub fn text_raw(text: &str) -> Vec<RawInput> {
    text.encode_utf16()
        .flat_map(|unit| {
            [false, true].map(|up| RawInput::Key {
                scancode: unit,
                flags: flags::KEY_UNICODE | if up { flags::KEY_UP } else { 0 },
            })
        })
        .collect()
}

pub fn send_text(text: &str) -> Result<(), OutputError> {
    SendInputSink::new().send_text(text)
}

pub fn tap(key: KeyCode, modifiers: &[KeyCode]) -> Result<(), OutputError> {
    SendInputSink::new().tap(key, modifiers)
}

pub trait OutputSink {
    fn send(&mut self, events: &[OutputEvent]) -> Result<(), OutputError>;
}

#[derive(Debug, Default)]
pub struct HeldState {
    keys: BTreeSet<KeyCode>,
    mouse: BTreeSet<MouseButton>,
}

impl HeldState {
    fn track(&mut self, event: OutputEvent) {
        match event {
            OutputEvent::KeyDown(k) => {
                self.keys.insert(k);
            }
            OutputEvent::KeyUp(k) => {
                self.keys.remove(&k);
            }
            OutputEvent::MouseDown(b) => {
                self.mouse.insert(b);
            }
            OutputEvent::MouseUp(b) => {
                self.mouse.remove(&b);
            }
            OutputEvent::MouseMove { .. }
            | OutputEvent::Wheel { .. }
            | OutputEvent::MouseSpring { .. } => {}
        }
    }

    pub fn release_events(&self) -> Vec<OutputEvent> {
        self.keys
            .iter()
            .map(|k| OutputEvent::KeyUp(*k))
            .chain(self.mouse.iter().map(|b| OutputEvent::MouseUp(*b)))
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty() && self.mouse.is_empty()
    }
}

impl RawInput {
    fn release(self) -> Option<Self> {
        use flags::*;
        match self {
            Self::Key { scancode, flags } => Some(Self::Key {
                scancode,
                flags: flags | KEY_UP,
            }),
            Self::Mouse { data, flags, .. } => Some(Self::Mouse {
                dx: 0,
                dy: 0,
                data,
                flags: match flags {
                    LEFT_DOWN | LEFT_UP => LEFT_UP,
                    RIGHT_DOWN | RIGHT_UP => RIGHT_UP,
                    MIDDLE_DOWN | MIDDLE_UP => MIDDLE_UP,
                    X_DOWN | X_UP => X_UP,
                    _ => return None,
                },
            }),
        }
    }
}

type Sender = dyn FnMut(&[RawInput]) -> Result<(), OutputError> + Send;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delivery {
    pub submitted: usize,
    pub accepted: usize,
    pub cursor_attempts: usize,
    pub cursor_moves: usize,
}

pub struct SendInputSink {
    sender: Box<Sender>,
    delivery: Delivery,
    held: BTreeSet<RawInput>,
    pending: BTreeSet<RawInput>,
}

impl Default for SendInputSink {
    fn default() -> Self {
        Self::with_sender(send_raw)
    }
}

impl SendInputSink {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_sender(
        sender: impl FnMut(&[RawInput]) -> Result<(), OutputError> + Send + 'static,
    ) -> Self {
        Self {
            sender: Box::new(sender),
            delivery: Delivery::default(),
            held: BTreeSet::new(),
            pending: BTreeSet::new(),
        }
    }

    pub fn take_delivery(&mut self) -> Delivery {
        std::mem::take(&mut self.delivery)
    }

    fn submit(&mut self, raw: &[RawInput]) -> Result<(), OutputError> {
        if raw.is_empty() {
            return Ok(());
        }
        let result = (self.sender)(raw);
        let sent = match result {
            Ok(()) => raw.len(),
            Err(OutputError::Partial { sent, .. }) => sent.min(raw.len()),
            Err(_) => 0,
        };
        self.delivery.submitted += raw.len();
        self.delivery.accepted += sent;
        for (index, event) in raw.iter().enumerate() {
            let Some(up) = event.release() else { continue };
            if index < sent {
                if *event == up {
                    self.held.remove(&up);
                    self.pending.remove(&up);
                } else {
                    self.held.insert(up);
                }
            } else if *event == up && self.held.contains(&up) {
                self.pending.insert(up);
            }
        }
        result
    }

    fn dispatch(&mut self, mut raw: Vec<RawInput>) -> Result<(), OutputError> {
        if raw.is_empty() {
            return self.retry_pending();
        }
        if raw.iter().any(|e| e.release() == Some(*e)) {
            let mut expected = self.held.clone();
            for up in &self.pending {
                expected.remove(up);
            }
            raw.retain(|event| match event.release() {
                Some(up) if *event == up => expected.remove(&up),
                Some(up) => {
                    expected.insert(up);
                    true
                }
                None => true,
            });
        }
        if !self.pending.is_empty() {
            raw.splice(0..0, self.pending.iter().copied());
        }
        self.submit(&raw)
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), OutputError> {
        self.dispatch(text_raw(text))
    }

    pub fn tap(&mut self, key: KeyCode, modifiers: &[KeyCode]) -> Result<(), OutputError> {
        let mut events: Vec<OutputEvent> =
            modifiers.iter().map(|m| OutputEvent::KeyDown(*m)).collect();
        events.push(OutputEvent::KeyDown(key));
        events.push(OutputEvent::KeyUp(key));
        events.extend(modifiers.iter().rev().map(|m| OutputEvent::KeyUp(*m)));
        self.send(&events)
    }

    pub fn retry_pending(&mut self) -> Result<(), OutputError> {
        let releases: Vec<_> = self.pending.iter().copied().collect();
        self.submit(&releases)
    }

    pub fn release_all(&mut self) -> Result<(), OutputError> {
        let releases: Vec<_> = self.held.iter().copied().collect();
        self.submit(&releases)
    }
}

impl OutputSink for SendInputSink {
    fn send(&mut self, events: &[OutputEvent]) -> Result<(), OutputError> {
        let raw = events.iter().flat_map(|e| to_raw(*e)).collect();
        self.dispatch(raw)?;
        for e in events {
            if let OutputEvent::MouseSpring { x, y, window } = *e {
                self.delivery.cursor_attempts += 1;
                spring(x, y, window)?;
                self.delivery.cursor_moves += 1;
            }
        }
        Ok(())
    }
}

impl Drop for SendInputSink {
    fn drop(&mut self) {
        let _ = self.release_all();
    }
}

#[cfg(windows)]
fn send_raw(raw: &[RawInput]) -> Result<(), OutputError> {
    let sent = sys::send(raw);
    if sent == raw.len() {
        Ok(())
    } else {
        Err(OutputError::Partial {
            sent,
            total: raw.len(),
        })
    }
}

#[cfg(not(windows))]
fn send_raw(_raw: &[RawInput]) -> Result<(), OutputError> {
    Err(OutputError::Unavailable)
}

pub fn spring_point(area: (i32, i32, i32, i32), x: i16, y: i16) -> (i32, i32) {
    let (left, top, right, bottom) = area;
    let half = ((right - left).min(bottom - top) / 2).max(0) as f32;
    let unit = half / yp_model::mapping::SPRING_UNITS;
    (
        (left + right) / 2 + (f32::from(x) * unit).round() as i32,
        (top + bottom) / 2 + (f32::from(y) * unit).round() as i32,
    )
}

#[cfg(windows)]
fn spring(x: i16, y: i16, window: bool) -> Result<(), OutputError> {
    let area = sys::spring_area(window).ok_or(OutputError::Cursor)?;
    let (px, py) = spring_point(area, x, y);
    if sys::set_cursor(px, py) {
        Ok(())
    } else {
        Err(OutputError::Cursor)
    }
}

#[cfg(not(windows))]
fn spring(_x: i16, _y: i16, _window: bool) -> Result<(), OutputError> {
    Err(OutputError::Unavailable)
}

#[derive(Debug, Default)]
pub struct RecordingSink {
    pub events: Vec<OutputEvent>,
    held: HeldState,
}

impl RecordingSink {
    pub fn held(&self) -> &HeldState {
        &self.held
    }
}

impl OutputSink for RecordingSink {
    fn send(&mut self, events: &[OutputEvent]) -> Result<(), OutputError> {
        for e in events {
            self.held.track(*e);
        }
        self.events.extend_from_slice(events);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_point_uses_the_smaller_side() {
        let area = (0, 0, 1920, 1080);
        assert_eq!(spring_point(area, 0, 0), (960, 540));
        assert_eq!(spring_point(area, 1000, -1000), (1500, 0));
        assert_eq!(spring_point((-1920, 0, 0, 1080), -500, 500), (-1230, 810));
    }

    #[test]
    fn text_becomes_unicode_pairs() {
        let raw = text_raw("Ä😀");
        assert_eq!(raw.len(), 6);
        assert_eq!(
            raw[0],
            RawInput::Key {
                scancode: 0xC4,
                flags: flags::KEY_UNICODE
            }
        );
        assert_eq!(
            raw[1],
            RawInput::Key {
                scancode: 0xC4,
                flags: flags::KEY_UNICODE | flags::KEY_UP
            }
        );
        assert_eq!(
            raw[2],
            RawInput::Key {
                scancode: 0xD83D,
                flags: flags::KEY_UNICODE
            }
        );
    }

    const SPACE: KeyCode = KeyCode {
        scancode: 0x39,
        extended: false,
    };
    const ARROW_UP: KeyCode = KeyCode {
        scancode: 0x48,
        extended: true,
    };

    #[test]
    fn key_flags() {
        assert_eq!(
            to_raw(OutputEvent::KeyDown(SPACE)),
            vec![RawInput::Key {
                scancode: 0x39,
                flags: flags::KEY_SCANCODE
            }]
        );
        assert_eq!(
            to_raw(OutputEvent::KeyUp(ARROW_UP)),
            vec![RawInput::Key {
                scancode: 0x48,
                flags: 0x0B
            }]
        );
    }

    #[test]
    fn mouse_flags() {
        assert_eq!(
            to_raw(OutputEvent::MouseDown(MouseButton::X2)),
            vec![RawInput::Mouse {
                dx: 0,
                dy: 0,
                data: 2,
                flags: flags::X_DOWN
            }]
        );
        assert_eq!(
            to_raw(OutputEvent::Wheel {
                vertical: -WHEEL_DELTA,
                horizontal: WHEEL_DELTA
            }),
            vec![
                RawInput::Mouse {
                    dx: 0,
                    dy: 0,
                    data: -120,
                    flags: flags::WHEEL
                },
                RawInput::Mouse {
                    dx: 0,
                    dy: 0,
                    data: 120,
                    flags: flags::HWHEEL
                },
            ]
        );
        assert!(
            to_raw(OutputEvent::Wheel {
                vertical: 0,
                horizontal: 0
            })
            .is_empty()
        );
    }

    fn fake_sender(
        counts: &'static [usize],
    ) -> (SendInputSink, std::sync::mpsc::Receiver<Vec<RawInput>>) {
        let (sent, received) = std::sync::mpsc::channel();
        let mut counts = counts.iter().copied();
        let sink = SendInputSink::with_sender(move |raw| {
            sent.send(raw.to_vec()).unwrap();
            let total = raw.len();
            match counts.next() {
                Some(sent) if sent < total => Err(OutputError::Partial { sent, total }),
                _ => Ok(()),
            }
        });
        (sink, received)
    }

    #[test]
    fn delivery_counts_only_submitted_raw_events_including_retries() {
        let (mut sink, _calls) = fake_sender(&[1, 1]);
        assert!(sink.tap(SPACE, &[]).is_err());
        assert_eq!(
            sink.take_delivery(),
            Delivery {
                submitted: 2,
                accepted: 1,
                ..Delivery::default()
            }
        );
        sink.retry_pending().unwrap();
        sink.send(&[OutputEvent::KeyUp(SPACE)]).unwrap();
        assert_eq!(
            sink.take_delivery(),
            Delivery {
                submitted: 1,
                accepted: 1,
                ..Delivery::default()
            }
        );
        assert_eq!(sink.take_delivery(), Delivery::default());
    }

    #[test]
    fn a_partial_tap_retries_only_the_unconfirmed_key_up() {
        let (mut sink, calls) = fake_sender(&[1, 0, 1]);
        assert_eq!(
            sink.tap(ARROW_UP, &[]),
            Err(OutputError::Partial { sent: 1, total: 2 })
        );
        let sent = calls.try_recv().unwrap();
        let up = to_raw(OutputEvent::KeyUp(ARROW_UP));
        assert_eq!(sent[1..], up);
        assert!(sink.send(&[]).is_err());
        assert_eq!(calls.try_recv().unwrap(), up);
        sink.release_all().unwrap();
        assert_eq!(calls.try_recv().unwrap(), up);
        sink.release_all().unwrap();
        assert!(calls.try_recv().is_err());
    }

    #[test]
    fn counts_raw_wheel_axes_and_skips_unconfirmed_presses() {
        let (mut sink, calls) = fake_sender(&[3]);
        let click = MouseButton::X2;
        let result = sink.send(&[
            OutputEvent::Wheel {
                vertical: 120,
                horizontal: 120,
            },
            OutputEvent::MouseDown(click),
            OutputEvent::MouseUp(click),
            OutputEvent::KeyDown(SPACE),
        ]);
        assert_eq!(result, Err(OutputError::Partial { sent: 3, total: 5 }));
        calls.try_recv().unwrap();
        sink.send(&[OutputEvent::KeyUp(SPACE)]).unwrap();
        assert_eq!(
            calls.try_recv().unwrap(),
            to_raw(OutputEvent::MouseUp(click))
        );
        sink.release_all().unwrap();
        assert!(calls.try_recv().is_err());
    }

    #[test]
    fn a_failed_release_does_not_cancel_unrelated_holds() {
        let (mut sink, calls) = fake_sender(&[2, 0]);
        sink.send(&[OutputEvent::KeyDown(SPACE), OutputEvent::KeyDown(ARROW_UP)])
            .unwrap();
        assert!(sink.send(&[OutputEvent::KeyUp(SPACE)]).is_err());
        sink.retry_pending().unwrap();
        sink.release_all().unwrap();
        let batches: Vec<_> = calls.try_iter().collect();
        assert_eq!(batches.len(), 4);
        assert_eq!(batches[2], to_raw(OutputEvent::KeyUp(SPACE)));
        assert_eq!(batches[3], to_raw(OutputEvent::KeyUp(ARROW_UP)));
    }

    #[test]
    fn partial_unicode_and_modifier_batches_release_only_accepted_units() {
        let (mut sink, calls) = fake_sender(&[3, 1, 1]);
        assert!(sink.send_text("😀").is_err());
        let unicode = calls.try_recv().unwrap();
        sink.retry_pending().unwrap();
        assert_eq!(calls.try_recv().unwrap(), unicode[3..]);
        assert!(sink.tap(SPACE, &[ARROW_UP]).is_err());
        calls.try_recv().unwrap();
        sink.retry_pending().unwrap();
        assert_eq!(
            calls.try_recv().unwrap(),
            to_raw(OutputEvent::KeyUp(ARROW_UP))
        );
        sink.release_all().unwrap();
        assert!(calls.try_recv().is_err());
    }

    #[test]
    fn held_state_releases_everything() {
        let mut sink = RecordingSink::default();
        sink.send(&[
            OutputEvent::KeyDown(SPACE),
            OutputEvent::KeyDown(ARROW_UP),
            OutputEvent::MouseDown(MouseButton::Left),
            OutputEvent::KeyUp(SPACE),
        ])
        .unwrap();
        assert_eq!(
            sink.held().release_events(),
            vec![
                OutputEvent::KeyUp(ARROW_UP),
                OutputEvent::MouseUp(MouseButton::Left)
            ]
        );
    }
}
