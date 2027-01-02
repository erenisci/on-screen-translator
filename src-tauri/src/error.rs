//! The error taxonomy that crosses the IPC boundary.
//!
//! Two rules from docs/architecture.md shape this file:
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

use crate::i18n::{language_name, t};

/// Stable, machine-readable. Generated into `src/lib/types.gen.ts`; keep the
/// table in docs/api.md in step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub enum ErrorCode {
    CaptureFailed,
    NoTextFound,
    OcrLangMissing,
    OcrFailed,
    ProviderUnconfigured,
    ProviderAddress,
    ProviderAuth,
    ProviderRateLimit,
    ProviderUnavailable,
    HotkeyConflict,
    SettingsCorrupt,
    UpdateFailed,
    Internal,
}

/// The one button that fits a fault. The core decides which, because it knows
/// the cause; the page only draws it (docs/site.md, Panel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub enum Remedy {
    TryAgain,
    OpenSettings,
    OpenLanguageSettings,
    ChangeShortcut,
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
    /// Missing when no button helps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub remedy: Option<Remedy>,
    /// Technical context for the log. Never shown by default.
    ///
    /// MUST NOT contain an API key, captured text, image data, or a user path
    /// outside the app's own directory (docs/security.md).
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
            remedy: None,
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

    pub fn with_remedy(mut self, remedy: Remedy) -> Self {
        self.remedy = Some(remedy);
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
                "Something went wrong in the app.",
                "Uygulamada bir sorun oluştu.",
            ),
        )
        .with_action(t(
            "Try again. If it keeps happening, quit the app and start it again.",
            "Yeniden deneyin. Düzelmezse uygulamadan çıkıp yeniden açın.",
        ))
        .with_detail(detail)
    }

    pub fn capture_failed(detail: impl Into<String>) -> Self {
        Self::no_picture(
            t(
                "Could not take a picture of the screen.",
                "Ekran görüntüsü alınamadı.",
            ),
            detail,
        )
    }

    /// TD-07: a fullscreen game or protected video is the usual cause, and
    /// leaving fullscreen is the only thing the person can do about it.
    fn no_picture(message: &str, detail: impl Into<String>) -> Self {
        Self::new(ErrorCode::CaptureFailed, message)
            .with_action(t(
                "If a game or video fills the screen, switch it to borderless or windowed mode. \
                 Then press the shortcut again.",
                "Tam ekran bir oyun ya da video açıksa kenarlıksız ya da pencere moduna alın, \
                 sonra kısayola yeniden basın.",
            ))
            .with_detail(detail)
    }

    /// Not every empty result is a failure: pointing at a blank area is normal
    /// use, so this stays a quiet, actionable message (FR-35).
    pub fn no_text_found() -> Self {
        Self::new(
            ErrorCode::NoTextFound,
            t("No text found here.", "Burada yazı bulunamadı."),
        )
        .with_action(t(
            "Draw the box a little larger.",
            "Kutuyu biraz daha geniş çizin.",
        ))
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
                    "This box is too small to read.",
                    "Bu kutu okunamayacak kadar küçük.",
                ),
            )
            .with_action(t(
                "Draw it around the whole text.",
                "Kutuyu yazının tamamının çevresine çizin.",
            )),

            CaptureError::SelectionOutsideFrame => AppError::new(
                ErrorCode::CaptureFailed,
                t(
                    "This box is outside the screen.",
                    "Bu kutu ekranın dışında kalıyor.",
                ),
            )
            .with_action(t("Press the shortcut again.", "Kısayola yeniden basın.")),

            // TD-07: not "no text found" — we never saw the screen at all.
            err @ CaptureError::BlankFrame => AppError::no_picture(
                t(
                    "The picture of the screen came out black.",
                    "Ekran görüntüsü simsiyah çıktı.",
                ),
                err.to_string(),
            ),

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
            OcrError::LanguageUnavailable { requested } => {
                let language = language_name(&requested);
                AppError::new(
                    ErrorCode::OcrLangMissing,
                    t(
                        format!("Windows cannot read {language} yet."),
                        format!("Windows henüz {language} okuyamıyor."),
                    ),
                )
                .with_action(t(
                    "Add the language in Windows, then draw the box again.",
                    "Dili Windows'a ekleyin, sonra kutuyu yeniden çizin.",
                ))
                .with_action_url(WINDOWS_LANGUAGE_SETTINGS)
                .with_remedy(Remedy::OpenLanguageSettings)
            }

            OcrError::NoLanguages => AppError::new(
                ErrorCode::OcrLangMissing,
                t(
                    "Windows has no language for reading text yet.",
                    "Windows'ta yazı okumak için yüklü dil yok.",
                ),
            )
            .with_action(t(
                "Add one in Windows, then draw the box again.",
                "Windows'a bir dil ekleyin, sonra kutuyu yeniden çizin.",
            ))
            .with_action_url(WINDOWS_LANGUAGE_SETTINGS)
            .with_remedy(Remedy::OpenLanguageSettings),

            // FR-35: pointing at a blank area is normal use, not an error.
            OcrError::NoText => AppError::no_text_found(),

            OcrError::ImageTooLarge { width, height, max } => AppError::new(
                ErrorCode::OcrFailed,
                t(
                    "This box is too large to read at once.",
                    "Bu kutu tek seferde okunamayacak kadar büyük.",
                ),
            )
            .with_action(t("Draw a smaller one.", "Daha küçük bir kutu çizin."))
            .with_detail(format!("{width}x{height} exceeds the engine maximum {max}")),

            other => AppError::new(
                ErrorCode::OcrFailed,
                t("The text could not be read.", "Yazı okunamadı."),
            )
            .with_action(t(
                "Draw the box again, a little larger.",
                "Kutuyu biraz daha geniş, yeniden çizin.",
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
            AppError::new(ErrorCode::ProviderUnconfigured, reason)
                .with_action(t(
                    "Enter it in Settings. The text that was read is below.",
                    "Ayarlar'da girin. Okunan yazı aşağıda duruyor.",
                ))
                .with_remedy(Remedy::OpenSettings)
        }
        TranslateError::UnknownService => AppError::new(
            ErrorCode::ProviderUnconfigured,
            t(
                "This version does not know the service in your settings. Nothing was sent.",
                "Bu sürüm, ayarlarınızdaki çeviri servisini tanımıyor. Hiçbir şey gönderilmedi.",
            ),
        )
        .with_action(t(
            "Choose a service in Settings. The text that was read is below.",
            "Ayarlar'da bir servis seçin. Okunan yazı aşağıda duruyor.",
        ))
        .with_remedy(Remedy::OpenSettings),
        TranslateError::SettingsUnreadable => AppError::new(
            ErrorCode::SettingsCorrupt,
            t(
                "Your settings cannot be read right now. Nothing was sent.",
                "Ayarlarınız şu anda okunamıyor. Hiçbir şey gönderilmedi.",
            ),
        )
        .with_action(t(
            "Try again in a moment. If it keeps happening, quit the app and start it again, \
             then check your settings.",
            "Biraz sonra yeniden deneyin. Düzelmezse uygulamadan çıkıp yeniden açın, sonra \
             ayarlarınızı kontrol edin.",
        ))
        .with_remedy(Remedy::TryAgain),
        TranslateError::Address(fault) => address_error(fault),
        TranslateError::KeyForOtherAddress => AppError::new(
            ErrorCode::ProviderUnconfigured,
            t(
                "The server needs a key. The saved one is for another server and was not sent.",
                "Sunucu bir anahtar istiyor. Kayıtlı anahtar başka bir sunucunun, bu yüzden \
                 gönderilmedi.",
            ),
        )
        .with_action(t(
            "Enter the key for this server in Settings.",
            "Ayarlar'da bu sunucunun anahtarını girin.",
        ))
        .with_remedy(Remedy::OpenSettings),
        TranslateError::Auth => AppError::new(
            ErrorCode::ProviderAuth,
            t(
                format!("{name} did not accept the key."),
                format!("{name} anahtarı kabul etmedi."),
            ),
        )
        .with_action(t(
            "Check the key in Settings.",
            "Ayarlar'daki anahtarı kontrol edin.",
        ))
        .with_remedy(Remedy::OpenSettings),
        TranslateError::QuotaExceeded if provider == ProviderId::MyMemory => AppError::new(
            ErrorCode::ProviderRateLimit,
            t(
                "Today's free translations are used up.",
                "Bugünkü ücretsiz çeviri hakkı doldu.",
            ),
        )
        .with_action(t(
            "Add your email in Settings for ten times as much, or try again tomorrow.",
            "E-postanızı Ayarlar'a eklerseniz hak on katına çıkar. Yoksa yarın yeniden deneyin.",
        ))
        .with_remedy(Remedy::OpenSettings),
        TranslateError::QuotaExceeded => AppError::new(
            ErrorCode::ProviderRateLimit,
            t(
                format!("{name} says your allowance is used up."),
                format!("{name} kullanım hakkınızın dolduğunu bildirdi."),
            ),
        )
        .with_action(t(
            "Check your plan there, or choose another service in Settings.",
            "Oradaki planınıza bakın ya da Ayarlar'da başka bir servis seçin.",
        ))
        .with_remedy(Remedy::OpenSettings),
        TranslateError::RateLimited => AppError::new(
            ErrorCode::ProviderRateLimit,
            t(
                format!("{name} is busy right now."),
                format!("{name} şu anda çok yoğun."),
            ),
        )
        .with_action(t(
            "Wait a few seconds, then try again.",
            "Birkaç saniye bekleyip yeniden deneyin.",
        ))
        .with_remedy(Remedy::TryAgain),
        // No button: the language select stands right above this message.
        TranslateError::UnsupportedLanguage(_) => AppError::new(
            ErrorCode::ProviderUnavailable,
            t(
                format!("{name} cannot translate between these two languages."),
                format!("{name} bu iki dil arasında çeviri yapamıyor."),
            ),
        )
        .with_action(t(
            "Choose another language above, or another service in Settings.",
            "Yukarıdan başka bir dil ya da Ayarlar'da başka bir servis seçin.",
        )),
        TranslateError::Network(_) => AppError::new(
            ErrorCode::ProviderUnavailable,
            t(
                format!("{name} cannot be reached."),
                format!("{name} ile bağlantı kurulamadı."),
            ),
        )
        .with_action(match provider {
            // Often a server of one's own, which the internet has no part in.
            ProviderId::LibreTranslate | ProviderId::Llm => t(
                "Check that the server is running and that its address in Settings is right.",
                "Sunucunun çalıştığını ve Ayarlar'daki adresin doğru olduğunu kontrol edin.",
            ),
            _ => t(
                "Check your internet connection, then try again.",
                "İnternet bağlantınızı kontrol edip yeniden deneyin.",
            ),
        })
        .with_remedy(Remedy::TryAgain),
        TranslateError::Http(_) | TranslateError::BadResponse(_) => AppError::new(
            ErrorCode::ProviderUnavailable,
            t(
                format!("{name} sent no usable answer."),
                format!("{name} anlaşılır bir yanıt göndermedi."),
            ),
        )
        .with_action(t(
            "Try again in a moment, or choose another service in Settings.",
            "Biraz sonra yeniden deneyin ya da Ayarlar'da başka bir servis seçin.",
        ))
        .with_remedy(Remedy::TryAgain),
    }
    .with_detail(detail)
}

