//! Tauri commands — the contract in docs/architecture/api.md.
//!
//! Invariant 8: handlers contain **no logic**. They validate, delegate, and map
//! errors. Logic in a command handler is logic that cannot be tested without
//! Tauri, which is why `pipeline`, `settings` and `capture` hold it instead.
//!
//! Anything slow — OCR, the network — is an `async` command that moves the
//! work onto a blocking worker thread. A plain `fn` command runs on the main
//! thread in Tauri v2, where a 500 ms translation would freeze every window
//! and make `Esc` unresponsive (NFR-R1).

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tracing::warn;

use crate::capture::{geometry::Rect, MonitorInfo};
use crate::error::{AppError, CommandResult};
use crate::hotkey::{self, HotkeyResult, HotkeyState};
use crate::i18n::t;
use crate::protocol;
use crate::session::{ResultStore, SessionStore};
use crate::settings::{self, Settings};
use crate::translate::{ProviderId, TranslateResult};
use crate::windows_mgr;

/// Run blocking work off the main thread.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> CommandResult<T> + Send + 'static,
) -> CommandResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::internal(format!("worker thread failed: {e}")))?
}

fn provider_id(raw: &str) -> CommandResult<ProviderId> {
    ProviderId::parse(raw).ok_or_else(|| AppError::internal(format!("unknown provider: {raw}")))
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct ProviderHealth {
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct CaptureFrameInfo {
    pub virtual_bounds: Rect,
    pub monitors: Vec<MonitorInfo>,
    pub frame_url: String,
    pub session_id: String,
    /// The overlay window's own scale factor. The frontend converts CSS to
    /// physical with THIS number and nothing else (ADR-0004).
    pub scale_factor: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct AppInfo {
    pub version: String,
    pub hotkey: String,
    pub degraded_reasons: Vec<String>,
}

/// FR-61: set when this launch found the settings file unreadable and started
/// on defaults. Shown in Settings until the user saves, which writes a good
/// file again.
#[derive(Default)]
pub struct SettingsRecovered(pub std::sync::atomic::AtomicBool);

pub fn emit_error(app: &AppHandle, error: &AppError) {
    let _ = app.emit("otr://error", error);
}

/* ----------------------------------------------------------- capture ---- */

#[tauri::command]
pub fn get_capture_frame(
    app: AppHandle,
    sessions: State<'_, SessionStore>,
) -> CommandResult<CaptureFrameInfo> {
    // The overlay's own scale factor, not any monitor's: Windows gives a window
    // one DPI even when it spans a 150% and a 100% display.
    let scale_factor = app
        .get_webview_window(windows_mgr::OVERLAY)
        .and_then(|w| w.scale_factor().ok())
        .unwrap_or(1.0);

    sessions
        .with(|session| CaptureFrameInfo {
            virtual_bounds: session.frame.bounds,
            monitors: session.topology.monitors.clone(),
            frame_url: protocol::frame_url(&session.id),
            session_id: session.id.clone(),
            scale_factor,
        })
        .ok_or_else(|| AppError::capture_failed("get_capture_frame called with no active session"))
}

#[tauri::command]
pub async fn translate_region(
    app: AppHandle,
    sessions: State<'_, SessionStore>,
    results: State<'_, ResultStore>,
    rect: Rect,
) -> CommandResult<TranslateResult> {
    let sessions = sessions.inner().clone();
    let results = results.inner().clone();
    blocking(move || crate::pipeline::translate_region(&app, &sessions, &results, rect)).await
}

/// OCR only — no translation, no network.
///
/// Separate from `translate_region` because the source text has a life of its
/// own: it is how recognition is exercised without a provider configured at
/// all.
#[tauri::command]
pub async fn recognize_region(
    sessions: State<'_, SessionStore>,
    rect: Rect,
) -> CommandResult<crate::ocr::OcrResult> {
    let sessions = sessions.inner().clone();
    blocking(move || crate::pipeline::recognize_region(&sessions, rect)).await
}

#[tauri::command]
pub async fn retranslate(
    app: AppHandle,
    results: State<'_, ResultStore>,
    target: String,
) -> CommandResult<TranslateResult> {
    let results = results.inner().clone();
    blocking(move || crate::pipeline::retranslate(&app, &results, &target)).await
}

#[tauri::command]
pub fn cancel_capture(
    app: AppHandle,
    sessions: State<'_, SessionStore>,
    results: State<'_, ResultStore>,
) {
    crate::pipeline::end_capture(&app, &sessions, &results);
}

#[tauri::command]
pub fn close_overlay(
    app: AppHandle,
    sessions: State<'_, SessionStore>,
    results: State<'_, ResultStore>,
) {
    crate::pipeline::end_capture(&app, &sessions, &results);
}

#[tauri::command]
pub fn close_panel(app: AppHandle, results: State<'_, ResultStore>) {
    crate::pipeline::close_panel(&app, &results);
}

#[tauri::command]
pub fn get_panel_result(results: State<'_, ResultStore>) -> CommandResult<Option<TranslateResult>> {
    Ok(results.result())
}

/* ---------------------------------------------------------- settings ---- */

#[tauri::command]
pub fn get_settings() -> CommandResult<Settings> {
    let mut current = settings::load().settings;
    // The registry is the truth for autostart: the user may have removed the
    // entry from Task Manager since we last wrote the file (F2).
    current.start_with_windows = crate::autostart::is_enabled();
    Ok(current)
}

#[tauri::command]
pub fn save_settings(app: AppHandle, mut settings: Settings) -> CommandResult<Settings> {
    settings.normalize();

    // The hotkey applies live (FR-60). If the rebind fails we keep the working
    // binding and persist that, so the stored value never claims something
    // that isn't actually registered.
    let current = app.state::<HotkeyState>().active();
    if current.as_deref() != Some(settings.hotkey.as_str()) {
        let result = hotkey::register(&app, &settings.hotkey);
        if !result.ok && !result.active.is_empty() {
            settings.hotkey = result.active;
        }
        crate::tray::refresh_tooltip(&app);
    }

    settings
        .save()
        .map_err(|e| AppError::internal(format!("settings save failed: {e}")))?;
    if let Some(recovered) = app.try_state::<SettingsRecovered>() {
        recovered
            .0
            .store(false, std::sync::atomic::Ordering::Relaxed);
    }

    // The interface language applies live too: the tray menu and the
    // Settings title switch now; other windows pick it up when next opened.
    let before = crate::i18n::current();
    if crate::i18n::apply(&settings.ui_language) != before {
        crate::tray::refresh_text(&app);
        windows_mgr::refresh_titles(&app);
    }

    let _ = app.emit("otr://settings-changed", &settings);
    Ok(settings)
}

#[tauri::command]
pub fn set_hotkey(app: AppHandle, accelerator: String) -> CommandResult<HotkeyResult> {
    let result = hotkey::register(&app, &accelerator);
    crate::tray::refresh_tooltip(&app);

    if result.ok {
        let mut current = settings::load().settings;
        current.hotkey = result.active.clone();
        if let Err(e) = current.save() {
            warn!(error = %e, "hotkey registered but settings save failed");
        }
    }
    Ok(result)
}

/// Write a key straight to Credential Manager. Never echoed back (FR-62).
/// An empty key clears it.
#[tauri::command]
pub fn set_provider_key(provider: String, key: String) -> CommandResult<()> {
    let id = provider_id(&provider)?;
    let result = if key.trim().is_empty() {
        crate::secrets::clear_key(id)
    } else {
        crate::secrets::set_key(id, &key)
    };
    result.map_err(|e| {
        AppError::new(
            crate::error::ErrorCode::Internal,
            t("Couldn't save the key.", "Anahtar kaydedilemedi."),
        )
        .with_action(t(
            "Try again. Windows Credential Manager refused the write.",
            "Tekrar deneyin. Windows Kimlik Bilgileri Yöneticisi kaydı reddetti.",
        ))
        .with_detail(e.to_string())
    })
}

#[tauri::command]
pub fn has_provider_key(provider: String) -> CommandResult<bool> {
    Ok(crate::secrets::has_key(provider_id(&provider)?))
}

#[tauri::command]
pub fn clear_provider_key(provider: String) -> CommandResult<()> {
    crate::secrets::clear_key(provider_id(&provider)?)
        .map_err(|e| AppError::internal(e.to_string()))
}

/// FR-63: one real round trip with a fixed English sample — never anything
/// from the screen.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> CommandResult<crate::updater::UpdateCheck> {
    crate::updater::check(&app).await
}

/// Downloads, verifies and runs the installer; on success the app exits.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> CommandResult<()> {
    crate::updater::install(&app).await
}

#[tauri::command]
pub async fn test_provider(provider: String) -> CommandResult<ProviderHealth> {
    let id = provider_id(&provider)?;
    blocking(move || {
        let mut current = settings::load().settings;
        current.provider = id.as_str().to_string();
        let target = if crate::translate::lang::same_language(&current.target_language, "en") {
            "tr".to_string()
        } else {
            current.target_language.clone()
        };
        let input = crate::translate::TranslationInput {
            blocks: vec![crate::translate::Block {
                text: "Good morning".into(),
                bbox: Rect::new(0, 0, 1, 1),
                confidence: None,
                line_height: 1,
                background: None,
            }],
            source: Some("en".into()),
            ocr_ms: 0,
        };
        let key = crate::secrets::get_key(id);
        let transport = crate::translate::UreqTransport::shared();
        let result = match crate::translate::build_provider(&current, key, transport) {
            Ok(p) => crate::translate::translate_input(&input, Ok(p.as_ref()), id, &target),
            Err(e) => crate::translate::translate_input(&input, Err(e), id, &target),
        };
        Ok(match result.error {
            Some(error) => ProviderHealth {
                ok: false,
                message: error.message,
            },
            None => ProviderHealth {
                ok: true,
                message: t(
                    format!(
                        "Working — \"Good morning\" → \"{}\"",
                        result.full_translation
                    ),
                    format!(
                        "Çalışıyor — \"Good morning\" → \"{}\"",
                        result.full_translation
                    ),
                ),
            },
        })
    })
    .await
}

#[tauri::command]
pub fn set_autostart(enabled: bool) -> CommandResult<bool> {
    let actual = crate::autostart::set(enabled).map_err(|e| {
        AppError::new(
            crate::error::ErrorCode::Internal,
            t(
                "Couldn't change the startup setting.",
                "Başlangıç ayarı değiştirilemedi.",
            ),
        )
        .with_action(t(
            "Try again, or check Task Manager → Startup apps.",
            "Tekrar deneyin ya da Görev Yöneticisi → Başlangıç uygulamaları'na bakın.",
        ))
        .with_detail(e)
    })?;

    let mut current = settings::load().settings;
    current.start_with_windows = actual;
    if let Err(e) = current.save() {
        warn!(error = %e, "autostart changed but settings save failed");
    }
    Ok(actual)
}

#[tauri::command]
pub fn list_ocr_languages() -> CommandResult<Vec<String>> {
    use crate::ocr::OcrEngine as _;

    // An empty list is a real answer — Settings shows "no OCR language packs
    // detected", which is a state FR-34 expects — but an engine failure is a
    // different thing and must not masquerade as one.
    crate::ocr::default_engine()
        .available_languages()
        .map_err(Into::into)
}

/* ----------------------------------------------------------- utility ---- */

#[tauri::command]
pub fn copy_to_clipboard(text: String) -> CommandResult<()> {
    crate::desktop::copy_text(&text).map_err(|e| {
        AppError::new(
            crate::error::ErrorCode::Internal,
            t("Couldn't copy to the clipboard.", "Panoya kopyalanamadı."),
        )
        .with_action(t(
            "Another app may be holding the clipboard. Try again.",
            "Pano başka bir uygulama tarafından kullanılıyor olabilir. Tekrar deneyin.",
        ))
        .with_detail(e)
    })
}

#[tauri::command]
pub fn open_settings(app: AppHandle) -> CommandResult<()> {
    windows_mgr::open_settings(&app)
        .map_err(|e| AppError::internal(format!("settings window failed: {e}")))
}

/// URLs the app may open. Anything else is refused: an unrestricted "open
/// this URL" command is a phishing primitive (docs/operations/security.md).
const EXTERNAL_ALLOWLIST: &[&str] = &[
    "ms-settings:regionlanguage",
    "https://github.com/erenisci/on-screen-translator",
    "https://www.deepl.com/",
    "https://cloud.google.com/translate",
    "https://portal.libretranslate.com",
    "https://mymemory.translated.net/",
];

pub fn is_allowed_external(url: &str) -> bool {
    EXTERNAL_ALLOWLIST.iter().any(|allowed| {
        url == *allowed
            || (url.starts_with(allowed)
                && (allowed.ends_with('/')
                    || allowed.ends_with(':')
                    || url[allowed.len()..].starts_with(['/', '?', '#'])))
    })
}

#[tauri::command]
pub fn open_external(url: String) -> CommandResult<()> {
    if !is_allowed_external(&url) {
        return Err(AppError::internal(
            "blocked an external url not on the allowlist",
        ));
    }
    crate::desktop::open_url(&url).map_err(AppError::internal)
}

/// Settings' "Quit" button; the same path as the tray's Quit.
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    crate::tray::quit(&app);
}

