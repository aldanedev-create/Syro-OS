//! Framebuffer text console (8x16 cells, 8x8 font doubled vertically).

use core::fmt;

use crate::font::FONT8X8;
use crate::serial;
use crate::sync::Global;

pub const CELL_W: u32 = 8;
pub const CELL_H: u32 = 16;

pub const COLOR_BLACK: u32 = 0x000000;
pub const COLOR_WHITE: u32 = 0xE8E8E8;
pub const COLOR_GRAY: u32 = 0x9A9A9A;
pub const COLOR_CYAN: u32 = 0x4FD6E8;
pub const COLOR_GREEN: u32 = 0x58D68D;
pub const COLOR_YELLOW: u32 = 0xF4D03F;
pub const COLOR_RED: u32 = 0xE74C3C;
pub const COLOR_BLUE: u32 = 0x1B2A4A;

#[derive(Clone, Copy)]
pub struct Console {
    pub addr: usize,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub bpp: u32,
    pub cols: u32,
    pub rows: u32,
    pub cx: u32,
    pub cy: u32,
    pub fg: u32,
    pub bg: u32,
    pub fb_enabled: bool,
    pub ready: bool,
}

static CONSOLE: Global<Console> = Global::new(Console {
    addr: 0,
    width: 0,
    height: 0,
    pitch: 0,
    bpp: 0,
    cols: 0,
    rows: 0,
    cx: 0,
    cy: 0,
    fg: COLOR_WHITE,
    bg: 0x0B1020,
    fb_enabled: true,
    ready: false,
});

pub fn init(addr: usize, width: u32, height: u32, pitch: u32, bpp: u32) {
    unsafe {
        let c = CONSOLE.m();
        if addr == 0 || width < 640 || height < 400 || pitch == 0 {
            c.ready = false;
            return;
        }
        c.addr = addr;
        c.width = width;
        c.height = height;
        c.pitch = pitch;
        c.bpp = bpp;
        c.cols = width / CELL_W;
        c.rows = height / CELL_H;
        c.cx = 0;
        c.cy = 0;
        c.fg = COLOR_WHITE;
        c.bg = 0x0B1020;
        c.fb_enabled = true;
        c.ready = true;
        clear();
    }
}

pub fn is_ready() -> bool {
    unsafe { CONSOLE.r().ready }
}

pub fn set_fb_enabled(on: bool) {
    unsafe {
        CONSOLE.m().fb_enabled = on;
    }
}

pub fn fb_enabled() -> bool {
    unsafe { CONSOLE.r().fb_enabled }
}

pub fn dimensions() -> (u32, u32, u32) {
    unsafe {
        let c = CONSOLE.r();
        (c.width, c.height, c.pitch)
    }
}

#[inline]
pub fn put_pixel(x: u32, y: u32, color: u32) {
    unsafe {
        let c = CONSOLE.r();
        if !c.ready || x >= c.width || y >= c.height {
            return;
        }
        let p = (c.addr as *mut u8).add((y * c.pitch + x * 4) as usize) as *mut u32;
        core::ptr::write_volatile(p, color);
    }
}

pub fn fill_rect(x: u32, y: u32, w: u32, h: u32, color: u32) {
    unsafe {
        let c = CONSOLE.r();
        if !c.ready {
            return;
        }
        let x0 = x.min(c.width);
        let y0 = y.min(c.height);
        let x1 = (x + w).min(c.width);
        let y1 = (y + h).min(c.height);
        for yy in y0..y1 {
            let row = (c.addr as *mut u8).add((yy * c.pitch) as usize) as *mut u32;
            for xx in x0..x1 {
                core::ptr::write_volatile(row.add(xx as usize), color);
            }
        }
    }
}

pub fn clear() {
    unsafe {
        let c = CONSOLE.r();
        if !c.ready {
            return;
        }
        let bg = c.bg;
        fill_rect(0, 0, c.width, c.height, bg);
        CONSOLE.m().cx = 0;
        CONSOLE.m().cy = 0;
    }
}

