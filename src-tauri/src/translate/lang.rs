//! Language tags: normalizing them, comparing them, and detecting one from
//! text.
//!
//! The app's canonical form is the ISO 639-1 primary subtag ("en", "tr"),
//! lower-case, with one exception: Traditional Chinese stays "zh-TW", because
//! "zh" alone means Simplified to every provider and the two are not
//! interchangeable for a reader.

/// Normalize any BCP-47-ish tag to the app's canonical form.
///
/// `"en-US"` → `"en"`, `"TR"` → `"tr"`, `"zh-Hant-TW"` → `"zh-TW"`,
/// `"zh-Hans-CN"` → `"zh"`, `"pt_BR"` → `"pt"`.
pub fn normalize(tag: &str) -> String {
    let lower = tag.trim().replace('_', "-").to_ascii_lowercase();
    let mut parts = lower.split('-');
    let primary = parts.next().unwrap_or_default().to_string();

    if primary == "zh" {
        let rest: Vec<&str> = parts.collect();
        let traditional = rest
            .iter()
            .any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo"));
        return if traditional {
            "zh-TW".into()
        } else {
            "zh".into()
        };
    }
    // ISO 639-1 has a few legacy aliases that Windows and providers still
    // emit. Fold them so "the same language" compares equal.
    match primary.as_str() {
        "iw" => "he".into(),
        "in" => "id".into(),
        "nb" | "nn" => "no".into(),
        "fil" => "tl".into(),
        _ => primary,
    }
}

/// Whether two tags name the same language for the purposes of FR-43.
pub fn same_language(a: &str, b: &str) -> bool {
    normalize(a) == normalize(b)
}

/// The English name of a language, for the LLM prompt. Falls back to the tag.
pub fn english_name(tag: &str) -> String {
    let code = normalize(tag);
    NAMES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, name)| (*name).to_string())
        .unwrap_or(code)
}

