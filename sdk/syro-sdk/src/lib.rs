//! Syro OS SDK - Application Development Framework
//!
//! This crate provides the core SDK for building Syro OS applications.
//! It includes:
//! - Application lifecycle management
//! - Window creation and management
//! - GUI toolkit integration
//! - System services integration
//! - Event handling
//! - Resource management

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod app;
pub mod lifecycle;

// Re-export for convenience
pub use app::{Application, ApplicationBuilder, WindowBuilder, WindowHandle};
pub use lifecycle::{Lifecycle, LifecycleState, LifecycleEvent};

// Re-export GUI toolkit
pub use syro_gui_toolkit::{
    Widget, WidgetId, Event, Color, Point, Size, Rect,
    Padding, Margin, Alignment, Font, Theme,
};

// Re-export service common
pub use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
};

/// SDK version
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// SDK initialization state
static SDK_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the SDK
pub fn init() -> Result<(), SdkError> {
    if SDK_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize core services
    syro_service_common::init();

    // Initialize GUI toolkit
    // TODO: Initialize GUI toolkit

    SDK_INITIALIZED.store(true, Ordering::Release);
    log::debug!("SDK initialized");
    Ok(())
}

/// Shutdown the SDK
pub fn shutdown() {
    if !SDK_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Shutdown GUI toolkit
    // TODO: Shutdown GUI toolkit

    // Shutdown core services
    syro_service_common::fini();

    SDK_INITIALIZED.store(false, Ordering::Release);
    log::debug!("SDK shutdown");
}

/// Check if the SDK is initialized
pub fn is_initialized() -> bool {
    SDK_INITIALIZED.load(Ordering::Acquire)
}

/// SDK error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdkError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// Permission denied
    PermissionDenied,
    /// Service not found
    ServiceNotFound,
    /// Invalid state
    InvalidState,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for SdkError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "SDK already initialized"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::ServiceNotFound => write!(f, "Service not found"),
            Self::InvalidState => write!(f, "Invalid state"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

/// SDK result type
pub type SdkResult<T> = core::result::Result<T, SdkError>;

/// Application information
#[derive(Debug, Clone)]
pub struct AppInfo {
    /// Application ID
    pub id: String,
    /// Application name
    pub name: String,
    /// Application version
    pub version: String,
    /// Application author
    pub author: String,
    /// Application description
    pub description: String,
    /// Application icon
    pub icon: String,
    /// Application category
    pub category: String,
}

/// Application manifest
#[derive(Debug, Clone)]
pub struct AppManifest {
    /// Application information
    pub info: AppInfo,
    /// Required permissions
    pub permissions: Vec<String>,
    /// Supported features
    pub features: Vec<String>,
    /// Dependencies
    pub dependencies: Vec<String>,
}

impl AppManifest {
    /// Create a new application manifest
    pub fn new(id: &str, name: &str, version: &str) -> Self {
        Self {
            info: AppInfo {
                id: id.to_string(),
                name: name.to_string(),
                version: version.to_string(),
                author: String::new(),
                description: String::new(),
                icon: String::new(),
                category: String::new(),
            },
            permissions: Vec::new(),
            features: Vec::new(),
            dependencies: Vec::new(),
        }
    }

    /// Set the author
    pub fn author(mut self, author: &str) -> Self {
        self.info.author = author.to_string();
        self
    }

    /// Set the description
    pub fn description(mut self, description: &str) -> Self {
        self.info.description = description.to_string();
        self
    }

    /// Set the icon
    pub fn icon(mut self, icon: &str) -> Self {
        self.info.icon = icon.to_string();
        self
    }

    /// Set the category
    pub fn category(mut self, category: &str) -> Self {
        self.info.category = category.to_string();
        self
    }

    /// Add a permission
    pub fn permission(mut self, permission: &str) -> Self {
        self.permissions.push(permission.to_string());
        self
    }

    /// Add a feature
    pub fn feature(mut self, feature: &str) -> Self {
        self.features.push(feature.to_string());
        self
    }

    /// Add a dependency
    pub fn dependency(mut self, dependency: &str) -> Self {
        self.dependencies.push(dependency.to_string());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sdk_init() {
        assert!(!is_initialized());

        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }

    #[test]
    fn test_app_manifest() {
        let manifest = AppManifest::new("test.app", "Test App", "1.0.0")
            .author("Test Author")
            .description("A test application")
            .icon("test.png")
            .category("Utility")
            .permission("network")
            .feature("gui");

        assert_eq!(manifest.info.id, "test.app");
        assert_eq!(manifest.info.name, "Test App");
        assert_eq!(manifest.info.version, "1.0.0");
        assert_eq!(manifest.info.author, "Test Author");
        assert_eq!(manifest.permissions.len(), 1);
        assert_eq!(manifest.features.len(), 1);
    }
}