pub fn draw_glyph(x: u32, y: u32, ch: u8, fg: u32, bg: u32) {
    let idx = if ch < 128 { ch as usize } else { b'?' as usize };
    let glyph = &FONT8X8[idx];
    for row in 0..8u32 {
        let bits = glyph[row as usize];
        for col in 0..8u32 {
            let on = (bits >> col) & 1 != 0;
            let color = if on { fg } else { bg };
            put_pixel(x + col, y + row * 2, color);
            put_pixel(x + col, y + row * 2 + 1, color);
        }
    }
}

pub fn draw_char_at(col: u32, row: u32, ch: u8, fg: u32, bg: u32) {
    draw_glyph(col * CELL_W, row * CELL_H, ch, fg, bg);
}

fn scroll() {
    unsafe {
        let c = CONSOLE.r();
        if !c.ready {
            return;
        }
        let line_bytes = (c.rows * CELL_H) as usize * c.pitch as usize;
        let src = (c.addr as *const u8).add(CELL_H as usize * c.pitch as usize);
        let dst = c.addr as *mut u8;
        core::ptr::copy(src, dst, line_bytes - CELL_H as usize * c.pitch as usize);
        let bottom_y = (c.rows - 1) * CELL_H;
        let bg = c.bg;
        fill_rect(0, bottom_y, c.width, CELL_H, bg);
        CONSOLE.m().cy = c.rows - 1;
    }
}

fn putc_fb(byte: u8) {
    unsafe {
        let c = CONSOLE.r();
        if !c.ready || !c.fb_enabled {
            return;
        }
        match byte {
            b'\n' => {
                let m = CONSOLE.m();
                m.cx = 0;
                m.cy += 1;
                if m.cy >= m.rows {
                    scroll();
                }
            }
            b'\r' => {
                CONSOLE.m().cx = 0;
            }
            8 => {
                let m = CONSOLE.m();
                if m.cx > 0 {
                    m.cx -= 1;
                    let (cx, cy, fg, bg) = (m.cx, m.cy, m.fg, m.bg);
                    draw_glyph(cx * CELL_W, cy * CELL_H, b' ', fg, bg);
                }
            }
            b'\t' => {
                let m = CONSOLE.m();
                let next = (m.cx / 8 + 1) * 8;
                while m.cx < next {
                    let (cx, cy, fg, bg) = (m.cx, m.cy, m.fg, m.bg);
                    draw_glyph(cx * CELL_W, cy * CELL_H, b' ', fg, bg);
                    m.cx += 1;
                }
            }
            _ => {
                let m = CONSOLE.m();
                let (cx, cy, fg, bg) = (m.cx, m.cy, m.fg, m.bg);
                draw_glyph(cx * CELL_W, cy * CELL_H, byte, fg, bg);
                m.cx += 1;
                if m.cx >= m.cols {
                    m.cx = 0;
                    m.cy += 1;
                    if m.cy >= m.rows {
                        scroll();
                    }
                }
            }
        }
    }
}

pub fn set_color(fg: u32, bg: u32) {
    unsafe {
        let m = CONSOLE.m();
        m.fg = fg;
        m.bg = bg;
    }
}

pub fn putc(byte: u8) {
    putc_fb(byte);
    serial::putc(byte);
}

pub fn write_str(s: &str) {
    for b in s.bytes() {
        putc(b);
    }
}

pub struct ConsoleWriter;

impl fmt::Write for ConsoleWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write_str(s);
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    let _ = fmt::Write::write_fmt(&mut ConsoleWriter, args);
}

/// Panic screen drawn directly on the framebuffer.
pub fn panic_screen(msg: &str, rip: u64, rsp: u64, cr2: u64, vector: u64) {
    unsafe {
        let m = CONSOLE.m();
        if m.ready {
            m.fb_enabled = true;
            m.fg = COLOR_WHITE;
            m.bg = 0x3A0A0A;
        }
    }
    clear();
    let _ = fmt::Write::write_fmt(
        &mut ConsoleWriter,
        format_args!(
            "\n  SYRO OS KERNEL PANIC\n  ====================\n\n  {}\n\n  vector={:#x} rip={:#x} rsp={:#x} cr2={:#x}\n\n  System halted. Reset the machine to reboot.\n",
            msg, vector, rip, rsp, cr2
        ),
    );
}
