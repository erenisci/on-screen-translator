//! Settings: one JSON file under `%APPDATA%`, plus built-in defaults.
//!
//! API keys are conspicuously absent — they live in Windows Credential Manager
//! (invariant 7). Anyone finding a key in this file has found a bug.
//!
//! The file is user-editable, so it is treated as untrusted input: a corrupt or
//! partially-invalid file must yield a working app and a clear message, never a
//! crash and never a silent reset (FR-61, docs/specs/settings.md).
//!
//! Everything that writes the file goes through [`update`]: read, change and
//! write under one lock. A window or a worker thread changes one value and can
//! never write back old ones it happened to hold (ADR-0013).

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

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
    /// Like `llm_endpoint` it may hold an address that cannot be used; see
    /// `translate::address`.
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
    /// Whether the panel outlives its capture (ADR-0012). Added in 1.1; a file
    /// without it loads as `false`.
    #[serde(default)]
    pub keep_panel: bool,

    /// Read by nothing: `RUST_LOG` alone decides (docs/security.md). It stays
    /// in the file because 1.0.2 and older refuse a file without it, and
    /// going back to them must not cost anybody their settings.
    #[serde(default = "default_log_level")]
    pub log_level: String,

    /// Fields this version doesn't know about.
    ///
    /// Preserved verbatim on write so that rolling back to an older build does
    /// not strip a newer build's settings — the one behaviour that makes a
    /// rollback survivable (docs/deploy.md).
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub extra: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            // NFR-U4: the app should be right for the user before they open
            // Settings, so this is the person's own language, not "en".
            target_language: system_format_language(),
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
            keep_panel: false,
            log_level: default_log_level(),
            extra: Map::new(),
        }
    }
}

fn default_ui_language() -> String {
    "system".to_string()
}

fn default_log_level() -> String {
    "info".to_string()
}

/// The text sizes Settings offers, in percent.
pub const TEXT_SCALES: [u32; 5] = [100, 125, 150, 175, 200];

fn default_text_scale() -> u32 {
    100
}

/// The language of Windows' regional format as a primary subtag, "tr-TR" ->
/// "tr". Not the display language, on purpose: an English Windows with Turkish
/// formats belongs to somebody who reads Turkish (FR-40).
fn system_format_language() -> String {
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
    /// The file is there and cannot be opened now: another program holds it,
    /// or the rights are missing. It is left alone and never overwritten.
    Locked(String),
}

pub struct Loaded {
    pub settings: Settings,
    pub outcome: LoadOutcome,
    /// The format the file had on the disk, before `migrate`.
    file_version: u32,
}

/// What this process remembers besides the file.
#[derive(Default)]
struct Memory {
    /// The last settings that were read or written well. They stay in force
    /// while the file cannot be read: falling back to the defaults would send
    /// text to a service the person did not choose.
    good: Option<Settings>,
    /// There was a file, and nothing of it was ever read.
    lost: bool,
}

/// One lock for reading and writing. Held for a few milliseconds of disk
/// access, never while a window is built or a request is under way.
static FILE: Mutex<Memory> = Mutex::new(Memory {
    good: None,
    lost: false,
});

fn hold_the_file() -> MutexGuard<'static, Memory> {
    // It guards nothing that a panic could leave half done.
    FILE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn load() -> Loaded {
    load_with(&settings_path(), &mut hold_the_file())
}

/// Settings to translate with. Not `known` means: the file is there, could not
/// be read, and the values are only defaults. Then nothing may be sent.
#[derive(Debug, Clone)]
pub struct ForTranslation {
    pub settings: Settings,
    pub known: bool,
}

pub fn for_translation() -> ForTranslation {
    for_translation_with(&settings_path(), &mut hold_the_file())
}

fn for_translation_with(path: &Path, memory: &mut Memory) -> ForTranslation {
    let settings = load_with(path, memory).settings;
    ForTranslation {
        settings,
        known: memory.good.is_some(),
    }
}

