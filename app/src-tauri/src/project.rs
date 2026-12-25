use serde::Deserialize;
use yp_model::i18n::tr;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ProjectPage {
    Repository,
    Guide,
    GermanGuide,
    Report,
}

impl ProjectPage {
    fn url(&self) -> &'static str {
        match self {
            Self::Repository => "https://github.com/Atrixo/yPadder",
            Self::Guide => "https://github.com/Atrixo/yPadder/blob/main/docs/Guide.md",
            Self::GermanGuide => "https://github.com/Atrixo/yPadder/blob/main/docs/Handbuch.md",
            Self::Report => "https://github.com/Atrixo/yPadder/issues/new/choose",
        }
    }
}

#[tauri::command]
pub(crate) fn open_project_page(window: tauri::Window, page: ProjectPage) -> Result<(), String> {
    let url = page.url();
    #[cfg(windows)]
    if window.label() == "main" {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let uri: Vec<_> = url.encode_utf16().chain(Some(0)).collect();
        let status = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                uri.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if status as usize > 32 {
            return Ok(());
        }
    }
    #[cfg(not(windows))]
    let _ = window;
    Err(format!(
        "{} {url}",
        tr(
            "Öffne diese Adresse im Browser.",
            "Open this address in your browser."
        )
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_project_pages_can_be_opened() {
        for key in ["guide", "germanGuide", "repository", "report"] {
            let page: ProjectPage = serde_json::from_value(key.into()).unwrap();
            assert!(page.url().starts_with("https://github.com/Atrixo/yPadder"));
        }
        for key in ["https://example.org", "file:///C:/", "../report"] {
            assert!(serde_json::from_value::<ProjectPage>(key.into()).is_err());
        }
    }
}
