//! Boot information structures for Syro OS
//!
//! This module defines the main boot information structure that is passed
//! from the bootloader to the kernel.

use core::ffi::{c_void, CStr};
use core::slice;

#[cfg(feature = "alloc")]
use alloc::vec::Vec;

use crate::memory_map::{MemoryMap, MemoryRegion};
use crate::{BootError, Result, BootProtocolVersion};

/// Main boot information structure
///
/// This structure is passed from the bootloader to the kernel at boot time.
/// It contains all the necessary information for the kernel to initialize
/// and run properly.
#[repr(C)]
#[derive(Debug, Clone)]
pub struct BootInfo {
    /// Magic number for validation
    pub magic: Option<u32>,
    
    /// Protocol version
    pub version: u32,
    
    /// Total size of the boot info structure
    pub size: usize,
    
    /// Bootloader information
    pub bootloader: *const BootloaderInfo,
    
    /// Memory map pointer
    pub memory_map_ptr: *const MemoryRegion,
    
    /// Number of memory map entries
    pub memory_map_entries: usize,
    
    /// Framebuffer information (optional)
    pub framebuffer_ptr: *const FramebufferInfo,
    
    /// ACPI RSDP pointer
    pub rsdp_ptr: *const c_void,
    
    /// SMBIOS entry point
    pub smbios_ptr: *const c_void,
    
    /// Command line string
    pub cmdline_ptr: *const u8,
    
    /// Initrd location
    pub initrd_ptr: *const u8,
    
    /// Initrd size
    pub initrd_size: usize,
    
    /// Bootloader specific data
    pub bootloader_data: *const c_void,
}

/// Version 1 of the boot information
#[repr(C)]
#[derive(Debug, Clone)]
pub struct BootInfoV1 {
    /// Magic number (0xDEAD_BEEF)
    pub magic: u32,
    
    /// Protocol version (1)
    pub version: u32,
    
    /// Size of this structure
    pub size: usize,
    
    /// Bootloader name string
    pub bootloader_name: *const u8,
    
    /// Bootloader version string
    pub bootloader_version: *const u8,
    
    /// Memory map address
    pub memory_map_addr: usize,
    
    /// Number of memory map entries
    pub memory_map_entries: usize,
    
    /// Framebuffer address
    pub framebuffer_addr: usize,
    
    /// Framebuffer width in pixels
    pub framebuffer_width: u32,
    
    /// Framebuffer height in pixels
    pub framebuffer_height: u32,
    
    /// Framebuffer pitch in bytes
    pub framebuffer_pitch: u32,
    
    /// Framebuffer bits per pixel
    pub framebuffer_bpp: u8,
    
    /// RSDP address (ACPI)
    pub rsdp_addr: usize,
    
    /// SMBIOS entry point
    pub smbios_addr: usize,
    
    /// Command line string
    pub cmdline_addr: usize,
    
    /// Initrd address
    pub initrd_addr: usize,
    
    /// Initrd size
    pub initrd_size: usize,
}

impl BootInfoV1 {
    /// Create a new BootInfoV1 with default values
    pub const fn new() -> Self {
        Self {
            magic: 0xDEAD_BEEF,
            version: 1,
            size: core::mem::size_of::<Self>(),
            bootloader_name: core::ptr::null(),
            bootloader_version: core::ptr::null(),
            memory_map_addr: 0,
            memory_map_entries: 0,
            framebuffer_addr: 0,
            framebuffer_width: 0,
            framebuffer_height: 0,
            framebuffer_pitch: 0,
            framebuffer_bpp: 0,
            rsdp_addr: 0,
            smbios_addr: 0,
            cmdline_addr: 0,
            initrd_addr: 0,
            initrd_size: 0,
        }
    }
    
    /// Validate the boot info structure
    pub fn validate(&self) -> Result<()> {
        if self.magic != 0xDEAD_BEEF {
            return Err(BootError::MalformedBootInfo);
        }
        
        if self.version != 1 {
            return Err(BootError::InvalidVersion);
        }
        
        if self.size < core::mem::size_of::<Self>() {
            return Err(BootError::MalformedBootInfo);
        }
        
        Ok(())
    }
    
