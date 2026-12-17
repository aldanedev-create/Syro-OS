//! PS/2 keyboard + mouse, serial input, tty queue and input event queue.

use syro_abi::{InputEvent, EV_KEY, EV_MOUSE, key};

use crate::serial;
use crate::sync::Global;

const TTY_SIZE: usize = 1024;
const EV_SIZE: usize = 128;

struct Ring<T: Copy + Default> {
    buf: [T; TTY_SIZE],
    head: usize,
    tail: usize,
}

struct EvRing {
    buf: [InputEvent; EV_SIZE],
    head: usize,
    tail: usize,
}

struct KbdState {
    shift: bool,
    ctrl: bool,
    alt: bool,
    ext: bool,
}

struct MouseState {
    pkt: [u8; 3],
    idx: usize,
}

static TTY: Global<Ring<u8>> = Global::new(Ring {
    buf: [0; TTY_SIZE],
    head: 0,
    tail: 0,
});
static EVENTS: Global<EvRing> = Global::new(EvRing {
    buf: [InputEvent {
        kind: 0,
        code: 0,
        ch: 0,
        value: 0,
        dx: 0,
        dy: 0,
    }; EV_SIZE],
    head: 0,
    tail: 0,
});
static KBD: Global<KbdState> = Global::new(KbdState {
    shift: false,
    ctrl: false,
    alt: false,
    ext: false,
});
static MOUSE: Global<MouseState> = Global::new(MouseState { pkt: [0; 3], idx: 0 });

