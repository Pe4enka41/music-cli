//! Shared HTTP client configuration.
//!
//! This fork targets Windows only. All outbound HTTPS goes through the platform
//! stack (Schannel) with the system root store: it keeps the TLS handshake
//! identical to the one browsers send, which matters on networks that
//! fingerprint, desync or otherwise tamper with TLS handshakes.

#[cfg(not(windows))]
compile_error!("This fork of music-cli targets Windows only.");

/// Builder type returned by [`ureq::Agent::config_builder`].
pub type AgentBuilder = ureq::config::ConfigBuilder<ureq::typestate::AgentScope>;

/// Selects the Windows TLS backend (Schannel + system roots) for outbound HTTPS.
pub fn platform_tls(builder: AgentBuilder) -> AgentBuilder {
    builder.tls_config(
        ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::NativeTls)
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build(),
    )
}
