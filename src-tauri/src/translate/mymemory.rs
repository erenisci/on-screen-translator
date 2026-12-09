//! MyMemory — the keyless default (ADR-0006).
//!
//! A documented public API that needs no account: 5,000 characters a day per
//! IP anonymously, 50,000 when the request carries a contact email (`de`).
//! Its limits shape this file:
//!
//! - **500 characters per query** (measured: 520 is rejected with
//!   "QUERY LENGTH LIMIT EXCEEDED"), so `batch` packs to `MAX_CHARS`.
//! - **One string per query.** Segments are joined with `\n`, which the
//!   service preserves (measured), and split back on the way out. A count
//!   mismatch is reported as misalignment, never guessed at.
//! - **Errors arrive as HTTP 200** with the message in `translatedText`, so
//!   the status field inside the body is what's checked.

use std::sync::Arc;

use serde_json::Value;

use super::http::{HttpRequest, HttpResponse, Transport};
use super::{lang, ProviderId, TranslateError, TranslationProvider};

pub const ENDPOINT: &str = "https://api.mymemory.translated.net/get";

/// The service's limit is 500; the margin absorbs the `\n` separators.
const MAX_CHARS: usize = 480;

pub struct MyMemory {
    transport: Arc<dyn Transport>,
    email: Option<String>,
}

impl MyMemory {
    pub fn new(transport: Arc<dyn Transport>, email: Option<String>) -> Self {
        let email = email.filter(|e| e.contains('@'));
        Self { transport, email }
    }

    fn request(&self, segments: &[String], source: Option<&str>, target: &str) -> HttpRequest {
        let source = source.map(code).unwrap_or_else(|| "autodetect".into());
        let mut request = HttpRequest::get(ENDPOINT)
            .query("q", segments.join("\n"))
            .query("langpair", format!("{source}|{}", code(target)));
        if let Some(email) = &self.email {
            request = request.query("de", email.clone());
        }
        request
    }
}

/// MyMemory wants RFC 3066 for Chinese and two letters for everything else.
fn code(tag: &str) -> String {
    match lang::normalize(tag).as_str() {
        "zh" => "zh-CN".into(),
        other => other.to_string(),
    }
}

impl TranslationProvider for MyMemory {
    fn id(&self) -> ProviderId {
        ProviderId::MyMemory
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
        parse(&response, segments)
    }

    fn max_chars_per_request(&self) -> usize {
        MAX_CHARS
    }
}

fn parse(response: &HttpResponse, segments: &[String]) -> Result<Vec<String>, TranslateError> {
    if response.status == 429 {
        return Err(TranslateError::RateLimited);
    }
    let Some(json) = response.json() else {
        return Err(if response.status >= 400 {
            TranslateError::Http(response.status)
        } else {
            TranslateError::BadResponse("not JSON".into())
        });
    };

    let text = json
        .pointer("/responseData/translatedText")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let details = json
        .get("responseDetails")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_ascii_uppercase();
    // Sometimes a number, sometimes a string ("403") — measured, both.
    let status = match json.get("responseStatus") {
        Some(Value::Number(n)) => n.as_u64().unwrap_or(0) as u16,
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        _ => response.status,
    };

    if json.get("quotaFinished").and_then(Value::as_bool) == Some(true)
        || text.starts_with("MYMEMORY WARNING")
    {
        return Err(TranslateError::QuotaExceeded);
    }

    if status != 200 {
        // Matching the service's own phrases, then dropping them: `details`
        // is the service's text and stays out of anything we log.
        if details.contains("DISTINCT LANGUAGES") {
            // The text is already in the target language. Not a failure:
            // hand it back unchanged and let FR-43 apply after the fact.
            return Ok(segments.to_vec());
        }
        if details.contains("INVALID") && details.contains("LANGUAGE") {
            return Err(TranslateError::UnsupportedLanguage(
                "MyMemory doesn't support this language".into(),
            ));
        }
        if status == 429 {
            return Err(TranslateError::RateLimited);
        }
        return Err(TranslateError::Http(status));
    }

    Ok(unescape(text)
        .split('\n')
        .map(|s| s.trim().to_string())
        .collect())
}

