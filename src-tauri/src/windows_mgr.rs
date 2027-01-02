//! Window lifecycle.
//!
//! All three windows are created on demand and destroyed after use. That is not
//! tidiness — it is how the 30 MB idle budget is met (NFR-P4): a resident
//! WebView2 process would blow it several times over for an app that is idle
//! 99% of the time. Cost: ~100-200 ms on the first capture, accepted as TD-04.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Theme, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tracing::warn;

use crate::capture::geometry::place_beside;
use crate::capture::{MonitorInfo, Rect};
use crate::error::AppError;
use crate::i18n::{self, t};
use crate::translate::TranslateResult;

pub const OVERLAY: &str = "overlay";
pub const PANEL: &str = "panel";
pub const SETTINGS: &str = "settings";

/// The pages a window may show: ours. None of them has a link that leads away;
/// this keeps it so if one ever appears, because a foreign page in our window
/// would sit behind our commands (docs/security.md).
fn is_own_page(url: &tauri::Url) -> bool {
    // Vite's address while developing, see `devUrl` in tauri.conf.json.
    let dev = tauri::is_dev() && url.host_str() == Some("localhost") && url.port() == Some(5173);
    dev || (matches!(url.scheme(), "http" | "https") && url.host_str() == Some("tauri.localhost"))
}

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
        .on_navigation(is_own_page)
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
    no_browser_menu(&window);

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

/// No browser menu in overlay and panel: its *Save as* and *Print* could put the
/// frozen screen on the disk (invariant 5). Settings keeps it, because a key or
/// an address is pasted with it, and the page hides it outside text fields.
///
/// The keys of the browser (reload, print, find) are stopped by the pages,
/// `browserHabits.ts`. WebView2 has a switch for them too, but it counts only
/// from the second page a window loads, and ours load one.
fn no_browser_menu(window: &WebviewWindow) {
    let result = window.with_webview(|webview| {
        // SAFETY: the live controller of our own window, on its own thread.
        let done = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|webview| webview.Settings())
                .and_then(|settings| settings.SetAreDefaultContextMenusEnabled(false))
        };
        if let Err(e) = done {
            warn!(code = e.code().0, "browser_menu_still_on");
        }
    });
    if let Err(e) = result {
        warn!(error = %e, "browser_menu_still_on");
    }
}

/* ------------------------------------------------------------- panel -- */

/// The measures of the panel (docs/design.md, section 7), in logical pixels.
/// `src/panel/` draws with the same ones; only texts grow with the text size.
mod panel {
    pub const WIDTH: f64 = 460.0;
    pub const WIDE: f64 = 560.0;
    /// More characters than this, both texts together, get the wide one.
    pub const WIDE_FROM: usize = 400;
    pub const HEADER: f64 = 48.0;
    pub const FOOT: f64 = 40.0;
    /// A section without its text: padding, the line with *Copy*, the gap.
    pub const SECTION: f64 = 24.0 + 32.0 + 3.0;
    /// Left and right of the text, the edge of the window included.
    pub const BESIDE_TEXT: f64 = 38.0;
    /// A message: padding above and below; then left, right, icon and gaps.
    pub const MESSAGE: f64 = 34.0;
    pub const BESIDE_MESSAGE: f64 = 36.0 + 28.0;
    pub const BUTTON: f64 = 12.0 + 130.0;
    /// Font size and line height at 100 %.
    pub const TRANSLATION: (f64, f64) = (18.0, 26.0);
    pub const ORIGINAL: (f64, f64) = (14.0, 20.0);
    pub const MIN: (f64, f64) = (300.0, 160.0);
}

/// How wide a letter is on average, in parts of the font size. Measured with
/// Segoe UI on sentences in English, Turkish, German and Russian.
fn letter_width(c: char) -> f64 {
    match u32::from(c) {
        // Chinese, Japanese, Korean: as wide as high.
        0x1100..=0x11FF | 0x2E80..=0xD7FF | 0xF900..=0xFAFF | 0xFF00..=0xFF60 => 1.0,
        0x0370.. => 0.57,
        _ => 0.5,
    }
}

