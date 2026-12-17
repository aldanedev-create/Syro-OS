//! Syro OS UEFI boot loader.
//!
//! Captures the UEFI memory map, GOP framebuffer, ACPI RSDP, command line and
//! initrd, exits boot services and transfers control to the kernel. The loader
//! is allocation-free: all storage lives in statically sized buffers.

#![no_main]
#![no_std]

use core::arch::asm;
use core::fmt::{self, Write};
use core::panic::PanicInfo;

use syro_boot_protocol::{BootInfoV1, MemoryRegion, MemoryRegionType};
use uefi::CStr16;
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::media::file::{File, FileAttribute, FileMode, RegularFile};
use uefi::table::boot::MemoryType;
use uefi::table::cfg::{ACPI2_GUID, ACPI_GUID};

const MAX_MEMORY_REGIONS: usize = 256;
const INITRD_MAX: usize = 24 * 1024 * 1024;

#[repr(C, align(8))]
struct MemoryMapStorage {
    regions: [MemoryRegion; MAX_MEMORY_REGIONS],
}

static mut MEMORY_MAP_STORAGE: MemoryMapStorage = MemoryMapStorage {
    regions: [MemoryRegion {
        base: 0,
        length: 0,
        region_type: MemoryRegionType::Reserved as u32,
        acpi_attributes: 0,
    }; MAX_MEMORY_REGIONS],
};

static mut BOOT_INFO: BootInfoV1 = BootInfoV1::new();

/// Dedicated loader stack used after ExitBootServices.
#[repr(C, align(16))]
struct LoaderStack([u8; 128 * 1024]);
static mut LOADER_STACK: LoaderStack = LoaderStack([0; 128 * 1024]);

static mut CMDLINE_BUF: [u8; 512] = [0; 512];

/// Static buffer for the initrd image (allocated as loader BSS).
#[repr(C, align(4096))]
struct InitrdBuf([u8; INITRD_MAX]);
static mut INITRD_BUF: InitrdBuf = InitrdBuf([0; INITRD_MAX]);

// ---------------------------------------------------------------------------
// Early serial logging (COM1, polled) - works before and after boot services.
// ---------------------------------------------------------------------------

fn serial_out(byte: u8) {
    unsafe {
        while (inb(0x3f8 + 5) & 0x20) == 0 {
            core::hint::spin_loop();
        }
        outb(0x3f8, byte);
    }
}

struct SerialWriter;
impl Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            if b == b'\n' {
                serial_out(b'\r');
            }
            serial_out(b);
        }
        Ok(())
    }
}

macro_rules! lprint {
    ($($arg:tt)*) => {{
        let _ = writeln!(SerialWriter, $($arg)*);
    }};
}

unsafe fn inb(port: u16) -> u8 {
    let v: u8;
    unsafe {
        asm!("in al, dx", in("dx") port, out("al") v, options(nomem, nostack, preserves_flags));
    }
    v
}

unsafe fn outb(port: u16, value: u8) {
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") value, options(nomem, nostack, preserves_flags));
    }
}

fn convert_memory_type(memory_type: MemoryType) -> MemoryRegionType {
    match memory_type {
        MemoryType::CONVENTIONAL => MemoryRegionType::Usable,
        MemoryType::BOOT_SERVICES_CODE | MemoryType::BOOT_SERVICES_DATA => {
            MemoryRegionType::BootloaderReclaimable
        }
        MemoryType::ACPI_RECLAIM => MemoryRegionType::AcpiReclaimable,
        MemoryType::ACPI_NON_VOLATILE => MemoryRegionType::AcpiNvs,
        MemoryType::RUNTIME_SERVICES_CODE | MemoryType::RUNTIME_SERVICES_DATA => {
            MemoryRegionType::Reserved
        }
        MemoryType::UNUSABLE => MemoryRegionType::BadMemory,
        MemoryType::LOADER_CODE | MemoryType::LOADER_DATA => MemoryRegionType::BootloaderReclaimable,
        _ => MemoryRegionType::Reserved,
    }
}

