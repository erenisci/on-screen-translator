//! Translation: the provider trait, the result types, and the one place in the
//! codebase that talks to the network (docs/architecture.md).
//!
//! ADR-0003 puts every provider behind `TranslationProvider`; ADR-0006 picks
//! MyMemory as the keyless default and explains the one exception to "one
//! request per capture"; ADR-0007 moves source-language detection from the OCR
//! recognizer to the recognized text.
//!
//! Two privacy rules shape everything below (invariant 5, NFR-S1/S2):
//!
//! - **Text only.** A provider receives strings. It never sees pixels, boxes,
//!   or anything else about the screen.
//! - **Nothing captured is logged.** Errors carry status codes and error kinds,
//!   never a URL (MyMemory puts the text in the query string) and never a
//!   response body (which can echo the text back).

pub mod address;
pub mod batch;
pub mod deepl;
pub mod google;
pub mod http;
pub mod lang;
pub mod libretranslate;
pub mod llm;
pub mod mymemory;

use std::sync::Arc;

use serde::Serialize;

use crate::capture::{Rect, Room};
use crate::error::AppError;
use crate::ocr::OcrResult;
use crate::secrets::StoredKey;
use crate::settings::Settings;

pub use http::{Gate, HttpRequest, HttpResponse, Transport, TransportError, UreqTransport};

/// Every provider the app can talk to. The string form is what `settings.json`
/// and the frontend use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    test,
    derive(ts_rs::TS),
    ts(export, export_to = "types.gen.ts", rename_all = "lowercase")
)]
pub enum ProviderId {
    MyMemory,
    LibreTranslate,
    DeepL,
    Google,
    Llm,
}

impl ProviderId {
    pub const ALL: [ProviderId; 5] = [
        ProviderId::MyMemory,
        ProviderId::LibreTranslate,
        ProviderId::DeepL,
        ProviderId::Google,
        ProviderId::Llm,
    ];

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.as_str() == raw)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ProviderId::MyMemory => "mymemory",
            ProviderId::LibreTranslate => "libretranslate",
            ProviderId::DeepL => "deepl",
            ProviderId::Google => "google",
            ProviderId::Llm => "llm",
        }
    }

    /// User-facing name. Every sentence has it at the beginning, so neither
    /// language needs an ending on it.
    pub fn display_name(self) -> &'static str {
        use crate::i18n::t;
        match self {
            ProviderId::MyMemory => "MyMemory",
            ProviderId::LibreTranslate => "LibreTranslate",
            ProviderId::DeepL => "DeepL",
            ProviderId::Google => t("Google Translate", "Google Çeviri"),
            ProviderId::Llm => t("Your AI model", "Yapay zekâ modeliniz"),
        }
    }

    /// Whether the provider is unusable without a key. LibreTranslate and LLM
    /// endpoints are optional-key: a self-hosted instance or a local model
    /// usually needs none.
    pub fn requires_key(self) -> bool {
        matches!(self, ProviderId::DeepL | ProviderId::Google)
    }

    /// Whether a key can be stored for this provider at all.
    pub fn accepts_key(self) -> bool {
        !matches!(self, ProviderId::MyMemory)
    }
}

/// The seam every provider plugs into (ADR-0003).
///
/// Synchronous on purpose: the pipeline already runs on a blocking worker
/// thread, and one request per capture does not need an async runtime.
pub trait TranslationProvider: Send + Sync {
    fn id(&self) -> ProviderId;

    /// Translate `segments` in ONE request. Returns one string per segment when
    /// the provider honoured the batch; a different count is reported by the
    /// caller as an alignment failure, never guessed at (TD-06).
    fn translate(
        &self,
        segments: &[String],
        source: Option<&str>,
        target: &str,
    ) -> Result<Vec<String>, TranslateError>;

    /// The most characters one request may carry, separators included.
    fn max_chars_per_request(&self) -> usize;

    /// The most segments one request may carry.
    fn max_segments_per_request(&self) -> usize {
        50
    }
}