/// How many lines a text takes at this width, broken between words as the page
/// breaks it. An estimate: what it gets wrong scrolls.
fn lines_of(text: &str, width: f64, font_px: f64) -> f64 {
    let letters = |word: &str| word.chars().map(letter_width).sum::<f64>() * font_px;
    text.lines()
        .map(|line| {
            let (mut lines, mut used) = (1.0, 0.0);
            for word in line.split(' ') {
                let length = letters(word);
                let space = if used > 0.0 { 0.28 * font_px } else { 0.0 };
                if used + space + length <= width {
                    used += space + length;
                    continue;
                }
                if used > 0.0 {
                    lines += 1.0;
                }
                // Longer than a whole line (a link, Chinese): broken inside.
                let more = (length / width).ceil().max(1.0) - 1.0;
                lines += more;
                used = length - more * width;
            }
            lines
        })
        .sum::<f64>()
        .max(1.0)
}

/// Logical height of a fault message, with its one button beside it.
fn message_height(fault: &AppError, width: f64) -> f64 {
    let button = if fault.remedy.is_some() {
        panel::BUTTON
    } else {
        0.0
    };
    let width = width - panel::BESIDE_MESSAGE - button;
    let lines = |text: &str| lines_of(text, width, 14.0);
    let text = lines(&fault.message) + fault.action.as_deref().map_or(0.0, lines);
    panel::MESSAGE + (text * 20.0).max(32.0)
}

fn within(height: f64, max_h: f64) -> f64 {
    height.ceil().clamp(panel::MIN.1, max_h.max(panel::MIN.1))
}

/// Logical size of the panel for this result at this text size.
///
/// The width does not follow the text size, and a panel that is open keeps its
/// size when A- or A+ is pressed: the person asked for larger text, not for a
/// larger window. What does not fit scrolls inside.
pub fn result_panel_size(result: &TranslateResult, text_scale: u32, max_h: f64) -> (f64, f64) {
    let scale = f64::from(text_scale) / 100.0;
    let (translation, original) = (&result.full_translation, &result.full_source);
    let characters = translation.chars().count() + original.chars().count();
    let w = if characters > panel::WIDE_FROM {
        panel::WIDE
    } else {
        panel::WIDTH
    };
    let section = |text: &str, (font, line): (f64, f64)| {
        panel::SECTION + lines_of(text, w - panel::BESIDE_TEXT, font * scale) * line * scale
    };

    let upper = match &result.error {
        Some(fault) => message_height(fault, w),
        // The page writes this sentence itself; any language is about as long.
        None if result.same_language => section(
            t(
                "This text is already in Portuguese.",
                "Bu yazı zaten Portekizce.",
            ),
            panel::TRANSLATION,
        ),
        None => section(translation, panel::TRANSLATION),
    };
    let h = panel::HEADER + upper + section(original, panel::ORIGINAL) + panel::FOOT;
    (w, within(h, max_h))
}

/// Logical size of the panel that only says what went wrong: no texts, no foot.
pub fn fault_panel_size(fault: &AppError, max_h: f64) -> (f64, f64) {
    let h = panel::HEADER + message_height(fault, panel::WIDTH) + 14.0;
    (panel::WIDTH, within(h, max_h))
}

pub enum PanelPlace<'a> {
    /// Beside this selection, on its monitor.
    Beside(Rect, &'a [MonitorInfo]),
    MiddleOfMainScreen,
    /// Kept open: neither moved nor resized.
    WhereItIs,
}

