//! Syro OS Compatibility Layer
//!
//! This crate provides compatibility layers for:
//! - POSIX APIs
//! - Legacy system interfaces
//! - C standard library functions
//! - Common Unix utilities
//!
//! # Overview
//!
//! The compatibility layer allows existing POSIX applications to
//! run on Syro OS with minimal modifications.

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![feature(asm_const)]
#![deny(missing_docs)]
#![allow(unsafe_code)]

#[macro_use]
extern crate alloc;

use core::ptr;
use core::slice;
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};

use alloc::string::String;
use alloc::vec::Vec;

// Module exports
pub mod posix;

// Re-export for convenience
pub use posix::*;

/// Compatibility layer version
pub const COMPAT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Compatibility layer initialization state
static COMPAT_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the compatibility layer
pub fn init() {
    if COMPAT_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Initialize POSIX layer
    posix::init();

    // Mark as initialized
    COMPAT_INITIALIZED.store(true, Ordering::Release);

    log::debug!("Compatibility layer initialized");
}

/// Finalize the compatibility layer
pub fn fini() {
    if !COMPAT_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Finalize POSIX layer
    posix::fini();

    COMPAT_INITIALIZED.store(false, Ordering::Release);

    log::debug!("Compatibility layer finalized");
}

/// Check if the compatibility layer is initialized
pub fn is_initialized() -> bool {
    COMPAT_INITIALIZED.load(Ordering::Acquire)
}

/// Compatibility error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompatError {
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// IO error
    IoError,
    /// Not found
    NotFound,
    /// Permission denied
    PermissionDenied,
    /// Already exists
    AlreadyExists,
    /// Not implemented
    NotImplemented,
    /// Invalid data
    InvalidData,
    /// Interrupted
    Interrupted,
    /// Timed out
    TimedOut,
    /// Would block
    WouldBlock,
}

impl core::fmt::Display for CompatError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::IoError => write!(f, "IO error"),
            Self::NotFound => write!(f, "Not found"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::AlreadyExists => write!(f, "Already exists"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::InvalidData => write!(f, "Invalid data"),
            Self::Interrupted => write!(f, "Interrupted"),
            Self::TimedOut => write!(f, "Timed out"),
            Self::WouldBlock => write!(f, "Would block"),
        }
    }
}

/// Compatibility result type
pub type CompatResult<T> = core::result::Result<T, CompatError>;

/// C-style string utilities
#[derive(Debug)]
pub struct CString {
    data: alloc::vec::Vec<u8>,
}

impl CString {
    /// Create a new C string from a Rust string
    pub fn new(s: &str) -> Self {
        let mut data = s.as_bytes().to_vec();
        data.push(0);
        Self { data }
    }

    /// Create a new C string from raw bytes
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let mut data = bytes.to_vec();
        data.push(0);
        Self { data }
    }

    /// Get the raw pointer
    pub fn as_ptr(&self) -> *const u8 {
        self.data.as_ptr()
    }

    /// Get the raw mutable pointer
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.data.as_mut_ptr()
    }

    /// Get the length (excluding null terminator)
    pub fn len(&self) -> usize {
        self.data.len().saturating_sub(1)
    }

    /// Check if the string is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Convert to a Rust string
    pub fn to_str(&self) -> CompatResult<&str> {
        core::str::from_utf8(&self.data[..self.len()])
            .map_err(|_| CompatError::InvalidData)
    }
}

/// CString builder
pub struct CStringBuilder {
    data: alloc::vec::Vec<u8>,
}

impl CStringBuilder {
    /// Create a new C string builder
    pub fn new() -> Self {
        Self {
            data: alloc::vec::Vec::new(),
        }
    }

    /// Append a string
    pub fn push_str(&mut self, s: &str) {
        self.data.extend_from_slice(s.as_bytes());
    }

    /// Append a character
    pub fn push_char(&mut self, c: char) {
        let mut buf = [0u8; 4];
        let bytes = c.encode_utf8(&mut buf).as_bytes();
        self.data.extend_from_slice(bytes);
    }