/// Provider failures, before they get user-facing copy in `error.rs`.
///
/// Deliberately free of anything the provider sent back verbatim: bodies can
/// echo the captured text, and these end up in logs.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum TranslateError {
    /// The provider needs something the user hasn't set. The string is
    /// user-facing ("DeepL needs a key").
    #[error("not configured: {0}")]
    Unconfigured(String),

    /// The settings name a service this version does not know. Nothing was
    /// sent, above all not to another service.
    #[error("unknown service in the settings")]
    UnknownService,

    /// The settings could not be read, so nobody knows which service was
    /// chosen. Nothing was sent.
    #[error("the settings could not be read")]
    SettingsUnreadable,

    /// The address the person gave this service cannot be used. Nothing was
    /// sent, above all not to some other address (ADR-0011).
    #[error("address: {0:?}")]
    Address(address::AddressFault),

    /// The service wants a key, and the saved one belongs to another address,
    /// so it was not sent there (ADR-0011).
    #[error("the saved key belongs to another address")]
    KeyForOtherAddress,

    #[error("credentials rejected")]
    Auth,

    #[error("rate limited")]
    RateLimited,

    /// A daily or monthly allowance is used up — different advice from a
    /// rate limit, so a different variant.
    #[error("quota exhausted")]
    QuotaExceeded,

    #[error("language pair not supported: {0}")]
    UnsupportedLanguage(String),

    /// DNS, connect, TLS, timeout. The string is an error *kind*, never a URL.
    #[error("network: {0}")]
    Network(String),

    #[error("provider answered HTTP {0}")]
    Http(u16),

    /// The provider answered 200 with something we couldn't read.
    #[error("unexpected response: {0}")]
    BadResponse(String),
}

/* ------------------------------------------------------------ results -- */

/// One translated unit, positioned in virtual-desktop space.
///
/// One per OCR **block** (paragraph), not per line: a sentence that wraps
/// over three lines is translated as one sentence, and its translation is
/// drawn over the union of those three lines. Translating line by line would
/// both wreck the grammar and make alignment depend on the provider keeping
/// line breaks it has no reason to keep (TD-06, ADR-0006).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct TranslatedLine {
    /// Physical pixels, virtual-desktop space.
    pub bbox: Rect,
    pub source: String,
    pub translated: String,
    pub confidence: Option<f32>,
    /// Average height of the source lines in this block, physical pixels.
    /// The overlay sizes the translation's font from this, not from `bbox`,
    /// which for a paragraph is several lines tall.
    pub line_height: i32,
    /// The colour behind the source text, RGB, so the translation can be
    /// painted in the colours of the app it covers. `None` = unknown.
    pub background: Option<[u8; 3]>,
    /// Empty ground around `bbox`.
    pub room: Room,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct Timings {
    #[cfg_attr(test, ts(type = "number"))]
    pub ocr_ms: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub translate_ms: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub total_ms: u64,
}

/// What `translate_region` and `retranslate` return.
///
/// A translation failure is a *field* here, not a rejected promise: the OCR
/// text was read successfully and must stay on screen and copyable
/// (invariant 9, FR-44).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct TranslateResult {
    /// What the text was treated as: the user's override, the language
    /// detected from the text, or `"auto"` when the provider was left to
    /// decide.
    pub source_lang: String,
    pub target_lang: String,
    /// Empty when `error` is set, when `same_language` is set, or when
    /// `alignment_ok` is false.
    pub lines: Vec<TranslatedLine>,
    pub full_source: String,
    /// Empty when `error` is set.
    pub full_translation: String,
    /// False => segments could not be matched back onto blocks; the overlay
    /// must not draw in place and the panel carries the translation (TD-06).
    pub alignment_ok: bool,
    /// The text is already in the target language, so nothing was sent
    /// (FR-43).
    pub same_language: bool,
    #[cfg_attr(test, ts(as = "ProviderId"))]
    pub provider: String,
    /// Set when translation failed. The source text above is still valid.
    pub error: Option<AppError>,
    pub timings: Timings,
}

/* ------------------------------------------------------------- blocks -- */

/// A paragraph of recognized text and where it sits on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub text: String,
    /// Physical pixels, virtual-desktop space: the union of the block's lines.
    pub bbox: Rect,
    pub confidence: Option<f32>,
    /// Average source line height, physical pixels.
    pub line_height: i32,
    /// Filled in by the pipeline from the frozen frame; see `TranslatedLine`.
    pub background: Option<[u8; 3]>,
    /// As `background`.
    pub room: Room,
}

/// Group OCR lines into the blocks `assemble` already decided on.
///
/// Lines inside a block are joined with a space, exactly as in `full_text`,
/// so what is translated and what the panel shows as the source are the same
/// string.
pub fn blocks_from_ocr(ocr: &OcrResult) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut heights: Vec<(i64, i64)> = Vec::new(); // (sum, count) per block
    let mut current: Option<u32> = None;

    for line in &ocr.lines {
        let text = line.text.trim();
        if text.is_empty() {
            continue;
        }
        match (current, blocks.last_mut()) {
            (Some(id), Some(block)) if id == line.block_id => {
                block.text.push(' ');
                block.text.push_str(text);
                block.bbox = block.bbox.union(&line.bbox);
                block.confidence = min_confidence(block.confidence, line.confidence);
                if let Some(h) = heights.last_mut() {
                    h.0 += i64::from(line.bbox.h);
                    h.1 += 1;
                }
            }
            _ => {
                blocks.push(Block {
                    text: text.to_string(),
                    bbox: line.bbox,
                    confidence: line.confidence,
                    line_height: line.bbox.h,
                    background: None,
                    room: Room::default(),
                });
                heights.push((i64::from(line.bbox.h), 1));
                current = Some(line.block_id);
            }
        }
    }
    for (block, (sum, count)) in blocks.iter_mut().zip(heights) {
        block.line_height = (sum / count.max(1)) as i32;
    }
    blocks
}

