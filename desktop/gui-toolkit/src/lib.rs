//! Syro OS userland framebuffer drawing toolkit.
//!
//! Used by the compositor and its apps. All drawing is direct to the mapped
//! linear framebuffer (32-bit RGB).

#![no_std]

extern crate alloc;

pub mod font;
pub mod texture;

use syro_crt::*;

// Hybrid theme: a Windows-style blue/grey shell with a Linux-style accent.
pub const COLOR_BG: u32 = 0x0f1420;
pub const COLOR_PANEL: u32 = 0x1b2231;
pub const COLOR_PANEL2: u32 = 0x252e42;
pub const COLOR_WINDOW: u32 = 0x151b29;
pub const COLOR_TITLE: u32 = 0x232c40;
pub const COLOR_BORDER: u32 = 0x3a4763;
pub const COLOR_TEXT: u32 = 0xe7edfa;
pub const COLOR_DIM: u32 = 0x93a1bd;
pub const COLOR_ACCENT: u32 = 0x4ea8ff;
pub const COLOR_ACCENT2: u32 = 0x7aa2f7;
pub const COLOR_GREEN: u32 = 0x5ad19a;
pub const COLOR_RED: u32 = 0xff6b7d;
pub const COLOR_YELLOW: u32 = 0xf4c95d;
pub const COLOR_SHADOW: u32 = 0x080b12;

/// Framebuffer surface.
#[derive(Clone, Copy)]
pub struct Screen {
    pub ptr: *mut u32,
    pub width: usize,
    pub height: usize,
    pub stride: usize, // pixels per row
}

impl Screen {
    /// Map the boot framebuffer into this process.
    pub fn new() -> Option<Screen> {
        let info = fb_info();
        if info.width == 0 || info.height == 0 {
            return None;
        }
        let ptr = fb_map();
        if ptr.is_null() {
            return None;
        }
        let width = info.width as usize;
        let height = info.height as usize;
        let pitch = info.pitch as usize;
        // A framebuffer that reports a pitch smaller than one packed row would
        // make every row pointer overlap the previous one and let `clear` and
        // `put` write past the mapping. Fall back to a packed stride instead.
        let stride = if pitch >= width.saturating_mul(4) {
            pitch / 4
        } else {
            width
        };
        if stride < width {
            return None;
        }
        Some(Screen { ptr, width, height, stride })
    }

    #[inline]
    pub fn put(&self, x: usize, y: usize, color: u32) {
        if x < self.width && y < self.height {
            unsafe {
                *self.ptr.add(y * self.stride + x) = color;
            }
        }
    }

    pub fn clear(&self, color: u32) {
        for y in 0..self.height {
            let row = unsafe { core::slice::from_raw_parts_mut(self.ptr.add(y * self.stride), self.width) };
            row.fill(color);
        }
    }

