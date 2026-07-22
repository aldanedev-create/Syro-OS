//! Syro OS UEFI Loader Library
//!
//! This crate provides the UEFI bootloader implementation for Syro OS.

#![no_std]
#![deny(missing_docs)]
#![deny(unsafe_code)]

/// Boot information structures
pub mod boot_info;

/// Graphics initialization and management
pub mod graphics;

/// Kernel loading and booting
pub mod kernel;

/// Memory management
pub mod memory;

/// Secure boot support
#[cfg(feature = "secure-boot")]
pub mod secure_boot;

/// Debug utilities
#[cfg(feature = "debug")]
pub mod debug;

/// UEFI loader error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaderError {
    /// Failed to initialize UEFI
    UefiInitFailed,
    /// Failed to allocate memory
    OutOfMemory,
    /// Failed to load kernel
    KernelLoadFailed,
    /// Invalid kernel format
    InvalidKernel,
    /// Failed to prepare boot info
    BootInfoFailed,
    /// Failed to boot kernel
    KernelBootFailed,
    /// Hardware not supported
    UnsupportedHardware,
    /// Secure boot verification failed
    SecureBootFailed,
}

/// Result type for loader operations
pub type Result<T> = core::result::Result<T, LoaderError>;