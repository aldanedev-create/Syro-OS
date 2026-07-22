//! Rendering for the compositor

use crate::ServiceResult;
use core::sync::atomic::AtomicBool;

/// Renderer
pub struct Renderer {
    /// Initialized flag
    initialized: AtomicBool,
    /// Current frame buffer
    frame_buffer: Option<Vec<u8>>,
    /// Screen width
    width: u32,
    /// Screen height
    height: u32,
}

impl Renderer {
    /// Create a new renderer
    pub const fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
            frame_buffer: None,
            width: 0,
            height: 0,
        }
    }

    /// Initialize the renderer
    pub fn init(&self) -> ServiceResult<()> {
        if self.initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        // TODO: Initialize rendering
        self.initialized.store(true, Ordering::Release);
        log::debug!("Renderer initialized");
        Ok(())
    }

    /// Set the framebuffer
    pub fn set_framebuffer(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.frame_buffer = Some(vec![0; (width * height * 4) as usize]);
    }

    /// Clear the framebuffer with a color
    pub fn clear(&mut self, r: u8, g: u8, b: u8, a: u8) {
        if let Some(ref mut fb) = self.frame_buffer {
            for chunk in fb.chunks_mut(4) {
                chunk[0] = b;
                chunk[1] = g;
                chunk[2] = r;
                chunk[3] = a;
            }
        }
    }

    /// Draw a rectangle
    pub fn draw_rect(&mut self, x: i32, y: i32, width: u32, height: u32, r: u8, g: u8, b: u8, a: u8) {
        if let Some(ref mut fb) = self.frame_buffer {
            let pitch = self.width * 4;
            for row in y..y + height as i32 {
                if row < 0 || row >= self.height as i32 {
                    continue;
                }
                let offset = (row * pitch as i32 + x * 4) as usize;
                let end = offset + (width as usize * 4);
                if end > fb.len() {
                    continue;
                }
                for chunk in fb[offset..end].chunks_mut(4) {
                    chunk[0] = b;
                    chunk[1] = g;
                    chunk[2] = r;
                    chunk[3] = a;
                }
            }
        }
    }

    /// Draw a border
    pub fn draw_border(&mut self, x: i32, y: i32, width: u32, height: u32, thickness: u32, r: u8, g: u8, b: u8) {
        // Top
        self.draw_rect(x, y, width, thickness, r, g, b, 255);
        // Bottom
        self.draw_rect(x, y + height as i32 - thickness as i32, width, thickness, r, g, b, 255);
        // Left
        self.draw_rect(x, y, thickness, height, r, g, b, 255);
        // Right
        self.draw_rect(x + width as i32 - thickness as i32, y, thickness, height, r, g, b, 255);
    }

    /// Get the framebuffer
    pub fn framebuffer(&self) -> Option<&[u8]> {
        self.frame_buffer.as_deref()
    }

    /// Get the framebuffer as mutable
    pub fn framebuffer_mut(&mut self) -> Option<&mut [u8]> {
        self.frame_buffer.as_deref_mut()
    }
}