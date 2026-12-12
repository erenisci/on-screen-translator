//! DPI awareness: the precondition for every physical pixel in ADR-0004.
//!
//! `app.manifest` makes the process per-monitor-v2 aware at creation. This
//! reports what Windows actually gave us, for the startup log line: a process
//! left DPI-unaware (a compatibility shim, say) draws blurry on a scaled screen
//! and works in virtualized pixels, and the log is where that shows.
//!
//! Deliberately NOT done: forcing per-monitor awareness on the capture thread
//! alone. Tried and measured at 125%: the grab then comes back in physical
//! pixels while the overlay window is still virtualized, and the frozen frame
//! is drawn 1.25× too big — cut off at the right and bottom. Capture and
//! windows must share one DPI mode, whichever it is.

use windows::Win32::UI::HiDpi::{
    AreDpiAwarenessContextsEqual, GetAwarenessFromDpiAwarenessContext,
    GetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    DPI_AWARENESS_PER_MONITOR_AWARE, DPI_AWARENESS_SYSTEM_AWARE, DPI_AWARENESS_UNAWARE,
};

/// The calling thread's DPI mode. On the main thread at startup this is the
/// process's own.
pub fn current_awareness() -> &'static str {
    // SAFETY: read-only queries on the current thread's context.
    unsafe {
        let context = GetThreadDpiAwarenessContext();
        if AreDpiAwarenessContextsEqual(context, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
            .as_bool()
        {
            return "per_monitor_v2";
        }
        match GetAwarenessFromDpiAwarenessContext(context) {
            DPI_AWARENESS_PER_MONITOR_AWARE => "per_monitor",
            DPI_AWARENESS_SYSTEM_AWARE => "system",
            DPI_AWARENESS_UNAWARE => "unaware",
            _ => "unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_mode_is_always_one_of_the_named_ones() {
        let mode = super::current_awareness();
        assert!(
            ["per_monitor_v2", "per_monitor", "system", "unaware"].contains(&mode),
            "{mode}"
        );
    }
}