    /// Get the bootloader name as a string
    pub fn bootloader_name(&self) -> Option<&str> {
        if self.bootloader_name.is_null() {
            None
        } else {
            unsafe {
                CStr::from_ptr(self.bootloader_name)
                    .to_str()
                    .ok()
            }
        }
    }
    
    /// Get the bootloader version as a string
    pub fn bootloader_version(&self) -> Option<&str> {
        if self.bootloader_version.is_null() {
            None
        } else {
            unsafe {
                CStr::from_ptr(self.bootloader_version)
                    .to_str()
                    .ok()
            }
        }
    }
    
    /// Get the memory map as a slice of memory regions
    pub fn memory_map(&self) -> Option<&[MemoryRegion]> {
        if self.memory_map_addr == 0 || self.memory_map_entries == 0 {
            None
        } else {
            unsafe {
                Some(slice::from_raw_parts(
                    self.memory_map_addr as *const MemoryRegion,
                    self.memory_map_entries,
                ))
            }
        }
    }
    
    /// Check if framebuffer is available
    pub fn has_framebuffer(&self) -> bool {
        self.framebuffer_addr != 0
            && self.framebuffer_width > 0
            && self.framebuffer_height > 0
            && self.framebuffer_pitch > 0
    }
    
    /// Get the framebuffer as a slice of pixels
    pub fn framebuffer(&self) -> Option<&[u8]> {
        if !self.has_framebuffer() {
            return None;
        }
        
        let size = (self.framebuffer_pitch * self.framebuffer_height) as usize;
        unsafe {
            Some(slice::from_raw_parts(
                self.framebuffer_addr as *const u8,
                size,
            ))
        }
    }
    
    /// Get the framebuffer as a mutable slice of pixels
    pub fn framebuffer_mut(&mut self) -> Option<&mut [u8]> {
        if !self.has_framebuffer() {
            return None;
        }
        
        let size = (self.framebuffer_pitch * self.framebuffer_height) as usize;
        unsafe {
            Some(slice::from_raw_parts_mut(
                self.framebuffer_addr as *mut u8,
                size,
            ))
        }
    }
    
    /// Get the command line as a string
    pub fn cmdline(&self) -> Option<&str> {
        if self.cmdline_addr == 0 {
            None
        } else {
            unsafe {
                CStr::from_ptr(self.cmdline_addr as *const u8)
                    .to_str()
                    .ok()
            }
        }
    }
    
    /// Get the initrd as a slice of bytes
    pub fn initrd(&self) -> Option<&[u8]> {
        if self.initrd_addr == 0 || self.initrd_size == 0 {
            None
        } else {
            unsafe {
                Some(slice::from_raw_parts(
                    self.initrd_addr as *const u8,
                    self.initrd_size,
                ))
            }
        }
    }
}

impl Default for BootInfoV1 {
    fn default() -> Self {
        Self::new()
    }
}

/// Framebuffer information
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct FramebufferInfo {
    /// Physical address of the framebuffer
    pub address: usize,
    
    /// Width in pixels
    pub width: u32,
    
    /// Height in pixels
    pub height: u32,
    
    /// Pitch in bytes
    pub pitch: u32,
    
    /// Bits per pixel
    pub bpp: u8,
    
    /// Red mask
    pub red_mask: u32,
    
    /// Green mask
    pub green_mask: u32,
    
    /// Blue mask
    pub blue_mask: u32,
    
    /// Red shift
    pub red_shift: u8,
    
    /// Green shift
    pub green_shift: u8,
    
    /// Blue shift
    pub blue_shift: u8,
    
    /// Pixel format type
    pub pixel_format: PixelFormat,
}