/// A block is only as trustworthy as its least certain line.
fn min_confidence(a: Option<f32>, b: Option<f32>) -> Option<f32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(x), None) | (None, Some(x)) => Some(x),
        (None, None) => None,
    }
}

/* ----------------------------------------------------------- the job -- */

/// Everything needed to translate a capture again without re-reading it
/// (FR-54). Held in memory only, and dropped when the result is dismissed.
#[derive(Debug, Clone)]
pub struct TranslationInput {
    pub blocks: Vec<Block>,
    /// Detected or user-specified source language; `None` = let the provider
    /// detect it.
    pub source: Option<String>,
    pub ocr_ms: u64,
}

impl TranslationInput {
    pub fn full_source(&self) -> String {
        self.blocks
            .iter()
            .map(|b| b.text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

/// Decide what language the text is in, without the network.
///
/// The user's explicit choice wins. Otherwise the recognized *text* is
/// classified — never the OCR recognizer's language, which on a Turkish
/// Windows is "tr" for an English dialog too (ADR-0007). `None` means "not
/// sure", and the provider is asked to detect it.
pub fn resolve_source(user_override: Option<&str>, text: &str) -> Option<String> {
    if let Some(tag) = user_override.filter(|t| !t.trim().is_empty()) {
        return Some(lang::normalize(tag));
    }
    lang::detect(text)
}

/// Translate a prepared input. Pure apart from the provider call, so the
/// pipeline's every branch is testable with a fake provider.
///
/// `provider` is a `Result` because "you haven't configured a key" is a
/// translation failure like any other: the source text must still come back.
pub fn translate_input(
    input: &TranslationInput,
    provider: Result<&dyn TranslationProvider, TranslateError>,
    provider_id: ProviderId,
    target: &str,
) -> TranslateResult {
    let started = std::time::Instant::now();
    let target = lang::normalize(target);
    let full_source = input.full_source();

    let mut result = TranslateResult {
        source_lang: input.source.clone().unwrap_or_else(|| "auto".into()),
        target_lang: target.clone(),
        lines: Vec::new(),
        full_source,
        full_translation: String::new(),
        alignment_ok: false,
        same_language: false,
        provider: provider_id.as_str().to_string(),
        error: None,
        timings: Timings {
            ocr_ms: input.ocr_ms,
            ..Timings::default()
        },
    };

    // FR-43: the text is already in the language the user reads. Sending it
    // would cost a request and, at best, return it unchanged.
    if input
        .source
        .as_deref()
        .is_some_and(|source| lang::same_language(source, &target))
    {
        result.same_language = true;
        result.full_translation = result.full_source.clone();
        return finish(result, started);
    }

    let provider = match provider {
        Ok(provider) => provider,
        Err(e) => {
            result.error = Some(crate::error::translate_error(e, provider_id));
            return finish(result, started);
        }
    };

    let segments: Vec<String> = input.blocks.iter().map(|b| b.text.clone()).collect();

    match batch::translate_all(provider, &segments, input.source.as_deref(), &target) {
        Ok(outcome) => {
            result.full_translation = outcome.full_text;
            if let Some(translated) = outcome.segments {
                // The provider handed everything back untouched: the text was
                // already in the target language and detection just couldn't
                // tell beforehand (MyMemory does this for same-language
                // pairs). Drawing it over itself would help nobody.
                let unchanged = input
                    .blocks
                    .iter()
                    .zip(&translated)
                    .all(|(block, t)| block.text.trim() == t.trim());
                if unchanged {
                    result.same_language = true;
                    return finish(result, started);
                }
                result.alignment_ok = true;
                result.lines = input
                    .blocks
                    .iter()
                    .zip(translated)
                    .map(|(block, translated)| TranslatedLine {
                        bbox: block.bbox,
                        source: block.text.clone(),
                        translated,
                        confidence: block.confidence,
                        line_height: block.line_height,
                        background: block.background,
                        room: block.room,
                    })
                    .collect();
            }
        }
        Err(e) => result.error = Some(crate::error::translate_error(e, provider_id)),
    }

    finish(result, started)
}

fn finish(mut result: TranslateResult, started: std::time::Instant) -> TranslateResult {
    result.timings.translate_ms = started.elapsed().as_millis() as u64;
    result.timings.total_ms = result.timings.ocr_ms + result.timings.translate_ms;
    result
}

/// The address a key for this service belongs to under these settings.
///
/// `None` for services whose address is fixed in the code. An address that
/// cannot be used, or is missing, is a fault: an empty LibreTranslate field
/// means the public server, a refused one never does (ADR-0011).
pub fn key_address(settings: &Settings, id: ProviderId) -> Result<Option<String>, TranslateError> {
    let endpoint = match id {
        ProviderId::MyMemory | ProviderId::DeepL | ProviderId::Google => return Ok(None),
        ProviderId::LibreTranslate => settings
            .libretranslate_endpoint
            .as_deref()
            .unwrap_or(libretranslate::DEFAULT_ENDPOINT),
        ProviderId::Llm => settings.llm_endpoint.as_deref().ok_or_else(|| {
            TranslateError::Unconfigured(
                crate::i18n::t(
                    "The AI model needs a server address.",
                    "Yapay zekâ modeli için sunucu adresi gerekli.",
                )
                .into(),
            )
        })?,
    };
    address::check(endpoint)
        .map(Some)
        .map_err(TranslateError::Address)
}

/// Build the configured provider. `key` comes from `secrets.rs` and is
/// handed straight to the provider that sends it — if it belongs to the
/// address that provider will talk to. This is the only place a stored key
/// turns into a sent one, so the comparison cannot be forgotten elsewhere.
pub fn build_provider(
    settings: &Settings,
    key: Option<StoredKey>,
    transport: Arc<dyn Transport>,
) -> Result<Box<dyn TranslationProvider>, TranslateError> {
    let id = ProviderId::parse(&settings.provider).ok_or(TranslateError::UnknownService)?;
    let address = key_address(settings, id)?;
    let key = key.filter(|k| !k.value.trim().is_empty());

    let withheld = key
        .as_ref()
        .is_some_and(|k| address.is_some() && k.address != address);
    let key = key.filter(|_| !withheld).map(|k| k.value);

    if id.requires_key() && key.is_none() {
        let name = id.display_name();
        return Err(TranslateError::Unconfigured(crate::i18n::t(
            format!("{name} needs a key."),
            format!("{name} için bir anahtar gerekli."),
        )));
    }

    let provider: Box<dyn TranslationProvider> = match id {
        ProviderId::MyMemory => Box::new(mymemory::MyMemory::new(
            transport,
            settings.mymemory_email.clone(),
        )),
        ProviderId::LibreTranslate => Box::new(libretranslate::LibreTranslate::new(
            transport,
            settings
                .libretranslate_endpoint
                .clone()
                .unwrap_or_else(|| libretranslate::DEFAULT_ENDPOINT.to_string()),
            key,
        )),
        ProviderId::DeepL => Box::new(deepl::DeepL::new(transport, key.unwrap_or_default())),
        ProviderId::Google => Box::new(google::Google::new(transport, key.unwrap_or_default())),
        ProviderId::Llm => {
            let model = settings.llm_model.clone().ok_or_else(|| {
                TranslateError::Unconfigured(
                    crate::i18n::t(
                        "The AI model needs a model name.",
                        "Yapay zekâ modeli için model adı gerekli.",
                    )
                    .into(),
                )
            })?;
            // `key_address` above has refused a missing endpoint already.
            let endpoint = settings.llm_endpoint.clone().unwrap_or_default();
            Box::new(llm::Llm::new(transport, endpoint, model, key))
        }
    };
    Ok(if withheld {
        Box::new(WithoutItsKey(provider))
    } else {
        provider
    })
}

/// A service that runs without the saved key, because that belongs to another
/// address. Many need none (a local model, a server at home), so this is no
/// fault by itself. If the service does ask for one, the answer must not be
/// "your key was rejected": it was never sent.
struct WithoutItsKey(Box<dyn TranslationProvider>);

impl TranslationProvider for WithoutItsKey {
    fn id(&self) -> ProviderId {
        self.0.id()
    }

    fn translate(
        &self,
        segments: &[String],
        source: Option<&str>,
        target: &str,
    ) -> Result<Vec<String>, TranslateError> {
        self.0
            .translate(segments, source, target)
            .map_err(|e| match e {
                TranslateError::Auth | TranslateError::Unconfigured(_) => {
                    TranslateError::KeyForOtherAddress
                }
                other => other,
            })
    }

    fn max_chars_per_request(&self) -> usize {
        self.0.max_chars_per_request()
    }

    fn max_segments_per_request(&self) -> usize {
        self.0.max_segments_per_request()
    }
}

/// How a service stands with the current settings, for the Settings window.
/// Found out without a request, and without ever showing a key.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct ProviderStatus {
    /// A key is saved and belongs to the address that is set now.
    pub key_ready: bool,
    /// Set when a key is saved that is *not* used, because it belongs to this
    /// other address (`https://host:port`). Empty text: saved by an old
    /// version, and its address is not known.
    pub other_key_address: Option<String>,
    /// Why translating would fail before anything is sent: an address that
    /// cannot be used, a missing key, a missing model name.
    pub problem: Option<AppError>,
}

pub fn provider_status(
    settings: &Settings,
    id: ProviderId,
    key: Option<StoredKey>,
) -> ProviderStatus {
    let settings = Settings {
        provider: id.as_str().to_string(),
        ..settings.clone()
    };
    let fits = match (&key, key_address(&settings, id)) {
        (Some(key), Ok(address)) => address.is_none() || key.address == address,
        _ => false,
    };
    let other_key_address = key
        .as_ref()
        .filter(|_| !fits)
        .map(|k| k.address.clone().unwrap_or_default());
    ProviderStatus {
        key_ready: fits,
        other_key_address,
        problem: build_provider(&settings, key, UreqTransport::shared())
            .err()
            .map(|e| crate::error::translate_error(e, id)),
    }
}

#[cfg(test)]
pub(crate) mod testing {
    //! A provider that does what the test tells it to, and remembers what it
    //! was asked.

    use super::*;
    use std::sync::Mutex;

    pub enum Behaviour {
        /// Prefix every segment, keeping the count.
        Echo(&'static str),
        /// Return one string for the whole batch.
        Merge,
        Fail(TranslateError),
    }

    pub struct FakeProvider {
        pub behaviour: Behaviour,
        pub max_chars: usize,
        pub calls: Mutex<Vec<Vec<String>>>,
    }

    impl FakeProvider {
        pub fn new(behaviour: Behaviour) -> Self {
            Self {
                behaviour,
                max_chars: 10_000,
                calls: Mutex::new(Vec::new()),
            }
        }

        pub fn call_count(&self) -> usize {
            self.calls.lock().unwrap().len()
        }
    }

    impl TranslationProvider for FakeProvider {
        fn id(&self) -> ProviderId {
            ProviderId::MyMemory
        }

        fn translate(
            &self,
            segments: &[String],
            _source: Option<&str>,
            _target: &str,
        ) -> Result<Vec<String>, TranslateError> {
            self.calls.lock().unwrap().push(segments.to_vec());
            match &self.behaviour {
                Behaviour::Echo(prefix) => {
                    Ok(segments.iter().map(|s| format!("{prefix}{s}")).collect())
                }
                Behaviour::Merge => Ok(vec![segments.join(" ")]),
                Behaviour::Fail(e) => Err(e.clone()),
            }
        }

        fn max_chars_per_request(&self) -> usize {
            self.max_chars
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Behaviour, FakeProvider};
    use super::*;
    use crate::error::ErrorCode;
    use crate::ocr::OcrLine;

    fn line(text: &str, x: i32, y: i32, w: i32, h: i32, block_id: u32) -> OcrLine {
        OcrLine {
            text: text.into(),
            bbox: Rect { x, y, w, h },
            confidence: None,
            block_id,
        }
    }

    fn ocr(lines: Vec<OcrLine>) -> OcrResult {
        OcrResult {
            lines,
            full_text: String::new(),
            source_lang: "tr".into(),
            engine: "test".into(),
        }
    }

    fn input(blocks: &[&str], source: Option<&str>) -> TranslationInput {
        TranslationInput {
            blocks: blocks
                .iter()
                .enumerate()
                .map(|(i, text)| Block {
                    text: (*text).into(),
                    bbox: Rect {
                        x: -1200,
                        y: 40 * i as i32,
                        w: 300,
                        h: 30,
                    },
                    confidence: None,
                    line_height: 30,
                    background: None,
                    room: Room::default(),
                })
                .collect(),
            source: source.map(Into::into),
            ocr_ms: 12,
        }
    }

    #[test]
    fn provider_ids_round_trip_through_their_string_form() {
        for id in ProviderId::ALL {
            assert_eq!(ProviderId::parse(id.as_str()), Some(id));
        }
        assert_eq!(ProviderId::parse("babelfish"), None);
    }

    #[test]
    fn only_deepl_and_google_refuse_to_run_without_a_key() {
        assert!(!ProviderId::MyMemory.requires_key());
        assert!(!ProviderId::LibreTranslate.requires_key());
        assert!(!ProviderId::Llm.requires_key());
        assert!(ProviderId::DeepL.requires_key());
        assert!(ProviderId::Google.requires_key());
    }

    #[test]
    fn blocks_join_their_lines_and_union_their_boxes_at_a_negative_origin() {
        let blocks = blocks_from_ocr(&ocr(vec![
            line("Save your changes", -1900, 100, 300, 24, 0),
            line("before closing.", -1900, 128, 220, 24, 0),
            line("Cancel", -1500, 300, 80, 24, 1),
        ]));

        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].text, "Save your changes before closing.");
        assert_eq!(
            blocks[0].bbox,
            Rect {
                x: -1900,
                y: 100,
                w: 300,
                h: 52
            }
        );
        assert_eq!(blocks[1].text, "Cancel");
        assert_eq!(blocks[1].bbox.x, -1500);
        // Two 24px lines make a 52px-tall block, but its text is 24px.
        assert_eq!(blocks[0].line_height, 24);
    }

    #[test]
    fn blank_lines_do_not_make_blank_blocks() {
        let blocks = blocks_from_ocr(&ocr(vec![
            line("   ", 0, 0, 10, 10, 0),
            line("Hello", 0, 20, 50, 10, 1),
        ]));
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].text, "Hello");
    }

