//! The settings as the running program uses them: change them, apply them at
//! once, tell every window.
//!
//! `settings.rs` knows the file and nothing else. Here the change meets the
//! shortcut, the tray, the title bar and the webviews. Every command and every
//! worker that changes a setting comes through [`change`], so no window is left
//! with old values (ADR-0013).

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};
use tracing::warn;

use crate::error::{AppError, ErrorCode};
use crate::hotkey::{self, HotkeyResult, HotkeyState};
use crate::i18n::{self, t};
use crate::settings::{self, Patch, Settings};
use crate::{autostart, tray, windows_mgr};

/// FR-61: set when this launch found the settings file unreadable and started
/// on defaults. Shown in Settings until something is saved, which writes a
/// good file again.
#[derive(Default)]
pub struct SettingsRecovered(pub AtomicBool);

/// The settings in force.
pub fn current() -> Settings {
    with_real_autostart(settings::load().settings)
}

/// The registry is the truth for autostart: the user may have removed the
/// entry in Task Manager since we last wrote the file (F2).
fn with_real_autostart(mut settings: Settings) -> Settings {
    settings.start_with_windows = autostart::is_enabled();
    settings
}

/// Save a change and bring it into force everywhere.
pub fn change(
    app: &AppHandle,
    change: impl FnOnce(&mut Settings) -> Result<(), String>,
) -> Result<Settings, AppError> {
    let settings = settings::update(change).map_err(not_saved)?;
    if let Some(recovered) = app.try_state::<SettingsRecovered>() {
        recovered.0.store(false, Ordering::Relaxed);
    }
    let settings = with_real_autostart(settings);

    let before = i18n::current();
    if i18n::apply(&settings.ui_language) != before {
        tray::refresh(app);
        windows_mgr::refresh_titles(app);
    }
    windows_mgr::apply_theme(app, &settings.theme);

    let _ = app.emit("otr://settings-changed", &settings);
    Ok(settings)
}

/// What a window changed (`update_settings`).
pub fn apply_patch(app: &AppHandle, mut patch: Patch) -> Result<Settings, AppError> {
    // A shortcut is stored only if it works; the one in force stays otherwise.
    // Settings uses `set_hotkey`, which also says why.
    if let Some(wanted) = patch.remove("hotkey") {
        let result = hotkey::choose(app, wanted.as_str().unwrap_or_default());
        tray::refresh(app);
        if result.ok {
            patch.insert("hotkey".into(), result.active.into());
        }
    }
    change(app, |settings| settings.apply(&patch))
}

pub fn set_hotkey(app: &AppHandle, accelerator: &str) -> HotkeyResult {
    let result = hotkey::choose(app, accelerator);
    tray::refresh(app);
    if result.ok {
        let active = result.active.clone();
        let saved = change(app, |settings| {
            settings.hotkey = active;
            Ok(())
        });
        if let Err(e) = saved {
            warn!(error = %e, "hotkey registered but settings save failed");
        }
    }
    result
}

pub fn set_autostart(app: &AppHandle, enabled: bool) -> Result<bool, AppError> {
    let actual = autostart::set(enabled).map_err(|e| {
        AppError::new(
            ErrorCode::Internal,
            t(
                "Start with Windows could not be changed.",
                "“Windows ile başlat” değiştirilemedi.",
            ),
        )
        .with_action(t(
            "Look in Task Manager under Startup apps.",
            "Görev Yöneticisi'nde Başlangıç uygulamaları bölümüne bakın.",
        ))
        .with_detail(e)
    })?;
    let saved = change(app, |settings| {
        settings.start_with_windows = actual;
        Ok(())
    });
    if let Err(e) = saved {
        warn!(error = %e, "autostart changed but settings save failed");
    }
    Ok(actual)
}

/// Why something works less than fully, for the notices in Settings.
pub fn degraded(app: &AppHandle) -> Vec<AppError> {
    let recovered = app
        .try_state::<SettingsRecovered>()
        .is_some_and(|r| r.0.load(Ordering::Relaxed));
    let wanted = match app.state::<HotkeyState>().active() {
        Some(_) => None,
        None => Some(settings::load().settings.hotkey),
    };
    reasons(recovered, wanted.as_deref())
}

/// `unregistered`: the shortcut that should work and does not.
fn reasons(recovered: bool, unregistered: Option<&str>) -> Vec<AppError> {
    let mut reasons = Vec::new();
    if recovered {
        reasons.push(
            AppError::new(
                ErrorCode::SettingsCorrupt,
                t("Your settings could not be read.", "Ayarlarınız okunamadı."),
            )
            .with_action(t(
                "The app started with its defaults. The old file was kept as \
                 settings.corrupt.json.",
                "Uygulama varsayılan ayarlarla açıldı. Eski dosya settings.corrupt.json \
                 adıyla duruyor.",
            )),
        );
    }
    if let Some(wanted) = unregistered {
        reasons.push(hotkey::not_registered(wanted));
    }
    reasons
}

fn not_saved(reason: String) -> AppError {
    AppError::new(
        ErrorCode::Internal,
        t("The setting could not be saved.", "Ayar kaydedilemedi."),
    )
    .with_action(t(
        "Check that the disk is not full, then try again.",
        "Diskin dolu olmadığını kontrol edip yeniden deneyin.",
    ))
    .with_detail(format!("settings: {reason}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Remedy;

    #[test]
    fn a_healthy_program_has_no_notice() {
        assert!(reasons(false, None).is_empty());
    }

    #[test]
    fn each_notice_says_what_helps_and_offers_a_button_only_if_one_does() {
        let both = reasons(true, Some("Alt+Shift+T"));
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].code, ErrorCode::SettingsCorrupt);
        assert_eq!(both[0].remedy, None);
        assert_eq!(both[1].code, ErrorCode::HotkeyConflict);
        assert_eq!(both[1].remedy, Some(Remedy::ChangeShortcut));
        assert!(both.iter().all(|reason| reason.action.is_some()));
    }
}
