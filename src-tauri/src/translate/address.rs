//! Which addresses a service may be given, and what counts as "the same one"
//! (ADR-0011).
//!
//! The address is parsed with the same URL parser the HTTP client uses, so
//! what is checked here is what gets contacted there.

use tauri::Url;

/// Why an address is not used. Nothing is ever sent instead of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressFault {
    /// Not a web address at all: no `http(s)://`, or no host.
    NotAnAddress,
    /// Plain HTTP to somewhere outside this computer and the local network.
    Unencrypted,
    /// `https://name:password@host`: a secret that would lie in the settings
    /// file (invariant 7), and a favourite way to disguise a host.
    HoldsLogin,
}

/// Check an address. The answer is its origin — scheme, host and port — which
/// is what a key belongs to.
pub fn check(raw: &str) -> Result<String, AddressFault> {
    let url = Url::parse(raw.trim()).map_err(|_| AddressFault::NotAnAddress)?;
    if !matches!(url.scheme(), "https" | "http") || !url.has_host() {
        return Err(AddressFault::NotAnAddress);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AddressFault::HoldsLogin);
    }
    if url.scheme() == "http" && !is_nearby(&url) {
        return Err(AddressFault::Unencrypted);
    }
    Ok(url.origin().ascii_serialization())
}

/// This computer, or a number address that no router passes on to the
/// internet. A name such as `http://nas` does not count: whoever runs the
/// network the laptop is in today decides where a name leads.
fn is_nearby(url: &Url) -> bool {
    // `Url::host` would need the `url` crate by name; the text form is enough.
    let Some(host) = url.host_str() else {
        return false;
    };
    if host == "localhost" {
        return true;
    }
    if let Ok(v4) = host.parse::<std::net::Ipv4Addr>() {
        return v4.is_loopback() || v4.is_private();
    }
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<std::net::Ipv6Addr>()
        // fc00::/7, the private range of IPv6.
        .is_ok_and(|v6| v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00)
}

/// Whether a request goes there directly. A proxy is the way to the internet;
/// what is meant for this computer or the local network must not pass it.
pub fn bypasses_proxy(url: &str) -> bool {
    Url::parse(url).is_ok_and(|url| is_nearby(&url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_addresses_and_the_own_network_are_usable() {
        for (raw, origin) in [
            ("https://api.openai.com/v1", "https://api.openai.com"),
            (
                "HTTPS://Example.invalid:8443/x",
                "https://example.invalid:8443",
            ),
            ("http://localhost:11434/v1", "http://localhost:11434"),
            ("http://localhost", "http://localhost"),
            ("http://127.0.0.1:5000", "http://127.0.0.1:5000"),
            ("http://[::1]:5000/", "http://[::1]:5000"),
            // A LibreTranslate server at home, without TLS: the normal case.
            ("http://192.168.1.10:5000", "http://192.168.1.10:5000"),
            ("http://10.0.0.7:5000", "http://10.0.0.7:5000"),
            ("http://172.16.3.4", "http://172.16.3.4"),
            ("http://[fd12:3456::1]:5000", "http://[fd12:3456::1]:5000"),
            ("  https://padded.invalid  ", "https://padded.invalid"),
        ] {
            assert_eq!(check(raw).as_deref(), Ok(origin), "{raw}");
        }
    }

    #[test]
    fn plain_http_never_leaves_the_own_network() {
        for raw in [
            "http://libretranslate.com",
            "http://8.8.8.8:5000",
            "http://172.32.0.1",
            "http://192.169.0.1",
            "http://169.254.169.254",
            "http://[2001:db8::1]",
            // Names, also those that look like home or like this computer.
            "http://nas:5000",
            "http://server.local",
            "http://localhost.evil.example",
            "http://192.168.1.10.evil.example",
        ] {
            assert_eq!(check(raw), Err(AddressFault::Unencrypted), "{raw}");
        }
    }

    #[test]
    fn a_login_in_the_address_is_refused_wherever_the_real_host_is() {
        for raw in [
            "http://localhost:x@evil.example",
            "https://me:secret@translate.invalid",
            "https://me@translate.invalid",
        ] {
            assert_eq!(check(raw), Err(AddressFault::HoldsLogin), "{raw}");
        }
    }

    #[test]
    fn what_is_no_web_address_is_named_as_such() {
        for raw in [
            "",
            "https://",
            "192.168.1.10:5000",
            "localhost:5000",
            "nas",
            "ftp://localhost",
            "file:///C:/x",
        ] {
            assert_eq!(check(raw), Err(AddressFault::NotAnAddress), "{raw}");
        }
    }

    #[test]
    fn scheme_host_and_port_make_the_origin() {
        let home = check("https://a.invalid/v1").unwrap();
        assert_eq!(check("https://a.invalid:443/v2/other").unwrap(), home);
        assert_ne!(check("https://a.invalid:8443/v1").unwrap(), home);
        assert_ne!(check("https://b.invalid/v1").unwrap(), home);
        assert_ne!(
            check("http://127.0.0.1").unwrap(),
            check("https://127.0.0.1").unwrap()
        );
    }
}
