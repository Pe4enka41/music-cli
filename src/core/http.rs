//! Shared HTTP client configuration.

/// Builder type returned by [`ureq::Agent::config_builder`].
pub type AgentBuilder = ureq::config::ConfigBuilder<ureq::typestate::AgentScope>;

/// Selects the TLS backend for outbound HTTPS.
///
/// On Windows the platform stack (Schannel) with the system root store is used.
/// This keeps the TLS handshake identical to the one browsers send, which matters
/// on networks that fingerprint, desync or otherwise tamper with TLS handshakes.
#[cfg(windows)]
pub fn platform_tls(builder: AgentBuilder) -> AgentBuilder {
    builder.tls_config(
        ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::NativeTls)
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build(),
    )
}

/// Non-Windows builds keep ureq's default rustls backend.
#[cfg(not(windows))]
pub fn platform_tls(builder: AgentBuilder) -> AgentBuilder {
    builder
}