/// Open the panel, or use the one that is open.
///
/// Created **unfocused**: the overlay must keep keyboard focus so `Esc`
/// still dismisses it (NFR-R1). Taking focus here would leave the user
/// pressing `Esc` at a panel while a full-screen overlay sits behind it.
///
/// `size` gets the largest height and answers with width and height, logical.
pub fn open_panel(
    app: &AppHandle,
    place: PanelPlace,
    size: impl Fn(f64) -> (f64, f64),
) -> tauri::Result<()> {
    let window = match app.get_webview_window(PANEL) {
        Some(existing) => existing,
        None => {
            let window =
                WebviewWindowBuilder::new(app, PANEL, WebviewUrl::App("panel.html".into()))
                    .title(t("Translation", "Çeviri"))
                    .initialization_script(i18n::window_script())
                    .on_navigation(is_own_page)
                    .decorations(false)
                    .transparent(true)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .inner_size(panel::WIDTH, 320.0)
                    .min_inner_size(panel::MIN.0, panel::MIN.1)
                    .resizable(true)
                    .focused(false)
                    .visible(false)
                    .build()?;
            no_browser_menu(&window);
            window
        }
    };

    let spot = match place {
        PanelPlace::WhereItIs => None,
        PanelPlace::Beside(selection, monitors) => {
            monitor_of(&selection, monitors).map(|m| (Some(selection), m.bounds, m.scale_factor))
        }
        PanelPlace::MiddleOfMainScreen => app
            .primary_monitor()?
            .map(|m| (None, rect_of(m.work_area()), m.scale_factor())),
    };
    if let Some((selection, screen, scale)) = spot {
        // Physical units: the selection and the monitor are both physical,
        // and the panel's size in physical pixels depends on the monitor it
        // lands on (ADR-0004).
        let (w, h) = size(f64::from(screen.h) / scale * 0.85);
        let w = (w * scale).round() as i32;
        let h = (h * scale).round() as i32;
        let (x, y) = match selection {
            Some(selection) => {
                let gap = (16.0 * scale).round() as i32;
                place_beside(&selection, w, h, &screen, gap)
            }
            None => middle_of(&screen, w, h),
        };
        // Position first. A window that lands on a monitor of another scale is
        // resized by that factor on the way, so a size set before the move is
        // scaled twice: at 150 % the panel was half as large again and ran off
        // the screen. The second round settles a window that lay half on each.
        for _ in 0..2 {
            window.set_position(PhysicalPosition::new(x, y))?;
            window.set_size(PhysicalSize::new(w as u32, h as u32))?;
        }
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

/// Give the panel the keyboard. Only for a fault that no overlay can show.
pub fn focus_panel(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PANEL) {
        let _ = window.set_focus();
    }
}

fn monitor_of<'a>(selection: &Rect, monitors: &'a [MonitorInfo]) -> Option<&'a MonitorInfo> {
    let (x, y) = (selection.x + selection.w / 2, selection.y + selection.h / 2);
    monitors
        .iter()
        .find(|m| m.bounds.contains_point(x, y))
        .or_else(|| monitors.iter().find(|m| m.is_primary))
        .or_else(|| monitors.first())
}

fn rect_of(area: &tauri::PhysicalRect<i32, u32>) -> Rect {
    Rect::new(
        area.position.x,
        area.position.y,
        area.size.width as i32,
        area.size.height as i32,
    )
}

/// Top left corner of a window of this size in the middle of `area`, never
/// above or left of it.
fn middle_of(area: &Rect, w: i32, h: i32) -> (i32, i32) {
    (
        area.x + ((area.w - w) / 2).max(0),
        area.y + ((area.h - h) / 2).max(0),
    )
}

/// Take the panel off the screen now. A hidden window is still in the picture
/// of the screen until Windows has put the next one together.
pub fn hide_panel(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PANEL) {
        let _ = window.hide();
        // SAFETY: no arguments; returns after the next composition, or at once
        // with an error if there is none.
        let _ = unsafe { windows::Win32::Graphics::Dwm::DwmFlush() };
    }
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

/* ---------------------------------------------------------- settings -- */

