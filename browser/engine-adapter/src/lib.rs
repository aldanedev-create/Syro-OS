//! Syro OS Browser Engine Adapter
//!
//! This crate provides an abstract interface for web rendering engines.
//! It allows the browser to use different engines (Servo, WebKit, etc.)
//! through a common API.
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
//! │                  Engine Adapter API                        │
//! │  ┌─────────────────────────────────────────────────────┐   │
//! │  │  EngineTrait: init, load_url, render, input, etc. │   │
//! │  └─────────────────────────────────────────────────────┘   │
//! └─────────────────────────────────────────────────────────────┘
//!                              │
//!              ┌───────────────┼───────────────┐
//!              ▼               ▼               ▼
//!       ┌───────────┐  ┌───────────┐  ┌───────────┐
//!       │   Servo   │  │   Mock    │  │  WebKit   │
//!       │  Engine   │  │  Engine   │  │  Engine   │
//!       └───────────┘  └───────────┘  └───────────┘
//! ```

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

mod mock;
mod traits;

pub use mock::MockEngine;
pub use traits::{Engine, EngineConfig, NavigationAction, LoadProgress, EngineCapabilities, EngineError};

/// Engine adapter version
pub const ENGINE_ADAPTER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Engine type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineType {
    /// Mock engine (for testing)
    Mock,
    /// Servo engine
    Servo,
    /// WebKit engine
    WebKit,
    /// Custom engine
    Custom,
}

impl EngineType {
    /// Get the engine type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Mock => "mock",
            Self::Servo => "servo",
            Self::WebKit => "webkit",
            Self::Custom => "custom",
        }
    }

    /// Get the engine type from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "mock" => Some(Self::Mock),
            "servo" => Some(Self::Servo),
            "webkit" => Some(Self::WebKit),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

/// Engine factory
pub struct EngineFactory;

impl EngineFactory {
    /// Create a new engine instance
    pub fn create(engine_type: EngineType) -> Result<Box<dyn Engine>, EngineError> {
        match engine_type {
            EngineType::Mock => {
                #[cfg(feature = "mock")]
                {
                    Ok(Box::new(MockEngine::new()))
                }
                #[cfg(not(feature = "mock"))]
                {
                    Err(EngineError::NotSupported)
                }
            }
            EngineType::Servo => {
                #[cfg(feature = "servo")]
                {
                    // TODO: Create Servo engine
                    Err(EngineError::NotSupported)
                }
                #[cfg(not(feature = "servo"))]
                {
                    Err(EngineError::NotSupported)
                }
            }
            EngineType::WebKit => {
                Err(EngineError::NotSupported)
            }
            EngineType::Custom => {
                Err(EngineError::NotSupported)
            }
        }
    }

    /// Get the default engine type
    pub fn default_type() -> EngineType {
        #[cfg(feature = "servo")]
        {
            EngineType::Servo
        }
        #[cfg(not(feature = "servo"))]
        {
            EngineType::Mock
        }
    }

    /// Create the default engine
    pub fn create_default() -> Result<Box<dyn Engine>, EngineError> {
        Self::create(Self::default_type())
    }
}

/// Engine manager
pub struct EngineManager {
    /// Active engine
    engine: Option<Box<dyn Engine>>,
    /// Initialized flag
    initialized: AtomicBool,
}

impl EngineManager {
    /// Create a new engine manager
    pub const fn new() -> Self {
        Self {
            engine: None,
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the engine manager
    pub fn init(&mut self, engine_type: EngineType) -> Result<(), EngineError> {
        if self.initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        let engine = EngineFactory::create(engine_type)?;
        self.engine = Some(engine);
        self.initialized.store(true, Ordering::Release);

        log::debug!("Engine manager initialized with {:?}", engine_type);
        Ok(())
    }

    /// Get the active engine
    pub fn engine(&self) -> Option<&dyn Engine> {
        self.engine.as_ref().map(|e| e.as_ref())
    }

    /// Get the active engine (mutable)
    pub fn engine_mut(&mut self) -> Option<&mut dyn Engine> {
        self.engine.as_mut().map(|e| e.as_mut())
    }

    /// Check if the manager is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }

    /// Shutdown the engine manager
    pub fn shutdown(&mut self) {
        if let Some(mut engine) = self.engine.take() {
            let _ = engine.shutdown();
        }
        self.initialized.store(false, Ordering::Release);
        log::debug!("Engine manager shutdown");
    }
}

impl Default for EngineManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Global engine manager
static ENGINE_MANAGER: spin::Mutex<EngineManager> = spin::Mutex::new(EngineManager::new());

/// Initialize the engine manager
pub fn init(engine_type: EngineType) -> Result<(), EngineError> {
    ENGINE_MANAGER.lock().init(engine_type)
}

/// Get the active engine
pub fn engine() -> Option<&'static dyn Engine> {
    // This is unsafe because we need to return a reference with static lifetime
    // The engine is stored in a static mutex, so it's safe as long as we hold the lock
    unsafe {
        let manager = ENGINE_MANAGER.lock();
        manager.engine().map(|e| {
            // Cast to static lifetime - the engine lives as long as the manager
            core::mem::transmute::<&dyn Engine, &'static dyn Engine>(e)
        })
    }
}

/// Get the active engine (mutable)
pub fn engine_mut() -> Option<&'static mut dyn Engine> {
    // This is unsafe because we need to return a mutable reference with static lifetime
    unsafe {
        let mut manager = ENGINE_MANAGER.lock();
        manager.engine_mut().map(|e| {
            // Cast to static lifetime - the engine lives as long as the manager
            core::mem::transmute::<&mut dyn Engine, &'static mut dyn Engine>(e)
        })
    }
}

/// Shutdown the engine manager
pub fn shutdown() {
    ENGINE_MANAGER.lock().shutdown();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_type() {
        assert_eq!(EngineType::Mock.as_str(), "mock");
        assert_eq!(EngineType::Servo.as_str(), "servo");
        assert_eq!(EngineType::from_str("mock"), Some(EngineType::Mock));
        assert_eq!(EngineType::from_str("unknown"), None);
    }

    #[test]
    fn test_engine_manager() {
        let mut manager = EngineManager::new();
        assert!(!manager.is_initialized());

        #[cfg(feature = "mock")]
        {
            let result = manager.init(EngineType::Mock);
            assert!(result.is_ok());
            assert!(manager.is_initialized());
        }
    }
}