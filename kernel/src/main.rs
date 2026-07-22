//! Syro OS Kernel Entry Point
//!
//! This is the main entry point for the Syro OS kernel.
//! The kernel is loaded by the bootloader and starts execution here.

#![no_std]
#![no_main]
#![feature(allocator_api)]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![feature(core_intrinsics)]
#![feature(lang_items)]
#![feature(asm_const)]
#![deny(missing_docs)]
#![deny(unsafe_code)]
#![allow(clippy::module_name_repetitions)]

extern crate alloc;

use core::ptr;
use core::panic::PanicInfo;

use syro_boot_protocol::{BootInfo, BootInfoV1};

// Import kernel modules
mod arch;
mod memory;
mod process;
mod scheduler;
mod syscall;
mod vfs;
mod drivers;
mod logging;
mod interrupts;
mod acpi;
mod debug;

// Export kernel entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    // The entry point is called by the bootloader
    // We need to set up the kernel environment
    kernel_main()
}

/// Kernel main entry point
///
/// This function is called after the bootloader has set up the
/// basic environment and loaded the kernel into memory.
///
/// # Safety
///
/// This function is unsafe because it assumes the bootloader
/// has provided a valid boot information structure.
#[no_mangle]
pub unsafe extern "C" fn kernel_main() -> ! {
    // Get the boot information from the bootloader
    // The bootloader passes the boot info in the rdi register (System V ABI)
    let boot_info_ptr: *const BootInfoV1;
    
    // Get boot info pointer from rdi
    #[cfg(target_arch = "x86_64")]
    {
        asm!(
            "mov {0}, rdi",
            out(reg) boot_info_ptr,
            options(nostack, readonly)
        );
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // For other architectures, we need to get the boot info differently
        boot_info_ptr = ptr::null();
    }
    
    // Validate the boot info
    if boot_info_ptr.is_null() {
        // No boot info provided, panic
        panic!("Boot info not provided by bootloader");
    }
    
    let boot_info = &*boot_info_ptr;
    
    // Validate the boot info
    if boot_info.magic != 0xDEAD_BEEF {
        panic!("Invalid boot info magic number");
    }
    
    if boot_info.version != 1 {
        panic!("Unsupported boot info version: {}", boot_info.version);
    }
    
    // Initialize the kernel
    kernel_init(boot_info)
}

/// Initialize the kernel
///
/// # Safety
///
/// This function is unsafe because it assumes the boot info is valid.
unsafe fn kernel_init(boot_info: &BootInfoV1) -> ! {
    // Initialize logging
    logging::init();
    log::info!("Syro OS Kernel starting...");
    log::info!("Bootloader: {:?}", boot_info.bootloader_name());
    log::info!("Bootloader version: {:?}", boot_info.bootloader_version());
    
    // Initialize memory management
    log::debug!("Initializing memory management...");
    memory::init(boot_info);
    
    // Initialize interrupt handling
    log::debug!("Initializing interrupt handling...");
    interrupts::init();
    
    // Initialize ACPI if available
    #[cfg(feature = "acpi")]
    {
        if boot_info.rsdp_addr != 0 {
            log::debug!("Initializing ACPI...");
            acpi::init(boot_info.rsdp_addr);
        } else {
            log::warn!("ACPI not available");
        }
    }
    
    // Initialize the process manager
    log::debug!("Initializing process management...");
    process::init();
    
    // Initialize the scheduler
    log::debug!("Initializing scheduler...");
    scheduler::init();
    
    // Initialize the filesystem
    log::debug!("Initializing filesystem...");
    vfs::init();
    
    // Initialize device drivers
    log::debug!("Initializing device drivers...");
    drivers::init();
    
    // Log kernel info
    log::info!("Syro OS Kernel initialized successfully");
    log::info!("Kernel version: {}", env!("CARGO_PKG_VERSION"));
    log::info!("Build: {} {}", env!("BUILD_DATE"), env!("BUILD_TIME"));
    
    // Initialize the first user process
    log::info!("Starting init process...");
    let init_pid = process::spawn_init();
    
    if init_pid == 0 {
        panic!("Failed to spawn init process");
    }
    
    log::info!("Init process started with PID: {}", init_pid);
    
    // Start the scheduler
    log::info!("Starting scheduler...");
    scheduler::run();
    
    // Should never reach here
    panic!("Scheduler returned");
}

/// Kernel panic handler
#[panic_handler]
fn panic_handler(info: &PanicInfo) -> ! {
    // Print panic information
    if let Some(location) = info.location() {
        log::error!(
            "Kernel panic at {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }
    
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    
    // Print stack trace if available
    #[cfg(feature = "debug")]
    {
        log::error!("Stack trace:");
        debug::print_stack_trace();
    }
    
    // Halt the system
    loop {
        unsafe {
            core::arch::x86_64::hlt();
        }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!(
        "Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    
    panic!("Out of memory");
}

/// Global allocator for the kernel
#[global_allocator]
static ALLOCATOR: memory::KernelAllocator = memory::KernelAllocator;

/// Kernel entry point for GCC/ELF
#[no_mangle]
#[cfg(target_os = "none")]
pub unsafe extern "C" fn _start_rust() -> ! {
    kernel_main()
}

/// C entry point for compatibility
#[no_mangle]
#[cfg(target_os = "none")]
pub unsafe extern "C" fn kernel_start(boot_info: *const BootInfoV1) -> ! {
    if boot_info.is_null() {
        panic!("Boot info is null");
    }
    
    let boot_info = &*boot_info;
    kernel_init(boot_info)
}

/// Kernel entry point for Limine protocol
#[no_mangle]
#[cfg(target_os = "none")]
pub unsafe extern "C" fn limine_boot(boot_info: *const BootInfoV1) -> ! {
    kernel_start(boot_info)
}

/// Test entry point for host testing
#[cfg(test)]
pub fn test_main() {
    println!("Running kernel tests...");
    // Run tests
}

/// Module-specific initialization
#[doc(hidden)]
mod __private {
    /// This is a private module used to ensure that certain
    /// kernel features are initialized in the correct order.
    #[allow(dead_code)]
    pub struct KernelInitGuard;
    
    impl KernelInitGuard {
        /// Create a new kernel initialization guard
        pub const fn new() -> Self {
            Self
        }
        
        /// Run initialization in the correct order
        pub fn init(self) {
            // Initialization order is handled by the kernel_init function
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_boot_info_validation() {
        // Create a test boot info
        let mut boot_info = BootInfoV1::new();
        boot_info.magic = 0xDEAD_BEEF;
        boot_info.version = 1;
        
        // Validate should pass
        assert!(boot_info.validate().is_ok());
        
        // Invalid magic
        boot_info.magic = 0x12345678;
        assert!(boot_info.validate().is_err());
        
        // Invalid version
        boot_info.magic = 0xDEAD_BEEF;
        boot_info.version = 2;
        assert!(boot_info.validate().is_err());
    }
}