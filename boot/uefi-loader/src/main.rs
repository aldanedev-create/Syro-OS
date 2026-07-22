//! UEFI loader entry point for Syro OS

#![no_std]
#![no_main]
#![feature(abi_efiapi)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

use core::fmt::Write;
use uefi::prelude::*;
use uefi::table::boot::MemoryType;
use uefi::table::Boot;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileInfo};
use uefi::proto::media::fs::SimpleFileSystem;

mod boot_info;
mod memory;
mod kernel;
mod graphics;

// Include build-time generated version info
include!(concat!(env!("OUT_DIR"), "/version.rs"));

/// Boot information structure passed to the kernel
const BOOT_INFO_MAGIC: u32 = 0xDEAD_BEEF;
const BOOT_INFO_VERSION: u32 = 1;

/// UEFI loader entry point
#[entry]
fn main(image_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    // Initialize UEFI services
    uefi_services::init(&mut system_table).unwrap();
    
    // Set up logging
    log::info!("Syro OS UEFI Loader v{}", VERSION);
    log::info!("Build: {} {}", BUILD_DATE, BUILD_TIME);
    log::info!("Git: {}", GIT_HASH.unwrap_or("unknown"));
    
    // Get boot services
    let boot_services = system_table.boot_services();
    
    // Initialize memory management
    log::debug!("Initializing memory management...");
    let memory_map = memory::init(boot_services);
    log::debug!("Memory map: {} entries", memory_map.len());
    
    // Find and initialize graphics
    log::debug!("Initializing graphics...");
    let graphics_info = graphics::init(boot_services);
    
    // Find boot partition
    log::debug!("Finding boot partition...");
    let boot_partition = find_boot_partition(boot_services, image_handle)
        .expect("Failed to find boot partition");
    
    // Load the kernel
    log::info!("Loading kernel...");
    let kernel_data = kernel::load(&boot_partition)
        .expect("Failed to load kernel");
    
    // Prepare boot information
    log::debug!("Preparing boot information...");
    let boot_info = boot_info::prepare(
        &memory_map,
        &graphics_info,
        &kernel_data,
    );
    
    // Validate boot information
    log::debug!("Validating boot information...");
    boot_info::validate(&boot_info)
        .expect("Invalid boot information");
    
    // Transfer control to the kernel
    log::info!("Transferring control to kernel...");
    kernel::boot(&boot_info, &kernel_data)
        .expect("Failed to boot kernel");
    
    // Should never reach here
    Status::UNSUPPORTED
}

/// Find the boot partition (ESP)
fn find_boot_partition(
    boot_services: &BootServices,
    image_handle: Handle,
) -> Result<SimpleFileSystem, Status> {
    // Try to get the file system from the image handle
    if let Ok(fs) = boot_services
        .open_protocol_exclusive::<SimpleFileSystem>(image_handle)
    {
        log::debug!("Found boot partition from image handle");
        return Ok(fs);
    }
    
    // Search for boot partitions
    let handles = boot_services
        .find_handles::<SimpleFileSystem>()
        .unwrap();
    
    for handle in handles {
        if let Ok(fs) = boot_services
            .open_protocol_exclusive::<SimpleFileSystem>(handle)
        {
            // Check if this partition has the /boot directory
            if has_boot_directory(&fs) {
                log::debug!("Found boot partition with /boot directory");
                return Ok(fs);
            }
        }
    }
    
    // No boot partition found
    log::error!("No boot partition found");
    Err(Status::NOT_FOUND)
}

/// Check if a file system has a /boot directory
fn has_boot_directory(fs: &SimpleFileSystem) -> bool {
    let root = fs.open_volume().ok()?;
    
    let mut buffer = [0u8; 1024];
    
    // Try to open /boot directory
    if let Ok(mut dir) = root.open(
        "boot",
        FileMode::Read,
        FileAttribute::READ_ONLY,
    ) {
        // Check if it's a directory
        let info = dir.get_info::<FileInfo>(&mut buffer).ok()?;
        Some(info.file_size() > 0)
    } else {
        false
    }
}

/// Global allocator for UEFI environment
#[global_allocator]
static ALLOCATOR: uefi_services::BootAllocator = uefi_services::BootAllocator;

/// Panic handler
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    log::error!("Panic: {}", info);
    
    // Try to print to the console
    if let Some(system_table) = unsafe { uefi_services::system_table() } {
        let stdout = system_table.stdout();
        let _ = stdout.write_fmt(format_args!("Panic: {}\n", info));
        let _ = stdout.flush();
    }
    
    // Halt the system
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}