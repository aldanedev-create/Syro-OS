//! Syro's first freestanding kernel stage.
//!
//! The UEFI loader links this crate directly into `BOOTX64.EFI`.  Keeping the
//! kernel entry in a library makes the handoff explicit and avoids treating a
//! host executable or a firmware return code as a successful boot.

#![no_std]
#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

use core::arch::asm;
use core::fmt::{self, Write};

use syro_boot_protocol::BootInfoV1;

const COM1: u16 = 0x3f8;
const DATA: u16 = 0;
const INTERRUPT_ENABLE: u16 = 1;
const FIFO_CONTROL: u16 = 2;
const LINE_CONTROL: u16 = 3;
const MODEM_CONTROL: u16 = 4;
const LINE_STATUS: u16 = 5;
const TRANSMITTER_EMPTY: u8 = 1 << 5;

macro_rules! serial_println {
    ($($arg:tt)*) => {{
        let _ = writeln!(SerialWriter, $($arg)*);
    }};
}

/// Enter the Syro kernel after the UEFI boot services have been terminated.
///
/// # Safety
///
/// The loader must pass a pointer to a live [`BootInfoV1`] that remains valid
/// for the duration of this call. The CPU must already be in 64-bit mode with
/// an identity-mapped view of the memory used by the kernel.
pub unsafe fn kernel_main(boot_info: *const BootInfoV1) -> ! {
    serial_init();
    serial_println!("Syro OS kernel starting");

    if boot_info.is_null() {
        serial_println!("Boot protocol error: missing boot information");
        halt();
    }

    // SAFETY: The loader-to-kernel ABI requires a valid BootInfoV1 pointer.
    let boot_info = unsafe { &*boot_info };
    if boot_info.validate().is_err() {
        serial_println!("Boot protocol error: invalid boot information");
        halt();
    }

    serial_println!("Boot protocol initialized");
    if boot_info.memory_map_entries != 0 {
        serial_println!("Memory map received");
    } else {
        serial_println!("Memory map unavailable");
    }

    if boot_info.framebuffer_addr != 0 {
        serial_println!("Framebuffer detected");
    } else {
        serial_println!("Framebuffer unavailable");
    }

    serial_println!("Kernel initialization complete");
    halt();
}

fn serial_init() {
    // SAFETY: These I/O port accesses target the conventional COM1 UART on
    // x86_64 machines before interrupts are enabled.
    unsafe {
        outb(COM1 + INTERRUPT_ENABLE, 0);
        outb(COM1 + LINE_CONTROL, 0x80);
        outb(COM1 + DATA, 1);
        outb(COM1 + INTERRUPT_ENABLE, 0);
        outb(COM1 + LINE_CONTROL, 0x03);
        outb(COM1 + FIFO_CONTROL, 0xc7);
        outb(COM1 + MODEM_CONTROL, 0x0b);
    }
}

fn halt() -> ! {
    loop {
        // SAFETY: `hlt` is valid at the kernel privilege level after boot.
        unsafe { asm!("hlt", options(nomem, nostack, preserves_flags)) };
    }
}

fn serial_write_byte(byte: u8) {
    // SAFETY: COM1 was initialized by `serial_init`.
    unsafe {
        while inb(COM1 + LINE_STATUS) & TRANSMITTER_EMPTY == 0 {
            core::hint::spin_loop();
        }
        outb(COM1 + DATA, byte);
    }
}

struct SerialWriter;

impl Write for SerialWriter {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            if byte == b'\n' {
                serial_write_byte(b'\r');
            }
            serial_write_byte(byte);
        }
        Ok(())
    }
}

/// Read an x86 I/O port.
///
/// # Safety
///
/// The caller must ensure the port belongs to a device that can be read at the
/// current privilege level.
unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: The caller upholds the I/O port access preconditions.
    unsafe {
        asm!(
            "in al, dx",
            in("dx") port,
            out("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}

/// Write an x86 I/O port.
///
/// # Safety
///
/// The caller must ensure the port belongs to a device that can be written at
/// the current privilege level.
unsafe fn outb(port: u16, value: u8) {
    // SAFETY: The caller upholds the I/O port access preconditions.
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}