#[tauri::command]
pub fn get_app_info(app: AppHandle) -> CommandResult<AppInfo> {
    let hotkey = app.state::<HotkeyState>().active();
    let mut degraded_reasons = Vec::new();
    let recovered = app
        .try_state::<SettingsRecovered>()
        .is_some_and(|r| r.0.load(std::sync::atomic::Ordering::Relaxed));
    if recovered {
        degraded_reasons.push(
            t(
                "Your settings file couldn't be read, so the defaults are in use. \
                 The old file was kept as settings.corrupt.json.",
                "Ayar dosyanız okunamadı, bu yüzden varsayılan ayarlar kullanılıyor. \
                 Eski dosya settings.corrupt.json olarak saklandı.",
            )
            .to_string(),
        );
    }
    if hotkey.is_none() {
        degraded_reasons.push(
            t(
                "No shortcut is registered — choose another one below. \
                 The tray icon still works.",
                "Kayıtlı bir kısayol yok — aşağıdan başka bir tane seçin. \
                 Tepsi simgesi yine de çalışır.",
            )
            .to_string(),
        );
    }
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        hotkey: hotkey.unwrap_or_default(),
        degraded_reasons,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_external_allowlist_matches_whole_prefixes_only() {
        assert!(is_allowed_external("ms-settings:regionlanguage"));
        assert!(is_allowed_external(
            "https://github.com/erenisci/on-screen-translator"
        ));
        assert!(is_allowed_external(
            "https://github.com/erenisci/on-screen-translator/issues"
        ));
        assert!(is_allowed_external("https://www.deepl.com/pro-api"));

        assert!(!is_allowed_external(
            "https://github.com/erenisci/on-screen-translator-evil"
        ));
        assert!(!is_allowed_external("https://www.deepl.com.evil.example/"));
        assert!(!is_allowed_external("https://cloud.google.com/translatex"));
        assert!(!is_allowed_external("file:///C:/Windows/System32/cmd.exe"));
        assert!(!is_allowed_external("https://example.com"));
    }
}
