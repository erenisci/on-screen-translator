//! Window lifecycle.
//!
//! All three windows are created on demand and destroyed after use. That is not
//! tidiness — it is how the 30 MB idle budget is met (NFR-P4): a resident
//! WebView2 process would blow it several times over for an app that is idle
//! 99% of the time. Cost: ~100-200 ms on the first capture, accepted as TD-04.

use tauri::{AppHandle, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::capture::geometry::place_beside;
use crate::capture::{MonitorInfo, Rect};
use crate::i18n::{self, t};

pub const OVERLAY: &str = "overlay";
pub const PANEL: &str = "panel";
pub const SETTINGS: &str = "settings";

/// Create the capture overlay spanning the whole virtual desktop.
///
/// `virtual_bounds` is in physical pixels and its origin may be negative, so
/// position and size are both set in physical units — passing logical units
/// here is the classic way to land the overlay on the wrong monitor.
pub fn open_overlay(app: &AppHandle, virtual_bounds: Rect) -> tauri::Result<()> {
    if let Some(existing) = app.get_webview_window(OVERLAY) {
        // The hotkey is a no-op while an overlay is already up (F3), so this
        // only happens if a previous one failed to close. Reuse it.
        existing.show()?;
        existing.set_focus()?;
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(app, OVERLAY, WebviewUrl::App("overlay.html".into()))
        .title("on-screen-translator")
        .initialization_script(i18n::window_script())
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .shadow(false)
        .visible(false)
        .focused(true)
        .build()?;

    // Physical units throughout: the window must cover the virtual desktop
    // exactly, including a negative origin.
    window.set_position(tauri::PhysicalPosition::new(
        virtual_bounds.x,
        virtual_bounds.y,
    ))?;
    window.set_size(tauri::PhysicalSize::new(
        virtual_bounds.w as u32,
        virtual_bounds.h as u32,
    ))?;

    window.show()?;
    window.set_focus()?;
    Ok(())
}

/// Destroy the overlay. Closing it must always be possible (NFR-R1).
pub fn close_overlay(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(OVERLAY) {
        let _ = window.destroy();
    }
}

/// Logical size of the result panel before anything is known about the text.
const PANEL_W: f64 = 460.0;
const PANEL_H: f64 = 340.0;

/// Logical size of the result panel for this text at this text size.
///
/// The panel used to be a fixed 440×340, which left a paragraph scrolling in
/// a box four lines tall. This estimates the height the two text blocks need
/// — the panel's CSS is rem-based, so `text_scale` scales all of it — and
/// clamps it to the monitor. An estimate is enough: each block still scrolls,
/// and the panel can be resized by hand.
pub fn panel_size(translation: &str, source: &str, text_scale: u32, max_h: f64) -> (f64, f64) {
    let scale = f64::from(text_scale) / 100.0;
    let total_chars = translation.chars().count() + source.chars().count();
    let base_w = if total_chars > 400 { 560.0 } else { PANEL_W };
    let w = (base_w * (1.0 + (scale - 1.0) * 0.6)).min(820.0);

    // Text area: panel padding (12 px) and block padding (8 px), both sides.
    let text_w = w - 40.0;
    // Average glyph width is about half the font size in Segoe UI.
    let lines = |text: &str, font_px: f64| -> f64 {
        let per_line = (text_w / (font_px * 0.5)).max(10.0);
        text.lines()
            .map(|line| (line.chars().count() as f64 / per_line).ceil().max(1.0))
            .sum::<f64>()
    };
    let translation_px = 16.0 * scale; // text-base
    let source_px = 14.0 * scale; // text-sm
    let translation_h = if translation.is_empty() {
        0.0
    } else {
        lines(translation, translation_px).clamp(2.0, 14.0) * translation_px * 1.5 + 16.0
    };
    let source_h = lines(source, source_px).clamp(2.0, 8.0) * source_px * 1.5 + 16.0;
    // Header, the two block labels, the footer; padding and gaps. Fixed: only
    // the text blocks follow the text size.
    let chrome = 160.0;

    let h = (chrome + translation_h + source_h).clamp(260.0, max_h.max(260.0));
    (w.round(), h.round())
}

/// Open the result panel beside the selection, on the selection's monitor.
///
/// Created **unfocused**: the overlay must keep keyboard focus so `Esc`
/// still dismisses it (NFR-R1). Taking focus here would leave the user
/// pressing `Esc` at a panel while a full-screen overlay sits behind it.
pub fn open_panel(
    app: &AppHandle,
    selection: Rect,
    monitors: &[MonitorInfo],
    size: impl Fn(f64) -> (f64, f64),
) -> tauri::Result<()> {
    let monitor = monitors
        .iter()
        .find(|m| {
            m.bounds
                .contains_point(selection.x + selection.w / 2, selection.y + selection.h / 2)
        })
        .or_else(|| monitors.iter().find(|m| m.is_primary))
        .or_else(|| monitors.first());

    let window = match app.get_webview_window(PANEL) {
        Some(existing) => existing,
        None => WebviewWindowBuilder::new(app, PANEL, WebviewUrl::App("panel.html".into()))
            .title(t("Translation", "Çeviri"))
            .initialization_script(i18n::window_script())
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .inner_size(PANEL_W, PANEL_H)
            .min_inner_size(300.0, 200.0)
            .resizable(true)
            .focused(false)
            .visible(false)
            .build()?,
    };

    if let Some(monitor) = monitor {
        // Physical units: the selection and the monitor are both physical,
        // and the panel's size in physical pixels depends on the monitor it
        // lands on (ADR-0004).
        let max_h = f64::from(monitor.bounds.h) / monitor.scale_factor * 0.85;
        let (w_logical, h_logical) = size(max_h);
        let w = (w_logical * monitor.scale_factor).round() as i32;
        let h = (h_logical * monitor.scale_factor).round() as i32;
        let gap = (16.0 * monitor.scale_factor).round() as i32;
        let (x, y) = place_beside(&selection, w, h, &monitor.bounds, gap);
        window.set_size(tauri::PhysicalSize::new(w as u32, h as u32))?;
        window.set_position(tauri::PhysicalPosition::new(x, y))?;
    }
    window.show()?;
    // A panel left open from the previous capture sits *under* this
    // capture's overlay, which is a newer topmost window. Raise it without
    // activating it, or the second translation lands in a hidden panel.
    raise_without_focus(&window);
    // Belt and braces: whatever `show` did to activation, keyboard focus goes
    // back to the overlay if one is up.
    if let Some(overlay) = app.get_webview_window(OVERLAY) {
        let _ = overlay.set_focus();
    }
    Ok(())
}

/// Top of the topmost band, keyboard focus untouched.
fn raise_without_focus(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    if let Ok(hwnd) = window.hwnd() {
        // SAFETY: a live window handle owned by this process.
        let _ = unsafe {
            SetWindowPos(
                windows::Win32::Foundation::HWND(hwnd.0),
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
        };
    }
}

pub fn is_panel_open(app: &AppHandle) -> bool {
    app.get_webview_window(PANEL).is_some()
}

pub fn close_panel(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PANEL) {
        let _ = window.destroy();
    }
}

/// NFR-U3: the settings window fits one small surface with no scrolling at a
/// 900px-tall display (760 + title bar + taskbar < 900). It still scrolls if
/// the user's text scaling makes it taller.
pub fn open_settings(app: &AppHandle) -> tauri::Result<()> {
    if let Some(existing) = app.get_webview_window(SETTINGS) {
        existing.show()?;
        existing.unminimize()?;
        existing.set_focus()?;
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App("settings.html".into()))
        .title(settings_title())
        .initialization_script(i18n::window_script())
        .inner_size(540.0, 780.0)
        .resizable(true)
        .minimizable(true)
        .maximizable(false)
        .center()
        .build()?;

    window.set_min_size(Some(LogicalSize::new(420.0, 480.0)))?;
    Ok(())
}

fn settings_title() -> &'static str {
    t(
        "on-screen-translator — Settings",
        "on-screen-translator — Ayarlar",
    )
}

/// Window titles that are already on screen, after a language change.
pub fn refresh_titles(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.set_title(settings_title());
    }
}

