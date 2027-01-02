//! Orchestrates a capture: topology -> frame -> overlay, then crop ->
//! pre-process -> OCR -> translate.
//!
//! This module knows nothing about Tauri commands and nothing about the
//! webview; that direction is one-way on purpose (docs/architecture.md).

use std::sync::Arc;
use std::time::Instant;

use tauri::{AppHandle, Emitter, Manager};
use tracing::{info, warn};
use uuid::Uuid;

use crate::capture::{geometry::Rect, grab, monitors, MonitorInfo};
use crate::error::{AppError, CaptureError, ErrorCode};
use crate::i18n::t;
use crate::ocr::{self, OcrResult};
use crate::preferences;
use crate::preprocess::{self, Preprocessed};
use crate::secrets;
use crate::session::{LastRegion, ResultStore, Session, SessionStore, StoredResult};
use crate::settings::{self, ForTranslation, Settings};
use crate::translate::{
    self, Gate, ProviderId, TranslateError, TranslateResult, TranslationInput, Transport,
    UreqTransport,
};
use crate::windows_mgr::{self, PanelPlace, SettingsPlace};

/// Start a capture: read the layout, grab one frame, open the overlay.
///
/// Topology is read fresh every time and never cached (NFR-R4) — monitors get
/// unplugged between captures, and a stale layout means capturing the wrong
/// rectangle of a desktop that no longer exists.
pub fn begin_capture(
    app: &AppHandle,
    sessions: &SessionStore,
    results: &ResultStore,
) -> Result<(), AppError> {
    let started = Instant::now();

    // A panel that is not kept belongs to an earlier capture. Left open, it
    // would be photographed, cover text and be read as text.
    // Only hidden here: closing waits for the event loop, which is this very
    // thread, and if the capture cannot start the same window says why.
    let old_panel = windows_mgr::is_panel_open(app) && !panel_stays(app);
    if old_panel {
        results.clear();
        windows_mgr::hide_panel(app);
    }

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
    // diagnosable (docs/security.md).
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
    if old_panel {
        windows_mgr::close_panel(app);
    }

    Ok(())
}

/// `Esc`, right click: back to work. Destroys the overlay, drops the buffers,
/// and closes the panel unless the person keeps it open (ADR-0012).
pub fn end_capture(app: &AppHandle, sessions: &SessionStore, results: &ResultStore) {
    end_overlay(app, sessions);
    if !panel_stays(app) {
        close_panel(app, results);
    }
}

fn end_overlay(app: &AppHandle, sessions: &SessionStore) {
    windows_mgr::close_overlay(app);
    sessions.clear();
}

/// Whether the panel outlives its capture: it is open, and *Keep open* is on.
fn panel_stays(app: &AppHandle) -> bool {
    windows_mgr::is_panel_open(app) && settings::load().settings.keep_panel
}

/// Open Settings. The overlay lies in front of everything and would hide it,
/// so it goes; the panel stays, because its text is what *Try again* needs.
pub fn open_settings(app: &AppHandle, place: Option<SettingsPlace>) -> Result<(), AppError> {
    end_overlay(app, &app.state::<SessionStore>());
    if !windows_mgr::is_panel_open(app) {
        app.state::<ResultStore>().clear();
    }
    windows_mgr::open_settings(app, place)
        .map_err(|e| AppError::internal(format!("settings window failed: {e}")))
}

/// The screen could not be captured. There is no overlay to say so on, and a
/// shortcut that does nothing looks broken, so the panel says it.
pub fn show_fault(app: &AppHandle, results: &ResultStore, fault: AppError) {
    results.fail(fault.clone());
    let size = |max_h| windows_mgr::fault_panel_size(&fault, max_h);
    let place = if panel_stays(app) {
        PanelPlace::WhereItIs
    } else {
        PanelPlace::MiddleOfMainScreen
    };
    if let Err(e) = windows_mgr::open_panel(app, place, size) {
        warn!(error = %e, "panel_window_failed");
        results.clear();
        return;
    }
    windows_mgr::focus_panel(app);
    let _ = app.emit("otr://panel-fault", &fault);
}