/// A place in the Settings window. `start` is the first view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub enum SettingsPlace {
    Start,
    #[default]
    General,
    Translation,
    About,
}

/// Where Settings was last told to stand. The page asks for it when it starts.
#[derive(Default)]
pub struct CurrentPlace(Mutex<SettingsPlace>);

impl CurrentPlace {
    pub fn get(&self) -> SettingsPlace {
        *self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn set(&self, place: SettingsPlace) {
        *self.0.lock().unwrap_or_else(|p| p.into_inner()) = place;
    }
}

/// Inner size of Settings, logical: as drawn, and the smallest.
const SETTINGS_SIZE: (f64, f64) = (720.0, 560.0);
const SETTINGS_MIN: (f64, f64) = (600.0, 480.0);

/// Open Settings at a place, or bring it to the front and go there. Without a
/// place: General, or where it stands if it is open.
pub fn open_settings(app: &AppHandle, place: Option<SettingsPlace>) -> tauri::Result<()> {
    let current = app.state::<CurrentPlace>();

    if let Some(existing) = app.get_webview_window(SETTINGS) {
        if let Some(place) = place {
            current.set(place);
            let _ = existing.set_title(settings_title(place));
            let _ = app.emit_to(SETTINGS, "otr://settings-place", place);
        }
        existing.show()?;
        existing.unminimize()?;
        existing.set_focus()?;
        return Ok(());
    }

    let place = place.unwrap_or_default();
    current.set(place);
    let theme = crate::settings::load().settings.theme;
    let window = WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App("settings.html".into()))
        .title(settings_title(place))
        .initialization_script(i18n::window_script())
        .on_navigation(is_own_page)
        .theme(window_theme(&theme))
        .inner_size(SETTINGS_SIZE.0, SETTINGS_SIZE.1)
        .resizable(true)
        .minimizable(true)
        .maximizable(false)
        // Shown when size, colour and icons are right, so nothing jumps.
        .visible(false)
        .build()?;
    set_drawn_icons(&window);
    settings_background(&window, window.theme()?);

    if let Some(monitor) = window.current_monitor()?.or(app.primary_monitor()?) {
        let (inner, outer) = (window.inner_size()?, window.outer_size()?);
        let frame = (
            outer.width as i32 - inner.width as i32,
            outer.height as i32 - inner.height as i32,
        );
        let fit = fit_settings(&rect_of(monitor.work_area()), monitor.scale_factor(), frame);
        window.set_min_size(Some(PhysicalSize::new(fit.min.0, fit.min.1)))?;
        window.set_size(PhysicalSize::new(fit.size.0, fit.size.1))?;
        window.set_position(PhysicalPosition::new(fit.position.0, fit.position.1))?;
    }
    window.show()?;
    window.set_focus()?;
    Ok(())
}

/// Physical pixels; `size` and `min` without the frame, `position` with it.
#[derive(Debug, PartialEq)]
struct SettingsFit {
    size: (u32, u32),
    min: (u32, u32),
    position: (i32, i32),
}

/// As large as drawn, never larger than the usable screen with the title bar
/// on it: a laptop at 150 % has 672 logical pixels above the task bar.
fn fit_settings(usable: &Rect, scale: f64, frame: (i32, i32)) -> SettingsFit {
    let room = ((usable.w - frame.0).max(1), (usable.h - frame.1).max(1));
    let within = |(w, h): (f64, f64)| {
        (
            ((w * scale).round() as i32).min(room.0),
            ((h * scale).round() as i32).min(room.1),
        )
    };
    let size = within(SETTINGS_SIZE);
    let min = within(SETTINGS_MIN);
    SettingsFit {
        size: (size.0 as u32, size.1 as u32),
        min: (min.0 as u32, min.1 as u32),
        position: middle_of(usable, size.0 + frame.0, size.1 + frame.1),
    }
}

