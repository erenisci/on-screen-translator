//! Tauri commands — the contract in docs/api.md.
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
use tauri::{AppHandle, Manager, State};

use crate::capture::{geometry::Rect, MonitorInfo};
use crate::error::{AppError, CommandResult};
use crate::hotkey::{HotkeyResult, HotkeyState};
use crate::i18n::t;
use crate::preferences;
use crate::protocol;
use crate::session::{LastRegion, PanelContent, ResultStore, SessionStore};
use crate::settings::{self, Settings};
use crate::translate::{ProviderId, ProviderStatus, TranslateResult};
use crate::windows_mgr::{self, CurrentPlace, SettingsPlace};

/// Run blocking work off the main thread.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> CommandResult<T> + Send + 'static,
) -> CommandResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        // Not the error itself: it quotes the panic message, which may hold
        // captured text. The place of the panic is in the log.
        .map_err(|_| AppError::internal("worker thread failed"))?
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
    /// The overlay window's own scale factor. Only a fallback: the page
    /// converts with its `devicePixelRatio`, and with this number if that is
    /// unusable (`coords.ts`, ADR-0004).
    pub scale_factor: f64,
    /// The area read last, physical pixels in virtual-desktop space. `null` if
    /// nothing was read yet or it is not completely on these screens.
    pub last_region: Option<Rect>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct AppInfo {
    pub version: String,
    pub hotkey: String,
    /// Why something works less than fully: no shortcut, settings reset.
    pub degraded_reasons: Vec<AppError>,
}

/* ----------------------------------------------------------- capture ---- */

#[tauri::command]
pub fn get_capture_frame(
    app: AppHandle,
    sessions: State<'_, SessionStore>,
    last: State<'_, LastRegion>,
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
            last_region: last.on(&session.topology.monitors),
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
pub fn close_panel(
    app: AppHandle,
    sessions: State<'_, SessionStore>,
    results: State<'_, ResultStore>,
) {
    crate::pipeline::dismiss_panel(&app, &sessions, &results);
}

#[tauri::command]
pub fn get_panel_content(results: State<'_, ResultStore>) -> CommandResult<PanelContent> {
    Ok(results.content())
}

/// `async` although it is quick: a window built inside a plain command, on the
/// main thread, blocks WebView2 and with it the whole program.
#[tauri::command]
pub async fn show_panel(app: AppHandle, results: State<'_, ResultStore>) -> CommandResult<()> {
    let results = results.inner().clone();
    blocking(move || crate::pipeline::show_panel(&app, &results)).await
}

/* ---------------------------------------------------------- settings ---- */

#[tauri::command]
pub fn get_settings() -> CommandResult<Settings> {
    Ok(preferences::current())
}

/// Only the fields that changed. A window cannot write back old values.
#[tauri::command]
pub fn update_settings(app: AppHandle, patch: settings::Patch) -> CommandResult<Settings> {
    preferences::apply_patch(&app, patch)
}

#[tauri::command]
pub fn set_hotkey(app: AppHandle, accelerator: String) -> CommandResult<HotkeyResult> {
    Ok(preferences::set_hotkey(&app, &accelerator))
}

/// Write a key straight to Credential Manager. Never echoed back (FR-62).
/// An empty key clears it. A key for a service with an address of one's own is
/// saved for the address that is set now, so that one has to be usable.
#[tauri::command]
pub fn set_provider_key(provider: String, key: String) -> CommandResult<()> {
    let id = provider_id(&provider)?;
    let result = if key.trim().is_empty() {
        crate::secrets::clear_key(id)
    } else {
        // Saved for the address in force, never for one of the defaults.
        let chosen = settings::for_translation();
        let address = if chosen.known {
            crate::translate::key_address(&chosen.settings, id)
        } else {
            Err(crate::translate::TranslateError::SettingsUnreadable)
        }
        .map_err(|e| crate::error::translate_error(e, id))?;
        crate::secrets::set_key(id, &key, address.as_deref())
    };
    result.map_err(|e| {
        AppError::new(
            crate::error::ErrorCode::Internal,
            t("The key could not be saved.", "Anahtar kaydedilemedi."),
        )
        .with_action(t(
            "Windows Credential Manager did not take it. Try again.",
            "Windows Kimlik Bilgileri Yöneticisi kabul etmedi. Yeniden deneyin.",
        ))
        .with_detail(e.to_string())
    })
}

/// How a service stands: key, address, what is missing. No request.
#[tauri::command]
pub fn get_provider_status(provider: String) -> CommandResult<ProviderStatus> {
    Ok(status_of(provider_id(&provider)?))
}

fn status_of(id: ProviderId) -> ProviderStatus {
    let settings = settings::load().settings;
    crate::translate::provider_status(&settings, id, crate::secrets::get_key(id))
}

#[tauri::command]
pub fn clear_provider_key(provider: String) -> CommandResult<()> {
    crate::secrets::clear_key(provider_id(&provider)?).map_err(|e| {
        AppError::new(
            crate::error::ErrorCode::Internal,
            t("The key could not be removed.", "Anahtar silinemedi."),
        )
        .with_action(t(
            "Try again, or remove it in Windows Credential Manager.",
            "Yeniden deneyin ya da Windows Kimlik Bilgileri Yöneticisi'nden silin.",
        ))
        .with_detail(e.to_string())
    })
}

/// One request to GitHub, only when the button is pressed (ADR-0010).
#[tauri::command]
pub async fn check_update(app: AppHandle) -> CommandResult<crate::updater::UpdateCheck> {
    crate::updater::check(&app).await
}

/// Downloads, verifies and runs the installer; on success the app exits.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> CommandResult<()> {
    crate::updater::install(&app).await
}