    /// Append a byte
    pub fn push_byte(&mut self, b: u8) {
        self.data.push(b);
    }

    /// Build the C string
    pub fn build(mut self) -> CString {
        self.data.push(0);
        CString { data: self.data }
    }
}

impl Default for CStringBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Environment variable operations
pub struct Env;

impl Env {
    /// Get an environment variable
    pub fn get(key: &str) -> Option<String> {
        unsafe {
            let key_ptr = key.as_ptr() as *const i8;
            let value_ptr = syro_syscall::user::syscall::syscall1(
                syro_abi::syscall::SyscallNumber::SecurityGetContext,
                key_ptr as usize,
            );
            if value_ptr == 0 {
                None
            } else {
                let cstr = core::ffi::CStr::from_ptr(value_ptr as *const i8);
                Some(cstr.to_str().unwrap_or("").to_string())
            }
        }
    }

    /// Set an environment variable
    pub fn set(key: &str, value: &str) -> CompatResult<()> {
        unsafe {
            let key_ptr = key.as_ptr() as *const i8;
            let value_ptr = value.as_ptr() as *const i8;
            let ret = syro_syscall::user::syscall::syscall2(
                syro_abi::syscall::SyscallNumber::SecuritySetContext,
                key_ptr as usize,
                value_ptr as usize,
            );
            if ret == 0 {
                Ok(())
            } else {
                Err(CompatError::PermissionDenied)
            }
        }
    }

    /// Remove an environment variable
    pub fn remove(key: &str) -> CompatResult<()> {
        unsafe {
            let key_ptr = key.as_ptr() as *const i8;
            let ret = syro_syscall::user::syscall::syscall1(
                syro_abi::syscall::SyscallNumber::SecuritySetContext,
                key_ptr as usize,
            );
            if ret == 0 {
                Ok(())
            } else {
                Err(CompatError::PermissionDenied)
            }
        }
    }
}

/// Program argument utilities
pub struct Args;

impl Args {
    /// Get the argument count
    pub fn count() -> i32 {
        unsafe { syro_syscall::user::syscall::syscall0(syro_abi::syscall::SyscallNumber::ProcessInfo) as i32 }
    }

    /// Get an argument by index
    pub fn get(index: usize) -> Option<String> {
        // TODO: Implement argument retrieval
        None
    }

    /// Get all arguments
    pub fn all() -> Vec<String> {
        let count = Self::count();
        let mut args = Vec::with_capacity(count as usize);
        for i in 0..count {
            if let Some(arg) = Self::get(i as usize) {
                args.push(arg);
            }
        }
        args
    }
}

/// Path utilities
pub struct Path;

impl Path {
    /// Get the current working directory
    pub fn current_dir() -> CompatResult<String> {
        // TODO: Implement getcwd
        Err(CompatError::NotImplemented)
    }

    /// Change the current working directory
    pub fn set_current_dir(path: &str) -> CompatResult<()> {
        // TODO: Implement chdir
        Err(CompatError::NotImplemented)
    }

    /// Check if a path is absolute
    pub fn is_absolute(path: &str) -> bool {
        path.starts_with('/')
    }

    /// Join two paths
    pub fn join(a: &str, b: &str) -> String {
        if a.ends_with('/') {
            format!("{}{}", a, b)
        } else {
            format!("{}/{}", a, b)
        }
    }

    /// Get the directory name
    pub fn dirname(path: &str) -> String {
        if let Some(last_slash) = path.rfind('/') {
            if last_slash == 0 {
                "/".to_string()
            } else {
                path[..last_slash].to_string()
            }
        } else {
            ".".to_string()
        }
    }

    /// Get the base name
    pub fn basename(path: &str) -> String {
        if let Some(last_slash) = path.rfind('/') {
            path[last_slash + 1..].to_string()
        } else {
            path.to_string()
        }
    }

    /// Get the extension
    pub fn extension(path: &str) -> Option<String> {
        if let Some(last_dot) = path.rfind('.') {
            Some(path[last_dot + 1..].to_string())
        } else {
            None
        }
    }