/// Convert an ASCII path into a static UTF-16 NUL-terminated buffer.
fn to_cstr16<'a, const N: usize>(src: &str, buf: &'a mut [u16; N]) -> Option<&'a CStr16> {
    let bytes = src.as_bytes();
    if bytes.len() + 1 > N {
        return None;
    }
    for (i, b) in bytes.iter().enumerate() {
        buf[i] = *b as u16;
    }
    buf[bytes.len()] = 0;
    CStr16::from_u16_with_nul(&buf[..bytes.len() + 1]).ok()
}

fn read_esp_file(
    bs: &BootServices,
    image_handle: Handle,
    name: &str,
    dst: *mut u8,
    max_len: usize,
) -> Option<usize> {
    let mut fs = bs.get_image_file_system(image_handle).ok()?;
    let mut root = fs.open_volume().ok()?;
    let mut path_buf = [0u16; 64];
    let cname = to_cstr16(name, &mut path_buf)?;
    let handle = root.open(cname, FileMode::Read, FileAttribute::empty()).ok()?;
    let mut file: RegularFile = handle.into_regular_file()?;
    let dst_slice = unsafe { core::slice::from_raw_parts_mut(dst, max_len) };
    let mut total = 0usize;
    loop {
        if total >= max_len {
            break;
        }
        match file.read(&mut dst_slice[total..]) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(_) => return None,
        }
    }
    Some(total)
}

