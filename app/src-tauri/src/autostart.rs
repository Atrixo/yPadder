pub const MINIMIZED_ARG: &str = "--minimized";

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    };

    use super::MINIMIZED_ARG;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "yPadder";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn command() -> Result<String, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        Ok(format!("\"{}\" {MINIMIZED_ARG}", exe.display()))
    }

    fn read() -> Option<String> {
        let (key, value) = (wide(RUN_KEY), wide(VALUE));
        let mut buf = [0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (rc == ERROR_SUCCESS).then(|| {
            let len = (size as usize / 2).saturating_sub(1);
            String::from_utf16_lossy(&buf[..len])
        })
    }

    pub fn is_enabled() -> bool {
        command().is_ok_and(|c| read().is_some_and(|v| v.eq_ignore_ascii_case(&c)))
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        let (key, value) = (wide(RUN_KEY), wide(VALUE));
        let rc = if enabled {
            let data = wide(&command()?);
            unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    value.as_ptr(),
                    REG_SZ,
                    data.as_ptr().cast(),
                    (data.len() * 2) as u32,
                )
            }
        } else {
            if read().is_none() {
                return Ok(());
            }
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) }
        };
        if rc == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!(
                "Autostart konnte nicht geändert werden (Fehler {rc})"
            ))
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn is_enabled() -> bool {
        false
    }

    pub fn set(_enabled: bool) -> Result<(), String> {
        Err("Autostart wird nur unter Windows unterstützt".into())
    }
}

pub use imp::{is_enabled, set};