/// The service occasionally returns HTML entities in plain text.
fn unescape(text: &str) -> String {
    text.replace("&#39;", "'")
        .replace("&#039;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::http::testing::Recorder;

    fn provider(recorder: Arc<Recorder>, email: Option<&str>) -> MyMemory {
        MyMemory::new(recorder, email.map(Into::into))
    }

    fn segs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    // Recorded 2026-12-08 from the live service, trimmed of `matches`.
    const OK_TWO_LINES: &str = r#"{"responseData":{"translatedText":"Kapatmadan önce değişikliklerinizi kaydedin.\nDosya açılamadı.","match":0.85},"quotaFinished":false,"mtLangSupported":null,"responseDetails":"","responseStatus":200,"responderId":null,"exception_code":null}"#;
    const SAME_LANGUAGE: &str = r#"{"responseData":{"translatedText":"PLEASE SELECT TWO DISTINCT LANGUAGES"},"quotaFinished":null,"mtLangSupported":null,"responseDetails":"PLEASE SELECT TWO DISTINCT LANGUAGES","responseStatus":"403","responderId":null,"exception_code":null,"matches":""}"#;
    const BAD_TARGET: &str = r#"{"responseData":{"translatedText":"'XX' IS AN INVALID TARGET LANGUAGE . EXAMPLE: LANGPAIR=EN|IT USING 2 LETTER ISO OR RFC3066 LIKE ZH-CN."},"quotaFinished":null,"mtLangSupported":null,"responseDetails":"'XX' IS AN INVALID TARGET LANGUAGE","responseStatus":403}"#;
    const TOO_LONG: &str = r#"{"responseData":{"translatedText":"QUERY LENGTH LIMIT EXCEEDED. MAX ALLOWED QUERY : 500 CHARS"},"quotaFinished":false,"responseDetails":"QUERY LENGTH LIMIT EXCEEDED. MAX ALLOWED QUERY : 500 CHARS","responseStatus":403}"#;
    const QUOTA: &str = r#"{"responseData":{"translatedText":"MYMEMORY WARNING: YOU USED ALL AVAILABLE FREE TRANSLATIONS FOR TODAY. NEXT AVAILABLE IN  10 HOURS 12 MINUTES 40 SECONDS"},"quotaFinished":true,"responseDetails":"","responseStatus":429}"#;

    #[test]
    fn sends_one_query_with_segments_joined_by_newlines() {
        let recorder = Arc::new(Recorder::replying(200, OK_TWO_LINES));
        let out = provider(recorder.clone(), None)
            .translate(
                &segs(&[
                    "Save your changes before closing.",
                    "The file could not be opened.",
                ]),
                Some("en-US"),
                "tr",
            )
            .unwrap();

        assert_eq!(
            out,
            segs(&[
                "Kapatmadan önce değişikliklerinizi kaydedin.",
                "Dosya açılamadı."
            ])
        );
        assert_eq!(recorder.sent.lock().unwrap().len(), 1);
        assert_eq!(
            recorder.query("q").as_deref(),
            Some("Save your changes before closing.\nThe file could not be opened.")
        );
        assert_eq!(recorder.query("langpair").as_deref(), Some("en|tr"));
        assert_eq!(recorder.query("de"), None);
    }

    #[test]
    fn an_unknown_source_asks_the_service_to_detect() {
        let recorder = Arc::new(Recorder::replying(200, OK_TWO_LINES));
        let _ = provider(recorder.clone(), None).translate(&segs(&["a", "b"]), None, "zh-Hans");
        assert_eq!(
            recorder.query("langpair").as_deref(),
            Some("autodetect|zh-CN")
        );
    }

    #[test]
    fn a_contact_email_is_sent_only_when_it_looks_like_one() {
        let recorder = Arc::new(Recorder::replying(200, OK_TWO_LINES));
        let _ = provider(recorder.clone(), Some("me@example.com")).translate(
            &segs(&["a", "b"]),
            Some("en"),
            "tr",
        );
        assert_eq!(recorder.query("de").as_deref(), Some("me@example.com"));

        let recorder = Arc::new(Recorder::replying(200, OK_TWO_LINES));
        let _ = provider(recorder.clone(), Some("not an email")).translate(
            &segs(&["a", "b"]),
            Some("en"),
            "tr",
        );
        assert_eq!(recorder.query("de"), None);
    }

    #[test]
    fn same_language_comes_back_unchanged_rather_than_as_an_error() {
        let recorder = Arc::new(Recorder::replying(200, SAME_LANGUAGE));
        let out = provider(recorder, None)
            .translate(&segs(&["Merhaba, nasılsın?"]), None, "tr")
            .unwrap();
        assert_eq!(out, segs(&["Merhaba, nasılsın?"]));
    }

    #[test]
    fn an_invalid_language_is_typed() {
        let recorder = Arc::new(Recorder::replying(200, BAD_TARGET));
        let err = provider(recorder, None)
            .translate(&segs(&["Hello"]), Some("en"), "xx")
            .unwrap_err();
        assert!(matches!(err, TranslateError::UnsupportedLanguage(_)));
    }

    #[test]
    fn the_daily_quota_is_its_own_error() {
        let recorder = Arc::new(Recorder::replying(200, QUOTA));
        let err = provider(recorder, None)
            .translate(&segs(&["Hello"]), Some("en"), "tr")
            .unwrap_err();
        assert_eq!(err, TranslateError::QuotaExceeded);
    }

    #[test]
    fn an_over_long_query_surfaces_as_an_http_error_not_a_translation() {
        // batch.rs should make this unreachable; if it ever isn't, the error
        // text must not be shown to the user as their translation.
        let recorder = Arc::new(Recorder::replying(200, TOO_LONG));
        let err = provider(recorder, None)
            .translate(&segs(&["x"]), Some("en"), "tr")
            .unwrap_err();
        assert_eq!(err, TranslateError::Http(403));
    }

    #[test]
    fn a_dropped_connection_is_a_network_error() {
        let recorder = Arc::new(Recorder::new(vec![Err(crate::translate::TransportError(
            "Connection Failed".into(),
        ))]));
        let err = provider(recorder, None)
            .translate(&segs(&["Hello"]), Some("en"), "tr")
            .unwrap_err();
        assert_eq!(err, TranslateError::Network("Connection Failed".into()));
    }

    #[test]
    fn html_entities_are_decoded() {
        let body = r#"{"responseData":{"translatedText":"Tom&#39;un &quot;dosyası&quot; &amp; verisi"},"responseStatus":200}"#;
        let recorder = Arc::new(Recorder::replying(200, body));
        let out = provider(recorder, None)
            .translate(&segs(&["Tom's \"file\" & data"]), Some("en"), "tr")
            .unwrap();
        assert_eq!(out, segs(&["Tom'un \"dosyası\" & verisi"]));
    }

    #[test]
    fn the_per_request_limit_stays_under_the_services_500() {
        let p = MyMemory::new(Arc::new(Recorder::new(vec![])), None);
        assert!(p.max_chars_per_request() < 500);
    }
}
