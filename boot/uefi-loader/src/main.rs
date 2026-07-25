//! UEFI entry point for the Syro boot path.
//!
//! The first boot stage initializes firmware, exits UEFI boot services, and
//! transfers control to the statically linked Syro kernel entry point.

#![no_main]
#![no_std]
#![deny(missing_docs)]

use log::info;
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::table::boot::{MemoryType, SearchType};

use syro_boot_protocol::BootInfoV1;

#[repr(C, align(8))]
struct MemoryMapStorage([u8; 4096]);

static mut MEMORY_MAP_STORAGE: MemoryMapStorage = MemoryMapStorage([0; 4096]);

/// Start the Syro UEFI boot stage.
#[entry]
fn main(_image_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    if uefi::helpers::init(&mut system_table).is_err() {
        return Status::ABORTED;
    }

    info!("Syro UEFI boot stage starting");
    info!("Firmware services initialized");
    info!("Preparing the kernel handoff");

    // Keep the ABI object in loader-owned memory. The kernel currently uses
    // only the protocol header; later loader milestones will populate the
    // memory map, GOP framebuffer, ACPI, and command line fields.
    let boot_info = BootInfoV1 {
        magic: 0xDEAD_BEEF,
        version: 1,
        size: core::mem::size_of::<BootInfoV1>(),
        bootloader_name: b"Syro UEFI\0".as_ptr(),
        bootloader_version: b"0.1.0\0".as_ptr(),
        memory_map_addr: 0,
        memory_map_entries: 0,
        framebuffer_addr: 0,
        framebuffer_width: 0,
        framebuffer_height: 0,
        framebuffer_pitch: 0,
        framebuffer_bpp: 0,
        rsdp_addr: 0,
        smbios_addr: 0,
        cmdline_addr: 0,
        initrd_addr: 0,
        initrd_size: 0,
    };

    if boot_info.validate().is_err() {
        return Status::COMPROMISED_DATA;
    }

    // This consumes the boot-services view and returns only runtime services
    // plus the final memory map. No UEFI protocol is used after this point.
    let (_runtime_table, _memory_map) = system_table.exit_boot_services(MemoryType::LOADER_DATA);

    // SAFETY: `boot_info` is live for the entire diverging kernel call and the
    // loader has transferred ownership of the machine by exiting boot services.
    unsafe { syro_kernel::kernel_main(&boot_info) }
}