#[entry]
fn main(image_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    lprint!("[loader] Syro OS UEFI loader 0.1.0");

    // ---- Framebuffer (GOP) ------------------------------------------------
    let mut fb_addr = 0usize;
    let mut fb_width = 0u32;
    let mut fb_height = 0u32;
    let mut fb_pitch = 0u32;
    let mut fb_bpp = 0u8;
    {
        let bs = system_table.boot_services();
        if let Ok(handle) = bs.get_handle_for_protocol::<GraphicsOutput>() {
            if let Ok(mut gop) = bs.open_protocol_exclusive::<GraphicsOutput>(handle) {
                let mode = gop.current_mode_info();
                let (w, h) = mode.resolution();
                let stride = mode.stride();
                let bpp: u8 = match mode.pixel_format() {
                    uefi::proto::console::gop::PixelFormat::Rgb => 32,
                    uefi::proto::console::gop::PixelFormat::Bgr => 32,
                    uefi::proto::console::gop::PixelFormat::Bitmask => 32,
                    uefi::proto::console::gop::PixelFormat::BltOnly => 0,
                };
                if bpp != 0 && w > 0 && h > 0 {
                    fb_addr = gop.frame_buffer().as_mut_ptr() as usize;
                    fb_width = w as u32;
                    fb_height = h as u32;
                    fb_pitch = (stride * 4) as u32;
                    fb_bpp = bpp;
                    lprint!(
                        "[loader] GOP framebuffer {}x{} stride={} addr={:#x}",
                        w, h, stride, fb_addr
                    );
                } else {
                    lprint!("[loader] GOP mode not usable (BLT-only or zero size)");
                }
            }
        } else {
            lprint!("[loader] no GOP found");
        }
    }

    // ---- ACPI RSDP --------------------------------------------------------
    let mut rsdp_addr = 0usize;
    for entry in system_table.config_table() {
        if entry.guid == ACPI2_GUID || entry.guid == ACPI_GUID {
            if !entry.address.is_null() {
                rsdp_addr = entry.address as usize;
                break;
            }
        }
    }
    lprint!("[loader] ACPI RSDP at {:#x}", rsdp_addr);

    // ---- ESP files: cmdline and initrd ------------------------------------
    let mut initrd_addr = 0usize;
    let mut initrd_size = 0usize;
    let mut cmdline_addr = 0usize;

    {
        let bs = system_table.boot_services();
        // command line file (optional)
        let cmd_dst = unsafe { core::ptr::addr_of_mut!(CMDLINE_BUF) as *mut u8 };
        if let Some(n) = read_esp_file(bs, image_handle, "\\syro.cmd", cmd_dst, 511) {
            unsafe {
                *cmd_dst.add(n) = 0;
            }
            cmdline_addr = cmd_dst as usize;
            lprint!("[loader] cmdline from \\syro.cmd ({} bytes)", n);
        } else {
            let def = b"console=serial desktop=1 autologin=1\0";
            unsafe {
                core::ptr::copy_nonoverlapping(def.as_ptr(), cmd_dst, def.len());
            }
            cmdline_addr = cmd_dst as usize;
            lprint!("[loader] cmdline default");
        }

        // initrd image
        let initrd_dst = unsafe { core::ptr::addr_of_mut!(INITRD_BUF) as *mut u8 };
        match read_esp_file(bs, image_handle, "\\initrd.img", initrd_dst, INITRD_MAX) {
            Some(len) => {
                initrd_addr = initrd_dst as usize;
                initrd_size = len;
                lprint!("[loader] initrd loaded: {} bytes at {:#x}", len, initrd_addr);
            }
            None => lprint!("[loader] no initrd.img on ESP"),
        }
    }

    // ---- Exit boot services ----------------------------------------------
    lprint!("[loader] exiting boot services...");
    let (_rt, memory_map) = system_table.exit_boot_services(MemoryType::LOADER_DATA);

    let mut count = 0usize;
    for d in memory_map.entries() {
        if count >= MAX_MEMORY_REGIONS {
            break;
        }
        let len = match d.page_count.checked_mul(4096) {
            Some(l) => l,
            None => continue,
        };
        let ty = convert_memory_type(d.ty) as u32;
        unsafe {
            let base = core::ptr::addr_of_mut!(MEMORY_MAP_STORAGE);
            (*base).regions[count] = MemoryRegion {
                base: d.phys_start,
                length: len,
                region_type: ty,
                acpi_attributes: d.att.bits(),
            };
        }
        count += 1;
    }

    lprint!("[loader] memory map: {} regions", count);

    // ---- BootInfoV1 -------------------------------------------------------
    let info = unsafe {
        let bi = core::ptr::addr_of_mut!(BOOT_INFO);
        (*bi).magic = 0xDEAD_BEEF;
        (*bi).version = 1;
        (*bi).size = core::mem::size_of::<BootInfoV1>();
        (*bi).bootloader_name = b"Syro UEFI\0".as_ptr();
        (*bi).bootloader_version = b"0.1.0\0".as_ptr();
        (*bi).memory_map_addr =
            core::ptr::addr_of_mut!(MEMORY_MAP_STORAGE) as *mut MemoryMapStorage as usize;
        (*bi).memory_map_entries = count;
        (*bi).framebuffer_addr = fb_addr;
        (*bi).framebuffer_width = fb_width;
        (*bi).framebuffer_height = fb_height;
        (*bi).framebuffer_pitch = fb_pitch;
        (*bi).framebuffer_bpp = fb_bpp;
        (*bi).rsdp_addr = rsdp_addr;
        (*bi).smbios_addr = 0;
        (*bi).cmdline_addr = cmdline_addr;
        (*bi).initrd_addr = initrd_addr;
        (*bi).initrd_size = initrd_size;
        &*bi
    };

    if info.validate().is_err() {
        lprint!("[loader] boot info validation failed");
        return Status::COMPROMISED_DATA;
    }

    lprint!("[loader] handoff to kernel");

    // Switch to the dedicated loader stack and enter the kernel.
    unsafe {
        let stack = core::ptr::addr_of_mut!(LOADER_STACK) as *mut LoaderStack as usize;
        let stack_top = (stack + core::mem::size_of::<LoaderStack>()) & !0xF;
        let entry: extern "C" fn(*const BootInfoV1) -> ! =
            core::mem::transmute(syro_kernel::kernel_main as *const ());
        enter_kernel(info as *const BootInfoV1, entry as usize, stack_top);
    }
}

#[unsafe(naked)]
unsafe extern "C" fn enter_kernel(_info: *const BootInfoV1, _entry: usize, _stack: usize) -> ! {
    core::arch::naked_asm!(
        "mov rsp, r8",
        "sub rsp, 8",
        "xor rbp, rbp",
        "jmp rdx",
    );
}

#[panic_handler]
fn panic_handler(info: &PanicInfo) -> ! {
    if syro_kernel::KERNEL_ACTIVE.load(core::sync::atomic::Ordering::Relaxed) {
        syro_kernel::panic_report(info);
    }
    lprint!("[loader] PANIC: {}", info);
    loop {
        unsafe {
            asm!("cli; hlt", options(nomem, nostack));
        }
    }
}
