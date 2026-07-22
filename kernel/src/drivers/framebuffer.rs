//! Framebuffer display driver
//!
//! This module provides framebuffer display support for graphics output.

use crate::drivers::{Driver, Device, DeviceId, DeviceType, DriverResult, DriverError};
use crate::drivers::manager::DriverManager;
use crate::fs::devfs::DeviceInfo;
use alloc::string::String;
use alloc::sync::Arc;
use spin::Mutex;

/// Framebuffer information
#[derive(Debug, Clone, Copy)]
pub struct FramebufferInfo {
    /// Physical address of framebuffer
    pub address: u64,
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
}

impl FramebufferInfo {
    /// Create a new framebuffer info
    pub const fn new(
        address: u64,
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
            red_mask: 0x00FF0000,
            green_mask: 0x0000FF00,
            blue_mask: 0x000000FF,
            red_shift: 16,
            green_shift: 8,
            blue_shift: 0,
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

    /// Get the framebuffer as a slice
    pub fn as_slice(&self) -> Option<&[u8]> {
        if !self.is_valid() {
            return None;
        }
        unsafe {
            Some(core::slice::from_raw_parts(
                self.address as *const u8,
                self.size(),
            ))
        }
    }

    /// Get the framebuffer as a mutable slice
    pub fn as_mut_slice(&self) -> Option<&mut [u8]> {
        if !self.is_valid() {
            return None;
        }
        unsafe {
            Some(core::slice::from_raw_parts_mut(
                self.address as *mut u8,
                self.size(),
            ))
        }
    }
}

/// Framebuffer device trait
pub trait FramebufferDevice: Device {
    /// Get framebuffer information
    fn framebuffer_info(&self) -> FramebufferInfo;

    /// Draw a pixel
    fn draw_pixel(&self, x: u32, y: u32, r: u8, g: u8, b: u8);

    /// Fill a rectangle
    fn fill_rect(&self, x: u32, y: u32, w: u32, h: u32, r: u8, g: u8, b: u8);

    /// Clear the screen
    fn clear(&self, r: u8, g: u8, b: u8);

    /// Flush the framebuffer
    fn flush(&self) -> DriverResult<()>;

    /// Get the framebuffer size
    fn size(&self) -> (u32, u32);

    /// Get the framebuffer pitch
    fn pitch(&self) -> u32;

    /// Get the framebuffer bits per pixel
    fn bpp(&self) -> u8;
}

/// Framebuffer driver trait
pub trait FramebufferDriver: Driver {
    /// Probe a framebuffer device
    fn probe_framebuffer(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn FramebufferDevice>>>;

    /// Get framebuffer information
    fn framebuffer_info(&self) -> FramebufferInfo;
}

/// Bootloader framebuffer driver
pub struct BootloaderFramebufferDriver;

impl Driver for BootloaderFramebufferDriver {
    fn name(&self) -> &str {
        "boot-fb"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // Framebuffer is a special device from bootloader
        id.vendor_id == 0xFFFF && id.device_id == 0xFFFF
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("Bootloader framebuffer driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        if !self.supports(device.id()) {
            return Ok(false);
        }

        // Check if the device provides framebuffer info
        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Display
    }
}

impl FramebufferDriver for BootloaderFramebufferDriver {
    fn probe_framebuffer(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn FramebufferDevice>>> {
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a framebuffer device
        Ok(None)
    }

    fn framebuffer_info(&self) -> FramebufferInfo {
        FramebufferInfo::new(0, 1024, 768, 4096, 32)
    }
}

/// VESA framebuffer driver
pub struct VesaFramebufferDriver;

impl Driver for VesaFramebufferDriver {
    fn name(&self) -> &str {
        "vesa-fb"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // VESA is detected through BIOS/bootloader
        id.vendor_id == 0xFFFF && id.device_id == 0xFFFE
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("VESA framebuffer driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        if !self.supports(device.id()) {
            return Ok(false);
        }

        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Display
    }
}

impl FramebufferDriver for VesaFramebufferDriver {
    fn probe_framebuffer(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn FramebufferDevice>>> {
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a framebuffer device
        Ok(None)
    }

    fn framebuffer_info(&self) -> FramebufferInfo {
        FramebufferInfo::new(0, 1024, 768, 4096, 32)
    }
}

/// Framebuffer manager
pub struct FramebufferManager {
    /// Registered framebuffer drivers
    drivers: Vec<Arc<dyn FramebufferDriver>>,
    /// Active framebuffer device
    current_device: Option<Arc<dyn FramebufferDevice>>,
    /// Framebuffer info
    info: Option<FramebufferInfo>,
}

impl FramebufferManager {
    /// Create a new framebuffer manager
    pub const fn new() -> Self {
        Self {
            drivers: Vec::new(),
            current_device: None,
            info: None,
        }
    }

