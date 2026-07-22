//! POSIX compatibility layer for Syro OS
//!
//! This module provides POSIX-compatible APIs for Syro OS applications.

use crate::{CompatResult, CompatError, CString, Env, Path, FileMode};
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr;
use core::ffi::c_void;

/// POSIX initialization
pub fn init() {
    log::debug!("POSIX compatibility layer initialized");
}

/// POSIX finalization
pub fn fini() {
    log::debug!("POSIX compatibility layer finalized");
}

// ============================================================================
// File System Functions (POSIX)
// ============================================================================

/// POSIX open function
#[no_mangle]
pub unsafe extern "C" fn open(path: *const i8, oflag: i32, ...) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    // Convert POSIX flags to Syro flags
    let mut flags = syro_abi::OpenFlags::empty();
    let oflag = oflag as u32;

    if oflag & 0x1 != 0 { // O_RDONLY
        flags.add(syro_abi::OpenFlags::READ);
    }
    if oflag & 0x2 != 0 { // O_WRONLY
        flags.add(syro_abi::OpenFlags::WRITE);
    }
    if oflag & 0x40 != 0 { // O_CREAT
        flags.add(syro_abi::OpenFlags::CREATE);
    }
    if oflag & 0x200 != 0 { // O_TRUNC
        flags.add(syro_abi::OpenFlags::TRUNCATE);
    }
    if oflag & 0x400 != 0 { // O_APPEND
        flags.add(syro_abi::OpenFlags::APPEND);
    }
    if oflag & 0x80 != 0 { // O_EXCL
        flags.add(syro_abi::OpenFlags::EXCLUSIVE);
    }
    if oflag & 0x800 != 0 { // O_NONBLOCK
        flags.add(syro_abi::OpenFlags::NON_BLOCKING);
    }

    match syro_std::fs::open(path_str, flags) {
        Ok(fd) => fd,
        Err(_) => -1,
    }
}

/// POSIX close function
#[no_mangle]
pub unsafe extern "C" fn close(fd: i32) -> i32 {
    match syro_std::fs::close(fd) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX read function
#[no_mangle]
pub unsafe extern "C" fn read(fd: i32, buf: *mut c_void, count: usize) -> isize {
    if buf.is_null() || count == 0 {
        return -1;
    }

    let buffer = core::slice::from_raw_parts_mut(buf as *mut u8, count);
    match syro_std::fs::read(fd, buffer) {
        Ok(bytes) => bytes as isize,
        Err(_) => -1,
    }
}

/// POSIX write function
#[no_mangle]
pub unsafe extern "C" fn write(fd: i32, buf: *const c_void, count: usize) -> isize {
    if buf.is_null() || count == 0 {
        return -1;
    }

    let buffer = core::slice::from_raw_parts(buf as *const u8, count);
    match syro_std::fs::write(fd, buffer) {
        Ok(bytes) => bytes as isize,
        Err(_) => -1,
    }
}

/// POSIX lseek function
#[no_mangle]
pub unsafe extern "C" fn lseek(fd: i32, offset: i64, whence: i32) -> i64 {
    match syro_std::fs::seek(fd, offset, whence as u32) {
        Ok(pos) => pos as i64,
        Err(_) => -1,
    }
}

/// POSIX mkdir function
#[no_mangle]
pub unsafe extern "C" fn mkdir(path: *const i8, mode: u32) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match syro_std::fs::mkdir(path_str, mode) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX rmdir function
#[no_mangle]
pub unsafe extern "C" fn rmdir(path: *const i8) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match syro_std::fs::rmdir(path_str) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX unlink function
#[no_mangle]
pub unsafe extern "C" fn unlink(path: *const i8) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match syro_std::fs::unlink(path_str) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX chmod function
#[no_mangle]
pub unsafe extern "C" fn chmod(path: *const i8, mode: u32) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match syro_std::fs::chmod(path_str, mode) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX chown function
#[no_mangle]
pub unsafe extern "C" fn chown(path: *const i8, owner: u32, group: u32) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match syro_std::fs::chown(path_str, owner, group) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX stat function
#[no_mangle]
pub unsafe extern "C" fn stat(path: *const i8, buf: *mut c_void) -> i32 {
    if path.is_null() || buf.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    // Open file to get stat
    let fd = match syro_std::fs::open(path_str, syro_abi::OpenFlags::READ) {
        Ok(fd) => fd,
        Err(_) => return -1,
    };

    let metadata = match syro_std::fs::stat(fd) {
        Ok(m) => m,
        Err(_) => {
            syro_std::fs::close(fd).ok();
            return -1;
        }
    };

    syro_std::fs::close(fd).ok();

    // Fill stat structure
    // This is a simplified implementation
    // In a real implementation, we'd fill the full stat structure
    0
}

/// POSIX fstat function
#[no_mangle]
pub unsafe extern "C" fn fstat(fd: i32, buf: *mut c_void) -> i32 {
    if buf.is_null() {
        return -1;
    }

    let metadata = match syro_std::fs::stat(fd) {
        Ok(m) => m,
        Err(_) => return -1,
    };

    // Fill stat structure
    // This is a simplified implementation
    0
}

/// POSIX access function
#[no_mangle]
pub unsafe extern "C" fn access(path: *const i8, amode: i32) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    // Check if file exists
    if !syro_std::fs::exists(path_str) {
        return -1;
    }

    // TODO: Check permissions
    0
}