    /// Normalize a path
    pub fn normalize(path: &str) -> String {
        let parts: Vec<&str> = path.split('/').collect();
        let mut result = Vec::new();

        for part in parts {
            match part {
                "" | "." => continue,
                ".." => {
                    result.pop();
                }
                _ => result.push(part),
            }
        }

        if result.is_empty() {
            "/".to_string()
        } else {
            result.join("/")
        }
    }
}

/// File permissions (Unix-style)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileMode {
    bits: u32,
}

impl FileMode {
    /// Create a new file mode
    pub const fn new(bits: u32) -> Self {
        Self { bits }
    }

    /// Default permissions (rwx r-x r-x)
    pub const fn default() -> Self {
        Self { bits: 0o755 }
    }

    /// Read-only permissions (r-- r-- r--)
    pub const fn read_only() -> Self {
        Self { bits: 0o444 }
    }

    /// Check if owner has read permission
    pub fn owner_read(&self) -> bool {
        (self.bits & 0o400) != 0
    }

    /// Check if owner has write permission
    pub fn owner_write(&self) -> bool {
        (self.bits & 0o200) != 0
    }

    /// Check if owner has execute permission
    pub fn owner_execute(&self) -> bool {
        (self.bits & 0o100) != 0
    }

    /// Check if group has read permission
    pub fn group_read(&self) -> bool {
        (self.bits & 0o040) != 0
    }

    /// Check if group has write permission
    pub fn group_write(&self) -> bool {
        (self.bits & 0o020) != 0
    }

    /// Check if group has execute permission
    pub fn group_execute(&self) -> bool {
        (self.bits & 0o010) != 0
    }

    /// Check if others have read permission
    pub fn others_read(&self) -> bool {
        (self.bits & 0o004) != 0
    }

    /// Check if others have write permission
    pub fn others_write(&self) -> bool {
        (self.bits & 0o002) != 0
    }

    /// Check if others have execute permission
    pub fn others_execute(&self) -> bool {
        (self.bits & 0o001) != 0
    }
}

/// Signal handling (POSIX)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Hangup
    SIGHUP = 1,
    /// Interrupt
    SIGINT = 2,
    /// Quit
    SIGQUIT = 3,
    /// Illegal instruction
    SIGILL = 4,
    /// Trace/breakpoint trap
    SIGTRAP = 5,
    /// Abort
    SIGABRT = 6,
    /// Bus error
    SIGBUS = 7,
    /// Floating point exception
    SIGFPE = 8,
    /// Kill
    SIGKILL = 9,
    /// User defined signal 1
    SIGUSR1 = 10,
    /// Segmentation fault
    SIGSEGV = 11,
    /// User defined signal 2
    SIGUSR2 = 12,
    /// Broken pipe
    SIGPIPE = 13,
    /// Alarm clock
    SIGALRM = 14,
    /// Termination
    SIGTERM = 15,
    /// Stack fault
    SIGSTKFLT = 16,
    /// Child stopped/terminated
    SIGCHLD = 17,
    /// Continue if stopped
    SIGCONT = 18,
    /// Stop
    SIGSTOP = 19,
    /// Tty stop
    SIGTSTP = 20,
    /// Tty input
    SIGTTIN = 21,
    /// Tty output
    SIGTTOU = 22,
    /// Urgent condition
    SIGURG = 23,
    /// CPU limit exceeded
    SIGXCPU = 24,
    /// File size limit exceeded
    SIGXFSZ = 25,
    /// Virtual alarm clock
    SIGVTALRM = 26,
    /// Profiling alarm clock
    SIGPROF = 27,
    /// Window size change
    SIGWINCH = 28,
    /// I/O possible
    SIGIO = 29,
    /// Power failure
    SIGPWR = 30,
    /// Bad system call
    SIGSYS = 31,
}

impl Signal {
    /// Get the signal number
    pub fn as_i32(&self) -> i32 {
        *self as i32
    }

