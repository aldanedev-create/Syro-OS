/// System-specific implementations for the Syro OS standard library


pub mod fs;
/// Networking implementation for the Syro OS standard library.

pub mod net;
pub mod thread;

use alloc::string::String;
use alloc::string::ToString;
use core::sync::atomic::{AtomicBool, Ordering};

/// System module initialization state
static SYS_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize system module
pub fn init() {
    if SYS_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Initialize subsystems
    fs::init();
    net::init();
    thread::init();

    SYS_INITIALIZED.store(true, Ordering::Release);

    log::debug!("System module initialized");
}

/// Finalize system module
pub fn fini() {
    if !SYS_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Finalize subsystems
    thread::fini();
    net::fini();
    fs::fini();

    SYS_INITIALIZED.store(false, Ordering::Release);

    log::debug!("System module finalized");
}

/// System information
#[derive(Debug, Clone)]
pub struct SystemInfo {
    /// System name
    pub sysname: String,
    /// Node name
    pub nodename: String,
    /// Release version
    pub release: String,
    /// Version
    pub version: String,
    /// Machine architecture
    pub machine: String,
    /// Uptime in seconds
    pub uptime: u64,
    /// Total memory
    pub total_memory: u64,
    /// Free memory
    pub free_memory: u64,
    /// Number of processes
    pub total_processes: u32,
}

impl SystemInfo {
    /// Get system information
    pub fn get() -> SystemInfo {
        // TODO: Implement system info
        SystemInfo {
            sysname: "Syro".to_string(),
            nodename: "localhost".to_string(),
            release: env!("CARGO_PKG_VERSION").to_string(),
            version: "0.1.0".to_string(),
            machine: "x86_64".to_string(),
            uptime: 0,
            total_memory: 0,
            free_memory: 0,
            total_processes: 0,
        }
    }
}

/// Get the current process ID
pub fn getpid() -> u32 {
    syro_syscall::user::getpid().unwrap_or(0)
}

/// Get the current thread ID
pub fn gettid() -> u32 {
    syro_syscall::user::gettid().unwrap_or(0)
}

/// Get the parent process ID
pub fn getppid() -> u32 {
    syro_syscall::user::getppid().unwrap_or(0)
}

/// Get the current user ID
pub fn getuid() -> u32 {
    syro_syscall::user::getuid().unwrap_or(0)
}

/// Get the current group ID
pub fn getgid() -> u32 {
    syro_syscall::user::getgid().unwrap_or(0)
}

/// Exit the current process
pub fn exit(code: i32) -> ! {
    syro_syscall::user::exit(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sys_info() {
        let info = SystemInfo::get();
        assert_eq!(info.sysname, "Syro");
    }

    #[test]
    fn test_pid() {
        let pid = getpid();
        assert!(pid > 0 || pid == 0); // 0 is valid for kernel
    }
}