//! Syro OS Standard Library Port
//!
//! This crate provides the standard library functionality for Syro OS.
//! It implements the Rust standard library interfaces using Syro OS
//! system calls.
//!
//! # Overview
//!
//! The Syro OS standard library port provides:
//! - File system operations
//! - Networking
//! - Threading
//! - Synchronization primitives
//! - Time and date
//! - I/O
//! - Process management

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![feature(asm_const)]
#![deny(missing_docs)]
#![allow(unsafe_code)]

#[macro_use]
extern crate alloc;

use core::ptr;
use core::slice;
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};

use alloc::string::String;
use alloc::vec::Vec;

/// System-dependent implementations for the standard library port.
pub mod sys;

// Re-export for convenience
pub use sys::fs;
pub use sys::net;
pub use sys::thread;

/// Standard library version
pub const STD_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Standard library initialization state
static STD_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the standard library
pub fn init() {
    if STD_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Initialize sys module
    sys::init();

    // Initialize CRT
    syro_crt::crt_init();

    // Mark as initialized
    STD_INITIALIZED.store(true, Ordering::Release);

    log::debug!("Standard library initialized");
}

/// Finalize the standard library
pub fn fini() {
    if !STD_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Finalize CRT
    syro_crt::crt_fini();

    // Finalize sys module
    sys::fini();

    STD_INITIALIZED.store(false, Ordering::Release);

    log::debug!("Standard library finalized");
}

/// Check if the standard library is initialized
pub fn is_initialized() -> bool {
    STD_INITIALIZED.load(Ordering::Acquire)
}

/// Standard library error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdError {
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// IO error
    IoError,
    /// Not found
    NotFound,
    /// Permission denied
    PermissionDenied,
    /// Already exists
    AlreadyExists,
    /// Invalid data
    InvalidData,
    /// Interrupted
    Interrupted,
    /// Timed out
    TimedOut,
    /// Would block
    WouldBlock,
    /// Connection refused
    ConnectionRefused,
    /// Connection reset
    ConnectionReset,
    /// Not connected
    NotConnected,
    /// Address in use
    AddressInUse,
    /// Address not available
    AddressNotAvailable,
    /// Network down
    NetworkDown,
    /// Network unreachable
    NetworkUnreachable,
    /// Not supported
    NotSupported,
    /// Unexpected EOF
    UnexpectedEof,
}

impl core::fmt::Display for StdError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::IoError => write!(f, "IO error"),
            Self::NotFound => write!(f, "Not found"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::AlreadyExists => write!(f, "Already exists"),
            Self::InvalidData => write!(f, "Invalid data"),
            Self::Interrupted => write!(f, "Interrupted"),
            Self::TimedOut => write!(f, "Timed out"),
            Self::WouldBlock => write!(f, "Would block"),
            Self::ConnectionRefused => write!(f, "Connection refused"),
            Self::ConnectionReset => write!(f, "Connection reset"),
            Self::NotConnected => write!(f, "Not connected"),
            Self::AddressInUse => write!(f, "Address in use"),
            Self::AddressNotAvailable => write!(f, "Address not available"),
            Self::NetworkDown => write!(f, "Network down"),
            Self::NetworkUnreachable => write!(f, "Network unreachable"),
            Self::NotSupported => write!(f, "Not supported"),
            Self::UnexpectedEof => write!(f, "Unexpected EOF"),
        }
    }
}

/// Standard library result type
pub type StdResult<T> = core::result::Result<T, StdError>;

/// Convert StdError to i32 (for errno)
impl From<StdError> for i32 {
    fn from(err: StdError) -> Self {
        match err {
            StdError::InvalidArgument => 22,      // EINVAL
            StdError::OutOfMemory => 12,           // ENOMEM
            StdError::IoError => 5,                // EIO
            StdError::NotFound => 2,               // ENOENT
            StdError::PermissionDenied => 13,      // EACCES
            StdError::AlreadyExists => 17,         // EEXIST
            StdError::InvalidData => 75,           // EOVERFLOW
            StdError::Interrupted => 4,            // EINTR
            StdError::TimedOut => 110,             // ETIMEDOUT
            StdError::WouldBlock => 11,            // EAGAIN
            StdError::ConnectionRefused => 111,    // ECONNREFUSED
            StdError::ConnectionReset => 104,      // ECONNRESET
            StdError::NotConnected => 107,         // ENOTCONN
            StdError::AddressInUse => 98,          // EADDRINUSE
            StdError::AddressNotAvailable => 99,   // EADDRNOTAVAIL
            StdError::NetworkDown => 100,          // ENETDOWN
            StdError::NetworkUnreachable => 101,   // ENETUNREACH
            StdError::NotSupported => 95,          // ENOTSUP
            StdError::UnexpectedEof => 0,          // Special case
        }
    }
}

/// Convert i32 (errno) to StdError
impl From<i32> for StdError {
    fn from(err: i32) -> Self {
        match err {
            22 => Self::InvalidArgument,
            12 => Self::OutOfMemory,
            5 => Self::IoError,
            2 => Self::NotFound,
            13 => Self::PermissionDenied,
            17 => Self::AlreadyExists,
            75 => Self::InvalidData,
            4 => Self::Interrupted,
            110 => Self::TimedOut,
            11 => Self::WouldBlock,
            111 => Self::ConnectionRefused,
            104 => Self::ConnectionReset,
            107 => Self::NotConnected,
            98 => Self::AddressInUse,
            99 => Self::AddressNotAvailable,
            100 => Self::NetworkDown,
            101 => Self::NetworkUnreachable,
            95 => Self::NotSupported,
            _ => Self::IoError,
        }
    }
}

/// Panic handler
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Panic at {}:{}:{}", 
            location.file(), 
            location.line(), 
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::asm!("hlt", options(nomem, nostack)); }
    }
}

/// Out of memory handler
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_std_version() {
        assert!(!STD_VERSION.is_empty());
    }

    #[test]
    fn test_is_initialized() {
        assert!(!is_initialized());

        init();
        assert!(is_initialized());

        fini();
        assert!(!is_initialized());
    }

    #[test]
    fn test_std_error_conversion() {
        let err = StdError::NotFound;
        let errno: i32 = err.into();
        assert_eq!(errno, 2);

        let back: StdError = errno.into();
        assert!(matches!(back, StdError::NotFound));
    }
}