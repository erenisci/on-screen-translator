//! Any OpenAI-compatible chat-completions endpoint: OpenAI, a local Ollama or
//! LM Studio, or a gateway in front of another model.
//!
//! The batch is sent as a JSON array and the model is told to answer with an
//! array of the same length. Models do not always comply, so the answer is
//! parsed defensively and a wrong count is reported as misalignment like any
//! other provider's (TD-06) — never patched up.

use std::sync::Arc;

use serde_json::{json, Value};

use super::http::{HttpRequest, HttpResponse, Transport};
use super::{lang, ProviderId, TranslateError, TranslationProvider};

pub struct Llm {
    transport: Arc<dyn Transport>,
    url: String,
    model: String,
    key: Option<String>,
}

impl Llm {
    pub fn new(
        transport: Arc<dyn Transport>,
        endpoint: String,
        model: String,
        key: Option<String>,
    ) -> Self {
        Self {
            transport,
            url: chat_url(&endpoint),
            model: model.trim().to_string(),
            key,
        }
    }

    fn request(&self, segments: &[String], source: Option<&str>, target: &str) -> HttpRequest {
        let from = source
            .map(|s| format!(" from {}", lang::english_name(s)))
            .unwrap_or_default();
        let system = format!(
            "You are a translation engine. The user sends a JSON array of strings read from a \
             screen. Translate each string{from} into {}. Reply with ONLY a JSON array of \
             strings: exactly one item per input item, in the same order. Keep numbers, names, \
             code and punctuation. No commentary, no code fences.",
            lang::english_name(target)
        );
        let user = serde_json::to_string(segments).unwrap_or_else(|_| "[]".into());

        let mut request = HttpRequest::post_json(
            self.url.clone(),
            json!({
                "model": self.model,
                "temperature": 0,
                "messages": [
                    { "role": "system", "content": system },
                    { "role": "user", "content": user },
                ],
            }),
        );
        if let Some(key) = &self.key {
            request = request.header("Authorization", format!("Bearer {key}"));
        }
        request
    }
}

/// Accept either a base URL (`https://api.openai.com/v1`) or the full
/// completions URL.
fn chat_url(endpoint: &str) -> String {
    let trimmed = endpoint.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/chat/completions")
    }
}

impl TranslationProvider for Llm {
    fn id(&self) -> ProviderId {
        ProviderId::Llm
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

    fn max_chars_per_request(&self) -> usize {
        6_000
    }

    fn max_segments_per_request(&self) -> usize {
        60
    }
}

fn parse(response: &HttpResponse) -> Result<Vec<String>, TranslateError> {
    match response.status {
        200 => {}
        401 | 403 => return Err(TranslateError::Auth),
        429 => return Err(TranslateError::RateLimited),
        other => return Err(TranslateError::Http(other)),
    }

    let json = response
        .json()
        .ok_or_else(|| TranslateError::BadResponse("not JSON".into()))?;
    let content = json
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .ok_or_else(|| TranslateError::BadResponse("no message content".into()))?;

    extract_array(content).ok_or_else(|| TranslateError::BadResponse("no JSON array".into()))
}

/// Find the JSON array in a model's answer, tolerating code fences and a
/// sentence of preamble.
fn extract_array(content: &str) -> Option<Vec<String>> {
    let start = content.find('[')?;
    let end = content.rfind(']')?;
    if end <= start {
        return None;
    }
    let items: Vec<Value> = serde_json::from_str(&content[start..=end]).ok()?;
    Some(
        items
            .into_iter()
            .map(|v| match v {
                Value::String(s) => s,
                other => other.to_string(),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::http::testing::Recorder;

    fn segs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn completion(content: &str) -> String {
        json!({ "choices": [{ "message": { "role": "assistant", "content": content } }] })
            .to_string()
    }

    #[test]
    fn sends_the_batch_as_a_json_array_with_a_bearer_key() {
        let recorder = Arc::new(Recorder::replying(
            200,
            &completion(r#"["Merhaba","Kapat"]"#),
        ));
        let out = Llm::new(
            recorder.clone(),
            "https://api.example.invalid/v1/".into(),
            "small-model".into(),
            Some("sk-test".into()),
        )
        .translate(&segs(&["Hello", "Close"]), Some("en"), "tr")
        .unwrap();

        assert_eq!(out, segs(&["Merhaba", "Kapat"]));
        let sent = recorder.last();
        assert_eq!(sent.url, "https://api.example.invalid/v1/chat/completions");
        assert_eq!(
            recorder.header("Authorization").as_deref(),
            Some("Bearer sk-test")
        );
        let body = sent.body.unwrap();
        assert_eq!(body["model"], "small-model");
        assert_eq!(body["messages"][1]["content"], r#"["Hello","Close"]"#);
        let system = body["messages"][0]["content"].as_str().unwrap();
        assert!(system.contains("into Turkish"));
        assert!(system.contains("from English"));
    }

    #[test]
    fn a_local_model_needs_no_key() {
        let recorder = Arc::new(Recorder::replying(200, &completion(r#"["a"]"#)));
        let _ = Llm::new(
            recorder.clone(),
            "http://localhost:11434/v1/chat/completions".into(),
            "llama".into(),
            None,
        )
        .translate(&segs(&["x"]), None, "tr");
        assert_eq!(recorder.header("Authorization"), None);
        assert_eq!(
            recorder.last().url,
            "http://localhost:11434/v1/chat/completions"
        );
    }

    #[test]
    fn tolerates_fences_and_preamble() {
        assert_eq!(
            extract_array("Here you go:\n```json\n[\"Bir\", \"İki\"]\n```"),
            Some(segs(&["Bir", "İki"]))
        );
        assert_eq!(extract_array("no array here"), None);
    }

    #[test]
    fn a_wrong_count_is_returned_as_is_for_the_caller_to_reject() {
        let recorder = Arc::new(Recorder::replying(200, &completion(r#"["only one"]"#)));
        let out = Llm::new(recorder, "https://x.invalid/v1".into(), "m".into(), None)
            .translate(&segs(&["a", "b"]), None, "tr")
            .unwrap();
        assert_eq!(out.len(), 1);
    }

    #[test]
    fn statuses_are_typed() {
        // 401 recorded live from api.openai.com with an invalid key, 2026-12-08.
        for (status, expected) in [
            (401, TranslateError::Auth),
            (429, TranslateError::RateLimited),
            (404, TranslateError::Http(404)),
        ] {
            let recorder = Arc::new(Recorder::replying(status, "{}"));
            let err = Llm::new(recorder, "https://x.invalid".into(), "m".into(), None)
                .translate(&segs(&["a"]), None, "tr")
                .unwrap_err();
            assert_eq!(err, expected);
        }
    }
}
