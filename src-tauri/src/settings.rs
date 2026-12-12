//! Settings: one JSON file under `%APPDATA%`, plus built-in defaults.
//!
//! API keys are conspicuously absent — they live in Windows Credential Manager
//! (invariant 7). Anyone finding a key in this file has found a bug.
//!
//! The file is user-editable, so it is treated as untrusted input: a corrupt or
//! partially-invalid file must yield a working app and a clear message, never a
//! crash and never a silent reset (FR-61, docs/operations/configuration.md).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// v2 (M3): the keyless default moved from LibreTranslate to MyMemory, and
/// two provider fields were added. See `migrate`.
pub const SCHEMA_VERSION: u32 = 2;
/// Not `Ctrl+Shift+T` (browsers' "reopen closed tab") — see ADR-0008. Existing
/// settings keep whatever they saved; this applies to new installs.
pub const DEFAULT_HOTKEY: &str = "Alt+Shift+T";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct Settings {
    pub schema_version: u32,

    pub target_language: String,
    /// `None` = auto-detect (FR-33).
    pub source_language: Option<String>,

    pub hotkey: String,
    #[cfg_attr(test, ts(type = "'overlay' | 'panel' | 'both'"))]
    pub result_display_mode: String,

    #[cfg_attr(test, ts(as = "crate::translate::ProviderId"))]
    pub provider: String,
    pub llm_endpoint: Option<String>,
    pub llm_model: Option<String>,
    /// A self-hosted LibreTranslate server. `None` = the public instance.
    #[serde(default)]
    pub libretranslate_endpoint: Option<String>,
    /// Optional contact email for MyMemory. Raises its free allowance from
    /// 5,000 to 50,000 characters a day. Sent to MyMemory and nowhere else.
    #[serde(default)]
    pub mymemory_email: Option<String>,

    pub start_with_windows: bool,
    #[cfg_attr(test, ts(type = "'system' | 'light' | 'dark'"))]
    pub theme: String,
    /// "system" (follow Windows), "en" or "tr" (ADR-0009). Added after v0.2.1;
    /// a file without it follows Windows.
    #[serde(default = "default_ui_language")]
    #[cfg_attr(test, ts(type = "'system' | 'en' | 'tr'"))]
    pub ui_language: String,
    /// Size of the translation text — on screen and in the panel — in
    /// percent of what the app would otherwise pick. One of `TEXT_SCALES`.
    #[serde(default = "default_text_scale")]
    pub text_scale: u32,

    pub log_level: String,

    /// Fields this version doesn't know about.
    ///
    /// Preserved verbatim on write so that rolling back to an older build does
    /// not strip a newer build's settings — the one behaviour that makes a
    /// rollback survivable (docs/operations/rollback.md).
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub extra: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            // NFR-U4: the app should be right for the user before they open
            // Settings, so this is the OS display language, not "en".
            target_language: system_display_language(),
            source_language: None,
            hotkey: DEFAULT_HOTKEY.to_string(),
            result_display_mode: "both".to_string(),
            // ADR-0006: the only provider that works with no key and no
            // account, which is what NFR-U1 asks of a first run.
            provider: "mymemory".to_string(),
            llm_endpoint: None,
            llm_model: None,
            libretranslate_endpoint: None,
            mymemory_email: None,
            // Opt-in. An app that adds itself to startup uninvited is rude.
            start_with_windows: false,
            theme: "system".to_string(),
            ui_language: default_ui_language(),
            text_scale: default_text_scale(),
            log_level: "info".to_string(),
            extra: Map::new(),
        }
    }
}

fn default_ui_language() -> String {
    "system".to_string()
}

/// The text sizes Settings offers, in percent.
pub const TEXT_SCALES: [u32; 5] = [100, 125, 150, 175, 200];

fn default_text_scale() -> u32 {
    100
}

/// The user's Windows display language as a BCP-47 tag, e.g. "tr-TR" -> "tr".
fn system_display_language() -> String {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::GetUserDefaultLocaleName;
        let mut buffer = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
        let len = unsafe { GetUserDefaultLocaleName(&mut buffer) };
        if len > 1 {
            let name = String::from_utf16_lossy(&buffer[..(len as usize - 1)]);
            // Keep the primary subtag: "tr-TR" -> "tr". Providers disagree on
            // regional tags, and the base language is what users mean.
            if let Some(primary) = name.split('-').next() {
                if !primary.is_empty() {
                    return primary.to_ascii_lowercase();
                }
            }
        }
    }
    "en".to_string()
}

pub fn settings_dir() -> PathBuf {
    let base = std::env::var("APPDATA")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("on-screen-translator")
}

pub fn settings_path() -> PathBuf {
    settings_dir().join("settings.json")
}

