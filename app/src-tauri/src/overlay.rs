use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::radial::MenuView;
use crate::{Core, Settings, lock};

pub(crate) const LABEL: &str = "overlay";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Position {
    #[default]
    Off,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Default, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Frame {
    position: Position,
    profile: Option<String>,
    layer: u8,
    layer_name: Option<String>,
    menu: Option<MenuView>,
    revision: u64,
}

impl Frame {
    fn visible(&self) -> bool {
        self.menu.is_some() || (self.position != Position::Off && self.profile.is_some())
    }
}

#[derive(Default)]
struct Display {
    frame: Frame,
    rendered: Option<u64>,
    last_sync: Option<Instant>,
    queued: bool,
    ready: bool,
    shown: bool,
}

impl Display {
    fn change(&mut self, update: impl FnOnce(&mut Frame), now: Instant) -> bool {
        let previous = self.frame.clone();
        update(&mut self.frame);
        if self.frame != previous {
            self.frame.revision += 1;
            self.rendered = None;
        } else if !self.frame.visible()
            || self
                .last_sync
                .is_some_and(|t| now.duration_since(t) < Duration::from_millis(500))
        {
            return false;
        }
        if self.queued || (!self.frame.visible() && !self.shown && !previous.visible()) {
            return false;
        }
        self.queued = true;
        self.last_sync = Some(now);
        true
    }

    fn radial_ready(&self) -> bool {
        self.shown && self.frame.menu.is_some() && self.rendered == Some(self.frame.revision)
    }
}

#[derive(Default)]
pub(crate) struct State(Mutex<Display>);

pub(crate) fn configure(app: &AppHandle, settings: &Settings) {
    app.state::<Core>()
        .shared
        .set_layer_rumble(settings.layer_rumble);
    update(app, |frame| frame.position = settings.overlay_position);
}

pub(crate) fn status(app: &AppHandle, live: &crate::runtime::LivePayload) {
    update(app, |frame| {
        if live.enabled && !live.osk && !live.calibrating && frame.position != Position::Off {
            frame.profile.clone_from(&live.mapping_name);
            frame.layer = live.layer;
            frame.layer_name.clone_from(&live.layer_name);
        } else {
            frame.profile = None;
            frame.layer_name = None;
            frame.layer = 0;
        }
    });
}

pub(crate) fn radial(app: &AppHandle, menu: Option<MenuView>) {
    update(app, |frame| frame.menu = menu);
}

pub(crate) fn radial_ready(app: &AppHandle) -> bool {
    lock(&app.state::<State>().0).radial_ready()
}

fn update(app: &AppHandle, change: impl FnOnce(&mut Frame)) {
    let Some(state) = app.try_state::<State>() else {
        return;
    };
    if !lock(&state.0).change(change, Instant::now()) {
        return;
    }
    let handle = app.clone();
    if app
        .run_on_main_thread(move || {
            if let Err(error) = sync(&handle) {
                handle
                    .state::<Core>()
                    .shared
                    .overlay_error(error.to_string());
            }
        })
        .is_err()
    {
        lock(&state.0).queued = false;
    }
}

#[cfg(windows)]
fn foreground_center() -> Option<(f64, f64)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};
    let hwnd = unsafe { GetForegroundWindow() };
    let mut rect = RECT::default();
    if hwnd.is_null() || unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    Some((
        (f64::from(rect.left) + f64::from(rect.right)) / 2.0,
        (f64::from(rect.top) + f64::from(rect.bottom)) / 2.0,
    ))
}

#[cfg(not(windows))]
fn foreground_center() -> Option<(f64, f64)> {
    None
}

fn place(app: &AppHandle, window: &WebviewWindow) -> tauri::Result<()> {
    let monitor = foreground_center()
        .and_then(|(x, y)| app.monitor_from_point(x, y).ok().flatten())
        .or(app.primary_monitor()?);
    if let Some(monitor) = monitor {
        if window.outer_position()? != *monitor.position() {
            window.set_position(*monitor.position())?;
        }
        if window.inner_size()? != *monitor.size() {
            window.set_size(*monitor.size())?;
        }
    }
    Ok(())
}

#[cfg(windows)]
fn visibility(window: &WebviewWindow, show: bool) -> tauri::Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_TOPMOST, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
        SetWindowPos,
    };
    let flags = SWP_NOACTIVATE
        | SWP_NOMOVE
        | SWP_NOSIZE
        | if show { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW };
    let hwnd = window.hwnd()?.0;
    if unsafe { SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

#[cfg(not(windows))]
fn visibility(window: &WebviewWindow, show: bool) -> tauri::Result<()> {
    if show { window.show() } else { window.hide() }
}

fn sync(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<State>();
    let (frame, ready, shown, rendered) = {
        let mut current = lock(&state.0);
        current.queued = false;
        (
            current.frame.clone(),
            current.ready,
            current.shown,
            current.rendered,
        )
    };
    let window = app.get_webview_window(LABEL);
    if !frame.visible() {
        if let Some(window) = window {
            if ready {
                let _ = app.emit_to(LABEL, "overlay", &frame);
            }
            visibility(&window, false)?;
        }
        lock(&state.0).shown = false;
        return Ok(());
    }
    let Some(window) = window else {
        {
            let mut current = lock(&state.0);
            current.ready = false;
            current.shown = false;
            current.rendered = None;
        }
        WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html#overlay".into()))
            .title("yPadder Overlay")
            .visible(false)
            .focused(false)
            .focusable(false)
            .transparent(true)
            .decorations(false)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .build()?;
        return Ok(());
    };
    if !ready {
        return Ok(());
    }
    place(app, &window)?;
    if !shown {
        window.set_ignore_cursor_events(true)?;
        visibility(&window, true)?;
        lock(&state.0).shown = true;
    }
    if rendered != Some(frame.revision) {
        app.emit_to(LABEL, "overlay", frame)?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn overlay_ready(window: WebviewWindow, app: AppHandle) {
    if window.label() != LABEL {
        return;
    }
    {
        let state = app.state::<State>();
        let mut current = lock(&state.0);
        current.ready = true;
        current.rendered = None;
        current.last_sync = None;
    }
    update(&app, |_| {});
}

#[tauri::command]
pub(crate) fn overlay_rendered(
    window: WebviewWindow,
    revision: u64,
    state: tauri::State<'_, State>,
) {
    if window.label() != LABEL {
        return;
    }
    let mut current = lock(&state.0);
    if current.shown && current.frame.revision == revision {
        current.rendered = Some(revision);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_until_configured_and_repositions_without_a_new_mapping() {
        let mut display = Display::default();
        let now = Instant::now();
        assert!(!display.change(|f| f.profile = Some("Test".into()), now));
        assert!(display.change(|f| f.position = Position::TopLeft, now));
        assert!(display.frame.visible());
        display.queued = false;
        display.shown = true;
        assert!(!display.change(|_| {}, now));
        assert!(display.change(|f| f.position = Position::BottomRight, now));
        assert!(!display.change(|f| f.position = Position::Off, now));
        assert!(!display.frame.visible());
    }

    #[test]
    fn legacy_settings_disable_feedback_and_preserve_explicit_choices() {
        let mut settings: Settings = toml::from_str("").unwrap();
        assert_eq!(settings.overlay_position, Position::Off);
        assert!(!settings.layer_rumble);
        settings.overlay_position = Position::BottomRight;
        settings.layer_rumble = true;
        let saved = toml::to_string(&settings).unwrap();
        assert_eq!(toml::from_str::<Settings>(&saved).unwrap(), settings);
    }
}