/// The person was told that the file was broken and sees the defaults that
/// took its place (FR-61). From now on those are their settings.
pub fn accept_defaults() {
    hold_the_file().good.get_or_insert_with(Settings::default);
}

/// Read the file, change it, write it. The only way to write settings.
pub fn update(
    change: impl FnOnce(&mut Settings) -> Result<(), String>,
) -> Result<Settings, String> {
    update_with(&settings_path(), &mut hold_the_file(), change)
}

fn load_with(path: &Path, memory: &mut Memory) -> Loaded {
    let mut loaded = load_from(path);
    match (&loaded.outcome, &memory.good) {
        (LoadOutcome::Loaded, _) => memory.good = Some(loaded.settings.clone()),
        // A true first start: the defaults are the settings.
        (LoadOutcome::CreatedDefaults, None) if !memory.lost => {
            memory.good = Some(loaded.settings.clone());
        }
        (_, None) => memory.lost = true,
        (outcome, Some(good)) => {
            // Broken by hand while we run: the broken one is kept under its
            // other name, and the one in force takes its place again.
            if matches!(outcome, LoadOutcome::RecoveredFromCorrupt(_)) {
                let _ = write_whole(path, good);
            }
            loaded.settings = good.clone();
        }
    }
    loaded
}

fn load_from(path: &Path) -> Loaded {
    let defaults = |outcome| Loaded {
        settings: Settings::default(),
        outcome,
        file_version: SCHEMA_VERSION,
    };

    let raw = match patiently(|| std::fs::read(path)) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return defaults(LoadOutcome::CreatedDefaults)
        }
        Err(e) => return defaults(LoadOutcome::Locked(e.to_string())),
    };
    let parsed = std::str::from_utf8(&raw)
        .map_err(|_| "not UTF-8".to_string())
        .and_then(|text| Ok((parse(text)?, version_of(text))));

    match parsed {
        Ok((settings, file_version)) => Loaded {
            settings,
            outcome: LoadOutcome::Loaded,
            file_version,
        },
        Err(reason) => {
            // Preserve, never delete: the user may have hand-edited it and a
            // typo should not cost them their configuration.
            let _ = std::fs::rename(path, path.with_file_name("settings.corrupt.json"));
            defaults(LoadOutcome::RecoveredFromCorrupt(reason))
        }
    }
}

fn update_with(
    path: &Path,
    memory: &mut Memory,
    change: impl FnOnce(&mut Settings) -> Result<(), String>,
) -> Result<Settings, String> {
    let loaded = load_with(path, memory);
    if let LoadOutcome::Locked(reason) = loaded.outcome {
        // What we hold may be the defaults. Writing them would be the silent
        // reset that FR-61 forbids.
        return Err(format!("the settings file cannot be read: {reason}"));
    }
    let mut settings = loaded.settings;
    change(&mut settings)?;
    settings.normalize();

    // Another version wrote this file in its own format: keep that one first.
    // A newer file also keeps its number, so here it looks newer every time,
    // and only the first copy is the one that version wrote.
    if loaded.outcome == LoadOutcome::Loaded && loaded.file_version != SCHEMA_VERSION {
        let copy = path.with_file_name(format!("settings.v{}.json", loaded.file_version));
        if loaded.file_version < SCHEMA_VERSION || !copy.exists() {
            std::fs::copy(path, copy).map_err(|e| format!("no copy of the other format: {e}"))?;
        }
    }
    write_whole(path, &settings)?;
    memory.good = Some(settings.clone());
    Ok(settings)
}

/// Written beside the file and then swapped: a full disk or a power cut leaves
/// the old file, never half of a new one.
fn write_whole(path: &Path, settings: &Settings) -> Result<(), String> {
    use std::io::Write as _;

    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let beside = path.with_extension("json.new");
    let written = (|| {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut file = std::fs::File::create(&beside)?;
        file.write_all(json.as_bytes())?;
        file.sync_all()?;
        drop(file);
        patiently(|| std::fs::rename(&beside, path))
    })();
    written.map_err(|e| {
        let _ = std::fs::remove_file(&beside);
        e.to_string()
    })
}

