//! The error taxonomy that crosses the IPC boundary.
//!
//! Two rules from docs/operations/error-handling.md shape this file:
//!
//! 1. **Errors are typed, not strings.** The UI matches on `ErrorCode` and
//!    never parses a message, so a new failure mode means a new code.
//! 2. **Every user-facing error names the cause AND the next action.**
//!    "Translation failed" is not acceptable.
//!
//! Module-local error types (`CaptureError`, `OcrError`, ...) stay local and
//! are mapped to `AppError` exactly once, here, so user-facing copy lives in
//! one place instead of scattered through the codebase.

use serde::{Deserialize, Serialize};

use crate::i18n::t;

/// Stable, machine-readable. Generated into `src/lib/types.gen.ts`; keep the
/// table in docs/architecture/api.md in step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub enum ErrorCode {
    CaptureFailed,
    NoTextFound,
    OcrLangMissing,
    OcrFailed,
    ProviderUnconfigured,
    ProviderAuth,
    ProviderRateLimit,
    ProviderUnavailable,
    HotkeyConflict,
    SettingsCorrupt,
    UpdateFailed,
    Internal,
}

/// What the frontend receives from every rejected command.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct AppError {
    pub code: ErrorCode,
    /// User-facing: what happened.
    pub message: String,
    /// User-facing: what to do about it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub action_url: Option<String>,
    /// Technical context for the log. Never shown by default.
    ///
    /// MUST NOT contain an API key, captured text, image data, or a user path
    /// outside the app's own directory (docs/operations/logging.md).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub detail: Option<String>,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            action: None,
            action_url: None,
            detail: None,
        }
    }

    pub fn with_action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    pub fn with_action_url(mut self, url: impl Into<String>) -> Self {
        self.action_url = Some(url.into());
        self
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::Internal,
            t(
                "Something went wrong inside the app.",
                "Uygulamanın içinde bir sorun oluştu.",
            ),
        )
        .with_action(t(
            "Try again. If it keeps happening, open the log from the tray menu.",
            "Tekrar deneyin. Sürerse, simge menüsünden günlük klasörünü açın.",
        ))
        .with_detail(detail)
    }

    pub fn capture_failed(detail: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::CaptureFailed,
            t("Couldn't capture the screen.", "Ekran görüntüsü alınamadı."),
        )
        // TD-07: exclusive fullscreen is the usual cause, and switching to
        // borderless is the only thing the user can actually do about it.
        .with_action(t(
            "If a game or video player is running fullscreen, try borderless windowed mode.",
            "Tam ekranda bir oyun ya da video oynatıcı varsa, kenarlıksız pencere moduna geçin.",
        ))
        .with_detail(detail)
    }

    /// Not every empty result is a failure: pointing at a blank area is normal
    /// use, so this stays a quiet, actionable message (FR-35).
    pub fn no_text_found() -> Self {
        Self::new(
            ErrorCode::NoTextFound,
            t(
                "No text found in that selection.",
                "Seçilen alanda yazı bulunamadı.",
            ),
        )
        .with_action(t(
            "Try selecting a slightly larger area.",
            "Biraz daha geniş bir alan seçmeyi deneyin.",
        ))
    }

    /// Not implemented yet — used while a milestone is still open.
    ///
    /// Better than a missing command, which surfaces to the user as an opaque
    /// "command not found" with no hint that the feature simply isn't built.
    pub fn not_implemented(what: &str, milestone: &str) -> Self {
        Self::new(
            ErrorCode::Internal,
            t(
                format!("{what} isn't implemented yet."),
                format!("{what} henüz yapılmadı."),
            ),
        )
        .with_action(t(
            format!("This arrives in {milestone}. See docs/project/roadmap.md."),
            format!("{milestone} ile gelecek. Bkz. docs/project/roadmap.md."),
        ))
        .with_detail(format!("unimplemented: {what} ({milestone})"))
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{:?}] {}", self.code, self.message)?;
        if let Some(detail) = &self.detail {
            write!(f, " ({detail})")?;
        }
        Ok(())
    }
}

impl std::error::Error for AppError {}

/// Commands return this. Tauri serializes the `AppError` into the promise
/// rejection, which `toAppError` in `src/lib/ipc.ts` narrows back to a type.
pub type CommandResult<T> = Result<T, AppError>;

