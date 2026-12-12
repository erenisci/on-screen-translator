//! Orchestrates a capture: topology -> frame -> overlay, then crop ->
//! pre-process -> OCR -> translate.
//!
//! This module knows nothing about Tauri commands and nothing about the
//! webview; that direction is one-way on purpose (project-structure.md).

use std::time::Instant;

use tauri::{AppHandle, Emitter};
use tracing::{info, warn};
use uuid::Uuid;

use crate::capture::{geometry::Rect, grab, monitors, MonitorInfo};
use crate::error::{AppError, CaptureError, ErrorCode};
use crate::ocr::{self, OcrResult};
use crate::preprocess::{self, Preprocessed};
use crate::secrets;
use crate::session::{ResultStore, Session, SessionStore};
use crate::settings::{self, Settings};
use crate::translate::{self, ProviderId, TranslateResult, TranslationInput, UreqTransport};
use crate::windows_mgr;

/// Start a capture: read the layout, grab one frame, open the overlay.
///
/// Topology is read fresh every time and never cached (NFR-R4) — monitors get
/// unplugged between captures, and a stale layout means capturing the wrong
/// rectangle of a desktop that no longer exists.
pub fn begin_capture(app: &AppHandle, sessions: &SessionStore) -> Result<(), AppError> {
    let started = Instant::now();

    let topology = monitors::read_topology(app)?;
    let bounds = topology.virtual_bounds;

    let topology_ms = started.elapsed().as_millis();
    let grab_started = Instant::now();

    let frame = grab::capture_frame(bounds)?;

    let capture_ms = grab_started.elapsed().as_millis();
    let id = Uuid::new_v4().to_string();

    // Shapes only — dimensions, counts, scale factors, timings. Never content.
    // scale_factors and monitor count are logged on purpose: mixed-DPI is this
    // project's worst bug class and these are what make a user's report
    // diagnosable (docs/operations/logging.md).
    info!(
        session = %id,
        monitors = topology.monitors.len(),
        scale_factors = ?topology.scale_factors(),
        mixed_dpi = topology.is_mixed_dpi(),
        virtual_bounds = ?bounds,
        frame_bytes = frame.pixels.len(),
        topology_ms,
        capture_ms,
        "capture_started"
    );

    sessions.set(Session::new(id, topology, frame));

    if let Err(e) = windows_mgr::open_overlay(app, bounds) {
        // Never leave a session holding a full-desktop buffer with no window
        // able to close it.
        sessions.clear();
        return Err(AppError::internal(format!("overlay window failed: {e}")));
    }

    Ok(())
}

/// End a capture: destroy the overlay and drop the buffers.
///
/// The last translation survives only if the panel is showing it — the panel
/// outlives the overlay on purpose, so the user can copy after `Esc`.
pub fn end_capture(app: &AppHandle, sessions: &SessionStore, results: &ResultStore) {
    windows_mgr::close_overlay(app);
    sessions.clear();
    if !windows_mgr::is_panel_open(app) {
        results.clear();
    }
}

/// Close the panel and forget what it was showing.
pub fn close_panel(app: &AppHandle, results: &ResultStore) {
    windows_mgr::close_panel(app);
    results.clear();
}

/// Crop the selection out of the frozen frame and run the pre-processing
/// ladder over it.
///
/// The screen is NOT re-captured (invariant 3): this reads the buffer grabbed
/// at hotkey time, which is what makes the freeze real and re-selection free.
///
/// Both steps happen while the session lock is held, and OCR deliberately does
/// not: cropping and pre-processing are tens of milliseconds, recognition is
/// hundreds, and holding the lock across it would block `Esc` from closing the
/// overlay.
pub fn crop_and_prepare(
    sessions: &SessionStore,
    selection: Rect,
) -> Result<Preprocessed, AppError> {
    let started = Instant::now();

    let outcome = sessions.with(|session| {
        let cropped = session.frame.crop(&selection)?;
        let prepared = preprocess::prepare(&cropped);
        session.last_crop = Some(cropped);
        Ok::<_, CaptureError>(prepared)
    });

    let Some(result) = outcome else {
        warn!("crop requested with no active session");
        return Err(CaptureError::NoSession.into());
    };
    let prepared = result?;

    info!(
        requested = ?selection,
        cropped = ?prepared.source,
        image = ?(prepared.image.width, prepared.image.height),
        steps = %prepared.steps_label(),
        text_height_px = ?prepared.text_height_px,
        prepare_ms = started.elapsed().as_millis(),
        "crop_complete"
    );

    Ok(prepared)
}