/// FR-63: one real round trip with a fixed English sample — never anything
/// from the screen.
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
                room: Default::default(),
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
                    format!("It works. Good morning → {}", result.full_translation),
                    format!("Çalışıyor. Good morning → {}", result.full_translation),
                ),
            },
        })
    })
    .await
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> CommandResult<bool> {
    preferences::set_autostart(&app, enabled)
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
            t("Could not copy.", "Kopyalanamadı."),
        )
        .with_action(t(
            "Another app may be using the clipboard. Try again.",
            "Panoyu başka bir uygulama kullanıyor olabilir. Yeniden deneyin.",
        ))
        .with_detail(e)
    })
}

/// `async` for the same reason as `show_panel`.
#[tauri::command]
pub async fn open_settings(app: AppHandle, place: Option<SettingsPlace>) -> CommandResult<()> {
    blocking(move || crate::pipeline::open_settings(&app, place)).await
}

#[tauri::command]
pub fn close_settings(app: AppHandle) {
    windows_mgr::close_settings(&app);
}

/// Where the page begins. It asks once, when it starts.
#[tauri::command]
pub fn get_settings_place(place: State<'_, CurrentPlace>) -> SettingsPlace {
    place.get()
}

/// The folder holds shapes and timings only (invariant 5).
#[tauri::command]
pub fn open_log_folder() -> CommandResult<()> {
    crate::desktop::open_url(&crate::logging::log_dir().to_string_lossy())
        .map_err(AppError::internal)
}

/// URLs the app may open. Anything else is refused: an unrestricted "open
/// this URL" command is a phishing primitive (docs/security.md).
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

/// Ends a capture that is open: the overlay lies in front of everything and
/// would hide what was just opened.
#[tauri::command]
pub fn open_external(
    app: AppHandle,
    sessions: State<'_, SessionStore>,
    results: State<'_, ResultStore>,
    url: String,
) -> CommandResult<()> {
    if !is_allowed_external(&url) {
        return Err(AppError::internal(
            "blocked an external url not on the allowlist",
        ));
    }
    // First opened, then closed: while the overlay has the keyboard, Windows
    // lets the new window come to the front.
    crate::desktop::open_url(&url).map_err(AppError::internal)?;
    if sessions.is_active() {
        crate::pipeline::end_capture(&app, &sessions, &results);
    }
    Ok(())
}

/// Settings' "Quit" button; the same path as the tray's Quit.
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    crate::tray::quit(&app);
}

#[tauri::command]
pub fn get_app_info(app: AppHandle) -> CommandResult<AppInfo> {
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        hotkey: app.state::<HotkeyState>().active().unwrap_or_default(),
        degraded_reasons: preferences::degraded(&app),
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

    #[test]
    fn a_panic_in_a_worker_tells_the_window_nothing_of_its_message() {
        let error = tauri::async_runtime::block_on(blocking::<()>(|| {
            panic!("{}", String::from("private words"))
        }))
        .unwrap_err();
        assert!(!serde_json::to_string(&error).unwrap().contains("private"));
    }
}