/// Open the panel with the result that is drawn on the text (the result bar).
pub fn show_panel(app: &AppHandle, results: &ResultStore) -> Result<(), AppError> {
    let stored = results.stored().ok_or_else(nothing_to_translate)?;
    let monitors = monitors::read_topology(app)?.monitors;
    let settings = settings::load().settings;
    let size = |max_h| windows_mgr::result_panel_size(&stored.result, settings.text_scale, max_h);
    windows_mgr::open_panel(app, PanelPlace::Beside(stored.selection, &monitors), size)
        .map_err(|e| AppError::internal(format!("panel window failed: {e}")))?;
    let _ = app.emit("otr://result", &stored.result);
    Ok(())
}

fn nothing_to_translate() -> AppError {
    AppError::new(
        ErrorCode::Internal,
        t(
            "There is nothing to translate yet.",
            "Henüz çevrilecek bir yazı yok.",
        ),
    )
    .with_action(t(
        "Press the shortcut and drag a box around a text.",
        "Kısayola basın ve bir yazının çevresine kutu çizin.",
    ))
}

/// The person closes the panel. While the overlay stands, its result stays:
/// the overlay still draws it and offers *Show panel*.
pub fn dismiss_panel(app: &AppHandle, sessions: &SessionStore, results: &ResultStore) {
    windows_mgr::close_panel(app);
    if !sessions.is_active() {
        results.clear();
    }
}

