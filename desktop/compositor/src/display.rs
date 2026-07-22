//! Display management for the compositor

use crate::ServiceResult;
use syro_framebuffer::FramebufferInfo;
use core::sync::atomic::{AtomicBool, Ordering};

/// Display manager
pub struct DisplayManager {
    /// Framebuffer information
    fb_info: Option<FramebufferInfo>,
    /// Screen width
    width: u32,
    /// Screen height
    height: u32,
    /// Initialized flag
    initialized: AtomicBool,
}

impl DisplayManager {
    /// Create a new display manager
    pub const fn new() -> Self {
        Self {
            fb_info: None,
            width: 0,
            height: 0,
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the display
    pub fn init(&self, width: u32, height: u32) -> ServiceResult<()> {
        if self.initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        // TODO: Get framebuffer from kernel
        // For now, create a dummy framebuffer info
        self.fb_info = Some(FramebufferInfo::new(0, width, height, width * 4, 32));
        self.width = width;
        self.height = height;

        self.initialized.store(true, Ordering::Release);
        log::debug!("Display initialized: {}x{}", width, height);
        Ok(())
    }

    /// Shutdown the display
    pub fn shutdown(&self) -> ServiceResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        self.initialized.store(false, Ordering::Release);
        log::debug!("Display shutdown");
        Ok(())
    }

    /// Set display resolution
    pub fn set_resolution(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        if let Some(ref mut fb) = self.fb_info {
            fb.width = width;
            fb.height = height;
            fb.pitch = width * 4;
        }
    }

    /// Get the framebuffer
    pub fn framebuffer(&self) -> Option<&FramebufferInfo> {
        self.fb_info.as_ref()
    }

    /// Get screen dimensions
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Present the framebuffer
    pub fn present(&self) -> ServiceResult<()> {
        // TODO: Actually present the framebuffer
        // For now, just return success
        Ok(())
    }
}