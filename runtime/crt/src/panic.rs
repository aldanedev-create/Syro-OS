//! Panic handling for the C runtime
//!
//! This module provides panic handling for Rust code running
//! in the Syro OS environment.

#![allow(unsafe_code)]

use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};

/// Panic handler state
static PANIC_OCCURRED: AtomicBool = AtomicBool::new(false);

/// Panic hook type
pub type PanicHook = fn(&PanicInfo) -> !;

/// Default panic hook
static mut PANIC_HOOK: Option<PanicHook> = None;

/// Initialize panic handling
pub fn init() {
    // Set the panic hook
    unsafe {
        PANIC_HOOK = Some(panic_handler_default);
    }
    log::debug!("Panic handler initialized");
}

/// Default panic handler
fn panic_handler_default(info: &PanicInfo) -> ! {
    // Mark that a panic occurred
    PANIC_OCCURRED.store(true, Ordering::Release);

    // Log the panic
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

    // Log stack trace (if available)
    #[cfg(feature = "debug")]
    {
        log::debug!("Stack trace:");
        // TODO: Print stack trace
    }

    // Halt the system
    loop {
        unsafe {
            core::arch::x86_64::hlt();
        }
    }
}

/// Set a custom panic hook
pub fn set_panic_hook(hook: PanicHook) {
    unsafe {
        PANIC_HOOK = Some(hook);
    }
}

/// Check if a panic has occurred
pub fn panic_occurred() -> bool {
    PANIC_OCCURRED.load(Ordering::Acquire)
}

/// Reset the panic state
pub fn reset_panic_state() {
    PANIC_OCCURRED.store(false, Ordering::Release);
}

/// Panic handler for the C runtime
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos"))))]
#[panic_handler]
fn panic_handler(info: &PanicInfo) -> ! {
    // Use the custom panic hook if set
    unsafe {
        if let Some(hook) = PANIC_HOOK {
            hook(info);
        }
    }

    // Fallback to default
    panic_handler_default(info)
}

/// Out of memory handler
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos"))))]
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}

/// Catch a panic and prevent it from aborting
pub fn catch_panic<F, R>(f: F) -> core::result::Result<R, ()>
where
    F: FnOnce() -> R,
{
    // Save current panic state
    let previous_state = panic_occurred();

    // Reset panic state
    reset_panic_state();

    // Run the function
    let result = panic::catch_unwind(panic::AssertUnwindSafe(f));

    // Restore panic state
    if !panic_occurred() && previous_state {
        PANIC_OCCURRED.store(true, Ordering::Release);
    }

    result.map_err(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_panic_state() {
        assert!(!panic_occurred());

        // Simulate a panic
        PANIC_OCCURRED.store(true, Ordering::Release);
        assert!(panic_occurred());

        // Reset
        reset_panic_state();
        assert!(!panic_occurred());
    }

    #[test]
    fn test_catch_panic() {
        let result = catch_panic(|| {
            // This should not panic
            42
        });
        assert_eq!(result, Ok(42));

        let result = catch_panic(|| {
            panic!("Test panic");
        });
        assert!(result.is_err());
    }
}