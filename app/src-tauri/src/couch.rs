use crate::Core;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{State, Window};
use yp_model::i18n::tr;

#[derive(Default)]
pub struct Couch {
    active: AtomicBool,
    focused: AtomicBool,
    restore: AtomicBool,
    neutral_required: AtomicBool,
}

impl Couch {
    pub fn focus(&self, focused: bool) {
        self.focused.store(focused, Ordering::SeqCst);
    }

    pub fn blocked(&self, idle: bool) -> bool {
        if self.active.load(Ordering::SeqCst) && self.focused.load(Ordering::SeqCst) {
            self.neutral_required.store(true, Ordering::SeqCst);
            return true;
        }
        if idle {
            self.neutral_required.store(false, Ordering::SeqCst);
        }
        self.neutral_required.load(Ordering::SeqCst)
    }
}

#[tauri::command]
pub fn set_couch(window: Window, active: bool, core: State<'_, Core>) -> Result<(), String> {
    if window.label() != "main" {
        return Err(tr("Hauptfenster erforderlich", "Main window required").into());
    }
    let couch = &core.shared.couch;
    if active == couch.active.load(Ordering::SeqCst) {
        return Ok(());
    }
    if active {
        let fullscreen = window.is_fullscreen().map_err(|e| e.to_string())?;
        couch.restore.store(fullscreen, Ordering::SeqCst);
        couch.focus(window.is_focused().map_err(|e| e.to_string())?);
        couch.active.store(true, Ordering::SeqCst);
        if let Err(e) = window.set_fullscreen(true) {
            couch.active.store(false, Ordering::SeqCst);
            return Err(e.to_string());
        }
    } else {
        window
            .set_fullscreen(couch.restore.load(Ordering::SeqCst))
            .map_err(|e| e.to_string())?;
        couch.active.store(false, Ordering::SeqCst);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn couch_requires_focus_and_neutral_input_before_resuming() {
        let state = Couch::default();
        state.focus(true);
        assert!(!state.blocked(false));
        state.active.store(true, Ordering::SeqCst);
        assert!(state.blocked(true));
        state.focus(false);
        assert!(state.blocked(false));
        assert!(!state.blocked(true));
        assert!(!state.blocked(false));
        state.focus(true);
        assert!(state.blocked(false));
        state.active.store(false, Ordering::SeqCst);
        assert!(state.blocked(false));
        assert!(!state.blocked(true));
    }
}
