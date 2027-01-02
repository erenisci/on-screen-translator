//! The tray icon — the app's entire permanent surface (F1).
//!
//! There is no main window and no taskbar entry. Everything the user can reach
//! without the hotkey, they reach from here.
//!
//! Built here and ONLY here — not also in `tauri.conf.json`'s `trayIcon`,
//! which would create a second icon with the same id.

use tauri::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
use tracing::{info, warn};

use crate::hotkey::{self, HotkeyState};
use crate::i18n::t;

const ID_CAPTURE: &str = "capture";
const ID_SETTINGS: &str = "settings";
const ID_QUIT: &str = "quit";

fn active_shortcut(app: &AppHandle) -> Option<String> {
    app.try_state::<HotkeyState>().and_then(|s| s.active())
}

/// Everything after the tab stands at the right edge of the menu. A plain
/// text and not a real accelerator: the shortcut belongs to all of Windows and
/// is registered elsewhere, here it is only recalled.
fn capture_label(shortcut: Option<&str>) -> String {
    let right = match shortcut {
        Some(accelerator) => hotkey::shown(accelerator),
        None => t("no shortcut", "kısayol yok").to_string(),
    };
    format!(
        "{}\t{right}",
        t("Translate text on screen", "Ekrandaki yazıyı çevir")
    )
}

/// The menu, in the current interface language (docs/site.md, Tray).
fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let capture = item(ID_CAPTURE, &capture_label(active_shortcut(app).as_deref()))?;
    let settings = item(ID_SETTINGS, t("Settings", "Ayarlar"))?;
    let line = PredefinedMenuItem::separator(app)?;
    let quit = item(ID_QUIT, t("Quit", "Çıkış"))?;
    Menu::with_items(app, &[&capture, &settings, &line, &quit])
}

/// The icon drawn for the size that the tray shows: 16 px at 100 %, 20 at
/// 125 %, 24 at 150 %, 32 at 200 %. The default window icon is always 32 px,
/// and Windows would scale it down to a blur.
fn tray_image() -> tauri::image::Image<'static> {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON};

    // SAFETY: reads one number, no pointers.
    match unsafe { GetSystemMetrics(SM_CXSMICON) } {
        ..=16 => tauri::include_image!("icons/tray/16.png"),
        17..=20 => tauri::include_image!("icons/tray/20.png"),
        21..=24 => tauri::include_image!("icons/tray/24.png"),
        25..=32 => tauri::include_image!("icons/tray/32.png"),
        33..=40 => tauri::include_image!("icons/tray/40.png"),
        _ => tauri::include_image!("icons/tray/48.png"),
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let menu = menu(app)?;

    TrayIconBuilder::with_id("main")
        .icon(tray_image())
        .menu(&menu)
        // Left-click captures; the menu is right-click only (FR-03).
        .show_menu_on_left_click(false)
        .tooltip(tooltip(active_shortcut(app).as_deref()))
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(on_tray_event)
        .build(app)?;

    Ok(())
}

/// The tooltip carries the current shortcut so the user can always recall it
/// without opening anything (F1).
fn tooltip(shortcut: Option<&str>) -> String {
    match shortcut {
        Some(accelerator) => format!("on-screen-translator: {}", hotkey::shown(accelerator)),
        None => t(
            "on-screen-translator: no shortcut",
            "on-screen-translator: kısayol yok",
        )
        .to_string(),
    }
}

/// Menu and tooltip anew, after another shortcut or interface language.
pub fn refresh(app: &AppHandle) {
    use tauri::tray::TrayIconId;
    // Not there yet while the program starts; `build` reads the same state.
    if let Some(tray) = app.tray_by_id(&TrayIconId::new("main")) {
        match menu(app) {
            Ok(menu) => {
                let _ = tray.set_menu(Some(menu));
            }
            Err(e) => warn!(error = %e, "tray_menu_rebuild_failed"),
        }
        let _ = tray.set_tooltip(Some(tooltip(active_shortcut(app).as_deref())));
    }
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        ID_CAPTURE => hotkey::trigger(app),
        ID_SETTINGS => {
            if let Err(e) = crate::pipeline::open_settings(app, None) {
                warn!(error = %e, "settings_window_failed");
            }
        }
        ID_QUIT => quit(app),
        other => warn!(id = other, "unknown tray menu item"),
    }
}

/// Quit from the tray or from Settings — one path for both.
pub fn quit(app: &AppHandle) {
    info!("quit_requested");
    // Cancel anything in flight and tear down every window first, so
    // quitting during a capture cannot leave an orphan process or a
    // full-screen window over the desktop (NFR-R5).
    if let (Some(sessions), Some(results)) = (
        app.try_state::<crate::session::SessionStore>(),
        app.try_state::<crate::session::ResultStore>(),
    ) {
        crate::pipeline::close_panel(app, &results);
        crate::pipeline::end_capture(app, &sessions, &results);
    }
    app.exit(0);
}

fn on_tray_event(tray: &tauri::tray::TrayIcon, event: TrayIconEvent) {
    // FR-03: left-click triggers a capture.
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        hotkey::trigger(tray.app_handle());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{with_lang, Lang};

    #[test]
    fn the_menu_recalls_the_shortcut_at_the_right() {
        assert_eq!(
            capture_label(Some("Alt+Shift+T")),
            "Translate text on screen\tAlt+Shift+T"
        );
        assert_eq!(tooltip(Some("Super+T")), "on-screen-translator: Win+T");
    }

    #[test]
    fn without_a_shortcut_menu_and_tip_say_so() {
        assert_eq!(capture_label(None), "Translate text on screen\tno shortcut");
        with_lang(Lang::Tr, || {
            assert_eq!(capture_label(None), "Ekrandaki yazıyı çevir\tkısayol yok");
            assert_eq!(tooltip(None), "on-screen-translator: kısayol yok");
        });
    }
}