    #[test]
    fn the_least_certain_line_sets_a_blocks_confidence() {
        assert_eq!(min_confidence(Some(0.9), Some(0.4)), Some(0.4));
        assert_eq!(min_confidence(None, Some(0.7)), Some(0.7));
        assert_eq!(min_confidence(None, None), None);
    }

    #[test]
    fn the_users_source_override_beats_detection() {
        let text = "This is clearly a sentence written in the English language.";
        assert_eq!(resolve_source(Some("de-DE"), text).as_deref(), Some("de"));
        assert_eq!(resolve_source(None, text).as_deref(), Some("en"));
        assert_eq!(resolve_source(Some("  "), text).as_deref(), Some("en"));
    }

    #[test]
    fn a_successful_translation_lands_on_its_blocks() {
        let fake = FakeProvider::new(Behaviour::Echo("TR:"));
        let result = translate_input(
            &input(&["Hello there", "Close"], Some("en")),
            Ok(&fake),
            ProviderId::MyMemory,
            "tr-TR",
        );

        assert!(result.error.is_none());
        assert!(result.alignment_ok);
        assert_eq!(result.target_lang, "tr");
        assert_eq!(result.lines.len(), 2);
        assert_eq!(result.lines[0].translated, "TR:Hello there");
        assert_eq!(result.lines[1].bbox.x, -1200);
        assert_eq!(result.full_translation, "TR:Hello there\n\nTR:Close");
        assert_eq!(result.full_source, "Hello there\n\nClose");
        // Invariant 4: one capture, one request.
        assert_eq!(fake.call_count(), 1);
        assert_eq!(result.timings.ocr_ms, 12);
    }

