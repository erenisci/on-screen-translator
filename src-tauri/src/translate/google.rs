//! Google Cloud Translation, Basic (v2).
//!
//! `q` is an array and the answer keeps its order. The key travels in the
//! `X-Goog-Api-Key` header rather than the `?key=` query parameter Google's
//! examples use, so it cannot end up in a URL that something might log.

use std::sync::Arc;

use serde_json::{json, Value};

use super::http::{HttpRequest, HttpResponse, Transport};
use super::{lang, ProviderId, TranslateError, TranslationProvider};

const ENDPOINT: &str = "https://translation.googleapis.com/language/translate/v2";

pub struct Google {
    transport: Arc<dyn Transport>,
    key: String,
}

impl Google {
    pub fn new(transport: Arc<dyn Transport>, key: String) -> Self {
        Self {
            transport,
            key: key.trim().to_string(),
        }
    }

    fn request(&self, segments: &[String], source: Option<&str>, target: &str) -> HttpRequest {
        let mut body = json!({
            "q": segments,
            "target": code(target),
            // Plain text in, plain text out — no HTML entities to undo.
            "format": "text",
        });
        if let Some(source) = source {
            body["source"] = Value::String(code(source));
        }
        HttpRequest::post_json(ENDPOINT, body).header("X-Goog-Api-Key", self.key.clone())
    }
}

fn code(tag: &str) -> String {
    match lang::normalize(tag).as_str() {
        "zh" => "zh-CN".into(),
        other => other.to_string(),
    }
}

impl TranslationProvider for Google {
    fn id(&self) -> ProviderId {
        ProviderId::Google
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
        parse(&response)
    }

    /// Google recommends at most 5k characters per request for v2 latency;
    /// the hard limit is higher. A capture rarely comes close.
    fn max_chars_per_request(&self) -> usize {
        5_000
    }

    fn max_segments_per_request(&self) -> usize {
        128
    }
}

fn parse(response: &HttpResponse) -> Result<Vec<String>, TranslateError> {
    let json = response.json();

    if response.status != 200 {
        let reason = json
            .as_ref()
            .map(|j| j.to_string().to_ascii_uppercase())
            .unwrap_or_default();
        return Err(match response.status {
            // Google answers an invalid key with 400 API_KEY_INVALID
            // (recorded live, 2026-12-08), not 401.
            400 if reason.contains("API_KEY_INVALID") || reason.contains("API KEY NOT VALID") => {
                TranslateError::Auth
            }
            400 => TranslateError::UnsupportedLanguage("Google rejected the language pair".into()),
            401 | 403 => TranslateError::Auth,
            429 => TranslateError::RateLimited,
            other => TranslateError::Http(other),
        });
    }

    let json = json.ok_or_else(|| TranslateError::BadResponse("not JSON".into()))?;
    json.pointer("/data/translations")
        .and_then(Value::as_array)
        .ok_or_else(|| TranslateError::BadResponse("no translations array".into()))?
        .iter()
        .map(|t| {
            t.get("translatedText")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| TranslateError::BadResponse("translation without text".into()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::http::testing::Recorder;

    fn segs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    const OK: &str = r#"{"data":{"translations":[{"translatedText":"Merhaba","detectedSourceLanguage":"en"},{"translatedText":"Kapat","detectedSourceLanguage":"en"}]}}"#;
    const BAD_KEY: &str = r#"{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","errors":[{"message":"API key not valid. Please pass a valid API key.","domain":"global","reason":"badRequest"}],"status":"INVALID_ARGUMENT","details":[{"@type":"type.googleapis.com/google.rpc.ErrorInfo","reason":"API_KEY_INVALID","domain":"googleapis.com"}]}}"#;

    #[test]
    fn sends_an_array_with_the_key_in_a_header_not_the_url() {
        let recorder = Arc::new(Recorder::replying(200, OK));
        let out = Google::new(recorder.clone(), "AIza-test".into())
            .translate(&segs(&["Hello", "Close"]), None, "tr-TR")
            .unwrap();

        assert_eq!(out, segs(&["Merhaba", "Kapat"]));
        let sent = recorder.last();
        assert!(!sent.url.contains("AIza-test"));
        assert!(sent.query.is_empty());
        assert_eq!(
            recorder.header("X-Goog-Api-Key").as_deref(),
            Some("AIza-test")
        );
        let body = sent.body.unwrap();
        assert_eq!(body["q"], json!(["Hello", "Close"]));
        assert_eq!(body["target"], "tr");
        assert_eq!(body["format"], "text");
        assert!(body.get("source").is_none());
    }

    #[test]
    fn an_invalid_key_is_an_auth_error_even_though_google_says_400() {
        let recorder = Arc::new(Recorder::replying(400, BAD_KEY));
        let err = Google::new(recorder, "bad".into())
            .translate(&segs(&["a"]), Some("en"), "tr")
            .unwrap_err();
        assert_eq!(err, TranslateError::Auth);
    }

    #[test]
    fn other_statuses_are_typed() {
        for (status, expected) in [
            (403, TranslateError::Auth),
            (429, TranslateError::RateLimited),
            (500, TranslateError::Http(500)),
        ] {
            let recorder = Arc::new(Recorder::replying(status, "{}"));
            let err = Google::new(recorder, "k".into())
                .translate(&segs(&["a"]), None, "tr")
                .unwrap_err();
            assert_eq!(err, expected);
        }
    }

    #[test]
    fn chinese_targets_get_the_region_google_expects() {
        assert_eq!(code("zh"), "zh-CN");
        assert_eq!(code("zh-Hant"), "zh-TW");
    }
}