/// A virus scanner or a backup holds a file for a moment. Three short waits
/// beat a failure the person can do nothing about.
fn patiently<T>(mut act: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    for _ in 0..3 {
        match act() {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            done => return done,
        }
    }
    act()
}

/// The `schemaVersion` a file names, ours if it names none.
fn version_of(raw: &str) -> u32 {
    serde_json::from_str::<Value>(raw.trim_start_matches('\u{feff}'))
        .ok()
        .and_then(|file| file.get("schemaVersion")?.as_u64())
        .and_then(|version| u32::try_from(version).ok())
        .unwrap_or(SCHEMA_VERSION)
}

/// What a window sends when something changes: only the fields it means.
pub type Patch = Map<String, Value>;

/// Parse and normalize. Invalid individual values fall back per field rather
/// than discarding the whole file.
pub fn parse(raw: &str) -> Result<Settings, String> {
    // Notepad (before Windows 10 1903) and PowerShell 5.1's `-Encoding utf8`
    // write a byte-order mark. serde_json rejects it, and a rejected file costs
    // the user every setting, so a BOM is not allowed to count as corruption.
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    // Kind and place only. The parser's own message quotes the value it
    // stumbled over, and the reason goes to the log.
    let mut settings: Settings = serde_json::from_str(raw).map_err(|e| {
        format!(
            "{:?} at line {} column {}",
            e.classify(),
            e.line(),
            e.column()
        )
    })?;
    settings.migrate();
    settings.normalize();
    Ok(settings)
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
        // An unknown service stays as it is written: a typing error, or a
        // newer version wrote it. Another one in its place would get text the
        // person never meant to send there. It is refused when it is used.
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = defaults.theme.clone();
        }
        if !crate::i18n::SETTING_VALUES.contains(&self.ui_language.as_str()) {
            self.ui_language = defaults.ui_language.clone();
        }
        if !TEXT_SCALES.contains(&self.text_scale) {
            self.text_scale = defaults.text_scale;
        }
        // Only blank fields become "not set". An address that cannot be used
        // is kept as it was typed: dropping it would mean the public
        // LibreTranslate server, which is the one thing its owner did not
        // want. It is refused, by name, when it is used (ADR-0011).
        for field in [
            &mut self.llm_endpoint,
            &mut self.libretranslate_endpoint,
            &mut self.llm_model,
            &mut self.mymemory_email,
        ] {
            if field.as_deref().is_some_and(|v| v.trim().is_empty()) {
                *field = None;
            }
        }
    }

    /// Lay a patch over these settings. A missing field stays as it is; `null`
    /// empties one that may be empty. A field that does not exist or a value of
    /// the wrong kind refuses the whole patch, so nothing is half applied.
    pub fn apply(&mut self, patch: &Patch) -> Result<(), String> {
        let known = to_map(&Settings::default())?;
        let mut merged = to_map(self)?;
        for (field, value) in patch {
            // The number belongs to the file and to `migrate`.
            if field == "schemaVersion" {
                continue;
            }
            if !known.contains_key(field) {
                return Err(format!("no such setting: {field}"));
            }
            merged.insert(field.clone(), value.clone());
        }
        // The reason is not passed on: it would quote the value.
        *self = serde_json::from_value(Value::Object(merged))
            .map_err(|_| "a value of the wrong kind".to_string())?;
        Ok(())
    }
}

