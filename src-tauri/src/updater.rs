//! Updates, on request only (ADR-0010).
//!
//! Nothing here runs by itself: no check at startup, no timer (invariants 2
//! and 6). The user presses "Check for updates" in Settings; that is one
//! request to GitHub Releases for `latest.json`. If they then press "Update",
//! the installer is downloaded, its minisign signature checked against the
//! public key built into this binary, and run in passive mode — it closes the
//! app, installs over it and starts it again.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use tracing::{info, warn};

use crate::error::{AppError, ErrorCode};
use crate::i18n::t;

/// What a check found. `version` is set only when it is newer than ours.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "types.gen.ts"))]
pub struct UpdateCheck {
    pub current: String,
    #[cfg_attr(test, ts(optional))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// The update found by the last check, kept so "Update" installs exactly
/// what the user was shown.
#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<Update>>);

impl PendingUpdate {
    /// A panic elsewhere must not make updating impossible: a poisoned lock
    /// still holds a usable value.
    fn slot(&self) -> std::sync::MutexGuard<'_, Option<Update>> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }
}

pub async fn check(app: &AppHandle) -> Result<UpdateCheck, AppError> {
    let current = app.package_info().version.to_string();
    let found = app
        .updater()
        .map_err(|e| not_checked(format!("updater: {e}")))?
        .check()
        .await
        .map_err(|e| {
            warn!(error = %e, "update_check_failed");
            not_checked(format!("check: {e}"))
        })?;

    info!(
        current = %current,
        available = ?found.as_ref().map(|u| u.version.clone()),
        "update_checked"
    );
    let version = found.as_ref().map(|u| u.version.clone());
    *app.state::<PendingUpdate>().slot() = found;
    Ok(UpdateCheck { current, version })
}

pub async fn install(app: &AppHandle) -> Result<(), AppError> {
    let update = app
        .state::<PendingUpdate>()
        .slot()
        .take()
        .ok_or_else(|| AppError::internal("install_update without a pending update"))?;

    info!(version = %update.version, "update_installing");
    // On Windows this does not return on success: the installer starts and
    // the process exits so it can replace the exe.
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| {
            warn!(error = %e, "update_failed");
            match e {
                tauri_plugin_updater::Error::Minisign(_)
                | tauri_plugin_updater::Error::SignatureUtf8(_) => {
                    not_genuine(format!("install: {e}"))
                }
                _ => not_downloaded(format!("install: {e}")),
            }
        })
}

const RELEASES_URL: &str = "https://github.com/erenisci/on-screen-translator/releases/latest";

/// Every failure leads to the releases page: updating by hand always works.
fn update_error(message: &str, action: &str, detail: String) -> AppError {
    AppError::new(ErrorCode::UpdateFailed, message)
        .with_action(action)
        .with_action_url(RELEASES_URL)
        .with_detail(detail)
}

/// The download doesn't carry our signature: corrupted, or not ours. It is
/// never run.
fn not_genuine(detail: String) -> AppError {
    update_error(
        t(
            "The update may be damaged or fake. It was not installed.",
            "Güncelleme bozuk ya da sahte olabilir. Kurulmadı.",
        ),
        t(
            "Get the new version from GitHub yourself.",
            "Yeni sürümü GitHub'dan kendiniz indirin.",
        ),
        detail,
    )
}

fn not_checked(detail: String) -> AppError {
    update_error(
        t("GitHub did not answer.", "GitHub yanıt vermedi."),
        t(
            "Check your internet connection, then try again.",
            "İnternet bağlantınızı kontrol edip yeniden deneyin.",
        ),
        detail,
    )
}

fn not_downloaded(detail: String) -> AppError {
    update_error(
        t(
            "The update did not download. This version keeps working.",
            "Güncelleme indirilemedi. Bu sürüm çalışmaya devam ediyor.",
        ),
        t(
            "Try again, or download it from GitHub.",
            "Yeniden deneyin ya da GitHub'dan indirin.",
        ),
        detail,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_update_points_somewhere_settings_may_open() {
        for error in [
            not_checked("check: offline".into()),
            not_downloaded("install: offline".into()),
            not_genuine("bad sig".into()),
        ] {
            assert_eq!(error.code, ErrorCode::UpdateFailed);
            let url = error.action_url.expect("a way out");
            assert!(crate::ipc::is_allowed_external(&url), "{url}");
        }
    }

    #[test]
    fn the_shipped_configuration_keeps_its_locks() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let updater = &config["plugins"]["updater"];
        // An old installer must not pass as a new version.
        assert_eq!(updater["requireSignedVersion"], true);
        for key in updater.as_object().unwrap().keys() {
            assert!(!key.starts_with("dangerous"), "{key} is for local trials");
        }
        let csp = config["app"]["security"]["csp"].as_str().unwrap();
        for rule in [
            "default-src 'self'",
            "script-src 'self';",
            "base-uri 'none'",
            "form-action 'none'",
            "frame-ancestors 'none'",
        ] {
            assert!(csp.contains(rule), "{rule}");
        }
    }
}