/// An address in Settings that cannot be used (ADR-0011). Says which rule it
/// broke and what to type instead. The address itself is not repeated: this
/// text may end up in a log or a screenshot.
fn address_error(fault: crate::translate::address::AddressFault) -> AppError {
    use crate::translate::address::AddressFault;

    let (message, action) = match fault {
        AddressFault::NotAnAddress => (
            t(
                "The server address is not complete.",
                "Sunucu adresi tam değil.",
            ),
            t(
                "It begins with https:// or http://, for example http://192.168.1.10:5000.",
                "Adres https:// ya da http:// ile başlar, örneğin http://192.168.1.10:5000.",
            ),
        ),
        AddressFault::Unencrypted => (
            t(
                "The connection to the server is not encrypted. Nothing was sent.",
                "Sunucu bağlantısı şifreli değil. Hiçbir şey gönderilmedi.",
            ),
            t(
                "Use https://. Plain http:// works only for this computer and for number \
                 addresses in your own network, for example http://192.168.1.10:5000.",
                "https:// kullanın. http:// yalnızca bu bilgisayar ve kendi ağınızdaki sayısal \
                 adresler için çalışır, örneğin http://192.168.1.10:5000.",
            ),
        ),
        AddressFault::HoldsLogin => (
            t(
                "The server address contains a name or password. Nothing was sent.",
                "Sunucu adresinde kullanıcı adı ya da parola var. Hiçbir şey gönderilmedi.",
            ),
            t(
                "Remove them from the address, and the @ too. A key goes into the key field.",
                "Bunları @ işaretiyle birlikte adresten silin. Anahtar kendi alanına yazılır.",
            ),
        ),
    };
    AppError::new(ErrorCode::ProviderAddress, message)
        .with_action(action)
        .with_remedy(Remedy::OpenSettings)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR-0009: every user-facing error exists in Turkish, and is not just
    /// the English copy.
    #[test]
    fn every_user_facing_error_is_translated() {
        use crate::i18n::{with_lang, Lang};
        use crate::translate::{address::AddressFault, ProviderId, TranslateError};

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
                TranslateError::UnknownService,
                TranslateError::SettingsUnreadable,
                TranslateError::Address(AddressFault::NotAnAddress),
                TranslateError::Address(AddressFault::Unencrypted),
                TranslateError::Address(AddressFault::HoldsLogin),
                TranslateError::KeyForOtherAddress,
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
            all.push(translate_error(
                TranslateError::Network("x".into()),
                ProviderId::Llm,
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
            TranslateError::Unconfigured("DeepL needs a key.".into()),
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

    /// The table "Which remedy belongs to which fault" (docs/api.md).
    #[test]
    fn every_fault_offers_the_one_button_that_helps() {
        use crate::ocr::OcrError;
        use crate::translate::{address::AddressFault, ProviderId, TranslateError as E};

        let of = |err: E| translate_error(err, ProviderId::LibreTranslate).remedy;
        for err in [
            E::Unconfigured("x".into()),
            E::KeyForOtherAddress,
            E::Address(AddressFault::NotAnAddress),
            E::Address(AddressFault::Unencrypted),
            E::Address(AddressFault::HoldsLogin),
            E::Auth,
            E::QuotaExceeded,
        ] {
            assert_eq!(of(err.clone()), Some(Remedy::OpenSettings), "{err:?}");
        }
        let free = translate_error(E::QuotaExceeded, ProviderId::MyMemory);
        assert_eq!(free.remedy, Some(Remedy::OpenSettings));
        for err in [
            E::Network("x".into()),
            E::RateLimited,
            E::Http(500),
            E::BadResponse("x".into()),
        ] {
            assert_eq!(of(err.clone()), Some(Remedy::TryAgain), "{err:?}");
        }
        assert_eq!(of(E::UnsupportedLanguage("x".into())), None);

        for err in [
            OcrError::NoLanguages,
            OcrError::LanguageUnavailable {
                requested: "ja".into(),
            },
        ] {
            let app: AppError = err.into();
            assert_eq!(app.remedy, Some(Remedy::OpenLanguageSettings));
        }
        for app in [
            AppError::no_text_found(),
            AppError::capture_failed("x"),
            CaptureError::BlankFrame.into(),
            CaptureError::SelectionTooSmall.into(),
            OcrError::ImageTooLarge {
                width: 1,
                height: 1,
                max: 1,
            }
            .into(),
        ] {
            assert_eq!(app.remedy, None, "{}", app.message);
        }
    }

    #[test]
    fn a_remedy_travels_in_snake_case() {
        let err = AppError::new(ErrorCode::HotkeyConflict, "x").with_remedy(Remedy::ChangeShortcut);
        let json = serde_json::to_string(&err).unwrap();
        assert!(json.contains(r#""remedy":"change_shortcut""#), "{json}");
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
            (ErrorCode::ProviderAddress, "\"PROVIDER_ADDRESS\""),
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
        assert_eq!(err.message, "Windows cannot read Japanese yet.");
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