    #[test]
    fn text_already_in_the_target_language_never_reaches_the_network() {
        let fake = FakeProvider::new(Behaviour::Echo("X"));
        let result = translate_input(
            &input(&["Merhaba dünya"], Some("tr")),
            Ok(&fake),
            ProviderId::MyMemory,
            "tr",
        );

        assert!(result.same_language);
        assert_eq!(fake.call_count(), 0);
        assert!(result.lines.is_empty());
        assert_eq!(result.full_translation, "Merhaba dünya");
    }

    #[test]
    fn an_unknown_source_is_left_to_the_provider_rather_than_skipped() {
        let fake = FakeProvider::new(Behaviour::Echo(">"));
        let result = translate_input(&input(&["OK"], None), Ok(&fake), ProviderId::MyMemory, "tr");
        assert!(!result.same_language);
        assert_eq!(fake.call_count(), 1);
        assert_eq!(result.source_lang, "auto");
    }

    #[test]
    fn a_provider_failure_keeps_the_source_text() {
        // Invariant 9: the OCR result survives every translation failure.
        let fake = FakeProvider::new(Behaviour::Fail(TranslateError::Network("dns".into())));
        let result = translate_input(
            &input(&["Hello", "World"], Some("en")),
            Ok(&fake),
            ProviderId::MyMemory,
            "tr",
        );

        let error = result.error.expect("a failure must be reported");
        assert_eq!(error.code, ErrorCode::ProviderUnavailable);
        assert_eq!(result.full_source, "Hello\n\nWorld");
        assert!(result.lines.is_empty());
        assert!(result.full_translation.is_empty());
    }

