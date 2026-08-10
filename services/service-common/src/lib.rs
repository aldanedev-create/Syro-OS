//! Syro OS Service Common Library
//!
//! This crate provides common types and utilities for system services
//! including:
//! - Service lifecycle management
//! - Health checking
//! - Service discovery
//! - IPC communication
//! - Configuration management

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;


use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

// Module exports
pub mod health;
pub mod service;

// Re-export for convenience
pub use health::{HealthStatus, HealthCheck, HealthError};
pub use service::{Service, ServiceId, ServiceType, ServiceStatus, ServiceManager};

/// Service common version
pub const SERVICE_COMMON_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Service common initialization state
static SERVICE_COMMON_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the service common library
pub fn init() {
    if SERVICE_COMMON_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Initialize modules
    health::init();
    service::init();

    SERVICE_COMMON_INITIALIZED.store(true, Ordering::Release);

    log::debug!("Service common library initialized");
}

/// Finalize the service common library
pub fn fini() {
    if !SERVICE_COMMON_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Finalize modules
    service::fini();
    health::fini();

    SERVICE_COMMON_INITIALIZED.store(false, Ordering::Release);

    log::debug!("Service common library finalized");
}

/// Check if the service common library is initialized
pub fn is_initialized() -> bool {
    SERVICE_COMMON_INITIALIZED.load(Ordering::Acquire)
}

/// Service error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    /// Service not found
    NotFound,
    /// Service already exists
    AlreadyExists,
    /// Service not running
    NotRunning,
    /// Service already running
    AlreadyRunning,
    /// Service failed to start
    StartFailed,
    /// Service failed to stop
    StopFailed,
    /// Service timeout
    Timeout,
    /// Service dependency is unhealthy
    DependencyUnhealthy,
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// Permission denied
    PermissionDenied,
    /// Internal error
    InternalError,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotFound => write!(f, "Service not found"),
            Self::AlreadyExists => write!(f, "Service already exists"),
            Self::NotRunning => write!(f, "Service not running"),
            Self::AlreadyRunning => write!(f, "Service already running"),
            Self::StartFailed => write!(f, "Service failed to start"),
            Self::StopFailed => write!(f, "Service failed to stop"),
            Self::Timeout => write!(f, "Service timeout"),
            Self::DependencyUnhealthy => write!(f, "Service dependency unhealthy"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::InternalError => write!(f, "Internal error"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

/// Service result type
pub type ServiceResult<T> = core::result::Result<T, ServiceError>;

/// Convert ServiceError to i32 (for errno)
impl From<ServiceError> for i32 {
    fn from(err: ServiceError) -> Self {
        match err {
            ServiceError::NotFound => 2,       // ENOENT
            ServiceError::AlreadyExists => 17,  // EEXIST
            ServiceError::NotRunning => 22,     // EINVAL
            ServiceError::AlreadyRunning => 22, // EINVAL
            ServiceError::StartFailed => 5,     // EIO
            ServiceError::StopFailed => 5,      // EIO
            ServiceError::Timeout => 110,       // ETIMEDOUT
            ServiceError::DependencyUnhealthy => 5, // EIO
            ServiceError::InvalidArgument => 22, // EINVAL
            ServiceError::OutOfMemory => 12,     // ENOMEM
            ServiceError::PermissionDenied => 13, // EACCES
            ServiceError::InternalError => 5,    // EIO
            ServiceError::NotImplemented => 38,  // ENOSYS
        }
    }
}

/// Convert i32 (errno) to ServiceError
impl From<i32> for ServiceError {
    fn from(err: i32) -> Self {
        match err {
            2 => Self::NotFound,
            17 => Self::AlreadyExists,
            22 => Self::InvalidArgument,
            12 => Self::OutOfMemory,
            13 => Self::PermissionDenied,
            110 => Self::Timeout,
            38 => Self::NotImplemented,
            _ => Self::InternalError,
        }
    }
}

/// Service configuration
#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Service name
    pub name: String,
    /// Service version
    pub version: String,
    /// Service description
    pub description: String,
    /// Service type
    pub service_type: ServiceType,
    /// Whether the service is enabled
    pub enabled: bool,
    /// Whether the service is required (critical)
    pub required: bool,
    /// Dependencies (service IDs)
    pub dependencies: Vec<String>,
    /// Startup timeout in milliseconds
    pub startup_timeout: u64,
    /// Shutdown timeout in milliseconds
    pub shutdown_timeout: u64,
    /// Health check interval in milliseconds
    pub health_interval: u64,
    /// Maximum retry attempts on failure
    pub max_retries: u32,
    /// Retry delay in milliseconds
    pub retry_delay: u64,
}

impl ServiceConfig {
    /// Create a new service configuration
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            version: "0.1.0".to_string(),
            description: String::new(),
            service_type: ServiceType::User,
            enabled: true,
            required: false,
            dependencies: Vec::new(),
            startup_timeout: 10000,
            shutdown_timeout: 5000,
            health_interval: 30000,
            max_retries: 3,
            retry_delay: 1000,
        }
    }

    /// Set the version
    pub fn version(mut self, version: &str) -> Self {
        self.version = version.to_string();
        self
    }

    /// Set the description
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Set the service type
    pub fn service_type(mut self, service_type: ServiceType) -> Self {
        self.service_type = service_type;
        self
    }

    /// Set enabled flag
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set required flag
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Add a dependency
    pub fn dependency(mut self, dep: &str) -> Self {
        self.dependencies.push(dep.to_string());
        self
    }

    /// Add multiple dependencies
    pub fn dependencies(mut self, deps: &[&str]) -> Self {
        for dep in deps {
            self.dependencies.push(dep.to_string());
        }
        self
    }

    /// Set startup timeout
    pub fn startup_timeout(mut self, timeout: u64) -> Self {
        self.startup_timeout = timeout;
        self
    }

    /// Set shutdown timeout
    pub fn shutdown_timeout(mut self, timeout: u64) -> Self {
        self.shutdown_timeout = timeout;
        self
    }

    /// Set health check interval
    pub fn health_interval(mut self, interval: u64) -> Self {
        self.health_interval = interval;
        self
    }

    /// Set max retries
    pub fn max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// Set retry delay
    pub fn retry_delay(mut self, delay: u64) -> Self {
        self.retry_delay = delay;
        self
    }
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self::new("service")
    }
}