/// Crop -> pre-process -> recognize. The M2 half of the pipeline.
///
/// The result is cached on the session so that re-translating into another
/// language costs one request and no second OCR pass (FR-54).
pub fn recognize_region(sessions: &SessionStore, selection: Rect) -> Result<OcrResult, AppError> {
    let prepared = crop_and_prepare(sessions, selection)?;

    // `None` means auto, which for this engine means the user's own profile
    // languages — Windows OCR recognizes *with* a language, it does not detect
    // one (ADR-0002).
    let requested = settings::load().settings.source_language;

    let started = Instant::now();
    let engine = ocr::default_engine();
    let result = ocr::recognize_best(&engine, &prepared, requested.as_deref())?;
    let ocr_ms = started.elapsed().as_millis();

    // Shapes only, never content (invariant 5): counts, languages and timings
    // are what make a bad recognition diagnosable from a user's log without
    // ever putting their screen in it.
    info!(
        engine = %result.engine,
        requested_lang = ?requested,
        source_lang = %result.source_lang,
        lines = result.lines.len(),
        blocks = result.block_count(),
        chars = result.full_text.chars().count(),
        ocr_ms,
        "ocr_complete"
    );

    sessions.with(|session| session.last_ocr = Some(result.clone()));

    Ok(result)
}