    #[test]
    fn a_missing_key_is_a_translation_failure_not_a_lost_capture() {
        let result = translate_input(
            &input(&["Hello"], Some("en")),
            Err(TranslateError::Unconfigured("DeepL needs a key.".into())),
            ProviderId::DeepL,
            "tr",
        );
        assert_eq!(
            result.error.map(|e| e.code),
            Some(ErrorCode::ProviderUnconfigured)
        );
        assert_eq!(result.full_source, "Hello");
    }

    #[test]
    fn a_merged_batch_falls_back_to_the_panel_instead_of_guessing() {
        // TD-06: a provider that returns fewer segments than it was sent must
        // not have its output smeared across the wrong boxes.
        let fake = FakeProvider::new(Behaviour::Merge);
        let result = translate_input(
            &input(&["One", "Two", "Three"], Some("en")),
            Ok(&fake),
            ProviderId::MyMemory,
            "tr",
        );

        assert!(!result.alignment_ok);
        assert!(result.lines.is_empty());
        assert_eq!(result.full_translation, "One Two Three");
        assert!(result.error.is_none());
    }

    #[test]
    fn deepl_and_google_without_a_key_fail_before_any_request() {
        let transport: Arc<dyn Transport> = Arc::new(http::testing::Recorder::new(vec![]));
        for provider in ["deepl", "google"] {
            let settings = Settings {
                provider: provider.into(),
                ..Default::default()
            };
            let built = build_provider(&settings, stored("   ", None), transport.clone());
            assert!(matches!(built, Err(TranslateError::Unconfigured(_))));
        }
    }

