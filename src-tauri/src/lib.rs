//! on-screen-translator core.
//!
//! Split per ADR-0001: everything expensive lives here (OS access, pixels,
//! network, secrets) and the webview only draws. See CLAUDE.md for the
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
use tracing::{error, info, warn};

use hotkey::HotkeyState;
use session::{ResultStore, SessionStore};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Held for the process lifetime; dropping it stops the log writer.
    let _log_guard = logging::init();
    install_panic_hook();

    let sessions = SessionStore::new();

    tauri::Builder::default()
        // FR-04: a second launch signals the first and exits, so there is
        // never a second tray icon or a second global hook. The running app
        // answers by opening Settings: someone double-clicking the shortcut
        // again is asking "is it running, and how do I use it?", and a launch
        // that visibly does nothing reads as broken.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            info!("second instance signalled; opening settings");
            if let Err(e) = windows_mgr::open_settings(app) {
                warn!(error = %e, "settings_window_failed");
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // Inert until Settings asks: no check at startup (ADR-0010).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(sessions.clone())
        .manage(ResultStore::new())
        .manage(HotkeyState::new())
        .manage(updater::PendingUpdate::default())
        .register_uri_scheme_protocol(protocol::SCHEME, move |ctx, request| {
            let sessions = ctx.app_handle().state::<SessionStore>();
            protocol::handle(&sessions, &request)
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::Destroyed => {
                windows_mgr::trim_if_idle(window.app_handle(), window.label());
            }
            // Minimizing Settings sends it to the tray, not the taskbar.
            tauri::WindowEvent::Resized(_) => {
                windows_mgr::settings_minimized_to_tray(window);
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            ipc::get_capture_frame,
            ipc::translate_region,
            ipc::recognize_region,
            ipc::retranslate,
            ipc::cancel_capture,
            ipc::close_overlay,
            ipc::close_panel,
            ipc::get_panel_result,
            ipc::get_settings,
            ipc::save_settings,
            ipc::set_hotkey,
            ipc::set_provider_key,
            ipc::has_provider_key,
            ipc::clear_provider_key,
            ipc::test_provider,
            ipc::check_update,
            ipc::install_update,
            ipc::set_autostart,
            ipc::list_ocr_languages,
            ipc::copy_to_clipboard,
            ipc::open_settings,
            ipc::open_external,
            ipc::get_app_info,
            ipc::quit_app,
        ])
        .setup(|app| {
            let handle = app.handle().clone();

            let loaded = settings::load();
            let first_run = loaded.outcome == settings::LoadOutcome::CreatedDefaults;
            let recovered = matches!(
                loaded.outcome,
                settings::LoadOutcome::RecoveredFromCorrupt(_)
            );
            app.manage(ipc::SettingsRecovered(recovered.into()));
            // Before anything with text is built: the tray menu, any window.
            let ui_language = i18n::apply(&loaded.settings.ui_language);
            match &loaded.outcome {
                settings::LoadOutcome::RecoveredFromCorrupt(reason) => {
                    // FR-61: start on defaults and say so, never crash and
                    // never silently reset.
                    warn!(reason, "settings file was unreadable; started on defaults");
                }
                settings::LoadOutcome::CreatedDefaults => {
                    info!(
                        target_language = %loaded.settings.target_language,
                        "no settings file; using defaults"
                    );
                }
                settings::LoadOutcome::Loaded => {}
            }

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

            // NFR-U1: a tray icon alone teaches nobody anything — on Windows
            // 11 it is hidden in the overflow by default. The first launch
            // opens Settings, which leads with how to use the app, and
            // writes the defaults so this happens exactly once.
            if first_run {
                if let Err(e) = loaded.settings.save() {
                    warn!(error = %e, "could not write default settings");
                }
            }
            // FR-61: a reset the user can't see is a silent reset. Settings
            // opens and says what happened; the log alone reaches nobody.
            if first_run || recovered {
                if let Err(e) = windows_mgr::open_settings(&handle) {
                    warn!(error = %e, "startup settings window failed");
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

/// A panic in a tray app is otherwise an invisible death: no window disappears,
/// nothing is reported, the hotkey just stops working (NFR-R6).
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown".into());
        error!(location, payload = %info, "panic");
        previous(info);
    }));
}
