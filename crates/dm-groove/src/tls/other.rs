//! rustls with the bundled Mozilla root certificates, which are ureq's defaults.

use ureq::tls::TlsConfig;

/// ureq's default TLS settings.
pub(super) fn config() -> TlsConfig {
    TlsConfig::default()
}
