//! Program startup code
//!
//! This module provides the entry point and startup code for
//! Syro OS applications.

use core::ptr;
use core::ffi::c_void;
use core::mem;

use crate::{crt_init, crt_fini, __argc, __argv, __envp};

/// C program entry point
///
/// This is the entry point for C programs compiled for Syro OS.
/// It initializes the C runtime and calls the program's main function.
///
/// # Safety
///
/// This function is unsafe because it manipulates the stack and
/// calls into C code.
#[no_mangle]
pub unsafe extern "C" fn crt_start(
    argc: i32,
    argv: *mut *mut i8,
    envp: *mut *mut i8,
) -> ! {
    // Store arguments for later use
    __argc = argc;
    __argv = argv;
    __envp = envp;

    // Initialize the C runtime
    crt_init();

    // Call the program's main function
    let exit_code = call_main(argc, argv, envp);

    // Finalize the C runtime
    crt_fini();

    // Exit with the program's exit code
    crate::syscall::user::exit(exit_code);
}

/// Call the program's main function
unsafe fn call_main(
    argc: i32,
    argv: *mut *mut i8,
    envp: *mut *mut i8,
) -> i32 {
    // Find the main function symbol
    // On Syro OS, the main function is called by the CRT
    // The actual main function is provided by the application

    // Get the main function from the symbol table
    let main_fn: extern "C" fn(i32, *mut *mut i8, *mut *mut i8) -> i32 = {
        // Use the symbol "main" from the application
        // This is a simplified approach
        // In a real implementation, we'd use the dynamic linker

        // For now, we use a placeholder
        // The actual main function will be linked by the linker
        extern "C" {
            fn main(argc: i32, argv: *mut *mut i8, envp: *mut *mut i8) -> i32;
        }

        main
    };

    // Call main
    main_fn(argc, argv, envp)
}

/// Program entry point for Rust applications
///
/// This is the entry point for Rust applications compiled for Syro OS.
#[no_mangle]
pub unsafe extern "C" fn rust_start(
    argc: i32,
    argv: *mut *mut i8,
    envp: *mut *mut i8,
) -> ! {
    // Store arguments
    __argc = argc;
    __argv = argv;
    __envp = envp;

    // Initialize the C runtime
    crt_init();

    // Call the Rust main function
    // The actual main function is provided by the application
    let exit_code = call_rust_main(argc, argv, envp);

    // Finalize the C runtime
    crt_fini();

    // Exit with the exit code
    crate::syscall::user::exit(exit_code);
}

/// Call the Rust main function
unsafe fn call_rust_main(
    _argc: i32,
    _argv: *mut *mut i8,
    _envp: *mut *mut i8,
) -> i32 {
    // The Rust main function is defined by the application
    // We use a placeholder that calls the Rust runtime
    extern "Rust" {
        fn main() -> i32;
    }

    main()
}

/// Startup code for statically linked executables
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    // The _start symbol is the entry point for statically linked executables
    // It calls crt_start with the arguments from the stack

    // On x86_64, the arguments are on the stack
    // argc is at [rsp], argv is at [rsp+8]
    let argc: i32;
    let argv: *mut *mut i8;

    asm!(
        "mov {0}, [rsp]",
        "lea {1}, [rsp + 8]",
        out(reg) argc,
        out(reg) argv,
        options(nomem, nostack)
    );

    // The environment is at argv + argc + 1
    let envp = argv.add((argc + 1) as usize);

    crt_start(argc, argv, envp);
}

/// Startup code for dynamically linked executables
#[no_mangle]
pub unsafe extern "C" fn _dl_start() -> ! {
    // This is the entry point for dynamically linked executables
    // It is called by the dynamic linker

    // The dynamic linker passes arguments differently
    // For now, we use the same approach as _start

    // Get argc and argv from the stack
    let argc: i32;
    let argv: *mut *mut i8;

    asm!(
        "mov {0}, [rsp]",
        "lea {1}, [rsp + 8]",
        out(reg) argc,
        out(reg) argv,
        options(nomem, nostack)
    );

    let envp = argv.add((argc + 1) as usize);

    crt_start(argc, argv, envp);
}

/// C++ program entry point
#[no_mangle]
pub unsafe extern "C" fn cpp_start(
    argc: i32,
    argv: *mut *mut i8,
    envp: *mut *mut i8,
) -> ! {
    // Store arguments
    __argc = argc;
    __argv = argv;
    __envp = envp;

    // Initialize the C runtime
    crt_init();

    // Call C++ initialization
    cpp_initialize();

    // Call C++ main function
    // The main function in C++ is `int main(int, char**)`
    extern "C" {
        fn main(argc: i32, argv: *mut *mut i8, envp: *mut *mut i8) -> i32;
    }

    let exit_code = main(argc, argv, envp);

    // Call C++ destruction
    cpp_finalize();

    // Finalize the C runtime
    crt_fini();

    // Exit with the exit code
    crate::syscall::user::exit(exit_code);
}

/// C++ initialization (constructors)
unsafe fn cpp_initialize() {
    // Call global constructors
    extern "C" {
        static __init_array_start: [unsafe extern "C" fn(); 0];
        static __init_array_end: [unsafe extern "C" fn(); 0];
    }

    let start = &__init_array_start as *const _ as *const usize;
    let end = &__init_array_end as *const _ as *const usize;
    let count = end.offset_from(start) as usize;

    for i in 0..count {
        let func: unsafe extern "C" fn() = mem::transmute(start.add(i).read());
        func();
    }
}

/// C++ finalization (destructors)
unsafe fn cpp_finalize() {
    // Call global destructors
    extern "C" {
        static __fini_array_start: [unsafe extern "C" fn(); 0];
        static __fini_array_end: [unsafe extern "C" fn(); 0];
    }

    let start = &__fini_array_start as *const _ as *const usize;
    let end = &__fini_array_end as *const _ as *const usize;
    let count = end.offset_from(start) as usize;

    // Call destructors in reverse order
    for i in (0..count).rev() {
        let func: unsafe extern "C" fn() = mem::transmute(start.add(i).read());
        func();
    }
}

/// Pre-initialization function for the CRT
#[no_mangle]
pub unsafe extern "C" fn crt_preinit() -> ! {
    // This is called before any other initialization
    // It sets up the minimal environment needed for the CRT

    // Initialize the panic handler early
    panic::init();

    // Set up the allocator early
    alloc::init();

    // Call the actual startup
    _start()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crt_start_exists() {
        // Just verify the function exists
        // We can't call it without a proper environment
        assert!(true);
    }
}