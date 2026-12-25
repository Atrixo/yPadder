use std::collections::BTreeSet;

#[cfg(any(windows, test))]
fn mapper(executable: &str) -> Option<&'static str> {
    match executable.to_ascii_lowercase().as_str() {
        "steam.exe" => Some("Steam"),
        "ds4windows.exe" => Some("DS4Windows"),
        "rewasd.exe" | "rewasdengine.exe" | "rewasdservice.exe" | "rewasdtray.exe" => {
            Some("reWASD")
        }
        "joytokey.exe" => Some("JoyToKey"),
        "xpadder.exe" => Some("Xpadder"),
        _ => None,
    }
}

#[cfg(windows)]
pub(crate) fn scan() -> Result<BTreeSet<&'static str>, std::io::Error> {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };

    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
    let mut found = BTreeSet::new();
    let mut ok = unsafe { Process32FirstW(snap, &mut entry) } != 0;
    while ok {
        let len = entry
            .szExeFile
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.szExeFile.len());
        if let Some(name) = mapper(&String::from_utf16_lossy(&entry.szExeFile[..len])) {
            found.insert(name);
        }
        ok = unsafe { Process32NextW(snap, &mut entry) } != 0;
    }
    let error = std::io::Error::last_os_error();
    unsafe { CloseHandle(snap) };
    if error.raw_os_error() != Some(ERROR_NO_MORE_FILES as i32) {
        return Err(error);
    }
    Ok(found)
}

#[cfg(not(windows))]
pub(crate) fn scan() -> Result<BTreeSet<&'static str>, std::io::Error> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[tauri::command]
pub fn running_mappers() -> Result<BTreeSet<&'static str>, String> {
    scan().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_only_recognised_programs_once() {
        let names = [
            "Steam.exe",
            "STEAM.EXE",
            "DS4Windows.exe",
            "reWASDService.exe",
            "reWASD.exe",
            "JoyToKey.exe",
            "XPADDER.exe",
            "unrelated.exe",
        ];
        let found: BTreeSet<_> = names.into_iter().filter_map(mapper).collect();
        assert_eq!(
            found,
            BTreeSet::from(["Steam", "DS4Windows", "reWASD", "JoyToKey", "Xpadder"])
        );
        assert_eq!(mapper("notsteam.exe"), None);
        assert_eq!(mapper("ds4windows.exe.bak"), None);
    }
}