    /// Get the signal name
    pub fn name(&self) -> &'static str {
        match self {
            Self::SIGHUP => "SIGHUP",
            Self::SIGINT => "SIGINT",
            Self::SIGQUIT => "SIGQUIT",
            Self::SIGILL => "SIGILL",
            Self::SIGTRAP => "SIGTRAP",
            Self::SIGABRT => "SIGABRT",
            Self::SIGBUS => "SIGBUS",
            Self::SIGFPE => "SIGFPE",
            Self::SIGKILL => "SIGKILL",
            Self::SIGUSR1 => "SIGUSR1",
            Self::SIGSEGV => "SIGSEGV",
            Self::SIGUSR2 => "SIGUSR2",
            Self::SIGPIPE => "SIGPIPE",
            Self::SIGALRM => "SIGALRM",
            Self::SIGTERM => "SIGTERM",
            Self::SIGSTKFLT => "SIGSTKFLT",
            Self::SIGCHLD => "SIGCHLD",
            Self::SIGCONT => "SIGCONT",
            Self::SIGSTOP => "SIGSTOP",
            Self::SIGTSTP => "SIGTSTP",
            Self::SIGTTIN => "SIGTTIN",
            Self::SIGTTOU => "SIGTTOU",
            Self::SIGURG => "SIGURG",
            Self::SIGXCPU => "SIGXCPU",
            Self::SIGXFSZ => "SIGXFSZ",
            Self::SIGVTALRM => "SIGVTALRM",
            Self::SIGPROF => "SIGPROF",
            Self::SIGWINCH => "SIGWINCH",
            Self::SIGIO => "SIGIO",
            Self::SIGPWR => "SIGPWR",
            Self::SIGSYS => "SIGSYS",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cstring() {
        let cstr = CString::new("hello");
        assert_eq!(cstr.len(), 5);
        assert!(!cstr.is_empty());

        let s = cstr.to_str().unwrap();
        assert_eq!(s, "hello");
    }

    #[test]
    fn test_cstring_builder() {
        let mut builder = CStringBuilder::new();
        builder.push_str("hello");
        builder.push_char(' ');
        builder.push_str("world");

        let cstr = builder.build();
        assert_eq!(cstr.len(), 11);
        assert_eq!(cstr.to_str().unwrap(), "hello world");
    }

    #[test]
    fn test_path_utilities() {
        assert!(Path::is_absolute("/test/path"));
        assert!(!Path::is_absolute("test/path"));

        assert_eq!(Path::join("/test", "path"), "/test/path");
        assert_eq!(Path::join("/test/", "path"), "/test/path");

        assert_eq!(Path::dirname("/test/path/file.txt"), "/test/path");
        assert_eq!(Path::dirname("/test"), "/");
        assert_eq!(Path::dirname("file.txt"), ".");

        assert_eq!(Path::basename("/test/path/file.txt"), "file.txt");
        assert_eq!(Path::basename("/test"), "test");

        assert_eq!(Path::extension("file.txt"), Some("txt".to_string()));
        assert_eq!(Path::extension("file"), None);

        assert_eq!(Path::normalize("/a/./b/../c"), "/a/c");
        assert_eq!(Path::normalize("/a/b/../../c"), "/c");
    }

    #[test]
    fn test_file_mode() {
        let mode = FileMode::default();
        assert!(mode.owner_read());
        assert!(mode.owner_write());
        assert!(mode.owner_execute());
        assert!(mode.group_read());
        assert!(!mode.group_write());
        assert!(mode.group_execute());
        assert!(mode.others_read());
        assert!(!mode.others_write());
        assert!(mode.others_execute());

        let mode = FileMode::read_only();
        assert!(mode.owner_read());
        assert!(!mode.owner_write());
        assert!(!mode.owner_execute());
    }

    #[test]
    fn test_signal_names() {
        assert_eq!(Signal::SIGINT.name(), "SIGINT");
        assert_eq!(Signal::SIGTERM.name(), "SIGTERM");
        assert_eq!(Signal::SIGKILL.name(), "SIGKILL");
        assert_eq!(Signal::SIGSEGV.name(), "SIGSEGV");
    }
}