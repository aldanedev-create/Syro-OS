//! Syro OS Shell Adapter for Ion
//!
//! This crate provides the platform-specific adapter layer for the Ion shell
//! to run on Syro OS. It implements:
//! - Filesystem operations (fs.rs)
//! - Process management (process.rs)
//! - Terminal/PTY handling (tty.rs)
//!
//! The adapter translates between Ion's expectations and Syro OS APIs.

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod fs;
pub mod process;
pub mod tty;

// Re-export for convenience
pub use fs::SyroFs;
pub use process::SyroProcess;
pub use tty::SyroTty;

/// Shell adapter version
pub const SHELL_ADAPTER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Shell adapter initialization state
static ADAPTER_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the shell adapter
pub fn init() -> Result<(), ShellError> {
    if ADAPTER_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize subsystems
    fs::init()?;
    process::init()?;
    tty::init()?;

    ADAPTER_INITIALIZED.store(true, Ordering::Release);

    log::debug!("Shell adapter initialized");
    Ok(())
}

/// Shutdown the shell adapter
pub fn shutdown() {
    if !ADAPTER_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Shutdown subsystems
    tty::shutdown();
    process::shutdown();
    fs::shutdown();

    ADAPTER_INITIALIZED.store(false, Ordering::Release);

    log::debug!("Shell adapter shutdown");
}

/// Check if the adapter is initialized
pub fn is_initialized() -> bool {
    ADAPTER_INITIALIZED.load(Ordering::Acquire)
}

/// Shell error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellError {
    /// Filesystem error
    FsError,
    /// Process error
    ProcessError,
    /// Terminal error
    TtyError,
    /// Permission denied
    PermissionDenied,
    /// Out of memory
    OutOfMemory,
    /// Invalid argument
    InvalidArgument,
    /// Not found
    NotFound,
    /// Already exists
    AlreadyExists,
    /// Not implemented
    NotImplemented,
    /// I/O error
    IoError,
    /// Would block
    WouldBlock,
    /// Interrupted
    Interrupted,
    /// Connection refused
    ConnectionRefused,
    /// Broken pipe
    BrokenPipe,
}

impl core::fmt::Display for ShellError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::FsError => write!(f, "Filesystem error"),
            Self::ProcessError => write!(f, "Process error"),
            Self::TtyError => write!(f, "Terminal error"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::NotFound => write!(f, "Not found"),
            Self::AlreadyExists => write!(f, "Already exists"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::IoError => write!(f, "I/O error"),
            Self::WouldBlock => write!(f, "Operation would block"),
            Self::Interrupted => write!(f, "Operation interrupted"),
            Self::ConnectionRefused => write!(f, "Connection refused"),
            Self::BrokenPipe => write!(f, "Broken pipe"),
        }
    }
}

/// Shell result type
pub type ShellResult<T> = core::result::Result<T, ShellError>;

/// Convert ShellError to i32 (for errno)
impl From<ShellError> for i32 {
    fn from(err: ShellError) -> Self {
        match err {
            ShellError::FsError => 5,       // EIO
            ShellError::ProcessError => 5,   // EIO
            ShellError::TtyError => 5,       // EIO
            ShellError::PermissionDenied => 13, // EACCES
            ShellError::OutOfMemory => 12,   // ENOMEM
            ShellError::InvalidArgument => 22, // EINVAL
            ShellError::NotFound => 2,       // ENOENT
            ShellError::AlreadyExists => 17, // EEXIST
            ShellError::NotImplemented => 38, // ENOSYS
            ShellError::IoError => 5,        // EIO
            ShellError::WouldBlock => 11,    // EAGAIN
            ShellError::Interrupted => 4,    // EINTR
            ShellError::ConnectionRefused => 111, // ECONNREFUSED
            ShellError::BrokenPipe => 32,    // EPIPE
        }
    }
}

/// Shell environment variables
pub struct ShellEnv {
    /// Environment variable map
    vars: spin::Mutex<alloc::collections::BTreeMap<String, String>>,
    /// Shell path
    path: spin::Mutex<Vec<String>>,
    /// Current working directory
    cwd: spin::Mutex<String>,
    /// Home directory
    home: spin::Mutex<String>,
    /// User name
    user: spin::Mutex<String>,
    /// Host name
    hostname: spin::Mutex<String>,
}