/// Failures inside the capture layer, before they get user-facing copy.
#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("no monitors reported by the system")]
    NoMonitors,

    #[error("virtual desktop has no area")]
    EmptyDesktop,

    #[error("selection lies outside the captured frame")]
    SelectionOutsideFrame,

    #[error("selection is too small to be intentional")]
    SelectionTooSmall,

    #[error("no capture session is active")]
    NoSession,

    #[error("win32 {call} failed: {detail}")]
    Win32 { call: &'static str, detail: String },

    #[error("frame is {actual} bytes, expected {expected}")]
    FrameSizeMismatch { actual: usize, expected: usize },

    #[error("the screen grab came back entirely black, twice")]
    BlankFrame,
}

impl From<CaptureError> for AppError {
    fn from(err: CaptureError) -> Self {
        match err {
            // The user can act on these two, so they get their own copy.
            CaptureError::SelectionTooSmall => AppError::new(
                ErrorCode::CaptureFailed,
                t(
                    "That selection was too small to read.",
                    "Seçilen alan okunamayacak kadar küçük.",
                ),
            )
            .with_action(t(
                "Drag a box around the text you want translated.",
                "Çevirmek istediğiniz yazının çevresine bir kutu çizin.",
            )),

            CaptureError::SelectionOutsideFrame => AppError::new(
                ErrorCode::CaptureFailed,
                t(
                    "That selection is outside the captured screen.",
                    "Seçilen alan yakalanan ekranın dışında.",
                ),
            )
            .with_action(t(
                "Press the hotkey again and reselect.",
                "Kısayola yeniden basıp tekrar seçin.",
            )),

            // TD-07: not "no text found" — we never saw the screen at all.
            err @ CaptureError::BlankFrame => AppError::new(
                ErrorCode::CaptureFailed,
                t(
                    "Windows returned a black image of the screen.",
                    "Windows ekranın siyah bir görüntüsünü verdi.",
                ),
            )
            .with_action(t(
                "Press the hotkey again. If a game or video is in exclusive fullscreen, \
                 switch it to borderless windowed mode.",
                "Kısayola yeniden basın. Tam ekranda bir oyun ya da video varsa \
                 kenarlıksız pencere moduna geçin.",
            ))
            .with_detail(err.to_string()),

            // The rest are environmental or our own bugs: one honest message,
            // with the specifics kept for the log.
            other => AppError::capture_failed(other.to_string()),
        }
    }
}

/// The Windows language setting. The only external URL the OCR errors offer,
/// and it is on the allowlist in `ipc::open_external` for that reason.
const WINDOWS_LANGUAGE_SETTINGS: &str = "ms-settings:regionlanguage";

impl From<crate::ocr::OcrError> for AppError {
    fn from(err: crate::ocr::OcrError) -> Self {
        use crate::ocr::OcrError;

        match err {
            // FR-34: the most likely OCR failure by far, and the one the user
            // can actually fix — so it names the language and links to the
            // place that installs it.
            OcrError::LanguageUnavailable { requested } => AppError::new(
                ErrorCode::OcrLangMissing,
                t(
                    format!("Windows can't recognize text in \"{requested}\" yet."),
                    format!("Windows henüz \"{requested}\" dilindeki yazıyı tanıyamıyor."),
                ),
            )
            .with_action(t(
                "Install that language's text-recognition pack in Windows language settings, \
                 then try again.",
                "Windows dil ayarlarından o dilin metin tanıma paketini yükleyip tekrar deneyin.",
            ))
            .with_action_url(WINDOWS_LANGUAGE_SETTINGS),

            OcrError::NoLanguages => AppError::new(
                ErrorCode::OcrLangMissing,
                t(
                    "Windows has no text-recognition pack installed.",
                    "Windows'ta yüklü bir metin tanıma paketi yok.",
                ),
            )
            .with_action(t(
                "Add a language with optical character recognition in Windows language settings, \
                 then try again.",
                "Windows dil ayarlarından optik karakter tanıma özellikli bir dil ekleyip \
                 tekrar deneyin.",
            ))
            .with_action_url(WINDOWS_LANGUAGE_SETTINGS),

            // FR-35: pointing at a blank area is normal use, not an error.
            OcrError::NoText => AppError::no_text_found(),

            OcrError::ImageTooLarge { width, height, max } => AppError::new(
                ErrorCode::OcrFailed,
                t(
                    "That selection is too large to read in one pass.",
                    "Seçilen alan tek seferde okunamayacak kadar büyük.",
                ),
            )
            .with_action(t("Select a smaller area.", "Daha küçük bir alan seçin."))
            .with_detail(format!("{width}x{height} exceeds the engine maximum {max}")),

            other => AppError::new(
                ErrorCode::OcrFailed,
                t(
                    "Couldn't read the text in that selection.",
                    "Seçilen alandaki yazı okunamadı.",
                ),
            )
            .with_action(t(
                "Try again, or drag a slightly larger box around the text.",
                "Tekrar deneyin ya da yazının çevresine biraz daha geniş bir kutu çizin.",
            ))
            .with_detail(other.to_string()),
        }
    }
}

