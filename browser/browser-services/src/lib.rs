//! Syro OS Browser Services
//!
//! This crate provides shared browser services including:
//! - Download management (downloads.rs)
//! - Permission management (permissions.rs)
//! - PWA installation and management
//! - Isolated storage for PWAs
//! - Package integration

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod downloads;
pub mod permissions;

// PWA support
#[cfg(feature = "pwa")]
pub mod pwa;

// Re-exports
pub use downloads::{DownloadService, DownloadEntry, DownloadStatus, DownloadProgress};
pub use permissions::{PermissionService, Permission, PermissionStatus, PermissionType};

#[cfg(feature = "pwa")]
pub use pwa::{PwaService, PwaManifest, PwaInstallInfo, PwaStorage};

/// Browser services version
pub const BROWSER_SERVICES_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Browser services initialization state
static SERVICES_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Global download service
static DOWNLOAD_SERVICE: downloads::DownloadService = downloads::DownloadService::new();

/// Global permission service
static PERMISSION_SERVICE: permissions::PermissionService = permissions::PermissionService::new();

#[cfg(feature = "pwa")]
/// Global PWA service
static PWA_SERVICE: pwa::PwaService = pwa::PwaService::new();

/// Initialize browser services
pub fn init() {
    if SERVICES_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Initialize download service
    DOWNLOAD_SERVICE.init();

    // Initialize permission service
    PERMISSION_SERVICE.init();

    #[cfg(feature = "pwa")]
    {
        PWA_SERVICE.init();
    }

    SERVICES_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Browser services initialized");
}

/// Shutdown browser services
pub fn shutdown() {
    if !SERVICES_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    #[cfg(feature = "pwa")]
    {
        PWA_SERVICE.shutdown();
    }

    PERMISSION_SERVICE.shutdown();
    DOWNLOAD_SERVICE.shutdown();

    SERVICES_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Browser services shutdown");
}

/// Check if services are initialized
pub fn is_initialized() -> bool {
    SERVICES_INITIALIZED.load(Ordering::Acquire)
}

/// Get the download service
pub fn downloads() -> &'static downloads::DownloadService {
    &DOWNLOAD_SERVICE
}

/// Get the permission service
pub fn permissions() -> &'static permissions::PermissionService {
    &PERMISSION_SERVICE
}

#[cfg(feature = "pwa")]
/// Get the PWA service
pub fn pwa() -> &'static pwa::PwaService {
    &PWA_SERVICE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_shutdown() {
        assert!(!is_initialized());

        init();
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }
}