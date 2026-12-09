//! The app's only door to the network (NFR-S5, project-structure.md).
//!
//! Providers describe a request as data (`HttpRequest`) and parse a response
//! from data (`HttpResponse`). Only `UreqTransport` actually sends anything,
//! so every provider is tested against recorded responses with no network,
//! and the privacy claim — text only, to the provider the user chose — is
//! verifiable by reading this one file.

use std::sync::Arc;
use std::time::Duration;

/// A request, described. Its `Debug` prints the method and host only:
/// headers carry keys, and MyMemory's query string carries the captured text.
#[derive(Clone)]
pub struct HttpRequest {
    pub method: Method,
    pub url: String,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub body: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

impl HttpRequest {
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: Method::Get,
            url: url.into(),
            query: Vec::new(),
            headers: Vec::new(),
            body: None,
        }
    }

    pub fn post_json(url: impl Into<String>, body: serde_json::Value) -> Self {
        Self {
            method: Method::Post,
            url: url.into(),
            query: Vec::new(),
            headers: Vec::new(),
            body: Some(body),
        }
    }

    pub fn query(mut self, key: &str, value: impl Into<String>) -> Self {
        self.query.push((key.to_string(), value.into()));
        self
    }

    pub fn header(mut self, key: &str, value: impl Into<String>) -> Self {
        self.headers.push((key.to_string(), value.into()));
        self
    }

    /// The host, for logs. Never the path or query.
    pub fn host(&self) -> &str {
        let without_scheme = self.url.split("://").nth(1).unwrap_or(&self.url);
        without_scheme.split('/').next().unwrap_or_default()
    }
}

impl std::fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} https://{}/…", self.method, self.host())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

impl HttpResponse {
    pub fn json(&self) -> Option<serde_json::Value> {
        serde_json::from_str(&self.body).ok()
    }
}

/// Network-level failure. Holds an error *kind* only ("Dns Failed",
/// "Connection Failed"), never the URL the request went to.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{0}")]
pub struct TransportError(pub String);

pub trait Transport: Send + Sync {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError>;
}

/// The real thing: blocking HTTPS through the OS's own TLS stack.
pub struct UreqTransport {
    agent: Result<ureq::Agent, TransportError>,
}

impl UreqTransport {
    pub fn new() -> Self {
        let agent = native_tls::TlsConnector::new()
            .map_err(|_| TransportError("TLS unavailable".into()))
            .map(|tls| {
                ureq::AgentBuilder::new()
                    .tls_connector(Arc::new(tls))
                    // Corporate networks: honour HTTPS_PROXY / HTTP_PROXY.
                    .try_proxy_from_env(true)
                    .timeout_connect(Duration::from_secs(6))
                    // Generous for an LLM; the overlay shows progress after
                    // 300 ms and Esc always works, so the user is never stuck.
                    .timeout(Duration::from_secs(30))
                    .user_agent(concat!("on-screen-translator/", env!("CARGO_PKG_VERSION")))
                    .build()
            });
        Self { agent }
    }

    pub fn shared() -> Arc<dyn Transport> {
        Arc::new(Self::new())
    }
}

impl Default for UreqTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for UreqTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
        let agent = self.agent.as_ref().map_err(Clone::clone)?;

        let method = match request.method {
            Method::Get => "GET",
            Method::Post => "POST",
        };
        let mut call = agent.request(method, &request.url);
        for (key, value) in &request.query {
            call = call.query(key, value);
        }
        for (key, value) in &request.headers {
            call = call.set(key, value);
        }

        let outcome = match &request.body {
            Some(body) => call.send_json(body),
            None => call.call(),
        };

        match outcome {
            Ok(response) => read(response),
            // Non-2xx is still an answer: the provider decides what it means.
            Err(ureq::Error::Status(_, response)) => read(response),
            // `kind()` and not `to_string()`: the full error embeds the URL,
            // and MyMemory's URL contains the user's text (invariant 5).
            Err(ureq::Error::Transport(transport)) => {
                Err(TransportError(transport.kind().to_string()))
            }
        }
    }
}

fn read(response: ureq::Response) -> Result<HttpResponse, TransportError> {
    let status = response.status();
    let body = response
        .into_string()
        .map_err(|_| TransportError("response body unreadable".into()))?;
    Ok(HttpResponse { status, body })
}

#[cfg(test)]
pub(crate) mod testing {
    //! A transport that replays canned responses and records what it was sent.

    use super::*;
    use std::sync::Mutex;

    pub struct Recorder {
        responses: Mutex<Vec<Result<HttpResponse, TransportError>>>,
        pub sent: Mutex<Vec<HttpRequest>>,
    }

    impl Recorder {
        pub fn new(responses: Vec<Result<HttpResponse, TransportError>>) -> Self {
            Self {
                responses: Mutex::new(responses),
                sent: Mutex::new(Vec::new()),
            }
        }

        pub fn replying(status: u16, body: &str) -> Self {
            Self::new(vec![Ok(HttpResponse {
                status,
                body: body.to_string(),
            })])
        }

        pub fn last(&self) -> HttpRequest {
            self.sent
                .lock()
                .unwrap()
                .last()
                .cloned()
                .expect("nothing sent")
        }

        pub fn header(&self, key: &str) -> Option<String> {
            self.last()
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v.clone())
        }

        pub fn query(&self, key: &str) -> Option<String> {
            self.last()
                .query
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        }
    }

    impl Transport for Recorder {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse, TransportError> {
            self.sent.lock().unwrap().push(request.clone());
            let mut responses = self.responses.lock().unwrap();
            if responses.is_empty() {
                return Err(TransportError("no canned response".into()));
            }
            responses.remove(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_never_contains_the_query_or_headers() {
        let request = HttpRequest::get("https://api.mymemory.translated.net/get")
            .query("q", "my private screen text")
            .header("Authorization", "DeepL-Auth-Key secret-key-123");
        let printed = format!("{request:?}");

        assert!(printed.contains("api.mymemory.translated.net"));
        assert!(!printed.contains("private"));
        assert!(!printed.contains("secret-key-123"));
        assert!(!printed.contains("/get"));
    }

    #[test]
    fn host_is_extracted_without_path() {
        let request = HttpRequest::post_json(
            "https://api-free.deepl.com/v2/translate",
            serde_json::json!({}),
        );
        assert_eq!(request.host(), "api-free.deepl.com");
    }

    #[test]
    fn an_unreachable_host_reports_a_kind_not_the_url() {
        // .invalid is reserved (RFC 2606) and never resolves, so this needs
        // no network and leaks nothing.
        let transport = UreqTransport::new();
        let request = HttpRequest::get("https://otr-test.invalid/get").query("q", "private text");
        let err = transport.send(&request).unwrap_err();
        assert!(!err.0.contains("private"));
        assert!(!err.0.contains("otr-test.invalid"));
    }
}