/// How loading went. The caller decides what to tell the user; this type just
/// refuses to hide that a fallback happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadOutcome {
    Loaded,
    CreatedDefaults,
    /// The file was unreadable and was preserved as `settings.corrupt.json`.
    RecoveredFromCorrupt(String),
}

pub struct Loaded {
    pub settings: Settings,
    pub outcome: LoadOutcome,
}

pub fn load() -> Loaded {
    let path = settings_path();

    let raw = match std::fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(_) => {
            return Loaded {
                settings: Settings::default(),
                outcome: LoadOutcome::CreatedDefaults,
            }
        }
    };

    match parse(&raw) {
        Ok(settings) => Loaded {
            settings,
            outcome: LoadOutcome::Loaded,
        },
        Err(reason) => {
            // Preserve, never delete: the user may have hand-edited it and a
            // typo should not cost them their configuration.
            let backup = settings_dir().join("settings.corrupt.json");
            let _ = std::fs::rename(&path, &backup);
            Loaded {
                settings: Settings::default(),
                outcome: LoadOutcome::RecoveredFromCorrupt(reason),
            }
        }
    }
}

/// Parse and normalize. Invalid individual values fall back per field rather
/// than discarding the whole file.
pub fn parse(raw: &str) -> Result<Settings, String> {
    // Notepad (before Windows 10 1903) and PowerShell 5.1's `-Encoding utf8`
    // write a byte-order mark. serde_json rejects it, and a rejected file costs
    // the user every setting, so a BOM is not allowed to count as corruption.
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let mut settings: Settings = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    settings.migrate();
    settings.normalize();
    Ok(settings)
}

/// A URL a provider may be pointed at: TLS, or plain HTTP to this machine
/// only — a self-hosted LibreTranslate or a local model never leaves it
/// (docs/operations/security.md).
pub fn is_allowed_endpoint(url: &str) -> bool {
    let url = url.trim().to_ascii_lowercase();
    if url.starts_with("https://") {
        return url.len() > "https://".len();
    }
    ["http://localhost", "http://127.0.0.1", "http://[::1]"]
        .iter()
        .any(|local| {
            url.strip_prefix(local)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with([':', '/']))
        })
}

impl Settings {
    /// Bring an older file up to the current schema.
    pub fn migrate(&mut self) {
        if self.schema_version < 2 {
            // v1 defaulted to the public LibreTranslate instance, which now
            // refuses keyless requests. A v1 user who never pointed it at
            // their own server was relying on the default, so they get the
            // new default rather than a provider that cannot work.
            if self.provider == "libretranslate" && self.libretranslate_endpoint.is_none() {
                self.provider = "mymemory".to_string();
            }
            self.schema_version = 2;
        }
    }

    /// Repair individual invalid values, leaving everything else intact.
    pub fn normalize(&mut self) {
        let defaults = Settings::default();

        if self.target_language.trim().is_empty() {
            self.target_language = defaults.target_language.clone();
        }
        if self
            .source_language
            .as_deref()
            .is_some_and(|s| s.trim().is_empty())
        {
            self.source_language = None;
        }
        if self.hotkey.trim().is_empty() {
            self.hotkey = defaults.hotkey.clone();
        }
        if !matches!(
            self.result_display_mode.as_str(),
            "overlay" | "panel" | "both"
        ) {
            self.result_display_mode = defaults.result_display_mode.clone();
        }
        if !matches!(
            self.provider.as_str(),
            "mymemory" | "libretranslate" | "deepl" | "google" | "llm"
        ) {
            self.provider = defaults.provider.clone();
        }
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = defaults.theme.clone();
        }
        if !crate::i18n::SETTING_VALUES.contains(&self.ui_language.as_str()) {
            self.ui_language = defaults.ui_language.clone();
        }
        if !TEXT_SCALES.contains(&self.text_scale) {
            self.text_scale = defaults.text_scale;
        }
        // Custom endpoints are user-trusted but must still be TLS unless they
        // are on this machine (docs/operations/security.md).
        for endpoint in [&mut self.llm_endpoint, &mut self.libretranslate_endpoint] {
            if endpoint
                .as_deref()
                .is_some_and(|url| !is_allowed_endpoint(url))
            {
                *endpoint = None;
            }
        }
        for field in [&mut self.llm_model, &mut self.mymemory_email] {
            if field.as_deref().is_some_and(|v| v.trim().is_empty()) {
                *field = None;
            }
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = settings_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(settings_path(), json).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_usable_with_no_configuration() {
        // NFR-U1: install -> hotkey -> translation, no key and no account.
        let settings = Settings::default();
        assert_eq!(settings.provider, "mymemory");
        assert_eq!(settings.hotkey, DEFAULT_HOTKEY);
        assert!(!settings.start_with_windows);
        assert!(!settings.target_language.is_empty());
        assert!(settings.source_language.is_none());
    }

    #[test]
    fn round_trips_through_json_in_camel_case() {
        let settings = Settings::default();
        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("\"targetLanguage\""));
        assert!(json.contains("\"startWithWindows\""));
        assert!(json.contains("\"schemaVersion\""));
        assert_eq!(parse(&json).unwrap(), settings);
    }

