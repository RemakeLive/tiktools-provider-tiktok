//! Platform preset, TLS provider selection and device runtime defaults.
use crate::NativeTikTokConfig;
use std::{path::PathBuf, time::Duration};

pub(in super::super) const DEFAULT_BUNDLE_URL: &str = "https://sf16-website-login.neutral.ttwstatic.com/obj/tiktok_web_login_static/webmssdk/1.0.0.388/webmssdk.js";

impl Default for NativeTikTokConfig {
    fn default() -> Self {
        Self {
            bundle_path: std::env::var_os("TIKTOOLS_TIKTOK_SIGNING_BUNDLE").map(PathBuf::from),
            bundle_cache_path: std::env::var_os("TIKTOOLS_TIKTOK_BUNDLE_CACHE").map(PathBuf::from),
            bundle_url: std::env::var("TIKTOOLS_TIKTOK_BUNDLE_URL")
                .unwrap_or_else(|_| DEFAULT_BUNDLE_URL.to_owned()),
            reconnect: ttl_live_ws::ReconnectPolicy {
                max_attempts: 5,
                initial_backoff: Duration::from_secs(2),
                max_backoff: Duration::from_secs(30),
            },
        }
    }
}

pub(in super::super) fn ensure_tls_provider() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        // Concurrent clients may race to install the same process-wide provider.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    }
}

pub(in super::super) fn default_preset() -> ttl_sign_core::Preset {
    #[cfg(target_os = "windows")]
    let device = ttl_sign_core::DevicePreset::chrome_windows();
    #[cfg(target_os = "macos")]
    let device = ttl_sign_core::DevicePreset::chrome_macos();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let device = ttl_sign_core::DevicePreset::chrome_linux();
    ttl_sign_core::Preset::new(
        device,
        ttl_sign_core::LocationPreset::us_east(),
        ttl_sign_core::ScreenPreset::FHD,
    )
}

#[test]
fn repeated_client_setup_preserves_the_installed_provider() {
    ensure_tls_provider();
    let installed = rustls::crypto::CryptoProvider::get_default().expect("TLS provider");
    ensure_tls_provider();
    let current = rustls::crypto::CryptoProvider::get_default().expect("TLS provider");
    assert!(std::sync::Arc::ptr_eq(installed, current));
}