    /// Register a framebuffer driver
    pub fn register_driver(&mut self, driver: Arc<dyn FramebufferDriver>) {
        self.drivers.push(driver);
    }

    /// Probe for a framebuffer device
    pub fn probe(&mut self, device: Arc<dyn Device>) -> DriverResult<()> {
        for driver in &self.drivers {
            if let Ok(Some(fb_dev)) = driver.probe_framebuffer(device.as_ref()) {
                self.current_device = Some(fb_dev);
                self.info = Some(driver.framebuffer_info());
                log::debug!("Framebuffer device attached: {}", driver.name());
                return Ok(());
            }
        }
        Err(DriverError::DeviceNotFound)
    }

    /// Get the current framebuffer device
    pub fn current_device(&self) -> Option<Arc<dyn FramebufferDevice>> {
        self.current_device.clone()
    }

    /// Get framebuffer information
    pub fn info(&self) -> Option<FramebufferInfo> {
        self.info
    }

    /// Clear the screen
    pub fn clear(&self, r: u8, g: u8, b: u8) -> DriverResult<()> {
        if let Some(ref device) = self.current_device {
            device.clear(r, g, b);
            Ok(())
        } else {
            Err(DriverError::DeviceNotFound)
        }
    }

    /// Draw a pixel
    pub fn draw_pixel(&self, x: u32, y: u32, r: u8, g: u8, b: u8) -> DriverResult<()> {
        if let Some(ref device) = self.current_device {
            device.draw_pixel(x, y, r, g, b);
            Ok(())
        } else {
            Err(DriverError::DeviceNotFound)
        }
    }

    /// Fill a rectangle
    pub fn fill_rect(&self, x: u32, y: u32, w: u32, h: u32, r: u8, g: u8, b: u8) -> DriverResult<()> {
        if let Some(ref device) = self.current_device {
            device.fill_rect(x, y, w, h, r, g, b);
            Ok(())
        } else {
            Err(DriverError::DeviceNotFound)
        }
    }
}

/// Global framebuffer manager
static mut FRAMEBUFFER_MANAGER: FramebufferManager = FramebufferManager::new();

/// Initialize framebuffer driver
pub fn init() {
    let manager = unsafe { &mut FRAMEBUFFER_MANAGER };

    // Register framebuffer drivers
    manager.register_driver(Arc::new(BootloaderFramebufferDriver));
    manager.register_driver(Arc::new(VesaFramebufferDriver));

    log::debug!("Framebuffer drivers initialized");
}

/// Get the framebuffer manager
pub fn manager() -> &'static mut FramebufferManager {
    unsafe { &mut FRAMEBUFFER_MANAGER }
}

/// Get current framebuffer info
pub fn framebuffer_info() -> Option<FramebufferInfo> {
    manager().info()
}

/// Clear the screen
pub fn clear(r: u8, g: u8, b: u8) -> DriverResult<()> {
    manager().clear(r, g, b)
}

/// Draw a pixel
pub fn draw_pixel(x: u32, y: u32, r: u8, g: u8, b: u8) -> DriverResult<()> {
    manager().draw_pixel(x, y, r, g, b)
}

/// Fill a rectangle
pub fn fill_rect(x: u32, y: u32, w: u32, h: u32, r: u8, g: u8, b: u8) -> DriverResult<()> {
    manager().fill_rect(x, y, w, h, r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framebuffer_info() {
        let info = FramebufferInfo::new(0x1000, 1024, 768, 4096, 32);
        assert_eq!(info.address, 0x1000);
        assert_eq!(info.width, 1024);
        assert_eq!(info.height, 768);
        assert_eq!(info.pitch, 4096);
        assert_eq!(info.bpp, 32);
        assert_eq!(info.size(), 4096 * 768);
        assert!(info.is_valid());
    }

    #[test]
    fn test_bootloader_fb_driver() {
        let driver = BootloaderFramebufferDriver;
        assert_eq!(driver.name(), "boot-fb");

        let id = DeviceId::new(0xFFFF, 0xFFFF, 0, 0);
        assert!(driver.supports(&id));
    }
}