/// `None` leaves the title bar to Windows.
fn window_theme(setting: &str) -> Option<Theme> {
    match setting {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

/// The title bar follows the theme setting, also while the window is open.
pub fn apply_theme(app: &AppHandle, setting: &str) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.set_theme(window_theme(setting));
    }
}

/// The background follows the title bar.
pub fn settings_theme_changed(window: &tauri::Window, theme: Theme) {
    if window.label() == SETTINGS {
        if let Some(window) = window.app_handle().get_webview_window(SETTINGS) {
            settings_background(&window, theme);
        }
    }
}

/// `page` of docs/design.md. Without it a dark window opens with a white flash.
fn settings_background(window: &WebviewWindow, theme: Theme) {
    let (r, g, b) = match theme {
        Theme::Dark => (0x1b, 0x20, 0x26),
        _ => (0xff, 0xff, 0xff),
    };
    let _ = window.set_background_color(Some(tauri::window::Color(r, g, b, 0xff)));
}

/// Title bar and task bar get the drawing of their own size from the icon file
/// inside the program. Tauri gives every window the 32 px picture instead.
fn set_drawn_icons(window: &WebviewWindow) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, WM_SETICON,
    };

    let Ok(handle) = window.hwnd() else { return };
    let hwnd = HWND(handle.0);
    // SAFETY: our own window, and icon 32512, which tauri-build puts into the
    // program. The two icons live as long as the program: Windows does not say
    // when a title bar has stopped using one, and Settings is opened rarely.
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            return;
        };
        let dpi = GetDpiForWindow(hwnd) as i32;
        // Title bar 16 px and task bar 24 px at 100 %.
        for (kind, base) in [(ICON_SMALL, 16), (ICON_BIG, 24)] {
            let size = base * dpi / 96;
            let name = PCWSTR(32512 as *const u16);
            if let Ok(icon) = LoadImageW(
                Some(module.into()),
                name,
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            ) {
                SendMessageW(
                    hwnd,
                    WM_SETICON,
                    Some(WPARAM(kind as usize)),
                    Some(LPARAM(icon.0 as isize)),
                );
            }
        }
    }
}

/// The first view greets with the name alone.
fn settings_title(place: SettingsPlace) -> &'static str {
    match place {
        SettingsPlace::Start => "on-screen-translator",
        _ => t(
            "on-screen-translator — Settings",
            "on-screen-translator — Ayarlar",
        ),
    }
}

/// *Done* in the first view: a page has no right to close its own window.
pub fn close_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.destroy();
    }
}

