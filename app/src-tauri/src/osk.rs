use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{
    AppHandle, Emitter, LogicalPosition, Manager, Monitor, PhysicalPosition, WebviewUrl,
    WebviewWindowBuilder,
};
use yp_input::{Button, GamepadState};

use crate::Core;

pub const LABEL: &str = "osk";
const WIDTH: f64 = 940.0;
const HEIGHT: f64 = 360.0;
const EDGE: f64 = 24.0;
const TASKBAR: f64 = 72.0;

static LAST: Mutex<Option<PhysicalPosition<i32>>> = Mutex::new(None);
static TOP: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
fn foreground_center() -> Option<(f64, f64)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return None;
    }
    let mut r: RECT = unsafe { std::mem::zeroed() };
    if unsafe { GetWindowRect(hwnd, &mut r) } == 0 {
        return None;
    }
    Some((
        f64::from(r.left + r.right) / 2.0,
        f64::from(r.top + r.bottom) / 2.0,
    ))
}

#[cfg(not(windows))]
fn foreground_center() -> Option<(f64, f64)> {
    None
}

fn target_monitor(h: &AppHandle) -> Option<Monitor> {
    foreground_center()
        .and_then(|(x, y)| h.monitor_from_point(x, y).ok().flatten())
        .or_else(|| h.primary_monitor().ok().flatten())
}

fn docked(m: &Monitor) -> LogicalPosition<f64> {
    let scale = m.scale_factor();
    let size = m.size().to_logical::<f64>(scale);
    let pos = m.position().to_logical::<f64>(scale);
    let y = if TOP.load(Ordering::SeqCst) {
        pos.y + EDGE
    } else {
        pos.y + size.height - HEIGHT - TASKBAR
    };
    LogicalPosition::new(pos.x + (size.width - WIDTH) / 2.0, y)
}

fn place(m: &Monitor) -> LogicalPosition<f64> {
    let last = LAST.lock().ok().and_then(|l| *l);
    if let Some(p) = last {
        let (mp, ms) = (m.position(), m.size());
        let w = (WIDTH * m.scale_factor()) as i32;
        let h = (HEIGHT * m.scale_factor()) as i32;
        if p.x >= mp.x
            && p.y >= mp.y
            && p.x + w <= mp.x + ms.width as i32
            && p.y + h <= mp.y + ms.height as i32
        {
            return p.to_logical(m.scale_factor());
        }
    }
    docked(m)
}

pub fn dock(handle: &AppHandle) {
    TOP.fetch_xor(true, Ordering::SeqCst);
    if let Ok(mut l) = LAST.lock() {
        *l = None;
    }
    let h = handle.clone();
    let _ = handle.run_on_main_thread(move || {
        if let Some(w) = h.get_webview_window(LABEL)
            && let Ok(Some(m)) = w.current_monitor()
        {
            let _ = w.set_position(docked(&m));
        }
    });
}
const REPEAT_DELAY: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OskInput {
    pub kind: &'static str,
    pub dir: Option<&'static str>,
}

impl OskInput {
    fn act(kind: &'static str) -> Self {
        Self { kind, dir: None }
    }

    fn mv(dir: &'static str) -> Self {
        Self {
            kind: "move",
            dir: Some(dir),
        }
    }
}

pub fn is_open(handle: &AppHandle) -> bool {
    handle.get_webview_window(LABEL).is_some()
}

pub fn toggle(handle: &AppHandle) {
    if is_open(handle) {
        close(handle);
    } else {
        open(handle);
    }
}

