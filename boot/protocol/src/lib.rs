//! Syro OS Boot Protocol
//!
//! This crate defines the boot protocol between the bootloader and the kernel.
//! It provides structures for passing boot information, memory maps, and other
//! system state from the bootloader to the kernel.
//!
//! # Overview
//!
//! The boot protocol is designed to be:
//! - **Simple**: Easy to implement and understand
//! - **Extensible**: Versioned to allow future additions
//! - **Architecture-agnostic**: Works across different CPU architectures
//! - **Memory-safe**: Uses Rust types with proper boundaries
//!
//! # Boot Information
//!
//! The primary structure is [`BootInfo`], which contains:
//! - Memory map information
//! - Framebuffer details
//! - ACPI/RSDP pointers
//! - Command line arguments
//! - Bootloader information
//! - System configuration
//!
//! # Usage in Kernel
//!
//! ```rust
//! use syro_boot_protocol::{BootInfo, BootInfoV1};
//!
//! #[no_mangle]
//! pub extern "C" fn kernel_main(boot_info_ptr: *const BootInfo) -> ! {
//!     let boot_info = unsafe { &*boot_info_ptr };
//!     
//!     // Validate the boot info version
//!     assert_eq!(boot_info.version, 1);
//!     
//!     // Initialize memory management
//!     memory_init(&boot_info.memory_map);
//!     
//!     // Initialize framebuffer if available
//!     if let Some(fb) = boot_info.framebuffer() {
//!         framebuffer_init(fb);
//!     }
//!     
//!     // Continue boot...
//!     loop {}
//! }
//! ```

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]
#![allow(clippy::module_name_repetitions)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod boot_info;
mod memory_map;

#[cfg(feature = "alloc")]
pub use boot_info::BootArgs;
pub use boot_info::{BootInfo, BootInfoV1, FramebufferInfo, ProtocolVersion};
pub use memory_map::{MemoryMap, MemoryMapIter, MemoryRegion, MemoryRegionType};

use core::fmt;

/// Result type for boot protocol operations
pub type Result<T> = core::result::Result<T, BootError>;

/// Boot protocol error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootError {
    /// Invalid boot information version
    InvalidVersion,
    /// Malformed boot information
    MalformedBootInfo,
    /// Invalid memory map
    InvalidMemoryMap,
    /// Missing required information
    MissingInfo,
    /// Out of bounds access
    OutOfBounds,
    /// Unsupported feature
    Unsupported,
}

impl fmt::Display for BootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVersion => write!(f, "Invalid boot information version"),
            Self::MalformedBootInfo => write!(f, "Malformed boot information"),
            Self::InvalidMemoryMap => write!(f, "Invalid memory map"),
            Self::MissingInfo => write!(f, "Missing required information"),
            Self::OutOfBounds => write!(f, "Out of bounds access"),
            Self::Unsupported => write!(f, "Unsupported feature"),
        }
    }
}

/// Boot protocol version
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BootProtocolVersion {
    /// Version 1 - Initial protocol
    V1 = 1,
}

impl Default for BootProtocolVersion {
    fn default() -> Self {
        Self::V1
    }
}

/// Validate boot information
pub fn validate_boot_info<T: AsRef<BootInfo>>(info: T) -> Result<()> {
    let info = info.as_ref();

    // Check version
    if info.version != 1 {
        return Err(BootError::InvalidVersion);
    }

    // Validate magic if present
    if let Some(magic) = info.magic {
        if magic != 0xDEAD_BEEF {
            return Err(BootError::MalformedBootInfo);
        }
    }

    // Validate memory map
    if info.memory_map_entries > 0 && info.memory_map_ptr.is_null() {
        return Err(BootError::InvalidMemoryMap);
    }

    Ok(())
}

/// Module configuration
#[cfg(feature = "serde")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootConfig {
    /// Enable verbose boot logging
    pub verbose: bool,
    /// Enable early serial logging
    pub early_serial: bool,
    /// Enable framebuffer
    pub framebuffer: bool,
    /// Enable ACPI
    pub acpi: bool,
}

#[cfg(feature = "serde")]
impl Default for BootConfig {
    fn default() -> Self {
        Self {
            verbose: false,
            early_serial: false,
            framebuffer: true,
            acpi: true,
        }
    }
}

/// Boot information entry point for kernel
#[repr(C)]
#[derive(Debug, Clone)]
pub struct BootInfoEntry {
    /// Entry point address
    pub entry_point: usize,
    /// Entry point arguments
    pub args: *const core::ffi::c_void,
}

impl BootInfoEntry {
    /// Create a new boot info entry
    pub const fn new(entry_point: usize, args: *const core::ffi::c_void) -> Self {
        Self { entry_point, args }
    }

    /// Get the entry point as a function pointer
    pub unsafe fn as_func_ptr<T>(&self) -> Option<fn() -> T> {
        if self.entry_point == 0 {
            None
        } else {
            // SAFETY: The caller guarantees that `entry_point` has the
            // requested function signature and remains valid for the call.
            Some(unsafe { core::mem::transmute(self.entry_point) })
        }
    }
}

/// Bootloader information
#[repr(C)]
#[derive(Debug, Clone)]
pub struct BootloaderInfo {
    /// Bootloader name
    pub name: *const u8,
    /// Bootloader version
    pub version: *const u8,
    /// Bootloader vendor
    pub vendor: *const u8,
}

impl BootloaderInfo {
    /// Create a new bootloader info
    pub const fn new(name: *const u8, version: *const u8, vendor: *const u8) -> Self {
        Self {
            name,
            version,
            vendor,
        }
    }

    /// Get the name as a string
    pub fn name_str(&self) -> Option<&str> {
        unsafe {
            if self.name.is_null() {
                None
            } else {
                core::ffi::CStr::from_ptr(self.name.cast()).to_str().ok()
            }
        }
    }

    /// Get the version as a string
    pub fn version_str(&self) -> Option<&str> {
        unsafe {
            if self.version.is_null() {
                None
            } else {
                core::ffi::CStr::from_ptr(self.version.cast()).to_str().ok()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boot_info_validation() {
        // TODO: Add tests when BootInfo is fully implemented
    }

    #[test]
    fn test_memory_map_iter() {
        // TODO: Add tests for memory map iteration
    }
}
