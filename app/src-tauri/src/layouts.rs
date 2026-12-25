use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use yp_formats::xpadder::{Layout, LayoutImport};
use yp_model::i18n::tr;

static WRITER: Mutex<()> = Mutex::new(());

#[derive(Deserialize, Serialize)]
struct Stored {
    device: String,
    layout: Layout,
}

fn path(dir: &Path, device: &str) -> PathBuf {
    if device.is_empty() {
        return dir.join("default.json");
    }
    let id = device.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    dir.join(format!("pad-{id:016x}.json"))
}

fn read(dir: &Path, device: &str) -> Result<Option<Layout>, String> {
    let data = match fs::read(path(dir, device)) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let saved: Stored = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    if saved.device != device {
        return Err(tr(
            "Das Layout gehört zu einem anderen Gerät.",
            "The layout belongs to a different device.",
        )
        .into());
    }
    saved.layout.validate()?;
    Ok(Some(saved.layout))
}

fn load(dir: &Path, device: &str) -> Result<Option<Layout>, String> {
    match read(dir, device)? {
        None if !device.is_empty() => read(dir, ""),
        layout => Ok(layout),
    }
}

fn save(dir: &Path, device: String, layout: Option<Layout>) -> Result<(), String> {
    let _guard = crate::lock(&WRITER);
    let dest = path(dir, &device);
    let exists = read(dir, &device)?.is_some();
    let Some(layout) = layout else {
        return if exists {
            fs::remove_file(dest).map_err(|e| e.to_string())
        } else {
            Ok(())
        };
    };
    layout.validate()?;
    let data = serde_json::to_vec(&Stored { device, layout }).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = dest.with_extension("tmp");
    if let Err(e) = fs::write(&tmp, data).and_then(|_| fs::rename(&tmp, &dest)) {
        let _ = fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(())
}

#[tauri::command]
pub async fn get_layout(device: String) -> Result<Option<Layout>, String> {
    load(&crate::portable::dir().join("layouts"), &device)
}

#[tauri::command]
pub async fn set_layout(device: String, layout: Option<Layout>) -> Result<(), String> {
    save(&crate::portable::dir().join("layouts"), device, layout)
}

#[tauri::command]
pub fn import_layout(request: tauri::ipc::Request<'_>) -> Result<LayoutImport, String> {
    match request.body() {
        tauri::ipc::InvokeBody::Raw(bytes) => Layout::import(bytes),
        _ => Err(tr("Controllerdatei erwartet", "Expected a controller file").into()),
    }
}

#[tauri::command]
pub async fn export_layout(window: tauri::Window, layout: Layout) -> Result<bool, String> {
    crate::dialog::save(window, "Controller", "xpaddercontroller", &layout.export()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};

    #[test]
    fn layout_import_accepts_raw_file_ipc() {
        let app = mock_builder()
            .invoke_handler(tauri::generate_handler![import_layout])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let bytes = b"DataType=Controller\nButton1Location=42,12";
        let result = get_ipc_response(
            &window,
            tauri::webview::InvokeRequest {
                cmd: "import_layout".into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: tauri::ipc::InvokeBody::Raw(bytes.to_vec()),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .unwrap()
        .deserialize::<serde_json::Value>()
        .unwrap();
        assert_eq!(result["layout"]["points"]["Button1"]["x"], 42);
    }

    #[test]
    fn layouts_are_isolated_by_device_and_reset_to_the_common_default() {
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path();
        let device = "../USB\\VID_1337:slot1";
        assert_eq!(path(dir, device).parent(), Some(dir));
        let common = Layout::import(b"DataType=Controller\nButton1Location=42,12")
            .unwrap()
            .layout;
        save(dir, "".into(), Some(common.clone())).unwrap();
        assert_eq!(load(dir, device).unwrap().as_ref(), Some(&common));
        let mut own = common.clone();
        own.points.get_mut("Button1").unwrap().x = 0;
        save(dir, device.into(), Some(own.clone())).unwrap();
        let mut broken = own.clone();
        broken.points.get_mut("Button1").unwrap().x = -1;
        assert!(save(dir, device.into(), Some(broken)).is_err());
        assert_eq!(load(dir, device).unwrap(), Some(own));
        assert_eq!(load(dir, "other").unwrap().as_ref(), Some(&common));
        save(dir, device.into(), None).unwrap();
        assert_eq!(load(dir, device).unwrap(), Some(common));
        save(dir, "".into(), None).unwrap();
        assert!(load(dir, device).unwrap().is_none());
    }
}
