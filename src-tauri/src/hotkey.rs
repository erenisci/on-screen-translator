//! The global shortcut.
//!
//! FR-12 is the rule that shapes this module: if a requested binding is already
//! claimed by another process, registration fails **visibly** and the previous
//! binding is kept. The app must never end up silently unbound — a tray app
//! with no working hotkey is indistinguishable from a broken one.

use std::str::FromStr;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tracing::{info, warn};

use crate::error::{AppError, ErrorCode, Remedy};
use crate::i18n::t;
use crate::session::{ResultStore, SessionStore};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct HotkeyResult {
    pub ok: bool,
    /// The binding actually in effect — the previous one if registration failed.
    pub active: String,
    pub message: Option<String>,
}

/// Remembers what is currently registered so a failed rebind can be reported
/// against the truth rather than against what the user typed.
#[derive(Clone, Default)]
pub struct HotkeyState(Arc<Mutex<Option<String>>>);

impl HotkeyState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active(&self) -> Option<String> {
        self.lock().clone()
    }

    fn set(&self, accelerator: Option<String>) {
        *self.lock() = accelerator;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }
}

/// The keys as a person reads them: "Win" for what the parser calls Super.
pub fn shown(accelerator: &str) -> String {
    accelerator
        .split('+')
        .map(|key| {
            let key = key.trim();
            match key.to_ascii_lowercase().as_str() {
                "super" | "cmd" | "command" => "Win",
                "control" | "commandorcontrol" | "cmdorctrl" => "Ctrl",
                "option" => "Alt",
                "space" => t("Space", "Boşluk"),
                _ => key,
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// A shortcut that somebody chooses now: a key with Ctrl, Alt or Win
/// (docs/site.md). Shift alone takes a letter from every other app.
fn parse(accelerator: &str) -> Result<Shortcut, String> {
    let shortcut = parse_saved(accelerator)?;
    if shortcut
        .mods
        .intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER)
    {
        return Ok(shortcut);
    }
    Err(needs_more(accelerator))
}

fn needs_more(accelerator: &str) -> String {
    let keys = shown(accelerator);
    t(
        format!("Other apps need {keys}. Add Ctrl, Alt or Win."),
        format!("{keys} tek başına olmaz. Ctrl, Alt ya da Win ekleyin."),
    )
}

/// One that stands in the file. 1.0.2 let people choose Shift with a function
/// key: whoever did keeps it until they choose another.
fn parse_saved(accelerator: &str) -> Result<Shortcut, String> {
    let trimmed = accelerator.trim();
    if trimmed.is_empty() {
        return Err(t("Press at least two keys.", "En az iki tuşa basın.").into());
    }
    let keys = shown(trimmed);
    let shortcut = Shortcut::from_str(trimmed).map_err(|_| {
        t(
            format!("{keys} cannot be used as a shortcut. Choose other keys."),
            format!("{keys} kısayol olarak kullanılamıyor. Başka tuşlar seçin."),
        )
    })?;
    let strong = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER;
    let function_key = format!("{:?}", shortcut.key)
        .strip_prefix('F')
        .is_some_and(|number| number.parse::<u8>().is_ok());
    let enough = shortcut.mods.intersects(strong)
        || (function_key && shortcut.mods.contains(Modifiers::SHIFT));
    if !enough {
        return Err(needs_more(trimmed));
    }
    Ok(shortcut)
}

/// Why no shortcut works, for the notice in Settings.
pub fn not_registered(wanted: &str) -> AppError {
    let keys = shown(wanted);
    let message = parse_saved(wanted).err().unwrap_or_else(|| {
        t(
            format!("Another app uses {keys}."),
            format!("{keys} başka bir uygulamada kullanılıyor."),
        )
    });
    AppError::new(ErrorCode::HotkeyConflict, message)
        .with_action(t(
            "Until you choose a new shortcut, click the icon beside the clock.",
            "Yeni bir kısayol seçene kadar saatin yanındaki simgeye tıklayın.",
        ))
        .with_remedy(Remedy::ChangeShortcut)
}

/// Register what a person chose, if it is a shortcut at all.
pub fn choose(app: &AppHandle, accelerator: &str) -> HotkeyResult {
    match parse(accelerator) {
        Ok(_) => register(app, accelerator),
        Err(message) => HotkeyResult {
            ok: false,
            active: app.state::<HotkeyState>().active().unwrap_or_default(),
            message: Some(message),
        },
    }
}

/// Register `accelerator`, replacing whatever is currently bound.
///
/// On failure the previous binding is restored, so a bad rebind costs the user
/// nothing.
pub fn register(app: &AppHandle, accelerator: &str) -> HotkeyResult {
    let state = app.state::<HotkeyState>();
    let previous = state.active();

    let shortcut = match parse_saved(accelerator) {
        Ok(shortcut) => shortcut,
        Err(message) => {
            return HotkeyResult {
                ok: false,
                active: previous.unwrap_or_default(),
                message: Some(message),
            }
        }
    };

    // Release the old binding first; holding both would leave a stale global
    // hook if the new one succeeds.
    if let Some(old) = &previous {
        if let Ok(old_shortcut) = parse_saved(old) {
            let _ = app.global_shortcut().unregister(old_shortcut);
        }
    }

    let handle = app.clone();
    let result = app
        .global_shortcut()
        .on_shortcut(shortcut, move |_, _, event| {
            // Edge-triggered: holding the keys must not queue repeat captures (F3).
            if event.state() != ShortcutState::Pressed {
                return;
            }
            on_triggered(&handle);
        });

    match result {
        Ok(()) => {
            info!(accelerator, "hotkey_registered");
            state.set(Some(accelerator.trim().to_string()));
            HotkeyResult {
                ok: true,
                active: accelerator.trim().to_string(),
                message: None,
            }
        }
        Err(e) => {
            warn!(accelerator, error = %e, "hotkey_registration_failed");

            // Put the old binding back so the app stays usable.
            let mut restored = String::new();
            if let Some(old) = previous {
                if let Ok(old_shortcut) = parse_saved(&old) {
                    let handle = app.clone();
                    if app
                        .global_shortcut()
                        .on_shortcut(old_shortcut, move |_, _, event| {
                            if event.state() == ShortcutState::Pressed {
                                on_triggered(&handle);
                            }
                        })
                        .is_ok()
                    {
                        restored = old.clone();
                        state.set(Some(old));
                    }
                }
            }

            HotkeyResult {
                ok: false,
                active: restored,
                message: Some({
                    let keys = shown(accelerator);
                    t(
                        format!("Another app uses {keys}. Choose other keys."),
                        format!("{keys} başka bir uygulamada kullanılıyor. Başka tuşlar seçin."),
                    )
                }),
            }
        }
    }
}

/// What the hotkey does. Kept here so the tray and the shortcut share one path.
fn on_triggered(app: &AppHandle) {
    let sessions = app.state::<SessionStore>();

    let results = app.state::<ResultStore>();

    // F3: pressing the hotkey while an overlay is open is a no-op, not a
    // nested capture.
    if sessions.is_active() {
        return;
    }

    if let Err(e) = crate::pipeline::begin_capture(app, &sessions, &results) {
        warn!(error = %e, "capture_failed_to_start");
        crate::pipeline::show_fault(app, &results, e);
    }
}

/// Trigger a capture from the tray, taking the same path as the hotkey.
pub fn trigger(app: &AppHandle) {
    on_triggered(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_an_empty_binding() {
        assert!(parse("").is_err());
        assert!(parse("   ").is_err());
    }

    #[test]
    fn rejects_what_every_other_app_needs() {
        // Binding a bare letter would swallow typing in every application.
        for keys in ["T", "F1", "Shift+T", "Shift+1", "Shift+Space"] {
            let err = parse(keys).unwrap_err();
            assert!(err.contains("Ctrl, Alt or Win"), "{keys}: {err}");
        }
    }

    #[test]
    fn shift_with_a_function_key_works_only_if_it_was_saved_before() {
        for keys in ["Shift+F9", "Shift+F12"] {
            assert!(parse(keys).is_err(), "{keys} can still be chosen");
            assert!(parse_saved(keys).is_ok(), "{keys} of 1.0.2 is lost");
        }
        assert!(parse_saved("Shift+T").is_err());
    }

    #[test]
    fn keys_are_shown_as_they_stand_on_the_keyboard() {
        use crate::i18n::{with_lang, Lang};
        assert_eq!(shown("Ctrl+Super+Space"), "Ctrl+Win+Space");
        with_lang(Lang::Tr, || assert_eq!(shown("Alt+Space"), "Alt+Boşluk"));
    }

    #[test]
    fn the_notice_names_the_keys_and_the_reason() {
        let taken = not_registered("Super+T");
        assert_eq!(taken.message, "Another app uses Win+T.");
        assert_eq!(taken.code, ErrorCode::HotkeyConflict);
        assert_eq!(taken.remedy, Some(Remedy::ChangeShortcut));
        // Typed into the file by hand: nobody else uses it, it cannot work.
        assert!(not_registered("F5").message.contains("Add Ctrl"));
    }

    #[test]
    fn accepts_the_default_binding() {
        assert!(parse("Ctrl+Shift+T").is_ok());
        assert!(parse("  Ctrl+Shift+T  ").is_ok());
    }

    #[test]
    fn accepts_other_reasonable_combinations() {
        assert!(parse("Ctrl+Alt+Q").is_ok());
        assert!(parse("Alt+Shift+1").is_ok());
    }

    #[test]
    fn rejects_nonsense_that_merely_contains_a_plus() {
        assert!(parse("Ctrl+NotARealKey").is_err());
    }

    #[test]
    fn state_starts_unbound_and_remembers_what_was_set() {
        let state = HotkeyState::new();
        assert_eq!(state.active(), None);
        state.set(Some("Ctrl+Shift+T".into()));
        assert_eq!(state.active().as_deref(), Some("Ctrl+Shift+T"));
    }
}
