//! Start with Windows: one value under the per-user `Run` key (FR-05, F2).
//!
//! Per-user rather than machine-wide, so it needs no elevation and an
//! uninstall by another user can't strand it. The registry is the source of
//! truth, not `settings.json`: the user, Task Manager's Startup tab, or a
//! cleanup tool can remove the entry at any time, so the UI always shows what
//! is actually there.

use std::ffi::c_void;

use windows::core::HSTRING;
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Must equal `productName` in tauri.conf.json: the NSIS uninstaller deletes
/// the `Run` value with that exact name, which is the only reason an uninstall
/// doesn't leave a startup entry pointing at a deleted exe. Tested below.
const VALUE_NAME: &str = "on-screen-translator";

/// Turn autostart on or off, then report what the registry actually says.
pub fn set(enabled: bool) -> Result<bool, String> {
    if enabled {
        write_value(VALUE_NAME, &command()?)?;
    } else {
        delete_value(VALUE_NAME)?;
    }
    Ok(is_enabled())
}

pub fn is_enabled() -> bool {
    read_value(VALUE_NAME).is_some()
}

/// F2: an entry pointing at an old install location is repaired to point at
/// this one, so moving or reinstalling the app doesn't silently break
/// autostart. Never *adds* an entry the user didn't ask for.
pub fn repair_if_stale() -> bool {
    let (Some(current), Ok(expected)) = (read_value(VALUE_NAME), command()) else {
        return false;
    };
    if current.eq_ignore_ascii_case(&expected) {
        return false;
    }
    write_value(VALUE_NAME, &expected).is_ok()
}

fn command() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    Ok(format!("\"{}\"", exe.display()))
}

/* ------------------------------------------------------------- win32 -- */

fn write_value(name: &str, data: &str) -> Result<(), String> {
    let wide: Vec<u16> = data.encode_utf16().chain(Some(0)).collect();
    // SAFETY: `wide` outlives the call; the size includes the terminator, as
    // REG_SZ requires.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(RUN_KEY),
            &HSTRING::from(name),
            REG_SZ.0,
            Some(wide.as_ptr() as *const c_void),
            (wide.len() * 2) as u32,
        )
    };
    status
        .ok()
        .map_err(|e| format!("RegSetKeyValueW {:#x}", e.code().0))
}

fn read_value(name: &str) -> Option<String> {
    let mut buffer = vec![0u16; 1024];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: `buffer` is `size` bytes and outlives the call.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(RUN_KEY),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr() as *mut c_void),
            Some(&mut size),
        )
    };
    if status.is_err() {
        return None;
    }
    let chars = (size as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buffer[..chars]))
}

fn delete_value(name: &str) -> Result<(), String> {
    // SAFETY: plain call with valid wide strings.
    let status = unsafe {
        RegDeleteKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(RUN_KEY),
            &HSTRING::from(name),
        )
    };
    if status.is_ok() || status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(format!("RegDeleteKeyValueW {:#x}", status.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests use their own value name so they can never touch a real
    /// install's autostart entry.
    fn scratch() -> String {
        format!("otr-test-{}", uuid::Uuid::new_v4())
    }

    #[test]
    fn a_value_round_trips_through_the_real_run_key() {
        let name = scratch();
        write_value(&name, r#""C:\Program Files\otr\otr.exe""#).unwrap();
        assert_eq!(
            read_value(&name).as_deref(),
            Some(r#""C:\Program Files\otr\otr.exe""#)
        );
        delete_value(&name).unwrap();
        assert_eq!(read_value(&name), None);
    }

    #[test]
    fn deleting_a_missing_value_is_not_an_error() {
        assert!(delete_value(&scratch()).is_ok());
    }

    #[test]
    fn the_command_quotes_the_path() {
        let cmd = command().unwrap();
        assert!(cmd.starts_with('"') && cmd.ends_with('"'));
    }

    #[test]
    fn the_run_value_is_named_after_the_product_so_uninstall_removes_it() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["productName"].as_str(), Some(VALUE_NAME));
    }
}