pub fn open(handle: &AppHandle) {
    let h = handle.clone();
    let _ = handle.run_on_main_thread(move || {
        if let Some(w) = h.get_webview_window(LABEL) {
            let _ = w.show();
            return;
        }
        let mut builder =
            WebviewWindowBuilder::new(&h, LABEL, WebviewUrl::App("index.html#osk".into()))
                .title("yPadder – Bildschirmtastatur")
                .inner_size(WIDTH, HEIGHT)
                .resizable(false)
                .decorations(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .focused(false)
                .focusable(false);
        if let Some(m) = target_monitor(&h) {
            let p = place(&m);
            builder = builder.position(p.x, p.y);
        }
        if builder.build().is_ok() {
            h.state::<Core>().shared.set_osk(true);
        }
    });
}

pub fn close(handle: &AppHandle) {
    handle.state::<Core>().shared.set_osk(false);
    if let Some(w) = handle.get_webview_window(LABEL) {
        if let (Ok(p), Ok(mut last)) = (w.outer_position(), LAST.lock()) {
            *last = Some(p);
        }
        let _ = w.close();
    }
}

#[derive(Default)]
pub struct Nav {
    prev: Option<GamepadState>,
    dir: Option<&'static str>,
    next_repeat: Option<Instant>,
}

impl Nav {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn direction(s: &GamepadState) -> Option<&'static str> {
        let b = |x| s.buttons.is_pressed(x);
        let (x, y) = (s.left_stick.x, s.left_stick.y);
        if b(Button::DPadUp) || (y > 0.6 && y.abs() >= x.abs()) {
            Some("up")
        } else if b(Button::DPadDown) || (y < -0.6 && y.abs() >= x.abs()) {
            Some("down")
        } else if b(Button::DPadLeft) || x < -0.6 {
            Some("left")
        } else if b(Button::DPadRight) || x > 0.6 {
            Some("right")
        } else {
            None
        }
    }

    pub fn update(&mut self, s: &GamepadState, now: Instant, close: &[Button]) -> Vec<OskInput> {
        let mut out = Vec::new();
        let dir = Self::direction(s);
        if dir != self.dir {
            self.dir = dir;
            if let Some(d) = dir {
                out.push(OskInput::mv(d));
                self.next_repeat = Some(now + REPEAT_DELAY);
            } else {
                self.next_repeat = None;
            }
        } else if let (Some(d), Some(at)) = (dir, self.next_repeat)
            && now >= at
        {
            out.push(OskInput::mv(d));
            self.next_repeat = Some(now + REPEAT_EVERY);
        }
        let prev = self.prev.unwrap_or(*s);
        let pressed = |b: Button| s.buttons.is_pressed(b) && !prev.buttons.is_pressed(b);
        for (b, kind) in [
            (Button::South, "press"),
            (Button::East, "backspace"),
            (Button::West, "space"),
            (Button::North, "shift"),
            (Button::Start, "enter"),
            (Button::LeftShoulder, "left"),
            (Button::RightShoulder, "right"),
            (Button::LeftStick, "dock"),
        ] {
            if pressed(b) && !close.contains(&b) {
                out.push(OskInput::act(kind));
            }
        }
        if close.iter().any(|b| pressed(*b)) || pressed(Button::Back) {
            out.push(OskInput::act("close"));
        }
        self.prev = Some(*s);
        out
    }
}

pub fn emit(handle: &AppHandle, inputs: Vec<OskInput>) {
    for i in inputs {
        if i.kind == "close" {
            close(handle);
        } else if i.kind == "dock" {
            dock(handle);
        } else {
            let _ = handle.emit_to(LABEL, "osk-input", i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(buttons: &[Button], lx: f32, ly: f32) -> GamepadState {
        let mut s = GamepadState::default();
        for b in buttons {
            s.buttons.set(*b, true);
        }
        s.left_stick.x = lx;
        s.left_stick.y = ly;
        s
    }

    #[test]
    fn navigation_repeats_and_buttons_fire_on_press() {
        let mut nav = Nav::default();
        let t = Instant::now();
        assert!(nav.update(&state(&[], 0.0, 0.0), t, &[]).is_empty());
        assert_eq!(
            nav.update(&state(&[], 0.9, 0.0), t, &[]),
            vec![OskInput::mv("right")]
        );
        assert!(
            nav.update(&state(&[], 0.9, 0.0), t + Duration::from_millis(100), &[])
                .is_empty()
        );
        assert_eq!(
            nav.update(&state(&[], 0.9, 0.0), t + Duration::from_millis(400), &[]),
            vec![OskInput::mv("right")]
        );
        assert_eq!(
            nav.update(
                &state(&[Button::South], 0.0, 0.0),
                t + Duration::from_millis(500),
                &[]
            ),
            vec![OskInput::act("press")]
        );
        assert!(
            nav.update(
                &state(&[Button::South], 0.0, 0.0),
                t + Duration::from_millis(510),
                &[]
            )
            .is_empty()
        );
        assert_eq!(
            nav.update(
                &state(&[Button::Back], 0.0, 0.0),
                t + Duration::from_millis(520),
                &[]
            ),
            vec![OskInput::act("close")]
        );
        assert_eq!(
            nav.update(
                &state(&[Button::North], 0.0, 0.0),
                t + Duration::from_millis(530),
                &[Button::North]
            ),
            vec![OskInput::act("close")]
        );
        assert_eq!(
            nav.update(
                &state(&[Button::LeftStick], 0.0, 0.0),
                t + Duration::from_millis(540),
                &[]
            ),
            vec![OskInput::act("dock")]
        );
    }
}
