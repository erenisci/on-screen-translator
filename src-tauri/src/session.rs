//! The capture session: the one frame, the current crop, and the current result.
//!
//! Everything here lives in **memory only** and is dropped when the overlay
//! closes (NFR-S6, invariant 5). Nothing captured is ever written to disk —
//! not for caching, not for debugging, not temporarily.

use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::capture::{BgraImage, MonitorInfo, Rect, Topology};
use crate::error::AppError;
use crate::translate::{TranslateResult, TranslationInput};

/// One overlay session, from hotkey press to overlay close.
pub struct Session {
    pub id: String,
    pub topology: Topology,
    pub frame: BgraImage,
    /// The most recent crop, served at `otr://crop/<id>` during development so
    /// the coordinate model can be eyeballed without writing a file.
    pub last_crop: Option<BgraImage>,
}

impl Session {
    pub fn new(id: String, topology: Topology, frame: BgraImage) -> Self {
        Self {
            id,
            topology,
            frame,
            last_crop: None,
        }
    }

    pub fn virtual_bounds(&self) -> Rect {
        self.frame.bounds
    }
}

/// Shared handle to the active session, if any.
///
/// A plain `Mutex<Option<..>>` rather than anything cleverer: there is exactly
/// one session at a time and contention is a handful of calls per capture.
#[derive(Clone, Default)]
pub struct SessionStore(Arc<Mutex<Option<Session>>>);

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&self, session: Session) {
        *self.lock() = Some(session);
    }

    /// Drop the session and its buffers. Called on overlay close and on cancel.
    pub fn clear(&self) {
        *self.lock() = None;
    }

    pub fn is_active(&self) -> bool {
        self.lock().is_some()
    }

    pub fn id(&self) -> Option<String> {
        self.lock().as_ref().map(|s| s.id.clone())
    }

    /// Whether this capture is still the one on screen.
    pub fn is_open(&self, id: &str) -> bool {
        self.lock().as_ref().is_some_and(|s| s.id == id)
    }

    /// Run `f` against this capture, unless it is over. Work that takes time
    /// uses this and not `with`: meanwhile the person may have pressed `Esc`,
    /// or even started the next capture.
    pub fn with_open<T>(&self, id: &str, f: impl FnOnce(&mut Session) -> T) -> Option<T> {
        self.lock().as_mut().filter(|s| s.id == id).map(f)
    }

    /// Run `f` against the active session, if there is one.
    pub fn with<T>(&self, f: impl FnOnce(&mut Session) -> T) -> Option<T> {
        self.lock().as_mut().map(f)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Session>> {
        // A poisoned lock means a panic happened mid-capture. The session is
        // just pixels and is about to be replaced or cleared, so recovering is
        // strictly better than propagating the panic into the tray app.
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// The area that was read last, so that `Enter` can read it again: the next
/// line of a game or film stands in the same place.
///
/// Four numbers, no picture and no text, in memory only. They outlive the
/// capture and are gone when the program quits.
#[derive(Clone, Default)]
pub struct LastRegion(Arc<Mutex<Option<Rect>>>);

impl LastRegion {
    pub fn remember(&self, region_physical: Rect) {
        *self.0.lock().unwrap_or_else(|p| p.into_inner()) = Some(region_physical);
    }

    /// `None` as well if it does not lie completely on these screens: one was
    /// unplugged or moved since.
    pub fn on(&self, monitors: &[MonitorInfo]) -> Option<Rect> {
        let region = (*self.0.lock().unwrap_or_else(|p| p.into_inner()))?;
        // Screens do not overlap, so the parts on each of them add up to the
        // whole area or some of it lies nowhere. The bounds of the virtual
        // desktop would not do: screens of different size leave gaps in it.
        let covered: u64 = monitors
            .iter()
            .map(|m| region.intersect(&m.bounds).area())
            .sum();
        (!region.is_empty() && covered == region.area()).then_some(region)
    }
}

/// What the panel shows, kept for it and for translating again (FR-54).
///
/// Separate from `SessionStore` because it can outlive the overlay: a panel
/// that is kept open stays after `Esc`. Memory only, like the session, and
/// dropped when the panel closes — or with the overlay, when no panel was ever
/// opened (NFR-S6).
#[derive(Clone, Default)]
pub struct ResultStore(Arc<Mutex<Shown>>);

/// A result or a fault, never both: the newer one replaces the other.
#[derive(Default)]
struct Shown {
    stored: Option<StoredResult>,
    fault: Option<AppError>,
}

#[derive(Clone)]
pub struct StoredResult {
    /// The session it came from, kept although that session may be over.
    pub capture: String,
    /// Where the text stood, physical pixels. The panel opens beside it.
    pub selection: Rect,
    pub input: TranslationInput,
    pub result: TranslateResult,
}

/// What the panel shows. A fault without a result: the screen could not be
/// captured.
#[derive(Debug, Clone, Default, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct PanelContent {
    pub result: Option<TranslateResult>,
    pub fault: Option<AppError>,
}

impl ResultStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&self, newest: StoredResult) {
        *self.lock() = Shown {
            stored: Some(newest),
            fault: None,
        };
    }

    /// The screen could not be captured: nothing else is to be shown.
    pub fn fail(&self, fault: AppError) {
        *self.lock() = Shown {
            stored: None,
            fault: Some(fault),
        };
    }

    pub fn content(&self) -> PanelContent {
        let shown = self.lock();
        PanelContent {
            result: shown.stored.as_ref().map(|s| s.result.clone()),
            fault: shown.fault.clone(),
        }
    }

    /// Whether this capture is still the one that is shown.
    pub fn holds(&self, capture: &str) -> bool {
        self.lock()
            .stored
            .as_ref()
            .is_some_and(|s| s.capture == capture)
    }

    /// Put a newer translation of the same capture in place. `false`, and
    /// nothing kept, if the panel was closed or shows another one by now.
    pub fn replace(&self, capture: &str, result: TranslateResult) -> bool {
        match self.lock().stored.as_mut().filter(|s| s.capture == capture) {
            Some(stored) => {
                stored.result = result;
                true
            }
            None => false,
        }
    }

    pub fn stored(&self) -> Option<StoredResult> {
        self.lock().stored.clone()
    }

    pub fn clear(&self) {
        *self.lock() = Shown::default();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shown> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(x: i32, y: i32, w: i32, h: i32) -> MonitorInfo {
        MonitorInfo {
            id: format!("{x},{y}"),
            bounds: Rect::new(x, y, w, h),
            scale_factor: 1.0,
            is_primary: x == 0 && y == 0,
        }
    }

    #[test]
    fn nothing_was_read_when_the_program_starts() {
        assert_eq!(LastRegion::default().on(&[screen(0, 0, 1920, 1080)]), None);
    }

    #[test]
    fn the_last_region_is_offered_while_its_screens_are_there() {
        let last = LastRegion::default();
        // Across the border of two screens, the left one with a negative origin.
        let across = Rect::new(-200, 900, 400, 60);
        last.remember(across);
        let (main, left) = (screen(0, 0, 1920, 1080), screen(-1920, 0, 1920, 1080));
        assert_eq!(last.on(&[main.clone(), left.clone()]), Some(across));
        // The left one is gone, or has become lower than the region.
        assert_eq!(last.on(std::slice::from_ref(&main)), None);
        assert_eq!(last.on(&[main, screen(-1280, 0, 1280, 720)]), None);
        assert_eq!(last.on(&[]), None);
    }

    #[test]
    fn the_last_region_may_touch_the_edges() {
        let last = LastRegion::default();
        let whole = Rect::new(0, 0, 1920, 1080);
        last.remember(whole);
        assert_eq!(last.on(&[screen(0, 0, 1920, 1080)]), Some(whole));
        assert_eq!(last.on(&[screen(0, 0, 1919, 1080)]), None);
    }

    #[test]
    fn a_fault_and_a_result_replace_each_other() {
        let results = ResultStore::new();
        results.fail(AppError::capture_failed("x"));
        assert!(results.content().fault.is_some());
        results.clear();
        let content = results.content();
        assert!(content.fault.is_none() && content.result.is_none());
    }
}
