//! The interface language (ADR-0009).
//!
//! Two languages, English and Turkish. The core localizes the text it
//! produces itself — error messages, the tray menu, window titles — at the
//! point where it is written, with both versions side by side:
//!
//! ```ignore
//! AppError::new(code, t("No text found here.", "Burada yazı bulunamadı."))
//! ```
//!
//! That keeps a message next to the code that knows why it happened, and makes
//! a missing translation impossible to write. The webview localizes its own
//! strings (`src/lib/i18n.ts`) and learns the language when its window is
//! created, so nothing is ever drawn in the wrong language first.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Tr,
}

impl Lang {
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Tr => "tr",
        }
    }

    /// A language tag's primary subtag, if it is one we have a UI for.
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag
            .trim()
            .split(['-', '_'])
            .next()?
            .to_ascii_lowercase()
            .as_str()
        {
            "en" => Some(Self::En),
            "tr" => Some(Self::Tr),
            _ => None,
        }
    }
}

/// The values the `uiLanguage` setting may hold.
pub const SETTING_VALUES: &[&str] = &["system", "en", "tr"];

static CURRENT: AtomicU8 = AtomicU8::new(0);

#[cfg(test)]
thread_local! {
    /// Tests run in parallel threads; a per-thread override keeps one test's
    /// language from leaking into another's assertions.
    static OVERRIDE: std::cell::Cell<Option<Lang>> = const { std::cell::Cell::new(None) };
}

pub fn current() -> Lang {
    #[cfg(test)]
    if let Some(lang) = OVERRIDE.with(std::cell::Cell::get) {
        return lang;
    }
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::Tr,
        _ => Lang::En,
    }
}

pub fn set(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::En => 0,
            Lang::Tr => 1,
        },
        Ordering::Relaxed,
    );
}

/// The English or the Turkish value, for the current interface language.
/// Works for `&str` and for `String` (pass two `format!`s).
pub fn t<T>(en: T, tr: T) -> T {
    match current() {
        Lang::En => en,
        Lang::Tr => tr,
    }
}

/// `setting` is the stored `uiLanguage`; `system` is Windows' display language.
/// Anything without a UI of its own falls back to English.
pub fn resolve(setting: &str, system: &str) -> Lang {
    match setting {
        "en" => Lang::En,
        "tr" => Lang::Tr,
        _ => Lang::from_tag(system).unwrap_or(Lang::En),
    }
}

/// Resolve the setting, make it current, and return it.
pub fn apply(setting: &str) -> Lang {
    let lang = resolve(setting, &system_ui_language());
    set(lang);
    lang
}

/// The Windows display language as a tag, e.g. "tr-TR". This is the language
/// Windows itself is shown in — not the regional format, which a Turkish
/// reader on an English Windows may well have set to Turkey.
pub fn system_ui_language() -> String {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
        // SAFETY: plain value-returning calls; the buffer is ours and sized to
        // LOCALE_NAME_MAX_LENGTH.
        unsafe {
            let lcid = u32::from(GetUserDefaultUILanguage());
            let mut buffer = [0u16; 85];
            let len = LCIDToLocaleName(lcid, Some(&mut buffer), 0);
            if len > 1 {
                return String::from_utf16_lossy(&buffer[..(len as usize - 1)]);
            }
        }
    }
    "en".to_string()
}

/// A language by its name in the interface language: "Japanese", "Japonca".
///
/// Windows knows every name in English and in its own language. A Turkish
/// interface on a Windows of another language gets the tag instead of a name
/// in a third language.
pub fn language_name(tag: &str) -> String {
    use windows::core::HSTRING;
    use windows::Win32::Globalization::{
        GetLocaleInfoEx, LOCALE_SENGLISHLANGUAGENAME, LOCALE_SLOCALIZEDLANGUAGENAME,
    };
    let kind = match current() {
        Lang::En => LOCALE_SENGLISHLANGUAGENAME,
        Lang::Tr if Lang::from_tag(&system_ui_language()) == Some(Lang::Tr) => {
            LOCALE_SLOCALIZEDLANGUAGENAME
        }
        Lang::Tr => return tag.to_string(),
    };
    let mut buffer = [0u16; 128];
    // SAFETY: a valid wide string, and a buffer whose length goes along.
    let len = unsafe { GetLocaleInfoEx(&HSTRING::from(tag), kind, Some(&mut buffer)) };
    let name = String::from_utf16_lossy(&buffer[..(len.max(1) as usize - 1)]);
    // Windows calls tags it does not know "Unknown language (xx)".
    if name.is_empty() || name.contains('(') {
        tag.to_string()
    } else {
        name
    }
}

/// The script a window runs before any page script, carrying the language so
/// the first paint is already in it. Built only from fixed language codes.
pub fn window_script() -> String {
    let system = Lang::from_tag(&system_ui_language()).unwrap_or(Lang::En);
    format!(
        "window.__OTR_I18N__={{lang:'{}',system:'{}'}};",
        current().code(),
        system.code()
    )
}

#[cfg(test)]
pub fn with_lang<R>(lang: Lang, body: impl FnOnce() -> R) -> R {
    OVERRIDE.with(|o| o.set(Some(lang)));
    let result = body();
    OVERRIDE.with(|o| o.set(None));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_explicit_choice_beats_the_system_language() {
        assert_eq!(resolve("en", "tr-TR"), Lang::En);
        assert_eq!(resolve("tr", "en-US"), Lang::Tr);
    }

    #[test]
    fn system_follows_windows_and_falls_back_to_english() {
        assert_eq!(resolve("system", "tr-TR"), Lang::Tr);
        assert_eq!(resolve("system", "en-GB"), Lang::En);
        assert_eq!(resolve("system", "de-DE"), Lang::En);
        assert_eq!(resolve("system", ""), Lang::En);
        assert_eq!(resolve("nonsense", "tr"), Lang::Tr);
    }

    #[test]
    fn t_picks_by_language() {
        assert_eq!(with_lang(Lang::En, || t("Quit", "Çık")), "Quit");
        assert_eq!(with_lang(Lang::Tr, || t("Quit", "Çık")), "Çık");
    }

    #[test]
    fn a_language_is_named_in_english_and_an_unknown_one_keeps_its_tag() {
        with_lang(Lang::En, || {
            assert_eq!(language_name("ja"), "Japanese");
            assert_eq!(language_name("de-DE"), "German");
            assert_eq!(language_name("no such tag"), "no such tag");
            assert_eq!(language_name("qq"), "qq");
        });
    }

    #[test]
    fn the_window_script_carries_only_known_codes() {
        let script = with_lang(Lang::Tr, window_script);
        assert!(script.starts_with("window.__OTR_I18N__={lang:'tr',system:'"));
        assert!(script.ends_with("'};"));
    }
}