impl FramebufferInfo {
    /// Create a new framebuffer info
    pub const fn new(
        address: usize,
        width: u32,
        height: u32,
        pitch: u32,
        bpp: u8,
    ) -> Self {
        Self {
            address,
            width,
            height,
            pitch,
            bpp,
            red_mask: 0,
            green_mask: 0,
            blue_mask: 0,
            red_shift: 0,
            green_shift: 0,
            blue_shift: 0,
            pixel_format: PixelFormat::Unknown,
        }
    }
    
    /// Get the framebuffer size in bytes
    pub fn size(&self) -> usize {
        (self.pitch * self.height) as usize
    }
    
    /// Check if the framebuffer is valid
    pub fn is_valid(&self) -> bool {
        self.address != 0
            && self.width > 0
            && self.height > 0
            && self.pitch > 0
            && self.bpp > 0
    }
}

/// Pixel format types
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// Unknown format
    Unknown = 0,
    /// RGB 8-8-8
    Rgb888 = 1,
    /// BGR 8-8-8
    Bgr888 = 2,
    /// RGB 5-6-5
    Rgb565 = 3,
    /// RGB 8-8-8-8 with alpha
    Rgba8888 = 4,
    /// BGRA 8-8-8-8 with alpha
    Bgra8888 = 5,
}

/// Boot arguments parser
#[derive(Debug, Clone)]
pub struct BootArgs {
    /// The raw command line string
    raw: &'static str,
    /// Parsed arguments
    args: Vec<(&'static str, Option<&'static str>)>,
}

impl BootArgs {
    /// Create a new boot args parser from a string
    pub fn new(cmdline: &'static str) -> Self {
        let args = Self::parse(cmdline);
        Self { raw: cmdline, args }
    }
    
    /// Parse a command line string
    fn parse(cmdline: &'static str) -> Vec<(&'static str, Option<&'static str>)> {
        let mut result = Vec::new();
        
        for arg in cmdline.split_whitespace() {
            if let Some((key, value)) = arg.split_once('=') {
                result.push((key, Some(value)));
            } else {
                result.push((arg, None));
            }
        }
        
        result
    }
    
    /// Get a value for a key
    pub fn get(&self, key: &str) -> Option<&'static str> {
        self.args
            .iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, v)| *v)
    }
    
    /// Check if a key is present
    pub fn has(&self, key: &str) -> bool {
        self.args.iter().any(|(k, _)| *k == key)
    }
    
    /// Get all arguments
    pub fn args(&self) -> &[(&'static str, Option<&'static str>)] {
        &self.args
    }
    
    /// Get the raw command line
    pub fn raw(&self) -> &'static str {
        self.raw
    }
}

/// Bootloader information struct
#[repr(C)]
#[derive(Debug, Clone)]
pub struct BootloaderInfo {
    /// Bootloader name
    pub name: *const u8,
    /// Bootloader version
    pub version: *const u8,
    /// Vendor name
    pub vendor: *const u8,
}

impl BootloaderInfo {
    /// Create a new bootloader info
    pub const fn new(name: *const u8, version: *const u8, vendor: *const u8) -> Self {
        Self { name, version, vendor }
    }
}

/// Protocol version type alias
pub type ProtocolVersion = u32;

/// Module tests
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_boot_info_v1_default() {
        let info = BootInfoV1::new();
        assert_eq!(info.magic, 0xDEAD_BEEF);
        assert_eq!(info.version, 1);
        assert_eq!(info.size, core::mem::size_of::<BootInfoV1>());
    }
    
    #[test]
    fn test_boot_args_parse() {
        let cmdline = "console=serial log_level=info test true";
        let args = BootArgs::new(cmdline);
        
        assert_eq!(args.get("console"), Some("serial"));
        assert_eq!(args.get("log_level"), Some("info"));
        assert!(args.has("test"));
        assert!(args.has("true"));
        assert!(!args.has("nonexistent"));
    }
    
    #[test]
    fn test_framebuffer_info() {
        let fb = FramebufferInfo::new(0x1000, 1024, 768, 4096, 32);
        assert!(fb.is_valid());
        assert_eq!(fb.size(), 4096 * 768);
    }
}