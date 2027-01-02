//! What reaches the log file, with everything switched on.
//!
//! One test in a file of its own: the log and the panic hook belong to the
//! whole process, and so does `RUST_LOG`.

use std::io::{Read, Write};

use otr_lib::logging;
use otr_lib::translate::{HttpRequest, Transport, UreqTransport};

/// Invented, and unlike anything a log writes by itself.
const TEXT: &str = "marker-screen-text";
const EMAIL: &str = "marker-email@private.invalid";
const KEY: &str = "marker-key-0123456789";

/// The whole request, body included. Closing a connection with unread bytes
/// resets it, and the answer is lost on the way.
fn read_request(stream: &mut std::net::TcpStream) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let (mut seen, mut buffer) = (String::new(), [0u8; 4096]);
    loop {
        if let Some((head, body)) = seen.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .filter_map(|l| l.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, value)| value.trim().parse().ok())
                .unwrap_or(0);
            if body.len() >= length {
                return;
            }
        }
        match stream.read(&mut buffer) {
            Ok(n) if n > 0 => seen += &String::from_utf8_lossy(&buffer[..n]),
            _ => return,
        }
    }
}

fn answer_everything() -> String {
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = socket.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in socket.incoming() {
            let Ok(mut stream) = stream else { return };
            read_request(&mut stream);
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}");
        }
    });
    address
}

#[test]
fn no_level_writes_text_email_or_key() {
    let folder = std::env::temp_dir().join(format!("otr-log-test-{}", uuid::Uuid::new_v4()));
    std::env::set_var("OTR_DEV_LOG_DIR", &folder);
    std::env::set_var("RUST_LOG", "trace,ureq=trace,ureq::unit=debug");
    let guard = logging::init().expect("a log file");
    logging::install_panic_hook();

    let server = answer_everything();
    let transport = UreqTransport::new();
    for request in [
        // As MyMemory gets it: text and email in the address.
        HttpRequest::get(format!("http://{server}/get"))
            .query("q", TEXT)
            .query("de", EMAIL),
        // As Google, and as a model gets it.
        HttpRequest::post_json(
            format!("http://{server}/v2"),
            serde_json::json!({ "q": TEXT }),
        )
        .header("X-Goog-Api-Key", KEY)
        .header("Authorization", format!("Bearer {KEY}")),
    ] {
        assert_eq!(transport.send(&request).unwrap().status, 200);
    }

    // A careless line that fails while it holds captured text.
    let place = line!() + 2;
    let _ = std::thread::spawn(|| {
        std::hint::black_box(Err::<(), String>(TEXT.into())).unwrap();
    })
    .join();

    // The counter-check: our own lines and foreign warnings still arrive.
    tracing::debug!(target: "otr_lib::test", "own-line");
    tracing::warn!(target: "some_library", "foreign-warning");
    tracing::info!(target: "some_library", "foreign-chatter");
    tracing::info!(target: "otr_library_of_somebody_else", "foreign-chatter");

    drop(guard);
    let mut log = String::new();
    for file in std::fs::read_dir(logging::log_dir()).unwrap() {
        log += &std::fs::read_to_string(file.unwrap().path()).unwrap();
    }
    let _ = std::fs::remove_dir_all(&folder);

    for marker in [TEXT, EMAIL, "marker-email", KEY] {
        assert!(!log.contains(marker), "{marker} is in the log:\n{log}");
    }
    assert!(!log.contains("foreign-chatter"));
    assert!(log.contains("own-line"));
    assert!(log.contains("foreign-warning"));
    assert!(
        log.contains(&format!("log_privacy.rs:{place}")),
        "the place of the panic is missing:\n{log}"
    );
}
