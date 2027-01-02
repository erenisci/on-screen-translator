//! Tracing setup, and the rule that shapes this whole module.
//!
//! > Captured content — recognized text, translated text, and image data —
//! > must never be written to a log, at any level, including `trace`.
//!
//! There is no debug flag that turns that off. People capture banking pages and
//! private messages; a log file sits on disk and gets attached to bug reports.
//! We log **shapes** instead: counts, dimensions, durations, confidences,
//! language tags. See docs/security.md.

use std::path::PathBuf;

use tracing::{error, level_filters::LevelFilter, Metadata};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{filter::filter_fn, fmt, prelude::*, EnvFilter};

pub fn log_dir() -> PathBuf {
    // Deliberately not tauri's path resolver: logging starts before the app is
    // built, so it cannot depend on an AppHandle existing yet.
    let base = std::env::var("OTR_DEV_LOG_DIR")
        .ok()
        .map(PathBuf::from)
        .or_else(|| std::env::var("APPDATA").ok().map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("on-screen-translator").join("logs")
}

/// Libraries may warn and report errors, whatever `RUST_LOG` asks for. Below
/// that they describe their work in full: the HTTP client writes whole
/// addresses and headers, and with them captured text, email and keys.
fn is_ours_or_a_warning(line: &Metadata<'_>) -> bool {
    let ours = line.target() == "otr_lib" || line.target().starts_with("otr_lib::");
    ours || *line.level() <= LevelFilter::WARN
}

/// Initialize tracing. The returned guard must be held for the process
/// lifetime — dropping it stops the background writer and loses buffered lines.
#[must_use]
pub fn init() -> Option<WorkerGuard> {
    let filter =
        EnvFilter::try_from_env("RUST_LOG").unwrap_or_else(|_| EnvFilter::new("otr_lib=info,warn"));

    let dir = log_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        // Without a log directory we still want a usable app, so fall back to
        // stderr rather than refusing to start.
        tracing_subscriber::registry()
            .with(filter)
            .with(filter_fn(is_ours_or_a_warning))
            .with(fmt::layer())
            .init();
        return None;
    }

    // Daily rotation. Retention is capped so a logging tool never quietly eats
    // a user's disk (docs/security.md).
    let appender = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("otr")
        .filename_suffix("log")
        .max_log_files(7)
        .build(&dir)
        .ok()?;

    let (writer, guard) = tracing_appender::non_blocking(appender);

    tracing_subscriber::registry()
        .with(filter)
        .with(filter_fn(is_ours_or_a_warning))
        .with(fmt::layer().with_ansi(false).with_target(true))
        .with(fmt::layer().json().with_writer(writer).with_ansi(false))
        .init();

    Some(guard)
}

/// A panic in a tray app is otherwise an invisible death: no window disappears,
/// nothing is reported, the hotkey just stops working (NFR-R6).
///
/// Only the place is written. The message may quote what the code was working
/// on, and that can be captured text (invariant 5); file and line lead to it
/// just as well.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown".into());
        error!(location, "panic");
        // The default hook prints the message. Only a developer's terminal
        // gets to see it.
        if cfg!(debug_assertions) {
            previous(info);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_dir_is_under_the_app_namespace() {
        let dir = log_dir();
        assert!(dir.ends_with("logs"));
        assert!(dir.to_string_lossy().contains("on-screen-translator"));
    }
}
