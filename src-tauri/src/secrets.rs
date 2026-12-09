//! API keys, in Windows Credential Manager — and nowhere else (invariant 7).
//!
//! The ONLY module that reads or writes a key. Keys never reach the settings
//! file, the log, an error message, or the webview: the frontend can write a
//! key and ask whether one exists, and that is all (FR-62).
//!
//! One generic credential per provider, so switching provider and back does
//! not mean pasting a key again (ADR-0003).

use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_FLAGS,
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
};

use crate::translate::ProviderId;

const PREFIX: &str = "on-screen-translator";

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("{0} does not use an API key")]
    NotApplicable(&'static str),
    #[error("credential manager: {0}")]
    Os(String),
}

fn target(provider: ProviderId) -> String {
    format!("{PREFIX}:{}", provider.as_str())
}

pub fn set_key(provider: ProviderId, key: &str) -> Result<(), SecretError> {
    if !provider.accepts_key() {
        return Err(SecretError::NotApplicable(provider.display_name()));
    }
    write(&target(provider), key.trim())
}

pub fn get_key(provider: ProviderId) -> Option<String> {
    if !provider.accepts_key() {
        return None;
    }
    read(&target(provider))
}

pub fn has_key(provider: ProviderId) -> bool {
    get_key(provider).is_some_and(|k| !k.is_empty())
}

pub fn clear_key(provider: ProviderId) -> Result<(), SecretError> {
    delete(&target(provider))
}

/* ------------------------------------------------------------- win32 -- */

fn write(target: &str, secret: &str) -> Result<(), SecretError> {
    let mut target_w: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    let mut user_w: Vec<u16> = PREFIX.encode_utf16().chain(Some(0)).collect();
    // Stored as UTF-8 bytes. Nothing but this module ever reads it back.
    let mut blob = secret.as_bytes().to_vec();

    let credential = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_w.as_mut_ptr()),
        Comment: PWSTR::null(),
        LastWritten: FILETIME::default(),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        // Per-user, survives reboots, does not roam to other machines.
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        AttributeCount: 0,
        Attributes: std::ptr::null_mut(),
        TargetAlias: PWSTR::null(),
        UserName: PWSTR(user_w.as_mut_ptr()),
    };

    // SAFETY: every pointer in `credential` borrows a buffer that outlives
    // the call; CredWriteW copies what it needs.
    let result = unsafe { CredWriteW(&credential, 0) };
    // Best effort: don't leave the key lying in this heap allocation.
    blob.iter_mut().for_each(|b| *b = 0);
    result.map_err(|e| SecretError::Os(format!("CredWriteW {:#x}", e.code().0)))
}

fn read(target: &str) -> Option<String> {
    let target_w = HSTRING::from(target);
    let mut credential: *mut CREDENTIALW = std::ptr::null_mut();

    // SAFETY: on success `credential` points to a block owned by the OS that
    // must be released with CredFree, which happens below on every path.
    unsafe {
        CredReadW(
            PCWSTR(target_w.as_ptr()),
            CRED_TYPE_GENERIC,
            None,
            &mut credential,
        )
        .ok()?;
        let value = {
            let c = &*credential;
            let bytes = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize);
            String::from_utf8(bytes.to_vec()).ok()
        };
        CredFree(credential as *const _);
        value
    }
}

fn delete(target: &str) -> Result<(), SecretError> {
    let target_w = HSTRING::from(target);
    // SAFETY: plain call with a valid, NUL-terminated wide string.
    match unsafe { CredDeleteW(PCWSTR(target_w.as_ptr()), CRED_TYPE_GENERIC, None) } {
        Ok(()) => Ok(()),
        // Deleting what isn't there is success: the end state is the same.
        Err(e) if e.code() == windows::Win32::Foundation::ERROR_NOT_FOUND.to_hresult() => Ok(()),
        Err(e) => Err(SecretError::Os(format!("CredDeleteW {:#x}", e.code().0))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A target no real install will ever use, unique per run.
    fn scratch_target() -> String {
        format!("{PREFIX}-test:{}", uuid::Uuid::new_v4())
    }

    #[test]
    fn a_key_round_trips_through_the_real_credential_manager() {
        let target = scratch_target();
        write(&target, "dk-test-ğüş-123:fx").unwrap();
        assert_eq!(read(&target).as_deref(), Some("dk-test-ğüş-123:fx"));

        write(&target, "replaced").unwrap();
        assert_eq!(read(&target).as_deref(), Some("replaced"));

        delete(&target).unwrap();
        assert_eq!(read(&target), None);
    }

    #[test]
    fn deleting_a_missing_key_is_not_an_error() {
        assert!(delete(&scratch_target()).is_ok());
    }

    #[test]
    fn the_keyless_provider_refuses_a_key() {
        assert!(matches!(
            set_key(ProviderId::MyMemory, "x"),
            Err(SecretError::NotApplicable(_))
        ));
        assert_eq!(get_key(ProviderId::MyMemory), None);
    }

    #[test]
    fn targets_are_namespaced_per_provider() {
        assert_eq!(target(ProviderId::DeepL), "on-screen-translator:deepl");
        assert_ne!(target(ProviderId::DeepL), target(ProviderId::Google));
    }
}