impl ShellEnv {
    /// Create a new shell environment
    pub const fn new() -> Self {
        Self {
            vars: spin::Mutex::new(alloc::collections::BTreeMap::new()),
            path: spin::Mutex::new(Vec::new()),
            cwd: spin::Mutex::new("/".to_string()),
            home: spin::Mutex::new("/home/user".to_string()),
            user: spin::Mutex::new("user".to_string()),
            hostname: spin::Mutex::new("syro".to_string()),
        }
    }

    /// Initialize the environment
    pub fn init(&self) {
        let mut vars = self.vars.lock();
        vars.insert("HOME".to_string(), self.home.lock().clone());
        vars.insert("USER".to_string(), self.user.lock().clone());
        vars.insert("HOSTNAME".to_string(), self.hostname.lock().clone());
        vars.insert("TERM".to_string(), "xterm-256color".to_string());
        vars.insert("SHELL".to_string(), "/bin/ion".to_string());
        vars.insert("PWD".to_string(), self.cwd.lock().clone());
        vars.insert("OLDPWD".to_string(), self.cwd.lock().clone());

        let mut path = self.path.lock();
        path.push("/bin".to_string());
        path.push("/usr/bin".to_string());
        path.push("/usr/local/bin".to_string());
    }

    /// Get an environment variable
    pub fn get(&self, key: &str) -> Option<String> {
        self.vars.lock().get(key).cloned()
    }

    /// Set an environment variable
    pub fn set(&self, key: &str, value: &str) {
        self.vars.lock().insert(key.to_string(), value.to_string());
    }

    /// Remove an environment variable
    pub fn remove(&self, key: &str) {
        self.vars.lock().remove(key);
    }

    /// Get the current working directory
    pub fn cwd(&self) -> String {
        self.cwd.lock().clone()
    }

    /// Set the current working directory
    pub fn set_cwd(&self, path: &str) {
        *self.cwd.lock() = path.to_string();
        self.set("PWD", path);
    }

    /// Get the shell path
    pub fn path(&self) -> Vec<String> {
        self.path.lock().clone()
    }

    /// Set the shell path
    pub fn set_path(&self, path: Vec<String>) {
        *self.path.lock() = path;
        self.set("PATH", &path.join(":"));
    }

    /// Get the home directory
    pub fn home(&self) -> String {
        self.home.lock().clone()
    }

    /// Set the home directory
    pub fn set_home(&self, home: &str) {
        *self.home.lock() = home.to_string();
        self.set("HOME", home);
    }

    /// Get the user name
    pub fn user(&self) -> String {
        self.user.lock().clone()
    }

    /// Set the user name
    pub fn set_user(&self, user: &str) {
        *self.user.lock() = user.to_string();
        self.set("USER", user);
    }

    /// Get the hostname
    pub fn hostname(&self) -> String {
        self.hostname.lock().clone()
    }

    /// Set the hostname
    pub fn set_hostname(&self, hostname: &str) {
        *self.hostname.lock() = hostname.to_string();
        self.set("HOSTNAME", hostname);
    }

    /// Get all environment variables
    pub fn all(&self) -> alloc::collections::BTreeMap<String, String> {
        self.vars.lock().clone()
    }
}

/// Global shell environment
static SHELL_ENV: ShellEnv = ShellEnv::new();

/// Get the global shell environment
pub fn env() -> &'static ShellEnv {
    &SHELL_ENV
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_env() {
        let env = ShellEnv::new();
        env.init();

        assert_eq!(env.get("HOME"), Some("/home/user".to_string()));
        assert_eq!(env.get("USER"), Some("user".to_string()));
        assert_eq!(env.get("TERM"), Some("xterm-256color".to_string()));
    }

    #[test]
    fn test_shell_error_conversion() {
        let err = ShellError::NotFound;
        let errno: i32 = err.into();
        assert_eq!(errno, 2);

        let err = ShellError::PermissionDenied;
        let errno: i32 = err.into();
        assert_eq!(errno, 13);
    }
}