//! LibreTranslate — for users who run their own instance.
//!
//! It was the planned keyless default (ADR-0003); the public instance at
//! libretranslate.com now answers every keyless request with "Visit
//! https://portal.libretranslate.com to get an API key" (measured
//! 2026-12-08), which is why ADR-0006 replaced it. It stays as a provider
//! because a self-hosted instance is the most private option there is.

use std::sync::Arc;

use serde_json::{json, Value};

use super::http::{HttpRequest, HttpResponse, Transport};
use super::{lang, ProviderId, TranslateError, TranslationProvider};

pub const DEFAULT_ENDPOINT: &str = "https://libretranslate.com";

pub struct LibreTranslate {
    transport: Arc<dyn Transport>,
    endpoint: String,
    key: Option<String>,
}

impl LibreTranslate {
    pub fn new(transport: Arc<dyn Transport>, endpoint: String, key: Option<String>) -> Self {
        Self {
            transport,
            endpoint: endpoint.trim().trim_end_matches('/').to_string(),
            key,
        }
    }

    fn request(&self, segments: &[String], source: Option<&str>, target: &str) -> HttpRequest {
        let mut body = json!({
            "q": segments,
            "source": source.map(code).unwrap_or_else(|| "auto".into()),
            "target": code(target),
            "format": "text",
        });
        if let Some(key) = &self.key {
            body["api_key"] = Value::String(key.clone());
        }
        HttpRequest::post_json(format!("{}/translate", self.endpoint), body)
    }
}

fn code(tag: &str) -> String {
    match lang::normalize(tag).as_str() {
        "zh" => "zh-Hans".into(),
        "zh-TW" => "zh-Hant".into(),
        other => other.to_string(),
    }
}

impl TranslationProvider for LibreTranslate {
    fn id(&self) -> ProviderId {
        ProviderId::LibreTranslate
    }

    fn translate(
        &self,
        segments: &[String],
        source: Option<&str>,
        target: &str,
    ) -> Result<Vec<String>, TranslateError> {
        let response = self
            .transport
            .send(&self.request(segments, source, target))
            .map_err(|e| TranslateError::Network(e.0))?;
        parse(&response, self.key.is_some())
    }

    fn max_chars_per_request(&self) -> usize {
        5_000
    }

    fn max_segments_per_request(&self) -> usize {
        100
    }
}

fn parse(response: &HttpResponse, has_key: bool) -> Result<Vec<String>, TranslateError> {
    let json = response.json();
    let error_text = json
        .as_ref()
        .and_then(|j| j.get("error"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_ascii_lowercase();

    if response.status != 200 {
        let about_key = error_text.contains("api key") || error_text.contains("api_key");
        return Err(match response.status {
            // A keyless request to an instance that wants one: the user has
            // to go and get a key, which is "unconfigured", not "rejected".
            400 | 403 if about_key && !has_key => TranslateError::Unconfigured(
                crate::i18n::t(
                    "This LibreTranslate server needs a key.",
                    "Bu LibreTranslate sunucusu bir anahtar istiyor.",
                )
                .into(),
            ),
            400 | 403 if about_key => TranslateError::Auth,
            400 => TranslateError::UnsupportedLanguage(
                "LibreTranslate rejected the language pair".into(),
            ),
            401 | 403 => TranslateError::Auth,
            429 => TranslateError::RateLimited,
            other => TranslateError::Http(other),
        });
    }

    let json = json.ok_or_else(|| TranslateError::BadResponse("not JSON".into()))?;
    match json.get("translatedText") {
        Some(Value::Array(items)) => items
            .iter()
            .map(|t| {
                t.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| TranslateError::BadResponse("non-string item".into()))
            })
            .collect(),
        // Older instances answer a single-element batch with a bare string.
        Some(Value::String(one)) => Ok(vec![one.clone()]),
        _ => Err(TranslateError::BadResponse("no translatedText".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::http::testing::Recorder;

    fn segs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn posts_an_array_to_the_configured_server() {
        let recorder = Arc::new(Recorder::replying(
            200,
            r#"{"translatedText":["Merhaba","Kapat"]}"#,
        ));
        let out = LibreTranslate::new(recorder.clone(), "http://localhost:5000/".into(), None)
            .translate(&segs(&["Hello", "Close"]), None, "tr")
            .unwrap();

        assert_eq!(out, segs(&["Merhaba", "Kapat"]));
        let sent = recorder.last();
        assert_eq!(sent.url, "http://localhost:5000/translate");
        let body = sent.body.unwrap();
        assert_eq!(body["source"], "auto");
        assert_eq!(body["q"], json!(["Hello", "Close"]));
        assert!(body.get("api_key").is_none());
    }

    #[test]
    fn the_public_instance_without_a_key_says_to_get_one() {
        // Recorded live from libretranslate.com, 2026-12-08.
        let recorder = Arc::new(Recorder::replying(
            400,
            r#"{"error":"Visit https://portal.libretranslate.com to get an API key"}"#,
        ));
        let err = LibreTranslate::new(recorder, DEFAULT_ENDPOINT.into(), None)
            .translate(&segs(&["Hello"]), None, "tr")
            .unwrap_err();
        assert!(matches!(err, TranslateError::Unconfigured(_)));
    }

    #[test]
    fn a_rejected_key_is_an_auth_error_and_the_key_is_sent_in_the_body() {
        let recorder = Arc::new(Recorder::replying(403, r#"{"error":"Invalid API key"}"#));
        let err = LibreTranslate::new(recorder.clone(), DEFAULT_ENDPOINT.into(), Some("k".into()))
            .translate(&segs(&["Hello"]), Some("en"), "tr")
            .unwrap_err();
        assert_eq!(err, TranslateError::Auth);
        assert_eq!(recorder.last().body.unwrap()["api_key"], "k");
    }

    #[test]
    fn a_bare_string_answer_is_accepted() {
        let recorder = Arc::new(Recorder::replying(200, r#"{"translatedText":"Merhaba"}"#));
        let out = LibreTranslate::new(recorder, DEFAULT_ENDPOINT.into(), None)
            .translate(&segs(&["Hello"]), Some("en"), "tr")
            .unwrap();
        assert_eq!(out, segs(&["Merhaba"]));
    }
}
