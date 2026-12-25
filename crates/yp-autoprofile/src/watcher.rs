use std::cell::RefCell;
use std::sync::mpsc::Sender;

use windows_sys::Win32::Foundation::{CloseHandle, HWND};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EVENT_SYSTEM_FOREGROUND, EnumWindows, GetClassNameW, GetForegroundWindow,
    GetMessageW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, MSG, TranslateMessage,
    WINEVENT_OUTOFCONTEXT,
};

use crate::ForegroundInfo;

thread_local! {
    static SINK: RefCell<Option<Sender<ForegroundInfo>>> = const { RefCell::new(None) };
}

fn describe(hwnd: HWND) -> Option<ForegroundInfo> {
    if hwnd.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid == 0 {
        return None;
    }
    let mut title = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32) };
    let title = String::from_utf16_lossy(&title[..len.max(0) as usize]);
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    let mut path = String::new();
    if !process.is_null() {
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        if unsafe { QueryFullProcessImageNameW(process, 0, buf.as_mut_ptr(), &mut size) } != 0 {
            path = String::from_utf16_lossy(&buf[..size as usize]);
        }
        unsafe { CloseHandle(process) };
    }
    let mut class = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) };
    let class = String::from_utf16_lossy(&class[..len.max(0) as usize]);
    Some(
        ForegroundInfo::new(pid, path, title)
            .with_class(class)
            .with_elevated(crate::elevation::process_elevated(pid)),
    )
}

pub fn windows() -> Vec<ForegroundInfo> {
    unsafe extern "system" fn collect(hwnd: HWND, data: isize) -> i32 {
        if unsafe { IsWindowVisible(hwnd) } != 0
            && let Some(info) = describe(hwnd)
            && info.pid != std::process::id()
            && !info.exe_name.is_empty()
            && !crate::is_transient(&info, &[])
        {
            unsafe { &mut *(data as *mut Vec<ForegroundInfo>) }.push(info);
        }
        1
    }
    let mut list: Vec<ForegroundInfo> = Vec::new();
    unsafe { EnumWindows(Some(collect), std::ptr::from_mut(&mut list) as isize) };
    list.sort_by(|a, b| a.exe_name.cmp(&b.exe_name).then(a.title.cmp(&b.title)));
    list
}

fn emit(hwnd: HWND) {
    if let Some(info) = describe(hwnd) {
        SINK.with(|s| {
            if let Some(tx) = s.borrow().as_ref() {
                let _ = tx.send(info);
            }
        });
    }
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    emit(hwnd);
}

pub fn watch(tx: Sender<ForegroundInfo>) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("yp-foreground".into())
        .spawn(move || {
            SINK.with(|s| *s.borrow_mut() = Some(tx));
            let hook = unsafe {
                SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_FOREGROUND,
                    std::ptr::null_mut(),
                    Some(on_event),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT,
                )
            };
            if hook.is_null() {
                return;
            }
            emit(unsafe { GetForegroundWindow() });
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
                unsafe {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        })
        .map(|_| ())
}