const NAMES: &[(&str, &str)] = &[
    ("af", "Afrikaans"),
    ("ar", "Arabic"),
    ("az", "Azerbaijani"),
    ("be", "Belarusian"),
    ("bg", "Bulgarian"),
    ("bn", "Bengali"),
    ("ca", "Catalan"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("de", "German"),
    ("el", "Greek"),
    ("en", "English"),
    ("eo", "Esperanto"),
    ("es", "Spanish"),
    ("et", "Estonian"),
    ("fa", "Persian"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("he", "Hebrew"),
    ("hi", "Hindi"),
    ("hr", "Croatian"),
    ("hu", "Hungarian"),
    ("hy", "Armenian"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ka", "Georgian"),
    ("kk", "Kazakh"),
    ("ko", "Korean"),
    ("lt", "Lithuanian"),
    ("lv", "Latvian"),
    ("mk", "Macedonian"),
    ("ms", "Malay"),
    ("nl", "Dutch"),
    ("no", "Norwegian"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("sk", "Slovak"),
    ("sl", "Slovenian"),
    ("sq", "Albanian"),
    ("sr", "Serbian"),
    ("sv", "Swedish"),
    ("th", "Thai"),
    ("tl", "Filipino"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("ur", "Urdu"),
    ("uz", "Uzbek"),
    ("vi", "Vietnamese"),
    ("zh", "Chinese (Simplified)"),
    ("zh-TW", "Chinese (Traditional)"),
];

/// Below this many letters a guess is noise: "OK", "File", "Cancel" are
/// valid words in half the languages on the list.
const MIN_LETTERS_TO_DETECT: usize = 12;

/// Below this, a detection is a guess. Measured on UI strings and dialog
/// text (2026-12-08): two-sentence dialogs score 0.69–1.0, short labels
/// ("Open file", "Cancel", "Kaydet ve kapat") 0.03–0.19. whatlang's own
/// `is_reliable()` is stricter and rejected a plain English two-sentence
/// dialog at 0.88 — exactly the case ADR-0007 exists for.
const MIN_CONFIDENCE: f64 = 0.5;

/// Detect the language of recognized text, offline.
///
/// Returns `None` when unsure, and the provider is then asked to detect it.
/// A wrong *confident* answer is the dangerous one: it can make FR-43 skip a
/// translation the user needed, so short text is never guessed at.
pub fn detect(text: &str) -> Option<String> {
    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    if letters < MIN_LETTERS_TO_DETECT {
        return None;
    }
    let info = whatlang::detect(text)?;
    if info.confidence() < MIN_CONFIDENCE {
        return None;
    }
    from_iso639_3(info.lang().code()).map(str::to_string)
}

/// whatlang speaks ISO 639-3; the rest of the app speaks 639-1.
fn from_iso639_3(code: &str) -> Option<&'static str> {
    Some(match code {
        "afr" => "af",
        "ara" => "ar",
        "aze" => "az",
        "bel" => "be",
        "ben" => "bn",
        "bul" => "bg",
        "cat" => "ca",
        "ces" => "cs",
        "cmn" => "zh",
        "dan" => "da",
        "deu" => "de",
        "ell" => "el",
        "eng" => "en",
        "epo" => "eo",
        "est" => "et",
        "fin" => "fi",
        "fra" => "fr",
        "heb" => "he",
        "hin" => "hi",
        "hrv" => "hr",
        "hun" => "hu",
        "hye" => "hy",
        "ind" => "id",
        "ita" => "it",
        "jpn" => "ja",
        "kat" => "ka",
        "kor" => "ko",
        "lav" => "lv",
        "lit" => "lt",
        "mkd" => "mk",
        "nld" => "nl",
        "nob" => "no",
        "pes" => "fa",
        "pol" => "pl",
        "por" => "pt",
        "ron" => "ro",
        "rus" => "ru",
        "slk" => "sk",
        "slv" => "sl",
        "spa" => "es",
        "srp" => "sr",
        "swe" => "sv",
        "tgl" => "tl",
        "tha" => "th",
        "tur" => "tr",
        "ukr" => "uk",
        "urd" => "ur",
        "uzb" => "uz",
        "vie" => "vi",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_regional_and_cased_tags_to_the_primary_subtag() {
        assert_eq!(normalize("en-US"), "en");
        assert_eq!(normalize("TR"), "tr");
        assert_eq!(normalize(" pt_BR "), "pt");
        assert_eq!(normalize("iw"), "he");
        assert_eq!(normalize("nb-NO"), "no");
    }

    #[test]
    fn traditional_chinese_is_not_folded_into_simplified() {
        assert_eq!(normalize("zh-Hant-TW"), "zh-TW");
        assert_eq!(normalize("zh-HK"), "zh-TW");
        assert_eq!(normalize("zh-Hans-CN"), "zh");
        assert_eq!(normalize("zh"), "zh");
        assert!(!same_language("zh", "zh-TW"));
    }

    #[test]
    fn same_language_ignores_region_and_case() {
        assert!(same_language("tr-TR", "tr"));
        assert!(same_language("EN", "en-GB"));
        assert!(!same_language("en", "tr"));
    }

    #[test]
    fn detects_english_that_a_turkish_recognizer_read() {
        // The bug ADR-0007 exists for: the engine says "tr", the text is not.
        assert_eq!(
            detect("Save your changes before closing the window. The file could not be opened.")
                .as_deref(),
            Some("en")
        );
    }

    #[test]
    fn detects_the_common_targets() {
        let cases = [
            (
                "Değişikliklerinizi kaydetmeden pencereyi kapatmak istediğinizden emin misiniz?",
                "tr",
            ),
            (
                "Möchten Sie die Änderungen speichern, bevor Sie das Fenster schließen?",
                "de",
            ),
            (
                "Voulez-vous enregistrer les modifications avant de fermer la fenêtre ?",
                "fr",
            ),
            (
                "¿Desea guardar los cambios antes de cerrar la ventana del programa?",
                "es",
            ),
            (
                "Вы хотите сохранить изменения перед закрытием этого окна?",
                "ru",
            ),
            ("変更を保存してからウィンドウを閉じますか？", "ja"),
        ];
        for (text, expected) in cases {
            assert_eq!(detect(text).as_deref(), Some(expected), "for {text}");
        }
    }

    #[test]
    fn short_ui_strings_are_left_to_the_provider() {
        for text in [
            "OK",
            "Cancel",
            "File Edit",
            "Kaydet",
            "Kaydet ve kapat",
            "Click here to continue",
            "Settings Display Sound Notifications Power",
        ] {
            assert_eq!(detect(text), None, "guessed a language for {text:?}");
        }
    }

    #[test]
    fn english_names_cover_the_canonical_forms() {
        assert_eq!(english_name("tr-TR"), "Turkish");
        assert_eq!(english_name("zh-Hant"), "Chinese (Traditional)");
        assert_eq!(english_name("xx"), "xx");
    }
}