    /// Fill a rectangle, clipped to the screen.
    pub fn fill_rect(&self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        // Saturating addition keeps negative edges from wrapping into a huge
        // usize, which used to make an off-screen-left rectangle fill the row.
        let right = x.saturating_add(w);
        let bottom = y.saturating_add(h);
        if right <= 0 || bottom <= 0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (right as usize).min(self.width);
        let y1 = (bottom as usize).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            let row = unsafe { core::slice::from_raw_parts_mut(self.ptr.add(yy * self.stride), self.width) };
            row[x0..x1].fill(color);
        }
    }

    pub fn frame_rect(&self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.fill_rect(x, y, w, 1, color);
        self.fill_rect(x, y.saturating_add(h - 1), w, 1, color);
        self.fill_rect(x, y, 1, h, color);
        self.fill_rect(x.saturating_add(w - 1), y, 1, h, color);
    }

    /// Fill a rectangle with a vertical two-colour gradient.
    pub fn gradient_rect(&self, x: i32, y: i32, w: i32, h: i32, top: u32, bottom: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let span = (h - 1).max(1) as u64;
        for row in 0..h {
            let t = (row as u64 * 255 / span) as usize;
            self.fill_rect(x, y.saturating_add(row), w, 1, mix(top, bottom, t));
        }
    }

    /// Blend a rectangle toward `color` with strength 0..255.
    ///
    /// Used for wallpaper scrims: a dark or light veil makes white text legible
    /// without hiding the photo behind it.
    pub fn tint_rect(&self, x: i32, y: i32, w: i32, h: i32, color: u32, strength: usize) {
        if w <= 0 || h <= 0 || strength == 0 {
            return;
        }
        let s = strength.min(255);
        let right = x.saturating_add(w);
        let bottom = y.saturating_add(h);
        if right <= 0 || bottom <= 0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (right as usize).min(self.width);
        let y1 = (bottom as usize).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            for xx in x0..x1 {
                unsafe {
                    let p = self.ptr.add(yy * self.stride + xx);
                    *p = mix(*p, color, s);
                }
            }
        }
    }

    /// Fill a rectangle with chamfered corners. Corner pixels are left alone,
    /// so whatever is behind the panel shows through the corners.
    pub fn fill_round_rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let rad = r.min(w / 2).min(h / 2);
        for row in 0..h {
            let inset = if row < rad {
                rad - row
            } else if row >= h - rad {
                row - (h - rad - 1)
            } else {
                0
            };
            self.fill_rect(x + inset, y + row, w - inset * 2, 1, color);
        }
    }

    /// A chamfered panel with a one-pixel border.
    pub fn round_rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, fill: u32, border: u32) {
        self.fill_round_rect(x, y, w, h, r, fill);
        let rad = r.min(w / 2).min(h / 2);
        for row in 0..h {
            let inset = if row < rad {
                rad - row
            } else if row >= h - rad {
                row - (h - rad - 1)
            } else {
                0
            };
            if row == 0 || row == h - 1 {
                self.fill_rect(x + inset, y + row, w - inset * 2, 1, border);
            } else {
                self.fill_rect(x + inset, y + row, 1, 1, border);
                self.fill_rect(x.saturating_add(w - 1 - inset), y + row, 1, 1, border);
            }
        }
    }

    /// Vertical two-colour gradient across the whole surface.
    pub fn gradient(&self, top: u32, bottom: u32) {
        for y in 0..self.height {
            let t = (y * 255 / self.height.max(1)) as i32;
            let r = ((hi(top) + (hi(bottom) - hi(top)) * t / 255) as u32) & 0xff;
            let g = ((gr(top) + (gr(bottom) - gr(top)) * t / 255) as u32) & 0xff;
            let b = ((bl(top) + (bl(bottom) - bl(top)) * t / 255) as u32) & 0xff;
            let row = unsafe { core::slice::from_raw_parts_mut(self.ptr.add(y * self.stride), self.width) };
            row.fill((r << 16) | (g << 8) | b);
        }
    }

    /// Draw a character with the 8x8 font, scaled by `scale`.
    pub fn draw_char(&self, x: i32, y: i32, ch: u8, color: u32, scale: i32) {
        if scale <= 0 {
            return;
        }
        let scale = scale.min(16);
        let idx = if ch < 128 { ch as usize } else { b'?' as usize };
        let glyph = &font::FONT8X8[idx];
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..8 {
                if (bits >> col) & 1 != 0 {
                    self.fill_rect(
                        x.saturating_add(col * scale),
                        y.saturating_add(row as i32 * scale),
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }

    /// Draw a string; returns the x coordinate after the last character.
    pub fn draw_text(&self, x: i32, y: i32, s: &str, color: u32, scale: i32) -> i32 {
        let mut cx = x;
        for b in s.bytes() {
            if b == b'\n' {
                continue;
            }
            self.draw_char(cx, y, b, color, scale);
            cx += 8 * scale;
        }
        cx
    }

    pub fn text_width(s: &str, scale: i32) -> i32 {
        if scale <= 0 {
            return 0;
        }
        (s.len() as i32).saturating_mul(8).saturating_mul(scale.min(16))
    }
}

#[inline]
fn hi(c: u32) -> i32 { ((c >> 16) & 0xff) as i32 }
#[inline]
fn gr(c: u32) -> i32 { ((c >> 8) & 0xff) as i32 }
#[inline]
fn bl(c: u32) -> i32 { (c & 0xff) as i32 }

/// Linear RGB blend. `t` is 0 (first colour) to 255 (second colour).
pub fn mix(a: u32, b: u32, t: usize) -> u32 {
    let t = t.min(255) as i32;
    let r = hi(a) + (hi(b) - hi(a)) * t / 255;
    let g = gr(a) + (gr(b) - gr(a)) * t / 255;
    let blu = bl(a) + (bl(b) - bl(a)) * t / 255;
    ((r.clamp(0, 255) as u32) << 16) | ((g.clamp(0, 255) as u32) << 8) | (blu.clamp(0, 255) as u32)
}

/// A palette-driven button with hover feedback and a subtle top highlight.
pub fn button_themed(
    s: &Screen,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    bg: u32,
    fg: u32,
    border: u32,
    hover: bool,
) {
    let fill = if hover { mix(bg, fg, 26) } else { bg };
    s.round_rect(x, y, w, h, 3, fill, border);
    s.fill_rect(x + 3, y + 1, w - 6, 1, mix(fill, fg, 18));
    let tw = Screen::text_width(label, 1);
    s.draw_text(x + (w - tw) / 2, y + (h - 8) / 2, label, fg, 1);
}

/// Draw a modern flat button with an optional accent fill.
pub fn button(s: &Screen, x: i32, y: i32, w: i32, h: i32, label: &str, active: bool) {
    let bg = if active { COLOR_ACCENT } else { COLOR_PANEL2 };
    let fg = if active { COLOR_SHADOW } else { COLOR_TEXT };
    s.fill_rect(x, y, w, h, bg);
    if !active {
        s.fill_rect(x, y, w, 1, COLOR_BORDER);
    }
    let tw = Screen::text_width(label, 1);
    s.draw_text(x + (w - tw) / 2, y + (h - 16) / 2, label, fg, 1);
}

/// Draw a small flat icon tile (used for app launchers and taskbar buttons).
pub fn tile(s: &Screen, x: i32, y: i32, sz: i32, bg: u32, glyph: &str, fg: u32) {
    s.fill_rect(x, y, sz, sz, bg);
    s.fill_rect(x, y, sz, 1, COLOR_BORDER);
    let tw = Screen::text_width(glyph, 1);
    s.draw_text(x + (sz - tw) / 2, y + (sz - 8) / 2, glyph, fg, 1);
}
