//! Syro OS kernel entry and initialization sequence.
//!
//! The UEFI loader links this crate into `BOOTX64.EFI` and calls
//! [`kernel_main`] after `ExitBootServices` with a [`BootInfoV1`] pointer.

#![no_std]
#![feature(alloc_error_handler)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(static_mut_refs)]

extern crate alloc;

mod acpi;
mod console;
mod cpu;
mod elf;
mod font;
mod fs;
mod input;
mod ipc;
mod mem;
mod net;
mod sched;
mod serial;
mod sync;
mod syscall;
mod virtio;

use core::alloc::Layout;
use core::fmt;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use syro_boot_protocol::BootInfoV1;

pub static BOOT_FB_ADDR: AtomicU64 = AtomicU64::new(0);
pub static BOOT_FB_END: AtomicU64 = AtomicU64::new(0);

#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => {{
        $crate::console::_print(format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! kprintln {
    () => { $crate::console::_print(format_args!("\n")) };
    ($($arg:tt)*) => {{
        $crate::console::_print(format_args!("{}\n", format_args!($($arg)*)));
    }};
}

#[alloc_error_handler]
fn alloc_error(layout: Layout) -> ! {
    kprintln!("[kernel] allocation error: size={} align={}", layout.size(), layout.align());
    panic_halt_str("kernel heap exhausted");
}

/// Set once the kernel has taken over from the loader.
pub static KERNEL_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Panic reporting entry used by the linked panic handler.
pub fn panic_report(info: &PanicInfo) -> ! {
    kprintln!("[kernel] PANIC: {}", info);
    console::panic_screen("kernel panic", 0, 0, 0, 0);
    loop {
        cpu::cli();
        cpu::hlt();
    }
}

fn panic_halt_str(msg: &str) -> ! {
    console::panic_screen(msg, 0, 0, 0, 0);
    loop {
        cpu::cli();
        cpu::hlt();
    }
}

/// Kernel entry point called by the UEFI loader.
///
/// # Safety
/// `boot_info` must point to a valid `BootInfoV1` that remains readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kernel_main(boot_info: *const BootInfoV1) -> ! {
    serial::init();
    KERNEL_ACTIVE.store(true, Ordering::Relaxed);
    serial::_print(format_args!("Syro OS kernel 0.1.0 (x86_64)\n"));

    if boot_info.is_null() {
        serial::_print(format_args!("boot protocol error: null boot info\n"));
        halt_loop();
    }
    let bi = unsafe { &*boot_info };
    if bi.magic != 0xDEAD_BEEF || bi.version != 1 {
        serial::_print(format_args!(
            "boot protocol error: ptr={:p} magic={:#x} version={:#x} size={}\n",
            boot_info, bi.magic, bi.version, bi.size
        ));
        halt_loop();
    }

    // Copy memory map into static storage before the heap exists.
    static mut EARLY_REGIONS: [mem::Region; 128] = [mem::Region { base: 0, len: 0, kind: 0 }; 128];
    let mut nregions = 0usize;
    if bi.memory_map_addr != 0 && bi.memory_map_entries > 0 {
        let count = bi.memory_map_entries.min(128);
        unsafe {
            let ptr = bi.memory_map_addr as *const syro_boot_protocol::MemoryRegion;
            for i in 0..count {
                let r = core::ptr::read_unaligned(ptr.add(i));
                EARLY_REGIONS[i] = mem::Region {
                    base: r.base,
                    len: r.length,
                    kind: r.region_type,
                };
            }
        }
        nregions = count;
    }
    let mut total_ram: u64 = 0;
    for i in 0..nregions {
        let r = unsafe { EARLY_REGIONS[i] };
        if r.kind == 1 {
            total_ram += r.len;
        }
    }

    // Framebuffer console
    let fb_addr = bi.framebuffer_addr;
    let fb_end = if bi.framebuffer_addr != 0 && bi.framebuffer_pitch != 0 {
        bi.framebuffer_addr + (bi.framebuffer_pitch as usize) * (bi.framebuffer_height as usize)
    } else {
        0
    };
    BOOT_FB_ADDR.store(fb_addr as u64, Ordering::Relaxed);
    BOOT_FB_END.store(fb_end as u64, Ordering::Relaxed);
    console::init(
        fb_addr,
        bi.framebuffer_width,
        bi.framebuffer_height,
        bi.framebuffer_pitch,
        bi.framebuffer_bpp as u32,
    );

    kprintln!("");
    kprintln!("  ===============================================");
    kprintln!("   Syro OS 0.1.0  (x86_64 UEFI)");
    kprintln!("  ===============================================");
    kprintln!("[boot] bootloader: {}", cstr(bi.bootloader_name as usize));
    kprintln!(
        "[boot] memory: {} usable MiB, {} map regions",
        total_ram / (1024 * 1024),
        nregions
    );
    kprintln!(
        "[boot] framebuffer: {}x{} pitch={} bpp={} @ {:#x}",
        bi.framebuffer_width,
        bi.framebuffer_height,
        bi.framebuffer_pitch,
        bi.framebuffer_bpp,
        bi.framebuffer_addr
    );
    kprintln!(
        "[boot] rsdp={:#x} initrd={:#x} ({} bytes) cmdline={}",
        bi.rsdp_addr,
        bi.initrd_addr,
        bi.initrd_size,
        cstr(bi.cmdline_addr as usize)
    );

    // CPU tables and interrupts
    cpu::init_gdt();
    cpu::init_idt();
    cpu::init_pic();
    cpu::init_pit(cpu::TICK_HZ as u32);
    kprintln!("[cpu] GDT/IDT/PIC/PIT initialized ({} Hz)", cpu::TICK_HZ);

    // Memory management
    let free = mem::init(unsafe { &EARLY_REGIONS[..nregions] });
    kprintln!(
        "[mem] frame allocator: {} MiB free of {} MiB",
        (free * 4096) / (1024 * 1024),
        total_ram / (1024 * 1024)
    );
    let pml4 = mem::init_paging();
    kprintln!("[mem] kernel page tables @ {:#x}", pml4);
    mem::init_heap();
    let (used, size) = mem::heap_usage();
    kprintln!("[mem] kernel heap: {} KiB ({} KiB used)", size / 1024, used / 1024);

    // ACPI
    acpi::init(bi.rsdp_addr);

    // Storage + filesystems
    fs::init();
    if virtio::init_blk() {
        if !fs::syrofs_mount() {
            kprintln!("[fs] failed to mount SyroFS on virtio-blk");
        }
    }
    match fs::unpack_initrd(bi.initrd_addr, bi.initrd_size) {
        Ok(n) => kprintln!("[fs] ramfs root populated from initrd: {} entries", n),
        Err(_) => kprintln!("[fs] no initrd loaded (ramfs root is empty)"),
    }

    // Input devices
    input::init();
    kprintln!("[input] PS/2 keyboard/mouse + serial input initialized");

    // Networking
    net::init();

    // Processes
    sched::init();
    cpu::init_syscall();

    // Start init-service (PID 1), passing the kernel command line as argv[1].
    let mut argv: alloc::vec::Vec<alloc::string::String> = alloc::vec::Vec::new();
    let cmdline = cstr(bi.cmdline_addr as usize);
    if cmdline != "<none>" {
        argv.push(alloc::string::String::from(cmdline));
    }
    match sched::spawn("/bin/init-service", &argv, 0) {
        Ok(pid) => kprintln!("[init] spawned /bin/init-service as PID {}", pid),
        Err(e) => {
            kprintln!("[init] failed to spawn /bin/init-service (err {})", e);
            // Fallback: try a plain shell
            match sched::spawn("/bin/shell", &argv, 0) {
                Ok(pid) => kprintln!("[init] spawned /bin/shell as PID {}", pid),
                Err(e2) => {
                    kprintln!("[init] failed to spawn /bin/shell (err {})", e2);
                    panic_halt_str("no init or shell binary in initrd");
                }
            }
        }
    }

    kprintln!("[init] entering scheduler");
    sched::idle_halt_forever()
}

fn cstr(addr: usize) -> &'static str {
    if addr == 0 {
        return "<none>";
    }
    unsafe {
        let p = addr as *const u8;
        let mut len = 0usize;
        while len < 256 && *p.add(len) != 0 {
            len += 1;
        }
        core::str::from_utf8_unchecked(core::slice::from_raw_parts(p, len))
    }
}

fn halt_loop() -> ! {
    loop {
        cpu::cli();
        cpu::hlt();
    }
}

/// Formatting helper used by panic paths.
pub fn _fmt(args: fmt::Arguments) {
    console::_print(args);
}
