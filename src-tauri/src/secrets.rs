//! API keys, in Windows Credential Manager — and nowhere else (invariant 7).
//!
//! The ONLY module that reads or writes a key. Keys never reach the settings
//! file, the log, an error message, or the webview: the frontend can write a
//! key and ask whether one exists, and that is all (FR-62).
//!
//! One generic credential per provider, so switching provider and back does
//! not mean pasting a key again (ADR-0003).
//!
//! Two services have an address the person can change. Their key remembers the
//! address it was entered for, in the credential's comment, and is used for no
//! other (ADR-0011). The comparison is made in `translate::build_provider`.

use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_FLAGS,
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
};

use crate::settings::Settings;
use crate::translate::{self, ProviderId};

const PREFIX: &str = "on-screen-translator";

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("{0} does not use an API key")]
    NotApplicable(&'static str),
    #[error("credential manager: {0}")]
    Os(String),
}

/// A key and the address it belongs to. No `Debug`: it must not be printable.
#[derive(Clone)]
pub struct StoredKey {
    pub value: String,
    /// Scheme, host and port, as `translate::address::check` gives them.
    /// `None` for services with a fixed address, and for keys saved by 1.0.2
    /// or older until `bind_old_keys` has seen them.
    pub address: Option<String>,
}

fn target(provider: ProviderId) -> String {
    format!("{PREFIX}:{}", provider.as_str())
}

/// `address` is what `translate::key_address` says for the current settings.
pub fn set_key(provider: ProviderId, key: &str, address: Option<&str>) -> Result<(), SecretError> {
    if !provider.accepts_key() {
        return Err(SecretError::NotApplicable(provider.display_name()));
    }
    write(&target(provider), key.trim(), address)
}

pub fn get_key(provider: ProviderId) -> Option<StoredKey> {
    if !provider.accepts_key() {
        return None;
    }
    read(&target(provider))
        .filter(|k| !k.value.is_empty())
        .map(known_address_only)
}

/// Keys saved by 1.0.2 or older name no address. They belong to the one that
/// is set at the first start of a newer version, which is where the old
/// version sent them, so they go on working. Later changes of the address
/// leave them behind like any other key.
///
/// Without a usable address at that start, or without settings that could be
/// read, it is noted that nobody knows. Otherwise a later start would give the
/// key to whatever address is set by then.
pub fn bind_old_keys(settings: Option<&Settings>) {
    for provider in [ProviderId::LibreTranslate, ProviderId::Llm] {
        let address = settings
            .and_then(|settings| translate::key_address(settings, provider).ok().flatten())
            .unwrap_or_else(|| UNKNOWN_ADDRESS.into());
        if let Err(e) = bind_if_unbound(&target(provider), &address) {
            tracing::warn!(provider = provider.as_str(), error = %e, "old_key_not_bound");
        }
    }
}

/// Stands where the address would be. No address looks like this.
const UNKNOWN_ADDRESS: &str = "unknown";

fn known_address_only(key: StoredKey) -> StoredKey {
    StoredKey {
        address: key.address.filter(|a| a != UNKNOWN_ADDRESS),
        ..key
    }
}

fn bind_if_unbound(target: &str, address: &str) -> Result<(), SecretError> {
    match read(target) {
        Some(key) if key.address.is_none() => write(target, &key.value, Some(address)),
        _ => Ok(()),
    }
}

pub fn clear_key(provider: ProviderId) -> Result<(), SecretError> {
    delete(&target(provider))
}

/* ------------------------------------------------------------- win32 -- */

fn write(target: &str, secret: &str, address: Option<&str>) -> Result<(), SecretError> {
    let mut target_w: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    let mut user_w: Vec<u16> = PREFIX.encode_utf16().chain(Some(0)).collect();
    let mut comment_w: Option<Vec<u16>> =
        address.map(|a| a.encode_utf16().chain(Some(0)).collect());
    // Stored as UTF-8 bytes. Nothing but this module ever reads it back.
    let mut blob = secret.as_bytes().to_vec();

    let credential = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_w.as_mut_ptr()),
        Comment: comment_w
            .as_mut()
            .map_or(PWSTR::null(), |c| PWSTR(c.as_mut_ptr())),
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