/// The panel is gone, whichever way: its cross, `Esc`, or `Alt+F4`, which asks
/// nobody here.
pub fn panel_closed(app: &AppHandle) {
    if app.state::<SessionStore>().is_active() {
        let _ = app.emit("otr://panel-closed", ());
    } else {
        app.state::<ResultStore>().clear();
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
fn crop_and_prepare(
    sessions: &SessionStore,
    capture: &str,
    selection: Rect,
) -> Result<Preprocessed, AppError> {
    let started = Instant::now();

    let outcome = sessions.with_open(capture, |session| {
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

/// Crop -> pre-process -> recognize. No network.
fn recognize_in(
    sessions: &SessionStore,
    last: &LastRegion,
    capture: &str,
    selection: Rect,
) -> Result<OcrResult, AppError> {
    let prepared = crop_and_prepare(sessions, capture, selection)?;
    last.remember(prepared.source);

    // `None` means auto, which for this engine means the user's own profile
    // languages — Windows OCR recognizes *with* a language, it does not detect
    // one (ADR-0002).
    let requested = settings::load().settings.source_language;

    let started = Instant::now();
    let engine = ocr::default_engine();
    // Colours and ruled lines of the frozen frame keep cells of a table apart.
    let apart = |a: &Rect, b: &Rect| {
        sessions
            .with_open(capture, |session| session.frame.parts(a, b))
            .unwrap_or(false)
    };
    let result = ocr::recognize_best(&engine, &prepared, requested.as_deref(), &apart)?;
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

    Ok(result)
}

/// The full pipeline: crop -> pre-process -> OCR -> translate -> present.
///
/// Returns `Err` only when there is no text to show at all (capture, crop or
/// OCR failed). A translation failure comes back as `Ok` with `error` set,
/// because the recognized text is still the user's to read and copy
/// (invariant 9).
///
/// `Esc` ends the capture at any point of this. From then on nothing more is
/// sent, and nothing is stored or shown: the answer belongs to a question
/// nobody asks any more. The next capture is another session, so the id is
/// compared and not merely whether there is one.
pub fn translate_region(
    app: &AppHandle,
    sessions: &SessionStore,
    results: &ResultStore,
    selection: Rect,
) -> Result<TranslateResult, AppError> {
    let started = Instant::now();
    let capture = sessions.id().ok_or(CaptureError::NoSession)?;
    let recognized = match recognize_in(sessions, &app.state::<LastRegion>(), &capture, selection) {
        Ok(recognized) => recognized,
        Err(e) => {
            // No readable text: what a panel still shows belongs to another
            // box. The overlay says what happened.
            if sessions.is_open(&capture) && !panel_stays(app) {
                close_panel(app, results);
            }
            return Err(e);
        }
    };
    let ocr_ms = started.elapsed().as_millis() as u64;

    let chosen = settings::for_translation();
    let settings = &chosen.settings;
    let mut blocks = translate::blocks_from_ocr(&recognized);
    // Sampled from the frame already in memory — no new capture (invariant
    // 3), and a colour is all that leaves this function.
    sessions
        .with_open(&capture, |session| {
            for block in &mut blocks {
                let (area, height) = (&block.bbox, block.line_height);
                block.background = session.frame.background_color(area, height);
                block.room = session.frame.room_around(area, height);
                // Not under the frame around the selection.
                let inside = selection.right() - 4 - area.right();
                block.room.right = block.room.right.min(inside).max(0);
            }
        })
        .ok_or(CaptureError::NoSession)?;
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
    let blocks = input.blocks.len();
    let transport = UreqTransport::shared();
    let Some(result) = translate_capture(
        sessions, results, &capture, &chosen, selection, input, transport,
    ) else {
        info!("translation_dropped: the capture ended first");
        return Err(CaptureError::NoSession.into());
    };
    log_result(&result, recognized.source_lang.as_str(), blocks);

    let monitors = sessions
        .with_open(&capture, |s| s.topology.monitors.clone())
        .unwrap_or_default();
    present(
        app, sessions, results, &capture, settings, &result, selection, &monitors,
    );
    Ok(for_overlay(settings, result))
}

/// Translate for a capture that is on screen and keep the result for the
/// panel. `None`, and nothing kept, if the capture ended meanwhile.
fn translate_capture(
    sessions: &SessionStore,
    results: &ResultStore,
    capture: &str,
    chosen: &ForTranslation,
    selection: Rect,
    input: TranslationInput,
    transport: Arc<dyn Transport>,
) -> Option<TranslateResult> {
    let gate = {
        let (sessions, capture) = (sessions.clone(), capture.to_string());
        Gate::before(transport, move || sessions.is_open(&capture))
    };
    let result = run_translation(chosen, &input, &chosen.settings.target_language, gate);

    // Stored while the session is held: `end_capture` clears the session
    // first and the result second, so `Esc` finds it either way.
    sessions.with_open(capture, |_| {
        results.set(StoredResult {
            capture: capture.to_string(),
            selection,
            input,
            result: result.clone(),
        })
    })?;
    Some(result)
}

/// Translate the last capture again, into the same or another language
/// (FR-54). No re-capture, no re-OCR: one request. Closing the panel ends this
/// the way `Esc` ends a capture, unless the overlay still shows the result.
///
/// The choice is remembered before anything is sent: it is the language the
/// person reads, whether or not the service answers this time.
pub fn retranslate(
    app: &AppHandle,
    results: &ResultStore,
    target: &str,
) -> Result<TranslateResult, AppError> {
    if results.stored().is_none() {
        return Err(nothing_to_translate());
    }
    let mut chosen = settings::for_translation();
    // Nothing is saved over settings that could not be read.
    if chosen.known && chosen.settings.target_language != target {
        let saved = preferences::change(app, |s| {
            s.target_language = target.to_string();
            Ok(())
        });
        match saved {
            Ok(now) => chosen.settings = now,
            Err(e) => warn!(error = %e, "target_language_not_saved"),
        }
    }
    let (result, newest) = retranslate_stored(results, &chosen, target, UreqTransport::shared())?;
    if newest {
        let _ = app.emit("otr://result", &result);
    }
    Ok(result)
}

/// The result, and whether it is now the one that is shown. A failure never
/// takes the place of a translation: that one stays, on the screen too.
fn retranslate_stored(
    results: &ResultStore,
    chosen: &ForTranslation,
    target: &str,
    transport: Arc<dyn Transport>,
) -> Result<(TranslateResult, bool), AppError> {
    let StoredResult {
        capture,
        input,
        result: earlier,
        ..
    } = results.stored().ok_or_else(nothing_to_translate)?;
    let gate = {
        let (results, capture) = (results.clone(), capture.clone());
        Gate::before(transport, move || results.holds(&capture))
    };
    let result = run_translation(chosen, &input, target, gate);
    let newest = result.error.is_none() || earlier.error.is_some();
    let still_shown = if newest {
        results.replace(&capture, result.clone())
    } else {
        results.holds(&capture)
    };
    if !still_shown {
        info!("translation_dropped: the panel was closed first");
        return Err(CaptureError::NoSession.into());
    }
    log_result(&result, "-", input.blocks.len());
    Ok((result, newest))
}

/// Resolve the provider and its key, then translate. Only with the service the
/// person chose: if it is not known which one that is, nothing is sent.
fn run_translation(
    chosen: &ForTranslation,
    input: &TranslationInput,
    target: &str,
    transport: Arc<dyn Transport>,
) -> TranslateResult {
    let named = ProviderId::parse(&chosen.settings.provider);
    // Without a service the result still has to name one. Its error says what
    // is the matter, and no provider is built.
    let id = named.unwrap_or(ProviderId::MyMemory);
    let provider = if !chosen.known {
        Err(TranslateError::SettingsUnreadable)
    } else {
        let key = named.and_then(secrets::get_key);
        translate::build_provider(&chosen.settings, key, transport)
    };
    match provider {
        Ok(provider) => translate::translate_input(input, Ok(provider.as_ref()), id, target),
        Err(e) => translate::translate_input(input, Err(e), id, target),
    }
}

/// Show the result where the user asked for it — and always in the panel when
/// the overlay can't show it in place, so no outcome ends with nothing on
/// screen (TD-06, invariant 9).
///
/// Opening the window takes a moment, and no lock may be held meanwhile: the
/// main thread builds it, and that is where `Esc` arrives too. So the capture
/// is asked before and after, and a panel that came too late goes again.
#[allow(clippy::too_many_arguments)]
fn present(
    app: &AppHandle,
    sessions: &SessionStore,
    results: &ResultStore,
    capture: &str,
    settings: &Settings,
    result: &TranslateResult,
    selection: Rect,
    monitors: &[MonitorInfo],
) {
    let open_before = windows_mgr::is_panel_open(app);
    if !wants_panel(settings, result, open_before) || !sessions.is_open(capture) {
        return;
    }
    let size = |max_h| windows_mgr::result_panel_size(result, settings.text_scale, max_h);
    let place = if panel_stays(app) {
        PanelPlace::WhereItIs
    } else {
        PanelPlace::Beside(selection, monitors)
    };
    if let Err(e) = windows_mgr::open_panel(app, place, size) {
        warn!(error = %e, "panel_window_failed");
        return;
    }
    // A panel that was kept open stays as `Esc` left it, with the newest text.
    if !sessions.is_open(capture) && !(open_before && panel_stays(app)) {
        close_panel(app, results);
        return;
    }
    let _ = app.emit("otr://result", result);
}

/// A panel that is open always shows the newest result, in every mode.
fn wants_panel(settings: &Settings, result: &TranslateResult, open: bool) -> bool {
    open || settings.result_display_mode != "overlay"
        || result.error.is_some()
        || (!result.alignment_ok && !result.same_language)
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
                room: Default::default(),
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

    /// A network that takes its time: `meanwhile` happens while the first
    /// request is on its way.
    struct Slow<F: Fn() + Send + Sync> {
        meanwhile: F,
        sent: std::sync::atomic::AtomicUsize,
    }

    impl<F: Fn() + Send + Sync> Slow<F> {
        fn new(meanwhile: F) -> Arc<Self> {
            Arc::new(Self {
                meanwhile,
                sent: Default::default(),
            })
        }

        fn requests(&self) -> usize {
            self.sent.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl<F: Fn() + Send + Sync> Transport for Slow<F> {
        fn send(
            &self,
            _: &translate::HttpRequest,
        ) -> Result<translate::HttpResponse, translate::TransportError> {
            self.sent.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            (self.meanwhile)();
            Ok(translate::HttpResponse {
                status: 200,
                body: r#"{"responseData":{"translatedText":"çeviri"},"responseStatus":200}"#.into(),
            })
        }
    }

    fn open_session(sessions: &SessionStore, id: &str) {
        let bounds = Rect::new(0, 0, 1, 1);
        sessions.set(Session::new(
            id.into(),
            crate::capture::Topology {
                monitors: Vec::new(),
                virtual_bounds: bounds,
            },
            crate::capture::BgraImage {
                bounds,
                pixels: vec![0; 4],
            },
        ));
    }

    /// Long enough for three MyMemory requests of 480 characters each.
    fn long_input() -> TranslationInput {
        TranslationInput {
            blocks: (0..3)
                .map(|_| Block {
                    text: "private words ".repeat(30).trim().into(),
                    bbox: Rect::new(0, 0, 1, 1),
                    confidence: None,
                    line_height: 1,
                    background: None,
                    room: Default::default(),
                })
                .collect(),
            source: Some("en".into()),
            ocr_ms: 0,
        }
    }

    fn to_turkish() -> ForTranslation {
        ForTranslation {
            settings: Settings {
                target_language: "tr".into(),
                ..Settings::default()
            },
            known: true,
        }
    }

    /// What was captured under these settings, and how many requests left.
    fn captured_with(chosen: &ForTranslation) -> (TranslateResult, usize) {
        let (sessions, results) = (SessionStore::new(), ResultStore::new());
        open_session(&sessions, "a");
        let network = Slow::new(|| {});
        let result = translate_capture(
            &sessions,
            &results,
            "a",
            chosen,
            Rect::new(0, 0, 1, 1),
            long_input(),
            network.clone(),
        )
        .expect("the capture is open");
        (result, network.requests())
    }

    #[test]
    fn nothing_is_sent_to_a_service_the_person_did_not_choose() {
        let unreadable = ForTranslation {
            known: false,
            ..to_turkish()
        };
        let mut unknown = to_turkish();
        unknown.settings.provider = "deeql".into();

        for (chosen, code) in [
            (unreadable, ErrorCode::SettingsCorrupt),
            (unknown, ErrorCode::ProviderUnconfigured),
        ] {
            let (result, requests) = captured_with(&chosen);
            assert_eq!(requests, 0, "text was sent");
            assert_eq!(result.error.map(|e| e.code), Some(code));
            // Invariant 9: the text that was read is still there.
            assert!(result.full_source.contains("private words"));
        }
        assert!(captured_with(&to_turkish()).1 > 0);
    }

    #[test]
    fn esc_stops_the_requests_that_are_left_and_keeps_nothing() {
        let (sessions, results) = (SessionStore::new(), ResultStore::new());
        open_session(&sessions, "a");
        let esc = {
            let sessions = sessions.clone();
            Slow::new(move || sessions.clear())
        };
        let outcome = translate_capture(
            &sessions,
            &results,
            "a",
            &to_turkish(),
            Rect::new(0, 0, 1, 1),
            long_input(),
            esc.clone(),
        );
        assert!(
            outcome.is_none(),
            "a result of a cancelled capture came back"
        );
        assert_eq!(esc.requests(), 1, "more text was sent after Esc");
        assert!(results.stored().is_none(), "the text was kept after Esc");
    }

    #[test]
    fn a_late_answer_does_not_land_in_the_next_capture() {
        let (sessions, results) = (SessionStore::new(), ResultStore::new());
        open_session(&sessions, "a");
        let next = {
            let sessions = sessions.clone();
            Slow::new(move || open_session(&sessions, "b"))
        };
        let outcome = translate_capture(
            &sessions,
            &results,
            "a",
            &to_turkish(),
            Rect::new(0, 0, 1, 1),
            long_input(),
            next.clone(),
        );
        assert!(outcome.is_none());
        assert_eq!(next.requests(), 1);
        assert!(results.stored().is_none());
        assert!(sessions.is_open("b"), "the new capture is untouched");
    }

    #[test]
    fn nothing_is_sent_if_esc_came_while_the_text_was_read() {
        let (sessions, results) = (SessionStore::new(), ResultStore::new());
        let network = Slow::new(|| {});
        let outcome = translate_capture(
            &sessions,
            &results,
            "a",
            &to_turkish(),
            Rect::new(0, 0, 1, 1),
            long_input(),
            network.clone(),
        );
        assert!(outcome.is_none());
        assert_eq!(network.requests(), 0);
    }

    #[test]
    fn an_open_capture_is_translated_and_kept() {
        let (sessions, results) = (SessionStore::new(), ResultStore::new());
        open_session(&sessions, "a");
        let network = Slow::new(|| {});
        let outcome = translate_capture(
            &sessions,
            &results,
            "a",
            &to_turkish(),
            Rect::new(0, 0, 1, 1),
            long_input(),
            network.clone(),
        );
        assert!(outcome.unwrap().error.is_none());
        assert_eq!(network.requests(), 3);
        assert!(results.stored().is_some());
    }

    fn shown(result: TranslateResult) -> ResultStore {
        let results = ResultStore::new();
        results.set(StoredResult {
            capture: "a".into(),
            selection: Rect::new(0, 0, 1, 1),
            input: long_input(),
            result,
        });
        results
    }

    fn target_shown(results: &ResultStore) -> String {
        results.stored().unwrap().result.target_lang
    }

    #[test]
    fn closing_the_panel_ends_a_second_translation() {
        let results = shown(translated());

        let network = Slow::new(|| {});
        let (_, newest) = retranslate_stored(&results, &to_turkish(), "de", network).unwrap();
        assert!(newest);
        assert_eq!(target_shown(&results), "de");

        let closed = {
            let results = results.clone();
            Slow::new(move || results.clear())
        };
        assert!(retranslate_stored(&results, &to_turkish(), "fr", closed.clone()).is_err());
        assert_eq!(closed.requests(), 1);
        assert!(
            results.stored().is_none(),
            "the text came back after closing"
        );
    }

    /// No network at all.
    struct Offline;

    impl Transport for Offline {
        fn send(
            &self,
            _: &translate::HttpRequest,
        ) -> Result<translate::HttpResponse, translate::TransportError> {
            Err(translate::TransportError("Dns".into()))
        }
    }

    #[test]
    fn a_failed_change_of_language_keeps_the_earlier_translation() {
        let results = shown(translated());
        let (result, newest) =
            retranslate_stored(&results, &to_turkish(), "de", Arc::new(Offline)).unwrap();
        assert!(result.error.is_some(), "the panel has to hear of it");
        assert!(!newest, "the overlay must go on drawing the earlier one");
        assert_eq!(target_shown(&results), "tr");
    }

    #[test]
    fn trying_again_after_a_failure_replaces_it() {
        let failed = TranslateResult {
            error: Some(AppError::internal("x")),
            ..translated()
        };
        let results = shown(failed);
        let (_, newest) =
            retranslate_stored(&results, &to_turkish(), "de", Arc::new(Offline)).unwrap();
        assert!(newest);
        let (result, newest) =
            retranslate_stored(&results, &to_turkish(), "de", Slow::new(|| {})).unwrap();
        assert!(newest && result.error.is_none());
        assert!(results.stored().unwrap().result.error.is_none());
    }

    #[test]
    fn without_a_result_there_is_nothing_to_translate_again() {
        let err = retranslate_stored(&ResultStore::new(), &to_turkish(), "de", Arc::new(Offline))
            .unwrap_err();
        assert_eq!(err.message, "There is nothing to translate yet.");
    }

    #[test]
    fn the_mode_on_the_text_only_still_opens_the_panel_when_it_must() {
        let drawn = translated();
        let failed = TranslateResult {
            error: Some(AppError::internal("x")),
            ..translated()
        };
        let unplaced = TranslateResult {
            alignment_ok: false,
            ..translated()
        };
        let same = TranslateResult {
            alignment_ok: false,
            same_language: true,
            ..translated()
        };
        let on_the_text = mode("overlay");
        assert!(!wants_panel(&on_the_text, &drawn, false));
        assert!(wants_panel(&on_the_text, &failed, false));
        assert!(wants_panel(&on_the_text, &unplaced, false));
        assert!(!wants_panel(&on_the_text, &same, false));
        // An open panel never goes on showing an older text.
        assert!(wants_panel(&on_the_text, &drawn, true));
        for value in ["both", "panel"] {
            assert!(wants_panel(&mode(value), &drawn, false));
        }
    }
}