    #[test]
    fn never_serializes_anything_key_shaped() {
        let json = serde_json::to_string(&Settings::default())
            .unwrap()
            .to_lowercase();
        for forbidden in ["apikey", "api_key", "secret", "token", "password"] {
            assert!(
                !json.contains(forbidden),
                "settings JSON mentions {forbidden}"
            );
        }
    }

    #[test]
    fn unknown_fields_survive_a_round_trip() {
        // A newer build wrote `futureSetting`; this build must not strip it.
        let raw = r#"{
            "schemaVersion": 1,
            "targetLanguage": "tr",
            "sourceLanguage": null,
            "hotkey": "Ctrl+Shift+T",
            "resultDisplayMode": "both",
            "provider": "deepl",
            "llmEndpoint": null,
            "llmModel": null,
            "startWithWindows": false,
            "theme": "system",
            "logLevel": "info",
            "futureSetting": {"nested": true}
        }"#;
        let settings = parse(raw).unwrap();
        assert!(settings.extra.contains_key("futureSetting"));

        let written = serde_json::to_string(&settings).unwrap();
        assert!(written.contains("futureSetting"));
        assert!(written.contains("nested"));
    }

    #[test]
    fn invalid_enum_values_fall_back_per_field_not_wholesale() {
        let raw = r#"{
            "schemaVersion": 1,
            "targetLanguage": "tr",
            "sourceLanguage": null,
            "hotkey": "Ctrl+Alt+Q",
            "resultDisplayMode": "hologram",
            "provider": "not-a-provider",
            "llmEndpoint": null,
            "llmModel": null,
            "startWithWindows": true,
            "theme": "neon",
            "logLevel": "info"
        }"#;
        let settings = parse(raw).unwrap();

        // Bad values repaired...
        assert_eq!(settings.result_display_mode, "both");
        assert_eq!(settings.provider, "mymemory");
        assert_eq!(settings.theme, "system");
        // ...good ones kept. Discarding these would be the silent reset that
        // FR-61 forbids.
        assert_eq!(settings.hotkey, "Ctrl+Alt+Q");
        assert_eq!(settings.target_language, "tr");
        assert!(settings.start_with_windows);
    }

    #[test]
    fn a_plaintext_llm_endpoint_is_rejected() {
        let mut settings = Settings {
            llm_endpoint: Some("http://insecure.invalid/v1".into()),
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(settings.llm_endpoint, None);

        let mut settings = Settings {
            llm_endpoint: Some("https://secure.invalid/v1".into()),
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(
            settings.llm_endpoint.as_deref(),
            Some("https://secure.invalid/v1")
        );
    }

    #[test]
    fn local_http_endpoints_are_allowed_and_remote_ones_are_not() {
        assert!(is_allowed_endpoint("https://api.openai.com/v1"));
        assert!(is_allowed_endpoint("http://localhost:11434/v1"));
        assert!(is_allowed_endpoint("http://127.0.0.1:5000"));
        assert!(is_allowed_endpoint("http://localhost"));
        assert!(!is_allowed_endpoint("http://192.168.1.10:5000"));
        assert!(!is_allowed_endpoint("http://localhost.evil.example"));
        assert!(!is_allowed_endpoint("https://"));
        assert!(!is_allowed_endpoint("ftp://localhost"));
    }

    #[test]
    fn a_v1_file_on_the_dead_public_default_moves_to_the_new_default() {
        let raw = r#"{
            "schemaVersion": 1, "targetLanguage": "tr", "sourceLanguage": null,
            "hotkey": "Ctrl+Shift+T", "resultDisplayMode": "both",
            "provider": "libretranslate", "llmEndpoint": null, "llmModel": null,
            "startWithWindows": false, "theme": "system", "logLevel": "info"
        }"#;
        let settings = parse(raw).unwrap();
        assert_eq!(settings.provider, "mymemory");
        assert_eq!(settings.schema_version, SCHEMA_VERSION);
    }

    #[test]
    fn a_v1_file_with_its_own_choice_keeps_it() {
        let raw = r#"{
            "schemaVersion": 1, "targetLanguage": "tr", "sourceLanguage": null,
            "hotkey": "Ctrl+Shift+T", "resultDisplayMode": "both",
            "provider": "deepl", "llmEndpoint": null, "llmModel": null,
            "startWithWindows": false, "theme": "system", "logLevel": "info"
        }"#;
        assert_eq!(parse(raw).unwrap().provider, "deepl");
    }

    #[test]
    fn a_self_hosted_libretranslate_survives_migration() {
        let raw = r#"{
            "schemaVersion": 1, "targetLanguage": "tr", "sourceLanguage": null,
            "hotkey": "Ctrl+Shift+T", "resultDisplayMode": "both",
            "provider": "libretranslate", "llmEndpoint": null, "llmModel": null,
            "libretranslateEndpoint": "http://localhost:5000",
            "startWithWindows": false, "theme": "system", "logLevel": "info"
        }"#;
        let settings = parse(raw).unwrap();
        assert_eq!(settings.provider, "libretranslate");
        assert_eq!(
            settings.libretranslate_endpoint.as_deref(),
            Some("http://localhost:5000")
        );
    }

    #[test]
    fn an_empty_source_language_means_auto_detect() {
        let mut settings = Settings {
            source_language: Some("   ".into()),
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(settings.source_language, None);
    }

    #[test]
    fn a_file_from_before_the_interface_language_follows_windows() {
        let raw = r#"{
            "schemaVersion": 2, "targetLanguage": "tr", "sourceLanguage": null,
            "hotkey": "Alt+Shift+T", "resultDisplayMode": "both",
            "provider": "mymemory", "llmEndpoint": null, "llmModel": null,
            "startWithWindows": false, "theme": "system", "logLevel": "info"
        }"#;
        assert_eq!(parse(raw).unwrap().ui_language, "system");
    }

    #[test]
    fn a_file_from_before_text_size_uses_the_normal_size() {
        let raw = r#"{"schemaVersion":2,"targetLanguage":"tr","sourceLanguage":null,"hotkey":"Alt+Shift+T","resultDisplayMode":"both","provider":"mymemory","llmEndpoint":null,"llmModel":null,"startWithWindows":false,"theme":"system","logLevel":"info"}"#;
        assert_eq!(parse(raw).unwrap().text_scale, 100);
    }

    #[test]
    fn a_text_size_settings_does_not_offer_is_reset() {
        let mut settings = Settings {
            text_scale: 130,
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(settings.text_scale, 100);
        settings.text_scale = 150;
        settings.normalize();
        assert_eq!(settings.text_scale, 150);
    }

    #[test]
    fn an_unknown_interface_language_is_reset() {
        let mut settings = Settings {
            ui_language: "klingon".into(),
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(settings.ui_language, "system");
        settings.ui_language = "tr".into();
        settings.normalize();
        assert_eq!(settings.ui_language, "tr");
    }

    #[test]
    fn a_saved_hotkey_survives_a_change_of_default() {
        // ADR-0008: v0.1.0 saved Ctrl+Shift+T; that user keeps it.
        let raw = r#"{
            "schemaVersion": 2, "targetLanguage": "tr", "sourceLanguage": null,
            "hotkey": "Ctrl+Shift+T", "resultDisplayMode": "both",
            "provider": "mymemory", "llmEndpoint": null, "llmModel": null,
            "startWithWindows": false, "theme": "system", "logLevel": "info"
        }"#;
        assert_eq!(parse(raw).unwrap().hotkey, "Ctrl+Shift+T");
        assert_eq!(Settings::default().hotkey, "Alt+Shift+T");
    }

    #[test]
    fn a_blank_required_field_falls_back_to_its_default() {
        let mut settings = Settings {
            hotkey: "  ".into(),
            target_language: String::new(),
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(settings.hotkey, DEFAULT_HOTKEY);
        assert!(!settings.target_language.is_empty());
    }

    #[test]
    fn malformed_json_is_an_error_not_a_panic() {
        assert!(parse("{ this is not json").is_err());
        assert!(parse("").is_err());
        assert!(parse("[]").is_err());
    }

    #[test]
    fn a_byte_order_mark_is_not_corruption() {
        let json = serde_json::to_string(&Settings {
            result_display_mode: "panel".into(),
            ..Settings::default()
        })
        .unwrap();
        let parsed = parse(&format!("\u{feff}{json}")).expect("a BOM must parse");
        assert_eq!(parsed.result_display_mode, "panel");
    }

    #[test]
    fn system_display_language_is_a_plausible_primary_subtag() {
        let lang = system_display_language();
        assert!(!lang.is_empty());
        assert!(!lang.contains('-'), "expected a primary subtag, got {lang}");
        assert_eq!(lang, lang.to_ascii_lowercase());
    }
}