// ============================================================================
// Process Functions (POSIX)
// ============================================================================

/// POSIX getpid function
#[no_mangle]
pub unsafe extern "C" fn getpid() -> u32 {
    syro_std::sys::getpid()
}

/// POSIX getppid function
#[no_mangle]
pub unsafe extern "C" fn getppid() -> u32 {
    syro_std::sys::getppid()
}

/// POSIX getuid function
#[no_mangle]
pub unsafe extern "C" fn getuid() -> u32 {
    syro_std::sys::getuid()
}

/// POSIX getgid function
#[no_mangle]
pub unsafe extern "C" fn getgid() -> u32 {
    syro_std::sys::getgid()
}

/// POSIX geteuid function
#[no_mangle]
pub unsafe extern "C" fn geteuid() -> u32 {
    syro_std::sys::getuid()
}

/// POSIX getegid function
#[no_mangle]
pub unsafe extern "C" fn getegid() -> u32 {
    syro_std::sys::getgid()
}

/// POSIX setuid function
#[no_mangle]
pub unsafe extern "C" fn setuid(uid: u32) -> i32 {
    match syro_syscall::user::setuid(uid) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX setgid function
#[no_mangle]
pub unsafe extern "C" fn setgid(gid: u32) -> i32 {
    match syro_syscall::user::setgid(gid) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX getcwd function
#[no_mangle]
pub unsafe extern "C" fn getcwd(buf: *mut i8, size: usize) -> *mut i8 {
    match Path::current_dir() {
        Ok(dir) => {
            if dir.len() + 1 > size {
                return ptr::null_mut();
            }
            let bytes = dir.as_bytes();
            ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, bytes.len());
            buf.add(bytes.len()).write(0);
            buf
        }
        Err(_) => ptr::null_mut(),
    }
}

/// POSIX chdir function
#[no_mangle]
pub unsafe extern "C" fn chdir(path: *const i8) -> i32 {
    if path.is_null() {
        return -1;
    }

    let path_str = match core::ffi::CStr::from_ptr(path).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match Path::set_current_dir(path_str) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX exit function
#[no_mangle]
pub unsafe extern "C" fn exit(status: i32) -> ! {
    syro_std::sys::exit(status)
}

// ============================================================================
// Environment Functions (POSIX)
// ============================================================================

/// POSIX getenv function
#[no_mangle]
pub unsafe extern "C" fn getenv(name: *const i8) -> *mut i8 {
    if name.is_null() {
        return ptr::null_mut();
    }

    let name_str = match core::ffi::CStr::from_ptr(name).to_str() {
        Ok(s) => s,
        Err(_) => return ptr::null_mut(),
    };

    if let Some(value) = Env::get(name_str) {
        // Allocate memory for the value
        let cstr = CString::new(&value);
        let ptr = cstr.as_ptr() as *mut i8;
        // TODO: Store the CString to prevent it from being freed
        ptr
    } else {
        ptr::null_mut()
    }
}

/// POSIX setenv function
#[no_mangle]
pub unsafe extern "C" fn setenv(name: *const i8, value: *const i8, overwrite: i32) -> i32 {
    if name.is_null() || value.is_null() {
        return -1;
    }

    let name_str = match core::ffi::CStr::from_ptr(name).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let value_str = match core::ffi::CStr::from_ptr(value).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    // Check if variable exists
    if Env::get(name_str).is_some() && overwrite == 0 {
        return 0;
    }

    match Env::set(name_str, value_str) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// POSIX unsetenv function
#[no_mangle]
pub unsafe extern "C" fn unsetenv(name: *const i8) -> i32 {
    if name.is_null() {
        return -1;
    }

    let name_str = match core::ffi::CStr::from_ptr(name).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match Env::remove(name_str) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

// ============================================================================
// Memory Functions (POSIX)
// ============================================================================

/// POSIX malloc function
#[no_mangle]
pub unsafe extern "C" fn malloc(size: usize) -> *mut c_void {
    syro_crt::malloc(size) as *mut c_void
}

/// POSIX free function
#[no_mangle]
pub unsafe extern "C" fn free(ptr: *mut c_void) {
    syro_crt::free(ptr as *mut u8);
}

/// POSIX calloc function
#[no_mangle]
pub unsafe extern "C" fn calloc(count: usize, size: usize) -> *mut c_void {
    syro_crt::calloc(count, size) as *mut c_void
}

/// POSIX realloc function
#[no_mangle]
pub unsafe extern "C" fn realloc(ptr: *mut c_void, new_size: usize) -> *mut c_void {
    syro_crt::realloc(ptr as *mut u8, new_size) as *mut c_void
}

/// POSIX mmap function
#[no_mangle]
pub unsafe extern "C" fn mmap(
    addr: *mut c_void,
    len: usize,
    prot: i32,
    flags: i32,
    fd: i32,
    offset: i64,
) -> *mut c_void {
    // TODO: Implement mmap
    ptr::null_mut()
}

/// POSIX munmap function
#[no_mangle]
pub unsafe extern "C" fn munmap(addr: *mut c_void, len: usize) -> i32 {
    // TODO: Implement munmap
    -1
}

// ============================================================================
// Time Functions (POSIX)
// ============================================================================

/// POSIX time function
#[no_mangle]
pub unsafe extern "C" fn time(t: *mut u64) -> u64 {
    let current = syro_syscall::user::clock_get(0).unwrap_or(0);
    if !t.is_null() {
        *t = current;
    }
    current
}

/// POSIX usleep function
#[no_mangle]
pub unsafe extern "C" fn usleep(usec: u32) -> i32 {
    let ms = usec / 1000;
    syro_std::thread::sleep(ms as u64);
    0
}

/// POSIX sleep function
#[no_mangle]
pub unsafe extern "C" fn sleep(seconds: u32) -> u32 {
    syro_std::thread::sleep((seconds * 1000) as u64);
    0
}

// ============================================================================
// String Functions (POSIX)
// ============================================================================

/// POSIX strlen function
#[no_mangle]
pub unsafe extern "C" fn strlen(s: *const i8) -> usize {
    if s.is_null() {
        return 0;
    }
    let mut len = 0;
    while *s.add(len) != 0 {
        len += 1;
    }
    len
}

/// POSIX strcpy function
#[no_mangle]
pub unsafe extern "C" fn strcpy(dest: *mut i8, src: *const i8) -> *mut i8 {
    if dest.is_null() || src.is_null() {
        return ptr::null_mut();
    }
    let mut i = 0;
    while *src.add(i) != 0 {
        *dest.add(i) = *src.add(i);
        i += 1;
    }
    *dest.add(i) = 0;
    dest
}

/// POSIX strncpy function
#[no_mangle]
pub unsafe extern "C" fn strncpy(dest: *mut i8, src: *const i8, n: usize) -> *mut i8 {
    if dest.is_null() || src.is_null() {
        return ptr::null_mut();
    }
    let mut i = 0;
    while i < n && *src.add(i) != 0 {
        *dest.add(i) = *src.add(i);
        i += 1;
    }
    while i < n {
        *dest.add(i) = 0;
        i += 1;
    }
    dest
}

/// POSIX strcat function
#[no_mangle]
pub unsafe extern "C" fn strcat(dest: *mut i8, src: *const i8) -> *mut i8 {
    if dest.is_null() || src.is_null() {
        return ptr::null_mut();
    }
    let dest_len = strlen(dest);
    let dest_end = dest.add(dest_len);
    strcpy(dest_end, src);
    dest
}

/// POSIX strcmp function
#[no_mangle]
pub unsafe extern "C" fn strcmp(s1: *const i8, s2: *const i8) -> i32 {
    if s1.is_null() || s2.is_null() {
        return 0;
    }
    let mut i = 0;
    while *s1.add(i) != 0 && *s2.add(i) != 0 {
        if *s1.add(i) != *s2.add(i) {
            return (*s1.add(i) as i32) - (*s2.add(i) as i32);
        }
        i += 1;
    }
    (*s1.add(i) as i32) - (*s2.add(i) as i32)
}

/// POSIX strncmp function
#[no_mangle]
pub unsafe extern "C" fn strncmp(s1: *const i8, s2: *const i8, n: usize) -> i32 {
    if s1.is_null() || s2.is_null() {
        return 0;
    }
    let mut i = 0;
    while i < n && *s1.add(i) != 0 && *s2.add(i) != 0 {
        if *s1.add(i) != *s2.add(i) {
            return (*s1.add(i) as i32) - (*s2.add(i) as i32);
        }
        i += 1;
    }
    if i == n {
        return 0;
    }
    (*s1.add(i) as i32) - (*s2.add(i) as i32)
}

/// POSIX strdup function
#[no_mangle]
pub unsafe extern "C" fn strdup(s: *const i8) -> *mut i8 {
    if s.is_null() {
        return ptr::null_mut();
    }
    let len = strlen(s) + 1;
    let dest = malloc(len) as *mut i8;
    if dest.is_null() {
        return ptr::null_mut();
    }
    strcpy(dest, s);
    dest
}

// ============================================================================
// Standard I/O (POSIX)
// ============================================================================

/// POSIX printf function (simplified)
#[no_mangle]
pub unsafe extern "C" fn printf(format: *const i8, ...) -> i32 {
    if format.is_null() {
        return -1;
    }

    let format_str = match core::ffi::CStr::from_ptr(format).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    // TODO: Implement full printf
    // For now, just print the format string
    let bytes = format_str.as_bytes();
    match syro_std::fs::write(1, bytes) {
        Ok(_) => bytes.len() as i32,
        Err(_) => -1,
    }
}

/// POSIX fprintf function (simplified)
#[no_mangle]
pub unsafe extern "C" fn fprintf(stream: *mut c_void, format: *const i8, ...) -> i32 {
    if format.is_null() {
        return -1;
    }

    let format_str = match core::ffi::CStr::from_ptr(format).to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    // TODO: Implement full fprintf
    let bytes = format_str.as_bytes();
    // stream is ignored for now
    match syro_std::fs::write(1, bytes) {
        Ok(_) => bytes.len() as i32,
        Err(_) => -1,
    }
}

/// POSIX puts function
#[no_mangle]
pub unsafe extern "C" fn puts(s: *const i8) -> i32 {
    if s.is_null() {
        return -1;
    }

    let s_str = match core::ffi::CStr::from_ptr(s).to_str() {
        Ok(str) => str,
        Err(_) => return -1,
    };

    let mut bytes = s_str.as_bytes().to_vec();
    bytes.push(b'\n');

    match syro_std::fs::write(1, &bytes) {
        Ok(_) => 1,
        Err(_) => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_functions() {
        unsafe {
            let s = strdup(b"hello\0".as_ptr() as *const i8);
            assert!(!s.is_null());

            assert_eq!(strlen(s), 5);
            assert_eq!(strcmp(s, b"hello\0".as_ptr() as *const i8), 0);
            assert!(strcmp(s, b"world\0".as_ptr() as *const i8) != 0);

            free(s as *mut c_void);
        }
    }

    #[test]
    fn test_strcat() {
        unsafe {
            let s1 = strdup(b"hello\0".as_ptr() as *const i8);
            let s2 = strdup(b"world\0".as_ptr() as *const i8);

            let dest = malloc(12) as *mut i8;
            strcpy(dest, s1);
            strcat(dest, s2);

            assert_eq!(strcmp(dest, b"helloworld\0".as_ptr() as *const i8), 0);

            free(s1 as *mut c_void);
            free(s2 as *mut c_void);
            free(dest as *mut c_void);
        }
    }
}