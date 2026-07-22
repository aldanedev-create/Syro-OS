//! Framebuffer management for UEFI bootloader
//!
//! This module handles graphics initialization and framebuffer
//! management for the Syro OS bootloader.

use uefi::prelude::*;
use uefi::table::boot::BootServices;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat, Mode};
use uefi::proto::console::gop::BltOp;
use uefi::Status;

use core::slice;
use core::ptr;

/// Framebuffer information structure
#[derive(Debug, Clone, Copy)]
pub struct FramebufferInfo {
    /// Physical address of the framebuffer
    pub address: u64,
    /// Width in pixels
    pub width: u32,
    /// Height in pixels
    pub height: u32,
    /// Pitch in bytes
    pub pitch: u32,
    /// Bits per pixel
    pub bpp: u8,
    /// Pixel format
    pub pixel_format: PixelFormat,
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
    pub fn new(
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
            pixel_format: PixelFormat::Rgb,
            red_mask: 0,
            green_mask: 0,
            blue_mask: 0,
            red_shift: 0,
            green_shift: 0,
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

    /// Get framebuffer as a slice
    pub fn as_slice(&self) -> Option<&[u8]> {
        if !self.is_valid() {
            return None;
        }
        unsafe {
            Some(slice::from_raw_parts(
                self.address as *const u8,
                self.size(),
            ))
        }
    }

    /// Get framebuffer as a mutable slice
    pub fn as_mut_slice(&mut self) -> Option<&mut [u8]> {
        if !self.is_valid() {
            return None;
        }
        unsafe {
            Some(slice::from_raw_parts_mut(
                self.address as *mut u8,
                self.size(),
            ))
        }
    }

    /// Calculate pixel offset
    pub fn pixel_offset(&self, x: u32, y: u32) -> usize {
        (y * self.pitch + x * (self.bpp / 8)) as usize
    }

    /// Set a pixel color (RGB)
    pub fn set_pixel(&mut self, x: u32, y: u32, r: u8, g: u8, b: u8) {
        if x >= self.width || y >= self.height {
            return;
        }

        let offset = self.pixel_offset(x, y);
        if let Some(frame) = self.as_mut_slice() {
            let bpp = self.bpp / 8;
            let dest = &mut frame[offset..offset + bpp as usize];

            match self.pixel_format {
                PixelFormat::Rgb => {
                    dest[0] = b;
                    dest[1] = g;
                    dest[2] = r;
                }
                PixelFormat::Bgr => {
                    dest[0] = r;
                    dest[1] = g;
                    dest[2] = b;
                }
                _ => {
                    // Generic RGB
                    dest[0] = b;
                    dest[1] = g;
                    dest[2] = r;
                }
            }
        }
    }

    /// Clear the framebuffer with a color
    pub fn clear(&mut self, r: u8, g: u8, b: u8) {
        if let Some(frame) = self.as_mut_slice() {
            let pixel_size = self.bpp / 8;
            let pitch_size = self.pitch as usize;

            for y in 0..self.height {
                for x in 0..self.width {
                    let offset = y * pitch_size + x * pixel_size as usize;
                    if offset + pixel_size as usize <= frame.len() {
                        match self.pixel_format {
                            PixelFormat::Rgb => {
                                frame[offset] = b;
                                frame[offset + 1] = g;
                                frame[offset + 2] = r;
                            }
                            PixelFormat::Bgr => {
                                frame[offset] = r;
                                frame[offset + 1] = g;
                                frame[offset + 2] = b;
                            }
                            _ => {
                                frame[offset] = b;
                                frame[offset + 1] = g;
                                frame[offset + 2] = r;
                            }
                        }
                    }
                }
            }
        }
    }

    /// Draw a rectangle
    pub fn draw_rect(&mut self, x: u32, y: u32, w: u32, h: u32, r: u8, g: u8, b: u8) {
        for row in y..(y + h).min(self.height) {
            for col in x..(x + w).min(self.width) {
                self.set_pixel(col, row, r, g, b);
            }
        }
    }

    /// Draw a filled rectangle with border
    pub fn draw_rect_border(&mut self, x: u32, y: u32, w: u32, h: u32, 
                           fill_r: u8, fill_g: u8, fill_b: u8,
                           border_r: u8, border_g: u8, border_b: u8,
                           border_width: u32) {
        // Fill rectangle
        self.draw_rect(x + border_width, y + border_width, 
                       w - border_width * 2, h - border_width * 2,
                       fill_r, fill_g, fill_b);

        // Draw borders
        for i in 0..border_width {
            // Top
            self.draw_rect(x + i, y + i, w - i * 2, 1, border_r, border_g, border_b);
            // Bottom
            self.draw_rect(x + i, y + h - i - 1, w - i * 2, 1, border_r, border_g, border_b);
            // Left
            self.draw_rect(x + i, y + i, 1, h - i * 2, border_r, border_g, border_b);
            // Right
            self.draw_rect(x + w - i - 1, y + i, 1, h - i * 2, border_r, border_g, border_b);
        }
    }
}

/// Initialize graphics and get framebuffer
pub fn init_graphics(boot_services: &BootServices) -> Result<FramebufferInfo, Status> {
    // Find the GOP protocol
    let handles = boot_services
        .find_handles::<GraphicsOutput>()
        .map_err(|_| Status::NOT_FOUND)?;

    if handles.is_empty() {
        return Err(Status::NOT_FOUND);
    }

    // Try to get graphics output from the first handle
    for handle in handles {
        if let Ok(gop) = boot_services
            .open_protocol_exclusive::<GraphicsOutput>(handle)
        {
            let mut framebuffer = unsafe { gop.frame_buffer() };
            let info = gop.current_mode_info();

            // Try to set a mode if current mode is invalid
            if info.resolution().0 == 0 || info.resolution().1 == 0 {
                if let Ok(mode) = set_best_mode(&gop) {
                    framebuffer = unsafe { gop.frame_buffer() };
                    let info = gop.current_mode_info();
                    return create_framebuffer_info(&framebuffer, info);
                }
                continue;
            }

            return create_framebuffer_info(&framebuffer, info);
        }
    }

    Err(Status::NOT_FOUND)
}

/// Set the best graphics mode
fn set_best_mode(gop: &GraphicsOutput) -> Result<usize, Status> {
    let modes = gop.modes();

    // Preferred modes (highest to lowest priority)
    let preferred = [
        (1920, 1080),
        (1600, 900),
        (1366, 768),
        (1280, 720),
        (1024, 768),
        (800, 600),
    ];

    // Try to find preferred modes
    for (i, mode) in modes.enumerate() {
        let info = mode.info();
        let (width, height) = info.resolution();

        for (pw, ph) in preferred {
            if width == pw && height == ph && info.pixel_format() == PixelFormat::Rgb {
                return gop.set_mode(&mode).map(|_| i);
            }
        }
    }

    // Try to find any mode
    for (i, mode) in modes.enumerate() {
        let info = mode.info();
        let (width, height) = info.resolution();
        if width >= 800 && height >= 600 && info.pixel_format() == PixelFormat::Rgb {
            return gop.set_mode(&mode).map(|_| i);
        }
    }

    Err(Status::UNSUPPORTED)
}

/// Create framebuffer info from GOP
fn create_framebuffer_info(
    framebuffer: &uefi::proto::console::gop::FrameBuffer,
    info: &uefi::proto::console::gop::ModeInfo,
) -> Result<FramebufferInfo, Status> {
    let (width, height) = info.resolution();
    let stride = info.stride();
    let pixel_format = info.pixel_format();

    let bpp = match pixel_format {
        PixelFormat::Rgb | PixelFormat::Bgr => 24,
        PixelFormat::Rgba | PixelFormat::Bgra => 32,
        _ => 32,
    };

    let pitch = stride * (bpp / 8);

    let mut fb_info = FramebufferInfo::new(
        framebuffer.as_mut_ptr() as u64,
        width,
        height,
        pitch,
        bpp as u8,
    );

    fb_info.pixel_format = pixel_format;

    // Set color masks based on pixel format
    match pixel_format {
        PixelFormat::Rgb => {
            fb_info.red_mask = 0x00ff0000;
            fb_info.green_mask = 0x0000ff00;
            fb_info.blue_mask = 0x000000ff;
            fb_info.red_shift = 16;
            fb_info.green_shift = 8;
            fb_info.blue_shift = 0;
        }
        PixelFormat::Bgr => {
            fb_info.red_mask = 0x000000ff;
            fb_info.green_mask = 0x0000ff00;
            fb_info.blue_mask = 0x00ff0000;
            fb_info.red_shift = 0;
            fb_info.green_shift = 8;
            fb_info.blue_shift = 16;
        }
        _ => {
            fb_info.red_mask = 0x00ff0000;
            fb_info.green_mask = 0x0000ff00;
            fb_info.blue_mask = 0x000000ff;
            fb_info.red_shift = 16;
            fb_info.green_shift = 8;
            fb_info.blue_shift = 0;
        }
    }

    // Clear the framebuffer to black
    let mut fb = fb_info;
    fb.clear(0, 0, 0);

    Ok(fb_info)
}

/// Draw the Syro OS boot logo
pub fn draw_logo(framebuffer: &mut FramebufferInfo) {
    // Draw a simple logo with a geometric design
    let center_x = framebuffer.width / 2;
    let center_y = framebuffer.height / 2;

    // Draw a diamond shape
    let size = 60;

    // Diamond points
    let points = [
        (center_x, center_y - size), // Top
        (center_x + size, center_y), // Right
        (center_x, center_y + size), // Bottom
        (center_x - size, center_y), // Left
    ];

    // Draw diamond with color gradient
    for i in 0..size {
        let ratio = i as f32 / size as f32;
        let r = (64.0 + 128.0 * ratio) as u8;
        let g = (128.0 + 64.0 * (1.0 - ratio)) as u8;
        let b = (200.0 - 100.0 * ratio) as u8;

        let x1 = center_x - i;
        let y1 = center_y - i;
        let x2 = center_x + i;
        let y2 = center_y + i;

        framebuffer.draw_rect(
            x1 as u32, y1 as u32,
            (i * 2) as u32, (i * 2) as u32,
            r, g, b,
        );
    }

    // Draw "Syro OS" text (simplified with filled rectangles)
    let text_y = center_y + size + 20;
    let text_start = center_x - 120;
    let letter_height = 30;
    let letter_width = 20;
    let spacing = 5;

    // Draw S
    framebuffer.draw_rect(text_start, text_y, letter_width, letter_height, 255, 255, 255);
    framebuffer.draw_rect(text_start, text_y, letter_width, 5, 0, 0, 0);
    framebuffer.draw_rect(text_start, text_y + letter_height - 5, letter_width, 5, 0, 0, 0);

    // Draw y (simplified)
    let y_start = text_start + letter_width + spacing;
    framebuffer.draw_rect(y_start, text_y, 5, letter_height, 255, 255, 255);
    framebuffer.draw_rect(y_start + 5, text_y + letter_height - 10, 10, 5, 255, 255, 255);

    // Draw r
    let r_start = y_start + letter_width + spacing;
    framebuffer.draw_rect(r_start, text_y, 5, letter_height, 255, 255, 255);
    framebuffer.draw_rect(r_start + 5, text_y, 15, 5, 255, 255, 255);
    framebuffer.draw_rect(r_start + 5, text_y + 12, 15, 5, 255, 255, 255);

    // Draw o
    let o_start = r_start + letter_width + spacing;
    framebuffer.draw_rect(o_start + 2, text_y + 2, letter_width - 4, letter_height - 4, 255, 255, 255);
    framebuffer.draw_rect(o_start + 5, text_y + 5, letter_width - 10, letter_height - 10, 0, 0, 0);

    // Draw space
    let space = o_start + letter_width + spacing;

    // Draw O
    let o2_start = space + spacing;
    framebuffer.draw_rect(o2_start + 2, text_y + 2, letter_width - 4, letter_height - 4, 255, 255, 255);
    framebuffer.draw_rect(o2_start + 5, text_y + 5, letter_width - 10, letter_height - 10, 0, 0, 0);

    // Draw S
    let s2_start = o2_start + letter_width + spacing;
    framebuffer.draw_rect(s2_start, text_y, letter_width, letter_height, 255, 255, 255);
    framebuffer.draw_rect(s2_start, text_y, letter_width, 5, 0, 0, 0);
    framebuffer.draw_rect(s2_start, text_y + letter_height - 5, letter_width, 5, 0, 0, 0);

    // Draw subtitle
    let subtitle_y = text_y + letter_height + 20;
    let subtitle = "Rust-first desktop operating system";
    let subtitle_start = center_x - (subtitle.len() as u32 * 6) / 2;

    // Draw simple dots for each character
    for (i, _) in subtitle.chars().enumerate() {
        let x = subtitle_start + i as u32 * 6;
        let y = subtitle_y + (i as u32 % 3) * 3;
        framebuffer.set_pixel(x, y, 100, 200, 255);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_framebuffer_info() {
        let fb = FramebufferInfo::new(0x1000, 1024, 768, 4096, 32);
        assert!(fb.is_valid());
        assert_eq!(fb.size(), 4096 * 768);
        assert_eq!(fb.pixel_offset(100, 100), 100 * 4 + 100 * 4096);
    }
}