mod service;

use service::{Error, Offer};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use yp_model::i18n::tr;

static INSTALL: Mutex<()> = Mutex::new(());
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn explain(error: Error) -> String {
    match error {
        Error::Authentication => tr("Kein Zugriff auf die Veröffentlichung. Für ein privates Repository brauchst du die GitHub CLI unter Programme und eine Anmeldung bei GitHub mit Leserechten.", "Cannot access the release. A private repository requires GitHub CLI under Program Files and a GitHub login with read access."),
        Error::Fetch => tr("GitHub ist nicht erreichbar. Prüfe deine Verbindung und versuche es erneut.", "Could not reach GitHub. Check your connection and try again."),
        Error::Invalid => tr("Das Update ist unvollständig oder die Prüfung ist fehlgeschlagen.", "The update is incomplete or failed verification."),
        Error::Storage => tr("Die neue Version konnte nicht gespeichert werden. Prüfe Schreibrechte und Speicherplatz.", "Could not save the new version. Check permissions and disk space."),
        Error::Start => tr("Das Installationsprogramm konnte nicht gestartet werden.", "Could not start the installer."),
        Error::Busy => tr("Schalte das Mapping aus und beende Kalibrierung und Bildschirmtastatur vor der Installation.", "Turn off mapping and close calibration and the on-screen keyboard before installing."),
        Error::Changed => tr("Die angebotene Version hat sich geändert. Suche erneut nach Updates.", "The available version has changed. Check for updates again."),
    }.into()
}

#[tauri::command]
pub(crate) async fn fetch_catalog(auth: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || service::catalog(auth))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|error| match error {
            Error::Authentication => tr(
                "Kein Zugriff auf die Profilbibliothek. Aktiviere in Einstellungen → Allgemein → Updates → Erweitert die angemeldete GitHub CLI mit Leserechten.",
                "Cannot access the profile library. Enable the signed-in GitHub CLI with read access under Settings → General → Updates → Advanced.",
            ).into(),
            Error::Invalid => tr("Ungültiger Profilkatalog.", "Invalid profile catalog.").into(),
            Error::Storage => tr("Temporäre Datei für den Profilkatalog nicht verfügbar.", "Temporary file for the profile catalog unavailable.").into(),
            other => explain(other),
        })
}

#[tauri::command]
pub(crate) async fn check_update(auth: bool) -> Result<Option<Offer>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        service::latest(auth, crate::portable::active(), VERSION)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(explain)
}

#[tauri::command]
pub(crate) async fn install_update(
    app: AppHandle,
    window: tauri::Window,
    version: String,
    auth: bool,
) -> Result<(), String> {
    if window.label() != "main" || crate::elevation::is_elevated() {
        return Err(tr(
            "Starte yPadder für Updates ohne Administratorrechte.",
            "Start yPadder without administrator rights to update.",
        )
        .into());
    }
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = INSTALL.try_lock().map_err(|_| Error::Changed)?;
        let offer =
            service::latest(auth, crate::portable::active(), VERSION)?.ok_or(Error::Changed)?;
        if offer.version != version {
            return Err(Error::Changed);
        }
        let exe = service::download(&offer, auth)?;
        let core = handle.state::<crate::Core>();
        if core.shared.enabled()
            || crate::lock(&core.shared.calibration).blocked()
            || core.shared.osk()
        {
            return Err(Error::Busy);
        }
        service::install(&offer, &exe)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(explain)?;
    if !crate::portable::active() {
        crate::quit(&app);
    }
    Ok(())
}
