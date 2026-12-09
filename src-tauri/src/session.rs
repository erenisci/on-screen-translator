//! The capture session: the one frame, the current crop, and the current result.
//!
//! Everything here lives in **memory only** and is dropped when the overlay
//! closes (NFR-S6, invariant 5). Nothing captured is ever written to disk —
//! not for caching, not for debugging, not temporarily.

use std::sync::{Arc, Mutex};

use crate::capture::{BgraImage, Rect, Topology};
use crate::ocr::OcrResult;

/// One overlay session, from hotkey press to overlay close.
pub struct Session {
    pub id: String,
    pub topology: Topology,
    pub frame: BgraImage,
    /// The most recent crop, served at `otr://crop/<id>` during development so
    /// the coordinate model can be eyeballed without writing a file.
    pub last_crop: Option<BgraImage>,
    /// The most recent recognition. Kept so re-translating into another
    /// language costs one request and no second OCR pass (FR-54), and so a
    /// translation failure still has source text to fall back on (invariant 9).
    pub last_ocr: Option<OcrResult>,
}

impl Session {
    pub fn new(id: String, topology: Topology, frame: BgraImage) -> Self {
        Self {
            id,
            topology,
            frame,
            last_crop: None,
            last_ocr: None,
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

/// The last translation, kept for the panel and for re-translation (FR-54).
///
/// Separate from `SessionStore` because it outlives the overlay: the panel
/// stays open after `Esc` so the user can copy from it. Memory only, like the
/// session, and dropped when the panel closes — or with the overlay, when no
/// panel was ever opened (NFR-S6).
#[derive(Clone, Default)]
pub struct ResultStore(Arc<Mutex<Option<StoredResult>>>);

#[derive(Clone)]
pub struct StoredResult {
    pub input: crate::translate::TranslationInput,
    pub result: crate::translate::TranslateResult,
}

impl ResultStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(
        &self,
        input: crate::translate::TranslationInput,
        result: crate::translate::TranslateResult,
    ) {
        *self.lock() = Some(StoredResult { input, result });
    }

    pub fn result(&self) -> Option<crate::translate::TranslateResult> {
        self.lock().as_ref().map(|s| s.result.clone())
    }

    pub fn input(&self) -> Option<crate::translate::TranslationInput> {
        self.lock().as_ref().map(|s| s.input.clone())
    }

    pub fn clear(&self) {
        *self.lock() = None;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<StoredResult>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
