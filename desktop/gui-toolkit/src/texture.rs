//! Compact indexed-colour textures for the Syro desktop.
//!
//! SYRTEX01 format (produced by tools/gen_assets.py):
//!   magic[8] | width:u16 LE | height:u16 LE | palette[256 * 3] | indices[w * h]
//!
//! The palette and pixels are kept in owned buffers so textures can be loaded
//! once at startup from `/system/share/assets/` and drawn every frame.

use alloc::vec::Vec;
use syro_crt::read_file;

use crate::Screen;

pub struct Texture {
    pub width: usize,
    pub height: usize,
    palette: Vec<u32>,
    pixels: Vec<u8>,
}

impl Texture {
    /// Load a SYRTEX01 texture from a file in the initrd.
    pub fn load(path: &str) -> Option<Texture> {
        let data = read_file(path).ok()?;
        Self::parse(&data)
    }

    /// Decode a SYRTEX01 byte slice.
    pub fn parse(data: &[u8]) -> Option<Texture> {
        if data.len() < 12 || &data[..8] != b"SYRTEX01" {
            return None;
        }
        let width = u16::from_le_bytes([data[8], data[9]]) as usize;
        let height = u16::from_le_bytes([data[10], data[11]]) as usize;
        // Reject absurd dimensions before any arithmetic on them. A corrupt
        // index file must not be able to drive a multi-gigabyte allocation.
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return None;
        }
        let pal_end: usize = 12 + 256 * 3;
        let pixels = width.checked_mul(height)?;
        let pix_end = pal_end.checked_add(pixels)?;
        if data.len() < pix_end {
            return None;
        }
        let mut palette = Vec::with_capacity(256);
        for i in 0..256 {
            let o = 12 + i * 3;
            palette.push(((data[o] as u32) << 16) | ((data[o + 1] as u32) << 8) | data[o + 2] as u32);
        }
        Some(Texture {
            width,
            height,
            palette,
            pixels: data[pal_end..pix_end].to_vec(),
        })
    }

    #[inline]
    fn color_at(&self, x: usize, y: usize) -> u32 {
        let idx = self.pixels[y * self.width + x] as usize;
        self.palette[idx]
    }

    /// Draw the texture into a rectangle, nearest-neighbour scaled.
    pub fn draw(&self, s: &Screen, x: i32, y: i32, w: i32, h: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        for dy in 0..h as usize {
            let sy = (dy * self.height / h as usize).min(self.height - 1);
            for dx in 0..w as usize {
                let sx = (dx * self.width / w as usize).min(self.width - 1);
                s.put(
                    x.saturating_add(dx as i32) as usize,
                    y.saturating_add(dy as i32) as usize,
                    self.color_at(sx, sy),
                );
            }
        }
    }

    /// Draw as a desktop wallpaper: cover the surface, preserving aspect ratio.
    pub fn draw_cover(&self, s: &Screen) {
        let sw = s.width as f64;
        let sh = s.height as f64;
        let tw = self.width as f64;
        let th = self.height as f64;
        let scale = if sw / tw > sh / th { sw / tw } else { sh / th };
        let dw = (tw * scale) as i64;
        let dh = (th * scale) as i64;
        if dw <= 0 || dh <= 0 {
            return;
        }
        let ox = (s.width as i64 - dw) / 2;
        let oy = (s.height as i64 - dh) / 2;
        for sy in 0..s.height as i64 {
            let ty = ((sy - oy) * self.height as i64 / dh).clamp(0, self.height as i64 - 1) as usize;
            for sx in 0..s.width as i64 {
                let tx = ((sx - ox) * self.width as i64 / dw).clamp(0, self.width as i64 - 1) as usize;
                s.put(sx as usize, sy as usize, self.color_at(tx, ty));
            }
        }
    }
}
