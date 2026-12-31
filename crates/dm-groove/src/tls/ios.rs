//! The system's TLS, through the Security framework. See this crate's `Cargo.toml`.

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// The system's TLS with the system's root certificates.
pub(super) fn config() -> TlsConfig {
    TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build()
}
