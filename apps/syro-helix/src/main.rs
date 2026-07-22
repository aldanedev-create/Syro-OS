//! Syro Helix - Native Helix editor for Syro OS

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use syro_sdk::{init, shutdown, is_initialized};
use syro_helix::HelixApp;

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro Helix v{}", env!("CARGO_PKG_VERSION"));

    // Initialize the SDK
    if let Err(e) = init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    // Create and run the Helix application
    let mut app = HelixApp::new();
    
    // Initialize the app
    if let Err(e) = app.init() {
        log::error!("Failed to initialize Helix: {:?}", e);
        return 1;
    }

    // Run the app
    if let Err(e) = app.run() {
        log::error!("Helix error: {:?}", e);
        return 1;
    }

    // Shutdown the app
    if let Err(e) = app.shutdown() {
        log::error!("Failed to shutdown Helix: {:?}", e);
        return 1;
    }

    // Shutdown the SDK
    shutdown();

    log::info!("Syro Helix exited successfully");
    0
}

/// Panic handler
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Panic at {}:{}:{}", 
            location.file(), 
            location.line(), 
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}

/// Entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}