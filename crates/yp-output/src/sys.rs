use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, SetCursorPos,
};

use super::{EXTRA_INFO_MARKER, RawInput};

fn convert(raw: &RawInput) -> INPUT {
    match *raw {
        RawInput::Key { scancode, flags } => INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: scancode,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: EXTRA_INFO_MARKER,
                },
            },
        },
        RawInput::Mouse {
            dx,
            dy,
            data,
            flags,
        } => INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    mouseData: data as _,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: EXTRA_INFO_MARKER,
                },
            },
        },
    }
}

pub(super) fn send(raw: &[RawInput]) -> usize {
    let inputs: Vec<INPUT> = raw.iter().map(convert).collect();
    let Ok(count) = u32::try_from(inputs.len()) else {
        return 0;
    };
    let sent = unsafe { SendInput(count, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    sent as usize
}

pub(super) fn spring_area(window: bool) -> Option<(i32, i32, i32, i32)> {
    let hwnd = unsafe { GetForegroundWindow() };
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if window && !hwnd.is_null() && unsafe { GetWindowRect(hwnd, &mut rect) } != 0 {
        return Some((rect.left, rect.top, rect.right, rect.bottom));
    }
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        rcMonitor: rect,
        rcWork: rect,
        dwFlags: 0,
    };
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    let r = info.rcMonitor;
    Some((r.left, r.top, r.right, r.bottom))
}

pub(super) fn set_cursor(x: i32, y: i32) -> bool {
    unsafe { SetCursorPos(x, y) != 0 }
}