    fn stored(value: &str, address: Option<&str>) -> Option<StoredKey> {
        Some(StoredKey {
            value: value.into(),
            address: address.map(Into::into),
        })
    }

    fn libretranslate_at(endpoint: Option<&str>) -> Settings {
        let mut settings = Settings {
            provider: "libretranslate".into(),
            libretranslate_endpoint: endpoint.map(Into::into),
            ..Default::default()
        };
        // As every loaded and every saved file goes through it.
        settings.normalize();
        settings
    }

    fn llm_at(endpoint: &str) -> Settings {
        Settings {
            provider: "llm".into(),
            llm_endpoint: Some(endpoint.into()),
            llm_model: Some("m".into()),
            ..Default::default()
        }
    }

    /// Translate one word with these settings and report what was sent.
    fn attempt(
        settings: &Settings,
        key: Option<StoredKey>,
        status: u16,
        body: &str,
    ) -> (Arc<http::testing::Recorder>, TranslateResult) {
        let recorder = Arc::new(http::testing::Recorder::replying(status, body));
        let id = ProviderId::parse(&settings.provider).unwrap();
        let text = input(&["private words"], Some("en"));
        let result = match build_provider(settings, key, recorder.clone()) {
            Ok(p) => translate_input(&text, Ok(p.as_ref()), id, "tr"),
            Err(e) => translate_input(&text, Err(e), id, "tr"),
        };
        (recorder, result)
    }

    #[test]
    fn a_refused_address_sends_nothing_to_anybody() {
        for bad in [
            "http://nas:5000",
            "http://libretranslate.example",
            "192.168.1.10:5000",
            "https://me:pw@translate.invalid",
        ] {
            let (recorder, result) = attempt(
                &libretranslate_at(Some(bad)),
                stored("k", Some("https://libretranslate.com")),
                200,
                r#"{"translatedText":["x"]}"#,
            );
            assert!(recorder.sent.lock().unwrap().is_empty(), "{bad} was sent");
            let error = result.error.expect("a named fault");
            assert_eq!(error.code, ErrorCode::ProviderAddress, "{bad}");
            assert!(error.action.is_some());
            // Invariant 9.
            assert_eq!(result.full_source, "private words");
        }
    }

    #[test]
    fn only_an_empty_address_means_the_public_server() {
        for empty in [None, Some(""), Some("   ")] {
            let (recorder, _) = attempt(&libretranslate_at(empty), None, 200, "{}");
            assert_eq!(recorder.last().url, "https://libretranslate.com/translate");
        }
    }

    #[test]
    fn a_server_in_the_own_network_works_without_tls() {
        let (recorder, result) = attempt(
            &libretranslate_at(Some("http://192.168.1.10:5000")),
            None,
            200,
            r#"{"translatedText":["özel sözler"]}"#,
        );
        assert_eq!(recorder.last().url, "http://192.168.1.10:5000/translate");
        assert!(result.error.is_none());
    }

    #[test]
    fn a_key_never_goes_to_an_address_it_was_not_entered_for() {
        for other in [
            "https://gateway.invalid/v1",
            "https://api.openai.com:8443/v1",
            "https://api.openai.com.gateway.invalid/v1",
        ] {
            for address in [Some("https://api.openai.com"), None] {
                let (recorder, _) = attempt(&llm_at(other), stored("sk-a", address), 200, "{}");
                assert_eq!(recorder.header("Authorization"), None, "{other}");
            }
        }
        let (recorder, _) = attempt(
            &libretranslate_at(Some("http://192.168.1.10:5000")),
            stored("k-a", Some("https://libretranslate.com")),
            200,
            "{}",
        );
        assert!(recorder.last().body.unwrap().get("api_key").is_none());
    }