/// Map a provider failure to user-facing copy.
///
/// Every message names the provider (the user may have several configured
/// over time) and every one says what to do. None mentions that the source
/// text is safe: the UI shows that, which is more convincing than saying it.
pub fn translate_error(
    err: crate::translate::TranslateError,
    provider: crate::translate::ProviderId,
) -> AppError {
    use crate::translate::{ProviderId, TranslateError};

    let name = provider.display_name();
    let detail = format!("{}: {err}", provider.as_str());

    match err {
        TranslateError::Unconfigured(reason) => {
            AppError::new(ErrorCode::ProviderUnconfigured, reason).with_action(t(
                "Open Settings → Translation to finish setting it up.",
                "Kurulumu tamamlamak için Ayarlar → Çeviri bölümünü açın.",
            ))
        }
        TranslateError::Auth => AppError::new(
            ErrorCode::ProviderAuth,
            t(
                format!("{name} didn't accept the API key."),
                format!("{name} API anahtarını kabul etmedi."),
            ),
        )
        .with_action(t(
            "Check the key in Settings → Translation, then use Test connection.",
            "Ayarlar → Çeviri'deki anahtarı kontrol edip \"Bağlantıyı test et\"e basın.",
        )),
        TranslateError::QuotaExceeded if provider == ProviderId::MyMemory => AppError::new(
            ErrorCode::ProviderRateLimit,
            t(
                "Today's free translation allowance is used up.",
                "Bugünkü ücretsiz çeviri hakkı doldu.",
            ),
        )
        .with_action(t(
            "Add your email in Settings → Translation to raise the free daily limit tenfold, \
             or try again tomorrow.",
            "Günlük ücretsiz sınırı on katına çıkarmak için Ayarlar → Çeviri'ye e-postanızı \
             ekleyin ya da yarın tekrar deneyin.",
        )),
        TranslateError::QuotaExceeded => AppError::new(
            ErrorCode::ProviderRateLimit,
            t(
                format!("Your {name} quota is used up."),
                format!("{name} kotanız doldu."),
            ),
        )
        .with_action(t(
            "Check your plan with the provider, or switch provider in Settings.",
            "Servisteki planınızı kontrol edin ya da Ayarlar'dan başka bir servis seçin.",
        )),
        TranslateError::RateLimited => AppError::new(
            ErrorCode::ProviderRateLimit,
            t(
                format!("{name} is getting too many requests right now."),
                format!("{name} şu anda çok fazla istek alıyor."),
            ),
        )
        .with_action(t(
            "Wait a few seconds and select the text again.",
            "Birkaç saniye bekleyip yazıyı yeniden seçin.",
        )),
        TranslateError::UnsupportedLanguage(_) => AppError::new(
            ErrorCode::ProviderUnavailable,
            t(
                format!("{name} can't translate between these two languages."),
                format!("{name} bu iki dil arasında çeviri yapamıyor."),
            ),
        )
        .with_action(t(
            "Pick another target language, or another provider in Settings.",
            "Başka bir hedef dil ya da Ayarlar'dan başka bir servis seçin.",
        )),
        TranslateError::Network(_) => AppError::new(
            ErrorCode::ProviderUnavailable,
            t(
                format!("Couldn't reach {name}."),
                format!("{name} servisine ulaşılamadı."),
            ),
        )
        .with_action(t(
            "Check your internet connection, then select the text again.",
            "İnternet bağlantınızı kontrol edip yazıyı yeniden seçin.",
        )),
        TranslateError::Http(_) | TranslateError::BadResponse(_) => AppError::new(
            ErrorCode::ProviderUnavailable,
            t(
                format!("{name} didn't give a usable answer."),
                format!("{name} kullanılabilir bir yanıt vermedi."),
            ),
        )
        .with_action(t(
            "Try again in a moment, or switch provider in Settings.",
            "Biraz sonra tekrar deneyin ya da Ayarlar'dan başka bir servis seçin.",
        )),
    }
    .with_detail(detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR-0009: every user-facing error exists in Turkish, and is not just
    /// the English copy.
    #[test]
    fn every_user_facing_error_is_translated() {
        use crate::i18n::{with_lang, Lang};
        use crate::translate::{ProviderId, TranslateError};

        let build = || -> Vec<AppError> {
            let mut all: Vec<AppError> = vec![
                AppError::internal("x"),
                AppError::capture_failed("x"),
                AppError::no_text_found(),
                CaptureError::SelectionTooSmall.into(),
                CaptureError::SelectionOutsideFrame.into(),
                CaptureError::BlankFrame.into(),
                crate::ocr::OcrError::NoLanguages.into(),
                crate::ocr::OcrError::LanguageUnavailable {
                    requested: "ja".into(),
                }
                .into(),
                crate::ocr::OcrError::ImageTooLarge {
                    width: 1,
                    height: 1,
                    max: 1,
                }
                .into(),
            ];
            for err in [
                TranslateError::Auth,
                TranslateError::QuotaExceeded,
                TranslateError::RateLimited,
                TranslateError::UnsupportedLanguage("x".into()),
                TranslateError::Network("x".into()),
                TranslateError::Http(500),
            ] {
                all.push(translate_error(err, ProviderId::DeepL));
            }
            all.push(translate_error(
                TranslateError::QuotaExceeded,
                ProviderId::MyMemory,
            ));
            all
        };

        let english = with_lang(Lang::En, build);
        let turkish = with_lang(Lang::Tr, build);
        for (en, tr) in english.iter().zip(&turkish) {
            assert!(!tr.message.is_empty());
            assert_ne!(en.message, tr.message, "untranslated: {}", en.message);
            assert_eq!(en.action.is_some(), tr.action.is_some());
            if let (Some(a), Some(b)) = (&en.action, &tr.action) {
                assert_ne!(a, b, "untranslated action: {a}");
            }
            // Codes are the machine contract and never change with language.
            assert_eq!(en.code, tr.code);
        }
    }

    #[test]
    fn every_translation_error_names_an_action_and_hides_internals() {
        use crate::translate::{ProviderId, TranslateError};

        let errors = [
            TranslateError::Unconfigured("DeepL needs an API key.".into()),
            TranslateError::Auth,
            TranslateError::RateLimited,
            TranslateError::QuotaExceeded,
            TranslateError::UnsupportedLanguage("x".into()),
            TranslateError::Network("Dns Failed".into()),
            TranslateError::Http(503),
            TranslateError::BadResponse("no translations array".into()),
        ];
        for provider in ProviderId::ALL {
            for err in errors.clone() {
                let app = translate_error(err, provider);
                assert!(app.action.is_some(), "no action for {}", app.message);
                assert!(!app.message.contains("503"));
                assert!(!app.message.contains("Dns"));
                assert!(app.detail.is_some());
            }
        }
    }

    #[test]
    fn the_free_tier_running_out_tells_the_user_how_to_raise_it() {
        use crate::translate::{ProviderId, TranslateError};
        let app = translate_error(TranslateError::QuotaExceeded, ProviderId::MyMemory);
        assert_eq!(app.code, ErrorCode::ProviderRateLimit);
        assert!(app.action.unwrap().contains("email"));
    }

    #[test]
    fn error_codes_serialize_to_the_wire_format_the_ui_matches_on() {
        // These strings are a contract with src/lib/types.ts. Changing one
        // without changing the other breaks error handling silently.
        let cases = [
            (ErrorCode::CaptureFailed, "\"CAPTURE_FAILED\""),
            (ErrorCode::NoTextFound, "\"NO_TEXT_FOUND\""),
            (ErrorCode::OcrLangMissing, "\"OCR_LANG_MISSING\""),
            (ErrorCode::OcrFailed, "\"OCR_FAILED\""),
            (ErrorCode::ProviderUnconfigured, "\"PROVIDER_UNCONFIGURED\""),
            (ErrorCode::ProviderAuth, "\"PROVIDER_AUTH\""),
            (ErrorCode::ProviderRateLimit, "\"PROVIDER_RATE_LIMIT\""),
            (ErrorCode::ProviderUnavailable, "\"PROVIDER_UNAVAILABLE\""),
            (ErrorCode::HotkeyConflict, "\"HOTKEY_CONFLICT\""),
            (ErrorCode::SettingsCorrupt, "\"SETTINGS_CORRUPT\""),
            (ErrorCode::Internal, "\"INTERNAL\""),
        ];
        for (code, expected) in cases {
            assert_eq!(serde_json::to_string(&code).unwrap(), expected);
        }
    }

    #[test]
    fn app_error_serializes_in_camel_case_and_omits_empty_fields() {
        let err = AppError::new(ErrorCode::NoTextFound, "nothing here");
        let json = serde_json::to_string(&err).unwrap();
        assert_eq!(json, r#"{"code":"NO_TEXT_FOUND","message":"nothing here"}"#);

        let err = err.with_action_url("https://example.invalid");
        let json = serde_json::to_string(&err).unwrap();
        assert!(json.contains(r#""actionUrl":"https://example.invalid""#));
    }

    #[test]
    fn every_actionable_capture_error_tells_the_user_what_to_do() {
        for err in [
            CaptureError::SelectionTooSmall,
            CaptureError::SelectionOutsideFrame,
            CaptureError::NoMonitors,
            CaptureError::EmptyDesktop,
            CaptureError::BlankFrame,
        ] {
            let app: AppError = err.into();
            assert!(
                app.action.is_some(),
                "user-facing error without an action: {}",
                app.message
            );
        }
    }

    #[test]
    fn internal_details_are_kept_out_of_the_user_message() {
        let err = AppError::capture_failed("BitBlt returned 0, GetLastError=5");
        assert!(!err.message.contains("BitBlt"));
        assert!(err.detail.unwrap().contains("BitBlt"));
    }

    #[test]
    fn a_missing_language_pack_names_it_and_links_to_the_windows_setting() {
        let err: AppError = crate::ocr::OcrError::LanguageUnavailable {
            requested: "ja".into(),
        }
        .into();

        assert_eq!(err.code, ErrorCode::OcrLangMissing);
        assert!(err.message.contains("\"ja\""));
        assert_eq!(err.action_url.as_deref(), Some(WINDOWS_LANGUAGE_SETTINGS));
    }

    #[test]
    fn an_empty_recognition_is_the_quiet_no_text_message_not_an_ocr_failure() {
        // FR-35: selecting a blank area is normal use. Reporting it as an
        // engine failure would teach the user the tool is broken.
        let err: AppError = crate::ocr::OcrError::NoText.into();
        assert_eq!(err.code, ErrorCode::NoTextFound);
        assert!(err.action.is_some());
    }

    #[test]
    fn an_engine_failure_keeps_the_hresult_out_of_the_user_message() {
        let err: AppError = crate::ocr::OcrError::Engine {
            call: "RecognizeAsync",
            detail: "The parameter is incorrect. (-2147024809)".into(),
        }
        .into();

        assert_eq!(err.code, ErrorCode::OcrFailed);
        assert!(!err.message.contains("RecognizeAsync"));
        assert!(err.detail.unwrap().contains("RecognizeAsync"));
    }

    #[test]
    fn every_ocr_error_tells_the_user_what_to_do() {
        for err in [
            crate::ocr::OcrError::NoLanguages,
            crate::ocr::OcrError::NoText,
            crate::ocr::OcrError::ImageTooLarge {
                width: 20_000,
                height: 9_000,
                max: 10_000,
            },
            crate::ocr::OcrError::Engine {
                call: "RecognizeAsync",
                detail: "boom".into(),
            },
        ] {
            let app: AppError = err.into();
            assert!(
                app.action.is_some(),
                "user-facing error without an action: {}",
                app.message
            );
        }
    }
}
