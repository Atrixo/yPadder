pub const WAIT_ARG: &str = "--wait-for";
pub const SHOW_ARG: &str = "--show";
pub const TASK_NAME: &str = "yPadder (Administrator)";

pub fn is_elevated() -> bool {
    static ELEVATED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ELEVATED.get_or_init(yp_autoprofile::is_elevated)
}

#[cfg(windows)]
mod imp {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };
    use windows_sys::Win32::UI::Shell::{
        SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

    use super::TASK_NAME;
    use crate::autostart::MINIMIZED_ARG;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn quote(arg: &str) -> String {
        if arg.is_empty() || arg.contains([' ', '\t', '"']) {
            format!("\"{}\"", arg.replace('"', "\\\""))
        } else {
            arg.to_owned()
        }
    }

    fn runas(file: &str, params: &str, show: i32, wait: bool) -> Result<u32, String> {
        let verb = wide("runas");
        let file = wide(file);
        let params = wide(params);
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = show;
        if unsafe { ShellExecuteExW(&mut info) } == 0 {
            let err = unsafe { GetLastError() };
            return Err(if err == ERROR_CANCELLED {
                "Die Windows-Rückfrage wurde abgebrochen".into()
            } else {
                format!("Start mit Administratorrechten fehlgeschlagen (Fehler {err})")
            });
        }
        let mut code = 0u32;
        if !info.hProcess.is_null() {
            if wait {
                unsafe {
                    WaitForSingleObject(info.hProcess, 30_000);
                    GetExitCodeProcess(info.hProcess, &mut code);
                }
            }
            unsafe { CloseHandle(info.hProcess) };
        }
        Ok(code)
    }

    pub fn restart(args: &[String]) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let params = args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ");
        runas(&exe.to_string_lossy(), &params, SW_SHOWNORMAL, false).map(|_| ())
    }

    pub fn wait_for_exit(pid: u32) {
        let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
        if !process.is_null() {
            unsafe {
                WaitForSingleObject(process, 8_000);
                CloseHandle(process);
            }
        }
    }

    pub fn task_exists() -> bool {
        Command::new("schtasks")
            .args(["/Query", "/TN", TASK_NAME])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .is_ok_and(|o| o.status.success())
    }

    fn escape(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    fn task_xml(exe: &str, user: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Startet yPadder bei der Anmeldung mit Administratorrechten, damit es auch Spiele steuern kann, die als Administrator laufen.</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
      <Delay>PT5S</Delay>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{exe}</Command>
      <Arguments>{MINIMIZED_ARG}</Arguments>
    </Exec>
  </Actions>
</Task>
"#,
            exe = escape(exe),
            user = escape(user),
        )
    }

    pub fn install_task() -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let user = match (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
            (Ok(d), Ok(u)) => format!("{d}\\{u}"),
            (_, Ok(u)) => u,
            _ => return Err("Der Windows-Benutzer konnte nicht ermittelt werden".into()),
        };
        let xml = task_xml(&exe.to_string_lossy(), &user);
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(xml.encode_utf16().flat_map(u16::to_le_bytes));
        let path = std::env::temp_dir().join("ypadder-task.xml");
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        let params = format!(
            "/Create /TN {} /XML {} /F",
            quote(TASK_NAME),
            quote(&path.to_string_lossy())
        );
        let result = runas("schtasks.exe", &params, SW_HIDE, true);
        let _ = std::fs::remove_file(&path);
        match result? {
            0 => Ok(()),
            code => Err(format!(
                "Die geplante Aufgabe konnte nicht angelegt werden (Fehler {code})"
            )),
        }
    }

    pub fn remove_task() -> Result<(), String> {
        if !task_exists() {
            return Ok(());
        }
        let params = format!("/Delete /TN {} /F", quote(TASK_NAME));
        match runas("schtasks.exe", &params, SW_HIDE, true)? {
            0 => Ok(()),
            code => Err(format!(
                "Die geplante Aufgabe konnte nicht entfernt werden (Fehler {code})"
            )),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn task_xml_escapes_and_contains_settings() {
            let xml = task_xml(r"C:\Spiele & Tools\yp-app.exe", r"PC\Max");
            assert!(xml.contains(r"<Command>C:\Spiele &amp; Tools\yp-app.exe</Command>"));
            assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
            assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
            assert!(xml.contains(r"<UserId>PC\Max</UserId>"));
        }

        #[test]
        fn quoting() {
            assert_eq!(quote("--profile"), "--profile");
            assert_eq!(quote("Elden Ring"), "\"Elden Ring\"");
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn restart(_args: &[String]) -> Result<(), String> {
        Err("Nur unter Windows verfügbar".into())
    }

    pub fn wait_for_exit(_pid: u32) {}

    pub fn task_exists() -> bool {
        false
    }

    pub fn install_task() -> Result<(), String> {
        Err("Nur unter Windows verfügbar".into())
    }

    pub fn remove_task() -> Result<(), String> {
        Ok(())
    }
}

pub use imp::{install_task, remove_task, restart, task_exists, wait_for_exit};
