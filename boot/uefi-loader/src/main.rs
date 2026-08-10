//! UEFI entry point for the Syro boot path.
//!
//! The first boot stage initializes firmware, captures the final UEFI memory
//! map and graphics framebuffer, exits UEFI boot services, and transfers
//! control to the Syro kernel.

#![no_main]
#![no_std]
#![deny(missing_docs)]

use core::panic::PanicInfo;

use log::info;
use syro_boot_protocol::{
    BootInfoV1,
    MemoryRegion,
    MemoryRegionType,
};
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::table::boot::MemoryType;

const MAX_MEMORY_REGIONS: usize = 128;

/// Fixed storage for the memory map passed to the kernel.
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

fn convert_memory_type(memory_type: MemoryType) -> MemoryRegionType {
    match memory_type {
        MemoryType::CONVENTIONAL
        | MemoryType::BOOT_SERVICES_CODE
        | MemoryType::BOOT_SERVICES_DATA => MemoryRegionType::Usable,

        MemoryType::ACPI_RECLAIM => MemoryRegionType::AcpiReclaimable,

        MemoryType::ACPI_NON_VOLATILE => MemoryRegionType::AcpiNvs,

        MemoryType::RUNTIME_SERVICES_CODE
        | MemoryType::RUNTIME_SERVICES_DATA => MemoryRegionType::Reserved,

        MemoryType::UNUSABLE => MemoryRegionType::BadMemory,

        MemoryType::LOADER_CODE
        | MemoryType::LOADER_DATA => MemoryRegionType::BootloaderReclaimable,

        _ => MemoryRegionType::Reserved,
    }
}

/// Start the Syro UEFI boot stage.
#[entry]
fn main(
    _image_handle: Handle,
    mut system_table: SystemTable<Boot>,
) -> Status {
    if uefi::helpers::init(&mut system_table).is_err() {
        return Status::ABORTED;
    }

    info!("Syro UEFI boot stage starting");
    info!("Firmware services initialized");

    // ---------------------------------------------------------------
    // Capture UEFI Graphics Output Protocol information.
    // ---------------------------------------------------------------
    //
    // This MUST happen before exit_boot_services(), while Boot Services
    // and the GOP protocol are still available.
    //
    let framebuffer = {
        let boot_services = system_table.boot_services();

        let gop_handle = match boot_services
            .get_handle_for_protocol::<GraphicsOutput>()
        {
            Ok(handle) => Some(handle),
            Err(_) => {
                info!("UEFI GOP not available");
                None
            }
        };

        match gop_handle {
            Some(handle) => {
                let mut gop = match boot_services
                    .open_protocol_exclusive::<GraphicsOutput>(handle)
                {
                    Ok(gop) => gop,
                    Err(_) => {
                        info!("Failed to open UEFI GOP");
                        return Status::ABORTED;
                    }
                };

                let mode_info = gop.current_mode_info();

                let (width, height) = mode_info.resolution();
                let stride = mode_info.stride();

                let bpp = match mode_info.pixel_format() {
                    uefi::proto::console::gop::PixelFormat::Rgb => 32,

                    uefi::proto::console::gop::PixelFormat::Bgr => 32,

                    uefi::proto::console::gop::PixelFormat::Bitmask => 32,

                    uefi::proto::console::gop::PixelFormat::BltOnly => {
                        info!("UEFI GOP is BLT-only; no framebuffer available");

                        0
                    }
                };

                let pitch = if bpp != 0 {
                    stride.saturating_mul((bpp / 8) as usize)
                } else {
                    0
                };

                let framebuffer_addr =
                    gop.frame_buffer().as_mut_ptr() as usize;

                info!(
                    "UEFI framebuffer: {}x{}, stride={}, pitch={}, bpp={}",
                    width,
                    height,
                    stride,
                    pitch,
                    bpp
                );

                if framebuffer_addr == 0
                    || width == 0
                    || height == 0
                    || pitch == 0
                {
                    None
                } else {
                    Some((
                        framebuffer_addr,
                        width as u32,
                        height as u32,
                        pitch as u32,
                        bpp,
                    ))
                }
            }

            None => None,
        }
    };

    let (
        framebuffer_addr,
        framebuffer_width,
        framebuffer_height,
        framebuffer_pitch,
        framebuffer_bpp,
    ) = match framebuffer {
        Some(values) => values,

        None => {
            info!("No framebuffer available");

            (0, 0, 0, 0, 0)
        }
    };

    info!("Preparing the kernel handoff");

    // ---------------------------------------------------------------
    // Exit UEFI Boot Services and obtain the final memory map.
    // ---------------------------------------------------------------

    let (_runtime_table, memory_map) =
        system_table.exit_boot_services(MemoryType::LOADER_DATA);

    let mut memory_map_entries = 0usize;

    for descriptor in memory_map.entries() {
        if memory_map_entries >= MAX_MEMORY_REGIONS {
            break;
        }

        let region_type = convert_memory_type(descriptor.ty);

        let length = match descriptor.page_count.checked_mul(4096) {
            Some(length) => length,

            None => return Status::COMPROMISED_DATA,
        };

        unsafe {
            MEMORY_MAP_STORAGE.regions[memory_map_entries] =
                MemoryRegion {
                    base: descriptor.phys_start,
                    length,
                    region_type: region_type as u32,
                    acpi_attributes: descriptor.att.bits(),
                };
        }

        memory_map_entries += 1;
    }

    info!(
        "UEFI memory map captured: {} regions",
        memory_map_entries
    );

    // ---------------------------------------------------------------
    // Construct the Syro boot information.
    // ---------------------------------------------------------------

    let boot_info = BootInfoV1 {
        magic: 0xDEAD_BEEF,
        version: 1,
        size: core::mem::size_of::<BootInfoV1>(),

        bootloader_name: b"Syro UEFI\0".as_ptr(),
        bootloader_version: b"0.1.0\0".as_ptr(),

        memory_map_addr: unsafe {
            core::ptr::addr_of!(MEMORY_MAP_STORAGE.regions[0]) as usize
        },

        memory_map_entries,

        framebuffer_addr,
        framebuffer_width,
        framebuffer_height,
        framebuffer_pitch,
        framebuffer_bpp,

        rsdp_addr: 0,
        smbios_addr: 0,
        cmdline_addr: 0,
        initrd_addr: 0,
        initrd_size: 0,
    };

    if boot_info.validate().is_err() {
        return Status::COMPROMISED_DATA;
    }

    info!(
        "Boot information prepared with {} memory regions",
        memory_map_entries
    );

    if framebuffer_addr != 0 {
        info!(
            "Framebuffer ready: {}x{} @ {:#x}",
            framebuffer_width,
            framebuffer_height,
            framebuffer_addr
        );
    } else {
        info!("No framebuffer available");
    }

    // SAFETY:
    //
    // MEMORY_MAP_STORAGE is static and therefore remains valid after
    // the UEFI memory map buffer is released.
    //
    // The framebuffer address was captured before exiting boot services.
    // The kernel must treat it as a memory-mapped framebuffer and use
    // volatile accesses when writing to it.
    unsafe {
        syro_kernel::kernel_main(&boot_info)
    }
}

/// Panic handler for the UEFI bootloader.
#[panic_handler]
fn panic_handler(info: &PanicInfo) -> ! {
    uefi::println!("PANIC: {}", info);

    loop {
        core::hint::spin_loop();
    }
}