fn to_map(settings: &Settings) -> Result<Map<String, Value>, String> {
    match serde_json::to_value(settings) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err("settings are no JSON object".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update_at(
        path: &Path,
        change: impl FnOnce(&mut Settings) -> Result<(), String>,
    ) -> Result<Settings, String> {
        update_with(path, &mut Memory::default(), change)
    }

    fn with_deepl() -> Settings {
        Settings {
            provider: "deepl".into(),
            ..Settings::default()
        }
    }

    fn held(path: &Path) -> std::fs::File {
        use std::os::windows::fs::OpenOptionsExt as _;
        std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .unwrap()
    }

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
        // ...but never by another service: text would go to it.
        assert_eq!(settings.provider, "not-a-provider");
        assert_eq!(settings.theme, "system");
        // ...good ones kept. Discarding these would be the silent reset that
        // FR-61 forbids.
        assert_eq!(settings.hotkey, "Ctrl+Alt+Q");
        assert_eq!(settings.target_language, "tr");
        assert!(settings.start_with_windows);
    }

    #[test]
    fn an_address_that_cannot_be_used_is_kept_and_not_silently_dropped() {
        // Dropped, it would mean the public LibreTranslate server (ADR-0011).
        let mut settings = Settings {
            llm_endpoint: Some("http://insecure.invalid/v1".into()),
            libretranslate_endpoint: Some("http://nas:5000".into()),
            ..Default::default()
        };
        settings.normalize();
        let reloaded = parse(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(
            reloaded.llm_endpoint.as_deref(),
            Some("http://insecure.invalid/v1")
        );
        assert_eq!(
            reloaded.libretranslate_endpoint.as_deref(),
            Some("http://nas:5000")
        );
    }

    #[test]
    fn a_blank_address_means_not_set() {
        let mut settings = Settings {
            llm_endpoint: Some("  ".into()),
            libretranslate_endpoint: Some(String::new()),
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(settings.llm_endpoint, None);
        assert_eq!(settings.libretranslate_endpoint, None);
    }

    #[test]
    fn the_reason_for_a_broken_file_quotes_nothing_from_it() {
        let raw = serde_json::to_string(&Settings::default())
            .unwrap()
            .replace(
                "\"startWithWindows\":false",
                "\"startWithWindows\":\"me@private.invalid\"",
            );
        let reason = parse(&raw).unwrap_err();
        assert!(!reason.contains("private"), "{reason}");
        assert!(reason.contains("line 1"), "{reason}");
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
    fn system_format_language_is_a_plausible_primary_subtag() {
        let lang = system_format_language();
        assert!(!lang.is_empty());
        assert!(!lang.contains('-'), "expected a primary subtag, got {lang}");
        assert_eq!(lang, lang.to_ascii_lowercase());
    }

    /* ------------------------------------------------- patches and file -- */

    fn patch(json: Value) -> Patch {
        json.as_object().unwrap().clone()
    }

    /// A folder of its own for each test, gone at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            // Spaces and accents on purpose: %APPDATA% has them too.
            let dir = std::env::temp_dir().join(format!("otr ayar ğü {}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(&self.0)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_patch_changes_only_what_it_names() {
        let mut settings = Settings {
            target_language: "tr".into(),
            text_scale: 150,
            mymemory_email: Some("me@example.invalid".into()),
            ..Default::default()
        };
        let before = settings.clone();
        settings
            .apply(&patch(
                serde_json::json!({ "theme": "dark", "keepPanel": true }),
            ))
            .unwrap();
        assert_eq!(
            settings,
            Settings {
                theme: "dark".into(),
                keep_panel: true,
                ..before
            }
        );
    }

    #[test]
    fn null_empties_a_field_and_a_missing_one_stays() {
        let mut settings = Settings {
            source_language: Some("en".into()),
            mymemory_email: Some("me@example.invalid".into()),
            ..Default::default()
        };
        settings
            .apply(&patch(serde_json::json!({ "sourceLanguage": null })))
            .unwrap();
        assert_eq!(settings.source_language, None);
        assert_eq!(
            settings.mymemory_email.as_deref(),
            Some("me@example.invalid")
        );
    }

    #[test]
    fn a_patch_that_makes_no_sense_changes_nothing() {
        for bad in [
            serde_json::json!({ "theme": "dark", "textScale": "large" }),
            serde_json::json!({ "theme": "dark", "targetLanguage": null }),
            serde_json::json!({ "theme": "dark", "apiKey": "secret-value" }),
        ] {
            let mut settings = Settings::default();
            let reason = settings.apply(&patch(bad)).unwrap_err();
            assert!(!reason.contains("secret-value"), "{reason}");
            assert_eq!(settings, Settings::default());
        }
    }

    #[test]
    fn a_patch_leaves_the_format_and_unknown_fields_alone() {
        let mut settings = Settings::default();
        settings.extra.insert("futureSetting".into(), 7.into());
        settings
            .apply(&patch(serde_json::json!({ "schemaVersion": 99 })))
            .unwrap();
        assert_eq!(settings.schema_version, SCHEMA_VERSION);
        assert_eq!(settings.extra["futureSetting"], 7);
    }

    #[test]
    fn changes_from_two_places_at_once_are_both_kept() {
        let folder = Folder::new();
        let lock = Mutex::new(());
        let (folder_ref, lock_ref) = (&folder, &lock);
        std::thread::scope(|threads| {
            for i in 0..8 {
                threads.spawn(move || {
                    for round in 0..5 {
                        // `update` does exactly this with the lock of the module.
                        let _held = lock_ref.lock().unwrap();
                        update_at(&folder_ref.file(), |s| {
                            s.extra.insert(format!("field{i}-{round}"), true.into());
                            Ok(())
                        })
                        .unwrap();
                    }
                });
            }
        });
        let settings = load_from(&folder.file()).settings;
        assert_eq!(settings.extra.len(), 40);
        assert_eq!(folder.names(), ["settings.json"], "nothing is left beside");
    }

    #[test]
    fn a_file_from_1_0_2_gets_a_panel_that_closes() {
        let raw = r#"{"schemaVersion":2,"targetLanguage":"tr","sourceLanguage":null,"hotkey":"Alt+Shift+T","resultDisplayMode":"both","provider":"mymemory","llmEndpoint":null,"llmModel":null,"startWithWindows":false,"theme":"system","logLevel":"info"}"#;
        assert!(!parse(raw).unwrap().keep_panel);
    }

    #[test]
    fn what_we_write_can_be_read_by_1_0_2() {
        // It refuses a file that lacks one of these.
        let file = to_map(&Settings::default()).unwrap();
        for field in [
            "schemaVersion",
            "targetLanguage",
            "hotkey",
            "resultDisplayMode",
            "provider",
            "startWithWindows",
            "theme",
            "logLevel",
        ] {
            assert!(file.contains_key(field), "{field}");
        }
    }

    #[test]
    fn a_change_of_the_format_first_makes_a_copy() {
        for version in [1, SCHEMA_VERSION + 1] {
            let folder = Folder::new();
            let raw = serde_json::to_string(&Settings::default())
                .unwrap()
                .replace(
                    &format!("\"schemaVersion\":{SCHEMA_VERSION}"),
                    &format!("\"schemaVersion\":{version},\"theirs\":1"),
                );
            std::fs::write(folder.file(), &raw).unwrap();

            // Reading alone writes nothing.
            load_from(&folder.file());
            assert_eq!(folder.names(), ["settings.json"]);

            for theme in ["light", "dark"] {
                update_at(&folder.file(), |s| {
                    s.theme = theme.into();
                    Ok(())
                })
                .unwrap();
            }
            let copy = folder.0.join(format!("settings.v{version}.json"));
            assert_eq!(std::fs::read_to_string(copy).unwrap(), raw);
            let now = load_from(&folder.file()).settings;
            assert_eq!(now.theme, "dark");
            assert_eq!(now.schema_version, version.max(SCHEMA_VERSION));
            assert_eq!(now.extra["theirs"], 1);
        }
    }

    #[test]
    fn a_broken_file_is_kept_under_another_name() {
        let folder = Folder::new();
        std::fs::write(folder.file(), "{ broken").unwrap();
        let loaded = load_from(&folder.file());
        assert!(matches!(
            loaded.outcome,
            LoadOutcome::RecoveredFromCorrupt(_)
        ));
        assert_eq!(folder.names(), ["settings.corrupt.json"]);
    }

    #[test]
    fn a_file_another_program_holds_is_never_replaced_by_defaults() {
        use std::os::windows::fs::OpenOptionsExt as _;
        let folder = Folder::new();
        update_at(&folder.file(), |s| {
            s.text_scale = 200;
            Ok(())
        })
        .unwrap();

        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(folder.file())
            .unwrap();
        assert!(matches!(
            load_from(&folder.file()).outcome,
            LoadOutcome::Locked(_)
        ));
        assert!(update_at(&folder.file(), |_| Ok(())).is_err());
        drop(held);

        assert_eq!(load_from(&folder.file()).settings.text_scale, 200);
        assert_eq!(folder.names(), ["settings.json"]);
    }

    #[test]
    fn a_change_that_is_refused_writes_nothing() {
        let folder = Folder::new();
        assert!(update_at(&folder.file(), |_| Err("no".into())).is_err());
        assert!(folder.names().is_empty());
    }

    #[test]
    fn a_true_first_start_translates_with_the_defaults() {
        let folder = Folder::new();
        let now = for_translation_with(&folder.file(), &mut Memory::default());
        assert!(now.known);
        assert_eq!(now.settings.provider, "mymemory");
    }

    #[test]
    fn a_file_that_cannot_be_read_while_running_changes_nothing() {
        let folder = Folder::new();
        let memory = &mut Memory::default();
        write_whole(&folder.file(), &with_deepl()).unwrap();
        load_with(&folder.file(), memory);

        // Held by another program.
        let hold = held(&folder.file());
        let now = for_translation_with(&folder.file(), memory);
        assert!(now.known);
        assert_eq!(now.settings.provider, "deepl");
        drop(hold);

        // Broken by hand: kept aside, and the one in force comes back.
        std::fs::write(folder.file(), "{ broken").unwrap();
        for _ in 0..2 {
            let now = for_translation_with(&folder.file(), memory);
            assert!(now.known);
            assert_eq!(now.settings.provider, "deepl");
        }
        assert_eq!(folder.names(), ["settings.corrupt.json", "settings.json"]);
        assert_eq!(load_from(&folder.file()).settings.provider, "deepl");

        // Deleted.
        std::fs::remove_file(folder.file()).unwrap();
        let now = for_translation_with(&folder.file(), memory);
        assert_eq!(now.settings.provider, "deepl");
    }

    #[test]
    fn a_file_never_read_gives_nothing_to_translate_with() {
        // Held since the start: until it is free again.
        let folder = Folder::new();
        let memory = &mut Memory::default();
        write_whole(&folder.file(), &with_deepl()).unwrap();
        let hold = held(&folder.file());
        assert!(!for_translation_with(&folder.file(), memory).known);
        drop(hold);
        let now = for_translation_with(&folder.file(), memory);
        assert!(now.known);
        assert_eq!(now.settings.provider, "deepl");

        // Broken at the start: the second look finds no file any more, and
        // that is still no first start.
        let folder = Folder::new();
        let memory = &mut Memory::default();
        std::fs::write(folder.file(), "{ broken").unwrap();
        for _ in 0..2 {
            assert!(!for_translation_with(&folder.file(), memory).known);
        }
        // Until something is saved.
        update_with(&folder.file(), memory, |s| {
            s.provider = "google".into();
            Ok(())
        })
        .unwrap();
        let now = for_translation_with(&folder.file(), memory);
        assert!(now.known);
        assert_eq!(now.settings.provider, "google");
    }
}
