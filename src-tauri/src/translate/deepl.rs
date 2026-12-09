//! DeepL API (Free and Pro).
//!
//! A real batch API: `text` is an array and the answer is an array of the
//! same length, so alignment is exact. Free keys end in `:fx` and live on a
//! different host — the key itself decides which one is called.

use std::sync::Arc;

use serde_json::{json, Value};

use super::http::{HttpRequest, HttpResponse, Transport};
use super::{lang, ProviderId, TranslateError, TranslationProvider};

const FREE_ENDPOINT: &str = "https://api-free.deepl.com/v2/translate";
const PRO_ENDPOINT: &str = "https://api.deepl.com/v2/translate";

pub struct DeepL {
    transport: Arc<dyn Transport>,
    key: String,
}

impl DeepL {
    pub fn new(transport: Arc<dyn Transport>, key: String) -> Self {
        Self {
            transport,
            key: key.trim().to_string(),
        }
    }

    fn endpoint(&self) -> &'static str {
        if self.key.ends_with(":fx") {
            FREE_ENDPOINT
        } else {
            PRO_ENDPOINT
        }
    }

    fn request(&self, segments: &[String], source: Option<&str>, target: &str) -> HttpRequest {
        let mut body = json!({
            "text": segments,
            "target_lang": target_code(target),
        });
        if let Some(source) = source {
            body["source_lang"] = Value::String(source_code(source));
        }
        HttpRequest::post_json(self.endpoint(), body)
            .header("Authorization", format!("DeepL-Auth-Key {}", self.key))
    }
}

/// DeepL wants upper case, and a variant for the few targets where the
/// unqualified code is deprecated.
fn target_code(tag: &str) -> String {
    match lang::normalize(tag).as_str() {
        "en" => "EN-US".into(),
        "pt" => "PT-BR".into(),
        "zh" => "ZH-HANS".into(),
        "zh-TW" => "ZH-HANT".into(),
        "no" => "NB".into(),
        other => other.to_ascii_uppercase(),
    }
}

/// Source languages are never regional for DeepL.
fn source_code(tag: &str) -> String {
    match lang::normalize(tag).as_str() {
        "zh-TW" => "ZH".into(),
        "no" => "NB".into(),
        other => other.to_ascii_uppercase(),
    }
}

impl TranslationProvider for DeepL {
    fn id(&self) -> ProviderId {
        ProviderId::DeepL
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

    /// DeepL's request limit is 128 KiB; a capture is nowhere near it.
    fn max_chars_per_request(&self) -> usize {
        30_000
    }

    /// Documented maximum of `text` entries per request.
    fn max_segments_per_request(&self) -> usize {
        50
    }
}

fn parse(response: &HttpResponse) -> Result<Vec<String>, TranslateError> {
    match response.status {
        200 => {}
        401 | 403 => return Err(TranslateError::Auth),
        429 => return Err(TranslateError::RateLimited),
        // DeepL's own "quota exceeded" status.
        456 => return Err(TranslateError::QuotaExceeded),
        400 => {
            return Err(TranslateError::UnsupportedLanguage(
                "DeepL rejected the language pair".into(),
            ))
        }
        other => return Err(TranslateError::Http(other)),
    }

    let json = response
        .json()
        .ok_or_else(|| TranslateError::BadResponse("not JSON".into()))?;
    json.get("translations")
        .and_then(Value::as_array)
        .ok_or_else(|| TranslateError::BadResponse("no translations array".into()))?
        .iter()
        .map(|t| {
            t.get("text")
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

    const OK: &str = r#"{"translations":[{"detected_source_language":"EN","text":"Merhaba"},{"detected_source_language":"EN","text":"Kapat"}]}"#;

    #[test]
    fn a_free_key_goes_to_the_free_host_with_an_array_body() {
        let recorder = Arc::new(Recorder::replying(200, OK));
        let out = DeepL::new(recorder.clone(), "abc-123:fx".into())
            .translate(&segs(&["Hello", "Close"]), Some("en-US"), "tr")
            .unwrap();

        assert_eq!(out, segs(&["Merhaba", "Kapat"]));
        let sent = recorder.last();
        assert_eq!(sent.url, FREE_ENDPOINT);
        let body = sent.body.unwrap();
        assert_eq!(body["text"], json!(["Hello", "Close"]));
        assert_eq!(body["target_lang"], "TR");
        assert_eq!(body["source_lang"], "EN");
        assert_eq!(
            recorder.header("Authorization").as_deref(),
            Some("DeepL-Auth-Key abc-123:fx")
        );
    }

    #[test]
    fn a_pro_key_goes_to_the_pro_host_and_auto_omits_the_source() {
        let recorder = Arc::new(Recorder::replying(200, OK));
        let _ = DeepL::new(recorder.clone(), "pro-key".into()).translate(
            &segs(&["a", "b"]),
            None,
            "en",
        );
        let sent = recorder.last();
        assert_eq!(sent.url, PRO_ENDPOINT);
        let body = sent.body.unwrap();
        assert!(body.get("source_lang").is_none());
        assert_eq!(body["target_lang"], "EN-US");
    }

    #[test]
    fn deprecated_bare_targets_are_qualified() {
        assert_eq!(target_code("pt"), "PT-BR");
        assert_eq!(target_code("zh-Hant"), "ZH-HANT");
        assert_eq!(target_code("de"), "DE");
        assert_eq!(source_code("zh-TW"), "ZH");
    }

    #[test]
    fn status_codes_map_to_typed_errors() {
        // 403 recorded live with an invalid key, 2026-12-08.
        let cases = [
            (403, TranslateError::Auth),
            (429, TranslateError::RateLimited),
            (456, TranslateError::QuotaExceeded),
            (503, TranslateError::Http(503)),
        ];
        for (status, expected) in cases {
            let recorder = Arc::new(Recorder::replying(status, ""));
            let err = DeepL::new(recorder, "k:fx".into())
                .translate(&segs(&["a"]), None, "tr")
                .unwrap_err();
            assert_eq!(err, expected, "status {status}");
        }
    }

    #[test]
    fn a_malformed_success_is_a_bad_response_not_a_panic() {
        let recorder = Arc::new(Recorder::replying(200, r#"{"unexpected":true}"#));
        let err = DeepL::new(recorder, "k:fx".into())
            .translate(&segs(&["a"]), None, "tr")
            .unwrap_err();
        assert!(matches!(err, TranslateError::BadResponse(_)));
    }
}