fn read(target: &str) -> Option<StoredKey> {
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
            // An entry without contents may carry a null pointer, and a slice
            // must never be made from one.
            let bytes = if c.CredentialBlob.is_null() {
                &[]
            } else {
                std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize)
            };
            let address = (!c.Comment.is_null())
                .then(|| c.Comment.to_string().ok())
                .flatten()
                .filter(|a| !a.is_empty());
            String::from_utf8(bytes.to_vec())
                .ok()
                .map(|value| StoredKey { value, address })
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
    use std::sync::{Mutex, MutexGuard, PoisonError};

    /// An entry no real install will ever use, unique per run, and gone at the
    /// end even if the test fails half-way. One test at a time: when several
    /// write at once, Windows now and then keeps an entry that was deleted.
    struct Scratch(String, #[allow(dead_code)] MutexGuard<'static, ()>);

    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    impl Scratch {
        fn new() -> Self {
            Self(
                format!("{PREFIX}-test:{}", uuid::Uuid::new_v4()),
                ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner),
            )
        }

        fn value(&self) -> Option<String> {
            read(&self.0).map(|k| k.value)
        }

        fn address(&self) -> Option<String> {
            read(&self.0).and_then(|k| k.address)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = delete(&self.0);
        }
    }

    #[test]
    fn a_key_round_trips_through_the_real_credential_manager() {
        let entry = Scratch::new();
        write(&entry.0, "dk-test-ğüş-123:fx", None).unwrap();
        assert_eq!(entry.value().as_deref(), Some("dk-test-ğüş-123:fx"));
        assert_eq!(entry.address(), None);

        write(&entry.0, "replaced", Some("https://a.invalid")).unwrap();
        assert_eq!(entry.value().as_deref(), Some("replaced"));
        assert_eq!(entry.address().as_deref(), Some("https://a.invalid"));

        delete(&entry.0).unwrap();
        assert_eq!(entry.value(), None);
    }

    #[test]
    fn an_old_key_is_bound_once_and_stays_with_its_address() {
        let entry = Scratch::new();
        // As 1.0.2 wrote it: no comment.
        write(&entry.0, "old-key", None).unwrap();

        bind_if_unbound(&entry.0, "https://first.invalid").unwrap();
        assert_eq!(entry.value().as_deref(), Some("old-key"));
        assert_eq!(entry.address().as_deref(), Some("https://first.invalid"));

        // Every later start, with another address set: nothing moves.
        bind_if_unbound(&entry.0, "https://second.invalid").unwrap();
        assert_eq!(entry.address().as_deref(), Some("https://first.invalid"));
    }

    #[test]
    fn an_old_key_without_an_address_is_never_bound_later() {
        let entry = Scratch::new();
        write(&entry.0, "old-key", None).unwrap();
        bind_if_unbound(&entry.0, UNKNOWN_ADDRESS).unwrap();
        bind_if_unbound(&entry.0, "https://later.invalid").unwrap();

        // It belongs to nobody, and says so like a key that was never bound.
        let key = known_address_only(read(&entry.0).unwrap());
        assert_eq!(key.value, "old-key");
        assert_eq!(key.address, None);
    }

    #[test]
    fn binding_makes_no_entry_where_there_was_none() {
        let entry = Scratch::new();
        bind_if_unbound(&entry.0, "https://first.invalid").unwrap();
        assert!(read(&entry.0).is_none());
    }

    #[test]
    fn an_entry_without_contents_is_read_without_harm() {
        let entry = Scratch::new();
        write(&entry.0, "", None).unwrap();
        assert!(entry.value().unwrap_or_default().is_empty());
    }

    #[test]
    fn deleting_a_missing_key_is_not_an_error() {
        assert!(delete(&Scratch::new().0).is_ok());
    }

    #[test]
    fn the_keyless_provider_refuses_a_key() {
        assert!(matches!(
            set_key(ProviderId::MyMemory, "x", None),
            Err(SecretError::NotApplicable(_))
        ));
        assert!(get_key(ProviderId::MyMemory).is_none());
    }

    #[test]
    fn targets_are_namespaced_per_provider() {
        assert_eq!(target(ProviderId::DeepL), "on-screen-translator:deepl");
        assert_ne!(target(ProviderId::DeepL), target(ProviderId::Google));
    }
}
