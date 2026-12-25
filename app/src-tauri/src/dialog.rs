use yp_model::i18n::tr;

#[cfg(windows)]
pub(crate) fn save(
    window: tauri::Window,
    name: &str,
    extension: &str,
    bytes: &[u8],
) -> Result<bool, String> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
    use windows_sys::Win32::UI::Controls::Dialogs::{
        CommDlgExtendedError, GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT,
        OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let stem: String = name
        .chars()
        .take(80)
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let mut file = vec![0u16; 32768];
    let suggested = format!("{}.{extension}", stem.trim_matches([' ', '.']));
    for (out, c) in file.iter_mut().zip(suggested.encode_utf16()) {
        *out = c;
    }
    let filter: Vec<_> = format!("*.{extension}\0*.{extension}\0\0")
        .encode_utf16()
        .collect();
    let ext: Vec<_> = format!("{extension}\0").encode_utf16().collect();
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: window.hwnd().map_err(|e| e.to_string())?.0,
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrDefExt: ext.as_ptr(),
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if unsafe { GetSaveFileNameW(&mut dialog) } == 0 {
        let code = unsafe { CommDlgExtendedError() };
        return if code == 0 {
            Ok(false)
        } else {
            Err(format!(
                "{} ({code})",
                tr("Dateidialog fehlgeschlagen", "File dialog failed")
            ))
        };
    }
    let end = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    let path = PathBuf::from(OsString::from_wide(&file[..end]));
    if !path
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case(extension))
    {
        return Err(format!(
            "{} .{extension}",
            tr("Erwartete Dateiendung", "Expected file extension")
        ));
    }
    std::fs::write(path, bytes).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(not(windows))]
pub(crate) fn save(_: tauri::Window, _: &str, _: &str, _: &[u8]) -> Result<bool, String> {
    Err(tr("Export erfordert Windows", "Export requires Windows").into())
}
