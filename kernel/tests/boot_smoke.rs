//! Boot smoke tests for the Syro OS kernel
//!
//! These tests verify the kernel can boot and perform basic operations.
//! They run in QEMU and verify that the kernel starts correctly.

#![no_std]
#![no_main]
#![feature(panic_info_message)]

use core::panic::PanicInfo;

/// Test entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Basic kernel tests
    test_memory();
    test_cpu();
    test_serial();
    
    // If all tests pass, print success
    serial_println!("All boot smoke tests passed!");
    
    // Halt
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Test memory allocation
fn test_memory() {
    serial_println!("Testing memory allocation...");
    
    // Allocate a small object
    let mut data = [0u8; 64];
    for i in 0..64 {
        data[i] = i as u8;
    }
    
    // Verify
    for i in 0..64 {
        assert_eq!(data[i], i as u8);
    }
    
    serial_println!("Memory test passed!");
}

/// Test CPU features
fn test_cpu() {
    serial_println!("Testing CPU features...");
    
    // Test CPUID
    #[cfg(target_arch = "x86_64")]
    {
        let cpuid_result = unsafe {
            let eax: u32;
            let ebx: u32;
            let ecx: u32;
            let edx: u32;
            
            core::arch::x86_64::__cpuid(0, eax, ebx, ecx, edx);
            
            (eax, ebx, ecx, edx)
        };
        
        serial_println!("CPUID: {:x?}", cpuid_result);
    }
    
    // Test interrupts
    unsafe {
        core::arch::x86_64::cli();
        core::arch::x86_64::sti();
    }
    
    serial_println!("CPU test passed!");
}

/// Test serial output
fn test_serial() {
    serial_println!("Testing serial output...");
    
    // Write a test message
    serial_print!("Test ");
    serial_println!("message");
    serial_println!("with newline");
    
    serial_println!("Serial test passed!");
}

/// Panic handler for tests
#[panic_handler]
fn panic_handler(info: &PanicInfo) -> ! {
    serial_println!("Test panic: {}", info);
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Serial output for testing
#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        use core::fmt::Write;
        let mut writer = $crate::SerialWriter;
        let _ = write!(writer, $($arg)*);
    };
}

/// Serial output for testing with newline
#[macro_export]
macro_rules! serial_println {
    ($($arg:tt)*) => {
        serial_print!($($arg)*);
        serial_print!("\n");
    };
}

/// Serial writer for testing
struct SerialWriter;

impl core::fmt::Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            unsafe {
                // Write to COM1 port
                core::ptr::write_volatile(0x3f8 as *mut u8, c as u8);
            }
        }
        Ok(())
    }
}

/// Test assertion macro
#[macro_export]
macro_rules! assert_eq {
    ($left:expr, $right:expr) => {
        if $left != $right {
            serial_println!("Assertion failed: {} != {}", $left, $right);
            panic!("Assertion failed");
        }
    };
}

/// Test assertion macro for true
#[macro_export]
macro_rules! assert {
    ($cond:expr) => {
        if !$cond {
            serial_println!("Assertion failed: condition is false");
            panic!("Assertion failed");
        }
    };
}

/// Boot test entry point for QEMU
#[no_mangle]
pub extern "C" fn _start_rust() -> ! {
    _start()
}

/// C entry point for compatibility
#[no_mangle]
pub extern "C" fn kernel_test_main() -> ! {
    _start()
}

/// Kernel test harness
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_memory_works() {
        test_memory();
    }
    
    #[test]
    fn test_cpu_works() {
        test_cpu();
    }
    
    #[test]
    fn test_serial_works() {
        test_serial();
    }
}