/// The full pipeline: crop -> pre-process -> OCR -> translate -> present.
///
/// Returns `Err` only when there is no text to show at all (capture, crop or
/// OCR failed). A translation failure comes back as `Ok` with `error` set,
/// because the recognized text is still the user's to read and copy
/// (invariant 9).
pub fn translate_region(
    app: &AppHandle,
    sessions: &SessionStore,
    results: &ResultStore,
    selection: Rect,
) -> Result<TranslateResult, AppError> {
    let started = Instant::now();
    let recognized = recognize_region(sessions, selection)?;
    let ocr_ms = started.elapsed().as_millis() as u64;

    let settings = settings::load().settings;
    let mut blocks = translate::blocks_from_ocr(&recognized);
    // Sampled from the frame already in memory — no new capture (invariant
    // 3), and a colour is all that leaves this function.
    sessions.with(|session| {
        for block in &mut blocks {
            block.background = session.frame.background_color(&block.bbox);
        }
    });
    let full_text = blocks
        .iter()
        .map(|b| b.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    // ADR-0007: from the text, never from the recognizer.
    let source = translate::resolve_source(settings.source_language.as_deref(), &full_text);
    let input = TranslationInput {
        blocks,
        source,
        ocr_ms,
    };

    emit_progress(app, "translate", started);
    let result = run_translation(&settings, &input, &settings.target_language);
    log_result(&result, recognized.source_lang.as_str(), input.blocks.len());

    results.set(input, result.clone());

    let monitors = sessions
        .with(|s| s.topology.monitors.clone())
        .unwrap_or_default();
    present(app, &settings, &result, selection, &monitors);
    Ok(for_overlay(&settings, result))
}

/// Translate the last capture again, into another language (FR-54). No
/// re-capture, no re-OCR: one request.
pub fn retranslate(
    app: &AppHandle,
    results: &ResultStore,
    target: &str,
) -> Result<TranslateResult, AppError> {
    let input = results.input().ok_or_else(|| {
        AppError::new(ErrorCode::Internal, "There's nothing to translate again.")
            .with_action("Press the hotkey and select some text first.")
    })?;
    let settings = settings::load().settings;
    let result = run_translation(&settings, &input, target);
    log_result(&result, "-", input.blocks.len());

    results.set(input, result.clone());
    let _ = app.emit("otr://result", &result);
    Ok(result)
}

/// Resolve the provider and its key, then translate.
fn run_translation(settings: &Settings, input: &TranslationInput, target: &str) -> TranslateResult {
    let id = ProviderId::parse(&settings.provider).unwrap_or(ProviderId::MyMemory);
    let key = secrets::get_key(id);
    match translate::build_provider(settings, key, UreqTransport::shared()) {
        Ok(provider) => translate::translate_input(input, Ok(provider.as_ref()), id, target),
        Err(e) => translate::translate_input(input, Err(e), id, target),
    }
}

/// Show the result where the user asked for it — and always in the panel when
/// the overlay can't show it in place, so no outcome ends with nothing on
/// screen (TD-06, invariant 9).
fn present(
    app: &AppHandle,
    settings: &Settings,
    result: &TranslateResult,
    selection: Rect,
    monitors: &[MonitorInfo],
) {
    let wants_panel = settings.result_display_mode != "overlay"
        || result.error.is_some()
        || (!result.alignment_ok && !result.same_language);
    if !wants_panel {
        return;
    }
    let size = |max_h| {
        windows_mgr::panel_size(
            &result.full_translation,
            &result.full_source,
            settings.text_scale,
            max_h,
        )
    };
    if let Err(e) = windows_mgr::open_panel(app, selection, monitors, size) {
        warn!(error = %e, "panel_window_failed");
        return;
    }
    let _ = app.emit("otr://result", result);
}

/// What the overlay draws in place. In "panel only" mode that is nothing:
/// the overlay renders whatever `lines` it is given, so the setting is
/// honoured here rather than mirrored in the frontend. The panel's copy (the
/// stored result) keeps everything.
fn for_overlay(settings: &Settings, mut result: TranslateResult) -> TranslateResult {
    if settings.result_display_mode == "panel" {
        result.lines.clear();
    }
    result
}

/// Shapes only (invariant 5): counts, languages, timings, outcome.
fn log_result(result: &TranslateResult, recognizer: &str, blocks: usize) {
    info!(
        provider = %result.provider,
        recognizer_lang = %recognizer,
        source_lang = %result.source_lang,
        target_lang = %result.target_lang,
        blocks,
        chars = result.full_source.chars().count(),
        same_language = result.same_language,
        alignment_ok = result.alignment_ok,
        error = ?result.error.as_ref().map(|e| e.code),
        error_detail = ?result.error.as_ref().and_then(|e| e.detail.as_deref()),
        ocr_ms = result.timings.ocr_ms,
        translate_ms = result.timings.translate_ms,
        "translate_complete"
    );
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
struct ProgressEvent {
    #[cfg_attr(test, ts(type = "'ocr' | 'translate'"))]
    stage: &'static str,
    #[cfg_attr(test, ts(type = "number"))]
    elapsed_ms: u64,
}

fn emit_progress(app: &AppHandle, stage: &'static str, started: Instant) {
    let _ = app.emit(
        "otr://progress",
        ProgressEvent {
            stage,
            elapsed_ms: started.elapsed().as_millis() as u64,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::Rect;
    use crate::translate::testing::{Behaviour, FakeProvider};
    use crate::translate::{translate_input, Block, ProviderId, TranslationInput};

    fn translated() -> TranslateResult {
        let input = TranslationInput {
            blocks: vec![Block {
                text: "Save your changes".into(),
                bbox: Rect::new(10, 10, 300, 30),
                confidence: None,
                line_height: 30,
                background: None,
            }],
            source: Some("en".into()),
            ocr_ms: 5,
        };
        let provider = FakeProvider::new(Behaviour::Echo("tr:"));
        translate_input(&input, Ok(&provider), ProviderId::MyMemory, "tr")
    }

    fn mode(value: &str) -> Settings {
        Settings {
            result_display_mode: value.into(),
            ..Settings::default()
        }
    }

    #[test]
    fn panel_only_mode_draws_nothing_in_place() {
        let result = for_overlay(&mode("panel"), translated());
        assert!(result.lines.is_empty());
        // The translation itself is still there, for the panel and copying.
        assert!(!result.full_translation.is_empty());
    }

    #[test]
    fn the_other_modes_draw_in_place() {
        for value in ["both", "overlay"] {
            assert_eq!(for_overlay(&mode(value), translated()).lines.len(), 1);
        }
    }
}