/// Minimizing Settings sends it to the tray: the window goes away and the tray
/// icon is how it comes back. It is destroyed rather than hidden — a hidden
/// window keeps a WebView2 process alive, which is exactly what the idle
/// budget forbids (invariant 2). Nothing is lost: every setting is saved the
/// moment it changes.
pub fn settings_minimized_to_tray(window: &tauri::Window) {
    if window.label() != SETTINGS || !window.is_minimized().unwrap_or(false) {
        return;
    }
    let _ = window.destroy();
}

/// Give memory back once the app is idle again (NFR-P5).
///
/// After a capture the process holds pages it no longer uses: the WebView2
/// client DLLs that the windows pulled in, and heap that held a full-desktop
/// frame. None of it is a leak, but all of it shows up as the app's memory
/// until Windows gets around to trimming it. Called when the last window
/// goes away, so a tray app that is idle 99% of the time also looks it.
pub fn trim_if_idle(app: &AppHandle, closing: &str) {
    let still_open = app
        .webview_windows()
        .keys()
        .any(|label| label.as_str() != closing);
    if still_open {
        return;
    }
    use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
    use windows::Win32::System::Threading::GetCurrentProcess;
    // SAFETY: the pseudo-handle for this process; nothing to release.
    let _ = unsafe { K32EmptyWorkingSet(GetCurrentProcess()) };
}

#[cfg(test)]
mod tests {
    use super::panel_size;

    const ROOMY: f64 = 900.0;

    #[test]
    fn a_short_result_gets_the_small_panel() {
        let (w, h) = panel_size("Kaydet", "Save", 100, ROOMY);
        assert_eq!(w, 460.0);
        assert!(h <= 300.0, "{h}");
    }

    #[test]
    fn a_paragraph_gets_a_taller_panel_than_a_word() {
        let paragraph = "Pencereyi kapatmadan önce değişikliklerinizi kaydedin. ".repeat(6);
        let (_, short) = panel_size("Kaydet", "Save", 100, ROOMY);
        let (_, long) = panel_size(&paragraph, &paragraph, 100, ROOMY);
        assert!(long > short + 150.0, "{short} -> {long}");
    }

    #[test]
    fn a_larger_text_size_gets_a_larger_panel() {
        let text = "The file could not be opened because it is in use.";
        let (w1, h1) = panel_size(text, text, 100, ROOMY);
        let (w2, h2) = panel_size(text, text, 150, ROOMY);
        assert!(w2 > w1 && h2 > h1);
    }

    #[test]
    fn the_panel_never_outgrows_the_monitor() {
        let page = "word ".repeat(2000);
        let (w, h) = panel_size(&page, &page, 200, 700.0);
        assert!(h <= 700.0);
        assert!(w <= 820.0);
    }

    #[test]
    fn a_failed_translation_sizes_for_the_source_alone() {
        let source = "The file could not be opened because it is in use.";
        let (_, with) = panel_size(source, source, 100, ROOMY);
        let (_, without) = panel_size("", source, 100, ROOMY);
        assert!(without < with);
    }
}