/// Service information
#[derive(Debug, Clone)]
pub struct ServiceInfo {
    /// Service ID
    pub id: String,
    /// Service name
    pub name: String,
    /// Service version
    pub version: String,
    /// Service description
    pub description: String,
    /// Service type
    pub service_type: ServiceType,
    /// Service status
    pub status: ServiceStatus,
    /// Process ID (if running)
    pub pid: Option<u32>,
    /// Start time
    pub start_time: Option<u64>,
    /// Uptime in milliseconds
    pub uptime: u64,
    /// Memory usage in bytes
    pub memory_usage: u64,
    /// CPU usage percentage
    pub cpu_usage: f32,
}

/// Service event
#[derive(Debug, Clone)]
pub enum ServiceEvent {
    /// Service started
    Started { id: String },
    /// Service stopped
    Stopped { id: String },
    /// Service restarted
    Restarted { id: String },
    /// Service failed
    Failed { id: String, error: String },
    /// Service health check passed
    HealthPassed { id: String },
    /// Service health check failed
    HealthFailed { id: String, error: String },
}

/// Service event handler
pub trait ServiceEventHandler: Send + Sync {
    /// Handle a service event
    fn on_event(&self, event: &ServiceEvent);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_config() {
        let config = ServiceConfig::new("test")
            .version("1.0.0")
            .description("Test service")
            .service_type(ServiceType::System)
            .enabled(true)
            .required(true)
            .dependency("other")
            .dependencies(&["dep1", "dep2"])
            .startup_timeout(5000)
            .shutdown_timeout(3000)
            .health_interval(10000)
            .max_retries(5)
            .retry_delay(2000);

        assert_eq!(config.name, "test");
        assert_eq!(config.version, "1.0.0");
        assert_eq!(config.description, "Test service");
        assert_eq!(config.service_type, ServiceType::System);
        assert!(config.enabled);
        assert!(config.required);
        assert_eq!(config.dependencies.len(), 3);
        assert_eq!(config.startup_timeout, 5000);
        assert_eq!(config.shutdown_timeout, 3000);
        assert_eq!(config.health_interval, 10000);
        assert_eq!(config.max_retries, 5);
        assert_eq!(config.retry_delay, 2000);
    }

    #[test]
    fn test_service_error_conversion() {
        let err = ServiceError::NotFound;
        let errno: i32 = err.into();
        assert_eq!(errno, 2);

        let back: ServiceError = errno.into();
        assert!(matches!(back, ServiceError::NotFound));
    }
}