const SCAN_NORMAL: [u8; 128] = [0, 27, 49, 50, 51, 52, 53, 54, 55, 56, 57, 48, 45, 61, 8, 9, 113, 119, 101, 114, 116, 121, 117, 105, 111, 112, 91, 93, 10, 0, 97, 115, 100, 102, 103, 104, 106, 107, 108, 59, 39, 96, 0, 92, 122, 120, 99, 118, 98, 110, 109, 44, 46, 47, 0, 42, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

const SCAN_SHIFT: [u8; 128] = [0, 27, 33, 64, 35, 36, 37, 94, 38, 42, 40, 41, 95, 43, 8, 9, 81, 87, 69, 82, 84, 89, 85, 73, 79, 80, 123, 125, 10, 0, 65, 83, 68, 70, 71, 72, 74, 75, 76, 58, 34, 126, 0, 124, 90, 88, 67, 86, 66, 78, 77, 60, 62, 63, 0, 42, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub fn init() {
    unsafe {
        // Disable both ports
        ps2_cmd(0xAD);
        ps2_cmd(0xA7);
        // Flush output buffer
        for _ in 0..64 {
            if (serial::inb(0x64) & 1) != 0 {
                let _ = serial::inb(0x60);
            }
        }
        // Read config byte
        ps2_cmd(0x20);
        let mut cfg = ps2_read();
        cfg |= 0x01; // IRQ1 keyboard
        cfg |= 0x02; // IRQ12 mouse
        cfg |= 0x40; // translate to scancode set 1
        cfg &= !0x10; // enable keyboard clock
        cfg &= !0x20; // enable aux clock
        ps2_cmd(0x60);
        ps2_write(cfg);
        // Enable aux port
        ps2_cmd(0xA8);
        // Enable keyboard port
        ps2_cmd(0xAE);

        // Mouse: set defaults, enable data reporting
        mouse_cmd(0xF6);
        mouse_cmd(0xF4);
    }
    serial::enable_rx_irq();
}

unsafe fn ps2_wait_write() {
    for _ in 0..100000 {
        unsafe {
            if (serial::inb(0x64) & 2) == 0 {
                return;
            }
        }
        core::hint::spin_loop();
    }
}

unsafe fn ps2_wait_read() {
    for _ in 0..100000 {
        unsafe {
            if (serial::inb(0x64) & 1) != 0 {
                return;
            }
        }
        core::hint::spin_loop();
    }
}

unsafe fn ps2_cmd(cmd: u8) {
    unsafe {
        ps2_wait_write();
        serial::outb(0x64, cmd);
    }
}

unsafe fn ps2_write(data: u8) {
    unsafe {
        ps2_wait_write();
        serial::outb(0x60, data);
    }
}

unsafe fn ps2_read() -> u8 {
    unsafe {
        ps2_wait_read();
        serial::inb(0x60)
    }
}

unsafe fn mouse_cmd(cmd: u8) {
    unsafe {
        ps2_cmd(0xD4);
        ps2_write(cmd);
        let _ack = ps2_read();
    }
}

// ---- TTY queue -------------------------------------------------------------

pub fn tty_push(b: u8) {
    unsafe {
        let r = TTY.m();
        let next = (r.head + 1) % TTY_SIZE;
        if next != r.tail {
            r.buf[r.head] = b;
            r.head = next;
        }
    }
    crate::sched::wake_reason(crate::sched::BlockReason::Tty);
}

pub fn tty_pop() -> Option<u8> {
    unsafe {
        let r = TTY.m();
        if r.head == r.tail {
            None
        } else {
            let b = r.buf[r.tail];
            r.tail = (r.tail + 1) % TTY_SIZE;
            Some(b)
        }
    }
}

pub fn tty_has_data() -> bool {
    unsafe {
        let r = TTY.r();
        r.head != r.tail
    }
}

pub fn push_event(ev: InputEvent) {
    unsafe {
        let r = EVENTS.m();
        let next = (r.head + 1) % EV_SIZE;
        if next != r.tail {
            r.buf[r.head] = ev;
            r.head = next;
        }
    }
}

pub fn poll_event(out: &mut InputEvent) -> bool {
    unsafe {
        let r = EVENTS.m();
        if r.head == r.tail {
            false
        } else {
            *out = r.buf[r.tail];
            r.tail = (r.tail + 1) % EV_SIZE;
            true
        }
    }
}

// ---- Serial input ----------------------------------------------------------

pub fn on_serial_irq() {
    while let Some(b) = serial::try_read() {
        let b = if b == b'\r' { b'\n' } else { b };
        tty_push(b);
    }
}

pub fn poll_serial() {
    while let Some(b) = serial::try_read() {
        let b = if b == b'\r' { b'\n' } else { b };
        tty_push(b);
    }
}

// ---- Keyboard --------------------------------------------------------------

fn emit_key(code: u32, ch: u32, pressed: bool) {
    push_event(InputEvent {
        kind: EV_KEY,
        code,
        ch,
        value: if pressed { 1 } else { 0 },
        dx: 0,
        dy: 0,
    });
}

pub fn on_keyboard_irq() {
    let status = unsafe { serial::inb(0x64) };
    if (status & 1) == 0 {
        return;
    }
    let sc = unsafe { serial::inb(0x60) };
    handle_scancode(sc);
}

fn handle_scancode(sc: u8) {
    unsafe {
        let kbd = KBD.m();
        if sc == 0xE0 {
            kbd.ext = true;
            return;
        }
        let ext = kbd.ext;
        kbd.ext = false;
        let released = (sc & 0x80) != 0;
        let code = sc & 0x7F;

        if code == 0x2A || code == 0x36 {
            kbd.shift = !released;
            return;
        }
        if code == 0x1D {
            kbd.ctrl = !released;
            return;
        }
        if code == 0x38 {
            kbd.alt = !released;
            return;
        }

        if ext {
            if released {
                return;
            }
            let (keycode, seq): (u32, &[u8]) = match code {
                0x48 => (key::UP, b"\x1b[A"),
                0x50 => (key::DOWN, b"\x1b[B"),
                0x4D => (key::RIGHT, b"\x1b[C"),
                0x4B => (key::LEFT, b"\x1b[D"),
                0x47 => (key::HOME, b"\x1b[H"),
                0x4F => (key::END, b"\x1b[F"),
                0x53 => (key::DELETE, b"\x1b[3~"),
                0x49 => (key::PAGEUP, b"\x1b[5~"),
                0x51 => (key::PAGEDOWN, b"\x1b[6~"),
                _ => return,
            };
            emit_key(keycode, 0, true);
            for b in seq {
                tty_push(*b);
            }
            return;
        }

        match code {
            0x3B => { if !released { emit_key(key::F1, 0, true); } return; }
            0x3C => { if !released { emit_key(key::F2, 0, true); } return; }
            0x3D => { if !released { emit_key(key::F3, 0, true); } return; }
            0x3E => { if !released { emit_key(key::F4, 0, true); } return; }
            0x3F => { if !released { emit_key(key::F5, 0, true); } return; }
            0x44 => { if !released { emit_key(key::F10, 0, true); } return; }
            0x57 => { if !released { emit_key(key::F11, 0, true); } return; }
            0x58 => { if !released { emit_key(key::F12, 0, true); } return; }
            _ => {}
        }

        if released {
            return;
        }

        let ch = if kbd.shift {
            SCAN_SHIFT[code as usize]
        } else {
            SCAN_NORMAL[code as usize]
        };
        if ch == 0 {
            return;
        }
        let keycode = match ch {
            b'\n' => key::ENTER,
            8 => key::BACKSPACE,
            b'\t' => key::TAB,
            27 => key::ESC,
            _ => 0,
        };
        if kbd.ctrl {
            // Ctrl+L clears the screen, Ctrl+C ignored.
            if ch == b'l' || ch == b'L' {
                crate::console::clear();
            }
        }
        emit_key(keycode, ch as u32, true);
        tty_push(ch);
    }
}

// ---- Mouse -----------------------------------------------------------------

pub fn on_mouse_irq() {
    let status = unsafe { serial::inb(0x64) };
    if (status & 0x21) != 0x21 {
        return;
    }
    let b = unsafe { serial::inb(0x60) };
    unsafe {
        let m = MOUSE.m();
        if m.idx == 0 && (b & 0x08) == 0 {
            return;
        }
        m.pkt[m.idx] = b;
        m.idx += 1;
        if m.idx == 3 {
            m.idx = 0;
            let p = m.pkt;
            let dx = p[1] as i8 as i32;
            let dy = -(p[2] as i8 as i32);
            let buttons = (p[0] & 0x07) as i32;
            push_event(InputEvent {
                kind: EV_MOUSE,
                code: 0,
                ch: 0,
                value: buttons,
                dx,
                dy,
            });
        }
    }
}
