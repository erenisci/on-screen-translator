//! on-screen-translator core.
//!
//! Split per ADR-0001: everything expensive lives here (OS access, pixels,
//! network, secrets) and the webview only draws. See docs/architecture.md for the
//! invariants this crate must not break.

pub mod autostart;
pub mod capture;
pub mod desktop;
pub mod error;
pub mod hotkey;
pub mod i18n;
pub mod ipc;
pub mod logging;
pub mod ocr;
pub mod pipeline;
pub mod preferences;
pub mod preprocess;
pub mod protocol;
pub mod secrets;
pub mod session;
pub mod settings;
pub mod translate;
pub mod tray;
pub mod updater;
pub mod windows_mgr;

use tauri::Manager;
use tracing::{info, warn};

use hotkey::HotkeyState;
use session::{LastRegion, ResultStore, SessionStore};
use settings::LoadOutcome;
use windows_mgr::SettingsPlace;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Held for the process lifetime; dropping it stops the log writer.
    let _log_guard = logging::init();
    logging::install_panic_hook();

    let sessions = SessionStore::new();

    tauri::Builder::default()
        // FR-04: a second launch signals the first and exits, so there is
        // never a second tray icon or a second global hook. The running app
        // answers by opening Settings: someone double-clicking the shortcut
        // again is asking "is it running, and how do I use it?", and a launch
        // that visibly does nothing reads as broken.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if autostart::started_by_windows(argv) {
                return;
            }
            info!("second instance signalled; opening settings");
            if let Err(e) = pipeline::open_settings(app, None) {
                warn!(error = %e, "settings_window_failed");
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // Inert until Settings asks: no check at startup (ADR-0010).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(sessions.clone())
        .manage(ResultStore::new())
        .manage(LastRegion::default())
        .manage(windows_mgr::CurrentPlace::default())
        .manage(HotkeyState::new())
        .manage(updater::PendingUpdate::default())
        .register_uri_scheme_protocol(protocol::SCHEME, move |ctx, request| {
            let sessions = ctx.app_handle().state::<SessionStore>();
            protocol::handle(&sessions, &request)
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::Destroyed => {
                if window.label() == windows_mgr::PANEL {
                    pipeline::panel_closed(window.app_handle());
                }
                windows_mgr::trim_if_idle(window.app_handle(), window.label());
            }
            // Minimizing Settings sends it to the tray, not the taskbar.
            tauri::WindowEvent::Resized(_) => {
                windows_mgr::settings_minimized_to_tray(window);
            }
            // The setting changed, or Windows did while it is followed.
            tauri::WindowEvent::ThemeChanged(theme) => {
                windows_mgr::settings_theme_changed(window, *theme);
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            ipc::get_capture_frame,
            ipc::translate_region,
            ipc::retranslate,
            ipc::cancel_capture,
            ipc::close_overlay,
            ipc::close_panel,
            ipc::get_panel_content,
            ipc::show_panel,
            ipc::get_settings,
            ipc::update_settings,
            ipc::set_hotkey,
            ipc::set_provider_key,
            ipc::get_provider_status,
            ipc::clear_provider_key,
            ipc::test_provider,
            ipc::check_update,
            ipc::install_update,
            ipc::set_autostart,
            ipc::list_ocr_languages,
            ipc::copy_to_clipboard,
            ipc::open_settings,
            ipc::close_settings,
            ipc::get_settings_place,
            ipc::open_log_folder,
            ipc::open_external,
            ipc::get_app_info,
            ipc::quit_app,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            let loaded = settings::load();
            let recovered = matches!(loaded.outcome, LoadOutcome::RecoveredFromCorrupt(_));
            app.manage(preferences::SettingsRecovered(recovered.into()));
            // Before anything with text is built: the tray menu, any window.
            let ui_language = i18n::apply(&loaded.settings.ui_language);
            match &loaded.outcome {
                LoadOutcome::RecoveredFromCorrupt(reason) => {
                    // FR-61: start on defaults and say so, never crash and
                    // never silently reset.
                    warn!(reason, "settings file was unreadable; started on defaults");
                }
                LoadOutcome::Locked(reason) => {
                    warn!(
                        reason,
                        "settings file cannot be opened; using defaults for now"
                    );
                }
                LoadOutcome::CreatedDefaults => {
                    info!(
                        target_language = %loaded.settings.target_language,
                        "no settings file; using defaults"
                    );
                }
                LoadOutcome::Loaded => {}
            }
            // Before the shortcut works: the first capture needs the key.
            secrets::bind_old_keys(
                (loaded.outcome == LoadOutcome::Loaded).then_some(&loaded.settings),
            );

            // FR-12: if this fails we start anyway, in a degraded state with a
            // visible reason, rather than refusing to run.
            let result = hotkey::register(&handle, &loaded.settings.hotkey);
            if !result.ok {
                warn!(
                    requested = %loaded.settings.hotkey,
                    message = ?result.message,
                    "starting without a global hotkey"
                );
            }

            tray::build(&handle)?;

            // F2: an autostart entry left by an older install location is
            // re-pointed here. Never adds one the user didn't ask for.
            if autostart::repair_if_stale() {
                info!("autostart entry repaired to the current executable");
            }

            // Writes the defaults, so that the first start happens once.
            if loaded.outcome == LoadOutcome::CreatedDefaults {
                if let Err(e) = settings::update(|_| Ok(())) {
                    warn!(error = %e, "could not write default settings");
                }
            }
            let by_windows = autostart::started_by_windows(std::env::args());
            if let Some(place) = window_at_start(&loaded.outcome, result.ok, by_windows) {
                match windows_mgr::open_settings(&handle, Some(place)) {
                    // It says that the file was broken and shows the defaults.
                    Ok(_) if recovered => settings::accept_defaults(),
                    Ok(_) => {}
                    Err(e) => warn!(error = %e, "startup settings window failed"),
                }
            }

            info!(
                version = %handle.package_info().version,
                hotkey_ok = result.ok,
                ui_language = ui_language.code(),
                // A DPI-unaware process draws blurry and captures part of a
                // scaled screen; this makes such a report diagnosable.
                dpi_awareness = capture::dpi::current_awareness(),
                "started"
            );
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build the application")
        .run(|_app, event| {
            if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
                // `code` distinguishes the two ways an exit is requested:
                //   None     - the last window closed. For a tray app that is
                //              normal life, not a reason to die (FR-01).
                //   Some(..) - someone called app.exit(), i.e. the user chose
                //              Quit. Preventing that leaves a tray icon the
                //              user cannot get rid of, which NFR-R5 forbids.
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}

/// Which place of Settings a start opens, if any (docs/site.md, First start).
///
/// A tray icon alone teaches nobody anything: Windows 11 hides it. So the
/// first start shows the first view (NFR-U1), and every later one by hand
/// shows that something happened. Windows starts us silently — unless there
/// is something the person has to know: the settings were reset (FR-61), or no
/// shortcut works (FR-12).
fn window_at_start(
    outcome: &LoadOutcome,
    shortcut_works: bool,
    by_windows: bool,
) -> Option<SettingsPlace> {
    match outcome {
        LoadOutcome::CreatedDefaults => Some(SettingsPlace::Start),
        LoadOutcome::RecoveredFromCorrupt(_) => Some(SettingsPlace::General),
        _ if !shortcut_works || !by_windows => Some(SettingsPlace::General),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_start_shows_the_first_view() {
        for (shortcut, by_windows) in [(true, false), (false, false), (true, true)] {
            assert_eq!(
                window_at_start(&LoadOutcome::CreatedDefaults, shortcut, by_windows),
                Some(SettingsPlace::Start)
            );
        }
    }

    #[test]
    fn a_start_by_hand_is_visible_and_one_by_windows_silent() {
        let general = Some(SettingsPlace::General);
        assert_eq!(window_at_start(&LoadOutcome::Loaded, true, false), general);
        assert_eq!(window_at_start(&LoadOutcome::Loaded, true, true), None);
    }

    #[test]
    fn what_the_person_has_to_know_is_shown_whatever_the_start_was() {
        let general = Some(SettingsPlace::General);
        assert_eq!(window_at_start(&LoadOutcome::Loaded, false, true), general);
        let broken = LoadOutcome::RecoveredFromCorrupt("x".into());
        assert_eq!(window_at_start(&broken, true, true), general);
    }
}
