use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, GetLastError, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};

enum Elevation {
    Yes,
    No,
    Denied,
    Unknown,
}

fn token_elevation(process: HANDLE) -> Elevation {
    let mut token: HANDLE = std::ptr::null_mut();
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return if unsafe { GetLastError() } == ERROR_ACCESS_DENIED {
            Elevation::Denied
        } else {
            Elevation::Unknown
        };
    }
    let mut info = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut len = 0u32;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            (&mut info as *mut TOKEN_ELEVATION).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
    };
    unsafe { CloseHandle(token) };
    match (ok != 0, info.TokenIsElevated != 0) {
        (false, _) => Elevation::Unknown,
        (true, true) => Elevation::Yes,
        (true, false) => Elevation::No,
    }
}

pub fn is_elevated() -> bool {
    matches!(
        token_elevation(unsafe { GetCurrentProcess() }),
        Elevation::Yes
    )
}

pub fn process_elevated(pid: u32) -> bool {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return false;
    }
    let state = token_elevation(process);
    unsafe { CloseHandle(process) };
    matches!(state, Elevation::Yes | Elevation::Denied)
}
