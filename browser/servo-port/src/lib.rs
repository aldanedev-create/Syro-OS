//! Syro OS Servo Engine Port
//!
//! This crate provides a port of the Servo web engine for Syro OS.
//! It implements the `syro-engine-adapter::Engine` trait using the
//! Servo embedding API.
//!
//! # Architecture
//!
//! ```
//! ┌─────────────────────────────────────────────────────────────┐
//! │                    Syro Browser App                        │
//! └─────────────────────────────────────────────────────────────┘
//!                              │
//!                              ▼
//! ┌─────────────────────────────────────────────────────────────┐
//! │                  syro-engine-adapter                       │
//! │                    (Engine trait)                          │
//! └─────────────────────────────────────────────────────────────┘
//!                              │
//!                              ▼
//! ┌─────────────────────────────────────────────────────────────┐
//! │                  syro-servo-port                          │
//! │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐   │
//! │  │  embedder   │  │  resources  │  │  ServoEngine    │   │
//! │  │  (Servo)    │  │  (resources)│  │  (Engine impl)  │   │
//! │  └─────────────┘  └─────────────┘  └─────────────────┘   │
//! └─────────────────────────────────────────────────────────────┘
//!                              │
//!                              ▼
//! ┌─────────────────────────────────────────────────────────────┐
//! │                      Servo Engine                          │
//! │                   (embedding API)                          │
//! └─────────────────────────────────────────────────────────────┘
//! ```

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

#[cfg(feature = "servo")]
extern crate servo as servo_crate;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod embedder;
pub mod resources;

// Re-export
pub use embedder::ServoEmbedder;
pub use resources::{ResourceManager, ResourceType};

/// Servo port version
pub const SERVO_PORT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Servo engine implementation
#[cfg(feature = "servo")]
pub type ServoEngine = embedder::ServoEngine;

#[cfg(feature = "servo")]
/// Create a new Servo engine instance
pub fn create_engine() -> Box<dyn syro_engine_adapter::Engine> {
    Box::new(ServoEngine::new())
}

#[cfg(not(feature = "servo"))]
/// Create a new Servo engine instance (fallback)
pub fn create_engine() -> Box<dyn syro_engine_adapter::Engine> {
    // Return mock engine if servo is not enabled
    syro_engine_adapter::EngineFactory::create(syro_engine_adapter::EngineType::Mock)
        .expect("Failed to create fallback engine")
}

/// Servo port initialization state
static SERVO_PORT_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the Servo port
pub fn init() -> Result<(), syro_engine_adapter::EngineError> {
    if SERVO_PORT_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize resources
    #[cfg(feature = "servo")]
    {
        resources::init();
    }

    SERVO_PORT_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Servo port initialized");
    Ok(())
}

/// Shutdown the Servo port
pub fn shutdown() {
    if !SERVO_PORT_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    #[cfg(feature = "servo")]
    {
        resources::shutdown();
    }

    SERVO_PORT_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Servo port shutdown");
}

/// Check if the Servo port is initialized
pub fn is_initialized() -> bool {
    SERVO_PORT_INITIALIZED.load(Ordering::Acquire)
}

/// Servo port error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServoPortError {
    /// Resource not found
    ResourceNotFound,
    /// Resource load failed
    ResourceLoadFailed,
    /// Servo initialization failed
    ServoInitFailed,
    /// Servo context creation failed
    ContextCreationFailed,
    /// Navigation failed
    NavigationFailed,
    /// Render failed
    RenderFailed,
    /// Input handling failed
    InputFailed,
    /// Invalid state
    InvalidState,
    /// Not supported
    NotSupported,
}

impl core::fmt::Display for ServoPortError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ResourceNotFound => write!(f, "Resource not found"),
            Self::ResourceLoadFailed => write!(f, "Resource load failed"),
            Self::ServoInitFailed => write!(f, "Servo initialization failed"),
            Self::ContextCreationFailed => write!(f, "Context creation failed"),
            Self::NavigationFailed => write!(f, "Navigation failed"),
            Self::RenderFailed => write!(f, "Render failed"),
            Self::InputFailed => write!(f, "Input handling failed"),
            Self::InvalidState => write!(f, "Invalid state"),
            Self::NotSupported => write!(f, "Not supported"),
        }
    }
}

/// Servo port result type
pub type ServoPortResult<T> = core::result::Result<T, ServoPortError>;

/// Convert ServoPortError to EngineError
impl From<ServoPortError> for syro_engine_adapter::EngineError {
    fn from(err: ServoPortError) -> Self {
        match err {
            ServoPortError::ResourceNotFound => syro_engine_adapter::EngineError::InvalidUrl,
            ServoPortError::ResourceLoadFailed => syro_engine_adapter::EngineError::LoadFailed,
            ServoPortError::ServoInitFailed => syro_engine_adapter::EngineError::NotInitialized,
            ServoPortError::ContextCreationFailed => syro_engine_adapter::EngineError::NotInitialized,
            ServoPortError::NavigationFailed => syro_engine_adapter::EngineError::LoadFailed,
            ServoPortError::RenderFailed => syro_engine_adapter::EngineError::RenderFailed,
            ServoPortError::InputFailed => syro_engine_adapter::EngineError::InvalidInput,
            ServoPortError::InvalidState => syro_engine_adapter::EngineError::Unknown,
            ServoPortError::NotSupported => syro_engine_adapter::EngineError::NotSupported,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_shutdown() {
        assert!(!is_initialized());
        
        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }
}