    #[test]
    fn a_key_still_goes_to_its_own_address() {
        let key = || stored("sk-a", Some("https://api.openai.com"));
        for path in ["/v1", "/v1/", "/v2/chat/completions"] {
            let (recorder, _) = attempt(
                &llm_at(&format!("https://api.openai.com{path}")),
                key(),
                200,
                "{}",
            );
            assert_eq!(
                recorder.header("Authorization").as_deref(),
                Some("Bearer sk-a")
            );
        }
        // DeepL and Google have one address; their old entries name none.
        let google = Settings {
            provider: "google".into(),
            ..Default::default()
        };
        let (recorder, _) = attempt(&google, stored("g-key", None), 200, "{}");
        assert_eq!(recorder.header("X-Goog-Api-Key").as_deref(), Some("g-key"));
    }

    #[test]
    fn a_service_that_wants_the_withheld_key_gets_a_true_message() {
        let (_, result) = attempt(
            &llm_at("https://gateway.invalid/v1"),
            stored("sk-a", Some("https://api.openai.com")),
            401,
            "{}",
        );
        let error = result.error.unwrap();
        assert_eq!(error.code, ErrorCode::ProviderUnconfigured);
        assert!(error.message.contains("another server"));

        // With the right key a refusal is still a refusal.
        let (_, result) = attempt(
            &llm_at("https://api.openai.com/v1"),
            stored("sk-a", Some("https://api.openai.com")),
            401,
            "{}",
        );
        assert_eq!(result.error.unwrap().code, ErrorCode::ProviderAuth);
    }

    #[test]
    fn settings_can_tell_how_a_service_stands() {
        let openai = || stored("sk-a", Some("https://api.openai.com"));

        let ready = provider_status(
            &llm_at("https://api.openai.com/v1"),
            ProviderId::Llm,
            openai(),
        );
        assert!(ready.key_ready && ready.problem.is_none());
        assert_eq!(ready.other_key_address, None);

        let moved = provider_status(&llm_at("https://b.invalid/v1"), ProviderId::Llm, openai());
        assert!(!moved.key_ready && moved.problem.is_none());
        assert_eq!(
            moved.other_key_address.as_deref(),
            Some("https://api.openai.com")
        );

        // The status of a service that is not the chosen one.
        let refused = provider_status(
            &Settings {
                libretranslate_endpoint: Some("http://nas:5000".into()),
                ..Default::default()
            },
            ProviderId::LibreTranslate,
            None,
        );
        assert_eq!(refused.problem.unwrap().code, ErrorCode::ProviderAddress);

        let deepl = provider_status(&Settings::default(), ProviderId::DeepL, None);
        assert_eq!(deepl.problem.unwrap().code, ErrorCode::ProviderUnconfigured);
    }

    #[test]
    fn an_old_key_belongs_to_the_address_it_was_sent_to() {
        let at = |s: &Settings, id| key_address(s, id).unwrap();
        // 1.0.2 sent it to the public server when the field was empty.
        assert_eq!(
            at(&libretranslate_at(None), ProviderId::LibreTranslate).as_deref(),
            Some("https://libretranslate.com")
        );
        assert_eq!(
            at(&llm_at("http://localhost:11434/v1"), ProviderId::Llm).as_deref(),
            Some("http://localhost:11434")
        );
        assert_eq!(at(&Settings::default(), ProviderId::DeepL), None);
    }

    #[test]
    fn the_keyless_default_builds_with_no_configuration() {
        let transport: Arc<dyn Transport> = Arc::new(http::testing::Recorder::new(vec![]));
        let built = build_provider(&Settings::default(), None, transport).unwrap();
        assert_eq!(built.id(), ProviderId::MyMemory);
    }

    #[test]
    fn an_llm_without_endpoint_or_model_says_which_is_missing() {
        let transport: Arc<dyn Transport> = Arc::new(http::testing::Recorder::new(vec![]));
        let settings = Settings {
            provider: "llm".into(),
            llm_endpoint: Some("https://api.example.invalid/v1".into()),
            llm_model: None,
            ..Default::default()
        };
        match build_provider(&settings, None, transport) {
            Err(TranslateError::Unconfigured(message)) => assert!(message.contains("model")),
            other => panic!("expected Unconfigured, got {:?}", other.map(|p| p.id())),
        }
    }
}