/// Window titles that are already on screen, after a language change.
pub fn refresh_titles(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.set_title(settings_title(app.state::<CurrentPlace>().get()));
    }
    if let Some(window) = app.get_webview_window(PANEL) {
        let _ = window.set_title(t("Translation", "Çeviri"));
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
    use super::*;
    use crate::error::{ErrorCode, Remedy};

    #[test]
    fn a_window_shows_no_foreign_page() {
        let own = |url: &str| is_own_page(&url.parse().unwrap());
        assert!(own("http://tauri.localhost/settings.html"));
        for foreign in [
            "https://example.com/",
            "http://tauri.localhost.evil.example/",
            "http://tauri.localhost@evil.example/",
            "http://localhost:8080/",
            "file:///C:/Windows/win.ini",
            "data:text/html,x",
        ] {
            assert!(!own(foreign), "{foreign}");
        }
    }

    const ROOMY: f64 = 900.0;

    fn result(translation: &str, original: &str) -> TranslateResult {
        TranslateResult {
            source_lang: "en".into(),
            target_lang: "tr".into(),
            lines: Vec::new(),
            full_source: original.into(),
            full_translation: translation.into(),
            alignment_ok: true,
            same_language: false,
            provider: "mymemory".into(),
            error: None,
            timings: Default::default(),
        }
    }

    fn fault(remedy: Option<Remedy>) -> AppError {
        AppError {
            remedy,
            ..AppError::new(
                ErrorCode::ProviderUnavailable,
                "MyMemory cannot be reached.",
            )
            .with_action("Check your internet connection, then try again.")
        }
    }

    fn height(result: &TranslateResult, text_scale: u32) -> f64 {
        result_panel_size(result, text_scale, ROOMY).1
    }

    /// The sample of docs/design.md, section 7: three lines over two at 100 %,
    /// five over four at 200 %. Within half a line, so a wrong number of lines
    /// fails.
    #[test]
    fn the_panel_has_the_measures_it_was_drawn_with() {
        let drawn = result(
            "Fener bekçisi üç gecedir feneri yakmadı. Sular yeniden yükselmeden su basmış \
             yolu geç ve nedenini öğren.",
            "The keeper has not lit the lamp for three nights. Cross the flooded road before \
             the tide returns and find out why.",
        );
        let (w, h) = result_panel_size(&drawn, 100, ROOMY);
        assert_eq!(w, 460.0);
        assert!((h - 320.0).abs() < 13.0, "{h}");
        let (w, h) = result_panel_size(&drawn, 200, ROOMY);
        assert_eq!(w, 460.0, "the width follows the text, not its size");
        assert!((h - 619.0).abs() < 26.0, "{h}");
    }

    #[test]
    fn every_text_size_gets_the_height_it_needs() {
        let text = result(
            "Dosya kullanımda olduğu için açılamadı. Lütfen sonra deneyin.",
            "The file could not be opened because it is in use. Please try later.",
        );
        let heights: Vec<f64> = crate::settings::TEXT_SCALES
            .iter()
            .map(|scale| height(&text, *scale))
            .collect();
        assert!(
            heights.windows(2).all(|pair| pair[0] < pair[1]),
            "{heights:?}"
        );
    }

    #[test]
    fn a_paragraph_gets_a_wider_and_taller_panel_than_a_word() {
        let paragraph = "Pencereyi kapatmadan önce değişikliklerinizi kaydedin. ".repeat(6);
        let short = result_panel_size(&result("Kaydet", "Save"), 100, ROOMY);
        let long = result_panel_size(&result(&paragraph, &paragraph), 100, ROOMY);
        assert_eq!((short.0, long.0), (460.0, 560.0));
        assert!(long.1 > short.1 + 150.0, "{short:?} -> {long:?}");
    }

    #[test]
    fn letters_as_wide_as_high_need_more_lines() {
        let chinese = "在关闭窗口之前请保存您的更改否则它们将会丢失".repeat(3);
        let latin = "x".repeat(chinese.chars().count());
        assert!(lines_of(&chinese, 400.0, 18.0) > lines_of(&latin, 400.0, 18.0));
        // No text is no reason for a panel without a line.
        assert_eq!(lines_of("", 400.0, 18.0), 1.0);
    }

    #[test]
    fn the_panel_never_outgrows_the_monitor() {
        let page = "word ".repeat(2000);
        for scale in crate::settings::TEXT_SCALES {
            let (w, h) = result_panel_size(&result(&page, &page), scale, 571.0);
            assert_eq!((w, h), (560.0, 571.0));
        }
    }

    #[test]
    fn a_failed_translation_has_its_message_in_place_of_the_text() {
        let original = "The file could not be opened because it is in use.";
        let failed = |remedy| TranslateResult {
            error: Some(fault(remedy)),
            ..result("", original)
        };
        let with_button = height(&failed(Some(Remedy::TryAgain)), 100);
        let without = height(&failed(None), 100);
        // The button takes room from the words, which then need more lines.
        assert!(with_button > without, "{with_button} {without}");
        // 48 header, 34 + 3 x 20 message, 59 + 20 original, 40 foot.
        assert_eq!(with_button, 48.0 + 94.0 + 59.0 + 20.0 + 40.0);
        // Only the original grows with the text size, the message does not.
        let larger = height(&failed(Some(Remedy::TryAgain)), 200);
        assert_eq!(larger, 48.0 + 94.0 + 59.0 + 2.0 * 40.0 + 40.0);
    }

    #[test]
    fn a_text_already_in_that_language_has_one_sentence_above_it() {
        let text = "Pencereyi kapatmadan önce değişikliklerinizi kaydedin. ".repeat(3);
        let same = TranslateResult {
            same_language: true,
            ..result(&text, &text)
        };
        assert!(height(&same, 100) < height(&result(&text, &text), 100));
        assert!(height(&same, 200) > height(&same, 100));
    }

    #[test]
    fn a_fault_alone_gets_a_small_panel() {
        let black: AppError = crate::error::CaptureError::BlankFrame.into();
        let (w, h) = fault_panel_size(&black, ROOMY);
        assert_eq!(w, 460.0);
        assert!((panel::MIN.1..=220.0).contains(&h), "{h}");
    }

    #[test]
    fn settings_open_as_drawn_where_there_is_room() {
        let fit = fit_settings(&Rect::new(0, 0, 1920, 1032), 1.0, (16, 39));
        assert_eq!(
            fit,
            SettingsFit {
                size: (720, 560),
                min: (600, 480),
                position: (592, 216),
            }
        );
    }

    #[test]
    fn settings_fit_a_laptop_at_150_percent() {
        // 1920 x 1080 with a task bar of 48 logical pixels.
        let usable = Rect::new(0, 0, 1920, 1008);
        let fit = fit_settings(&usable, 1.5, (24, 58));
        assert_eq!(fit.size, (1080, 840));
        assert_eq!(fit.min, (900, 720));
        assert!(fit.position.1 >= 0 && fit.position.1 + 840 + 58 <= 1008);
    }

    #[test]
    fn settings_are_never_larger_than_the_usable_screen() {
        // 1366 x 768 at 150 %, on a screen left of the main one.
        let usable = Rect::new(-1366, 0, 1366, 696);
        let fit = fit_settings(&usable, 1.5, (24, 58));
        assert_eq!(fit.size, (1080, 696 - 58));
        assert_eq!(
            fit.min,
            (900, 696 - 58),
            "or Windows would enlarge it again"
        );
        assert_eq!(fit.position, (-1366 + (1366 - 1104) / 2, 0));
    }

    #[test]
    fn the_first_view_has_only_the_name_in_its_title() {
        assert_eq!(settings_title(SettingsPlace::Start), "on-screen-translator");
        assert!(settings_title(SettingsPlace::About).ends_with("Settings"));
    }

    #[test]
    fn the_title_bar_follows_the_setting_and_else_windows() {
        assert_eq!(window_theme("light"), Some(Theme::Light));
        assert_eq!(window_theme("dark"), Some(Theme::Dark));
        assert_eq!(window_theme("system"), None);
    }

    /// The webviews get what the code uses and nothing else. A new entry needs
    /// a reason, and this list needs it too.
    #[test]
    fn the_windows_are_granted_exactly_what_they_use() {
        let granted = |file: &str| -> (Vec<String>, Vec<String>) {
            let json: serde_json::Value = serde_json::from_str(file).unwrap();
            let list = |key: &str| {
                json[key]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_string())
                    .collect()
            };
            (list("windows"), list("permissions"))
        };
        let (windows, permissions) = granted(include_str!("../capabilities/default.json"));
        assert_eq!(windows, ["overlay", "panel", "settings"]);
        assert_eq!(
            permissions,
            ["core:event:allow-listen", "core:event:allow-unlisten"]
        );
        let (windows, permissions) = granted(include_str!("../capabilities/panel.json"));
        assert_eq!(windows, ["panel"]);
        assert_eq!(
            permissions,
            [
                "core:window:allow-start-dragging",
                "core:window:allow-internal-toggle-maximize"
            ]
        );
    }
}
