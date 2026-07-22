//! Syro OS Application Binary Interface (ABI)
//!
//! This crate defines the stable ABI between user-space applications
//! and the Syro OS kernel.
//!
//! # Overview
//!
//! The Syro OS ABI provides:
//! - System call numbers and signatures
//! - IPC protocol definitions
//! - Core data structures
//! - Error codes
//! - Capability definitions
//!
//! # Stability
//!
//! This ABI follows Semantic Versioning. The current version is 1.0.0.
//! See the [stability policy](https://docs.syro-os.org/abi/stability)
//! for more information.
//!
//! # Usage
//!
//! ## In the Kernel
//!
//! ```rust
//! use syro_abi::syscall::SyscallNumber;
//! use syro_abi::ipc::Message;
//! use syro_abi::fs::FileStat;
//! ```
//!
//! ## In User Applications
//!
//! ```rust
//! use syro_abi::syscall::syscall;
//! use syro_abi::error::Errno;
//! use syro_abi::types::Pid;
//! ```
//!
//! # Feature Flags
//!
//! - `serde`: Enable serialization support
//! - `alloc`: Enable allocation support
//! - `std`: Enable standard library support

#![no_std]
#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]
#![allow(clippy::module_name_repetitions)]
#![cfg_attr(feature = "serde", allow(unused_imports))]

// External crate imports
#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(test)]
extern crate std;

// Module exports
pub mod error;
pub mod handle;
pub mod ipc;
pub mod types;

// Re-exports for convenience
pub use error::{Errno, Result};
pub use handle::{Handle, HandlePermissions, HandleType};
pub use ipc::{Capability, Channel, IpcFlags, IpcPriority, Message, Port};
pub use types::{
    AddressFamily, FilePermissions, FileType, Gid, OpenFlags, Pid, ProcessPriority, ProcessState,
    SecurityContext, SecurityLevel, SocketAddress, SocketType, Tid, Uid,
};

/// ABI version information
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbiVersion {
    /// Major version (breaking changes)
    pub major: u32,
    /// Minor version (new features, backward compatible)
    pub minor: u32,
    /// Patch version (bug fixes)
    pub patch: u32,
}

impl AbiVersion {
    /// Current ABI version: 1.0.0
    pub const CURRENT: Self = Self {
        major: 1,
        minor: 0,
        patch: 0,
    };

    /// Create a new version
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Get the ABI version as a string
    pub fn as_str(&self) -> &'static str {
        // This is a compile-time constant, so we can return a static string
        // In a real implementation, we'd format at runtime
        "1.0.0"
    }

    /// Check if this version is compatible with another
    pub fn compatible_with(&self, other: &Self) -> bool {
        self.major == other.major
    }

    /// Check if this version is newer than another
    pub fn newer_than(&self, other: &Self) -> bool {
        self.major > other.major
            || (self.major == other.major && self.minor > other.minor)
            || (self.major == other.major && self.minor == other.minor && self.patch > other.patch)
    }
}

impl core::fmt::Display for AbiVersion {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Magic number for ABI validation
pub const ABI_MAGIC: u32 = 0xDEAD_BEEF;

/// Maximum ABI name length
pub const ABI_NAME_MAX: usize = 64;

/// ABI name for version identification
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AbiName {
    /// Magic number for validation
    pub magic: u32,
    /// ABI name (null-terminated)
    pub name: [u8; ABI_NAME_MAX],
    /// ABI version
    pub version: AbiVersion,
}

impl AbiName {
    /// Create a new ABI name with the current version
    pub fn new() -> Self {
        let mut name = [0u8; ABI_NAME_MAX];
        let name_bytes = b"syro-abi";
        let len = name_bytes.len().min(ABI_NAME_MAX - 1);
        name[..len].copy_from_slice(&name_bytes[..len]);

        Self {
            magic: ABI_MAGIC,
            name,
            version: AbiVersion::CURRENT,
        }
    }

    /// Check if the magic number is valid
    pub fn is_valid(&self) -> bool {
        self.magic == ABI_MAGIC
    }

    /// Get the ABI name as a string
    pub fn name_str(&self) -> &str {
        let len = self
            .name
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(ABI_NAME_MAX);
        core::str::from_utf8(&self.name[..len]).unwrap_or("unknown")
    }
}

impl Default for AbiName {
    fn default() -> Self {
        Self::new()
    }
}

/// ABI feature flags
#[derive(Debug, Clone, Copy)]
pub struct AbiFeatures {
    bits: u32,
}

impl AbiFeatures {
    /// Empty features
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// System call interface
    pub const SYSCALL: Self = Self { bits: 1 << 0 };
    /// IPC protocol
    pub const IPC: Self = Self { bits: 1 << 1 };
    /// Capability system
    pub const CAPABILITY: Self = Self { bits: 1 << 2 };
    /// Audit logging
    pub const AUDIT: Self = Self { bits: 1 << 3 };
    /// Networking
    pub const NETWORK: Self = Self { bits: 1 << 4 };
    /// Filesystem
    pub const FILESYSTEM: Self = Self { bits: 1 << 5 };

    /// Check if a feature is present
    pub fn has(&self, feature: Self) -> bool {
        (self.bits & feature.bits) != 0
    }

    /// Add a feature
    pub fn add(&mut self, feature: Self) {
        self.bits |= feature.bits;
    }

    /// Remove a feature
    pub fn remove(&mut self, feature: Self) {
        self.bits &= !feature.bits;
    }

    /// Get all features
    pub const fn all() -> Self {
        Self {
            bits: Self::SYSCALL.bits
                | Self::IPC.bits
                | Self::CAPABILITY.bits
                | Self::AUDIT.bits
                | Self::NETWORK.bits
                | Self::FILESYSTEM.bits,
        }
    }
}

impl Default for AbiFeatures {
    fn default() -> Self {
        Self::all()
    }
}

/// System call interface module
pub mod syscall {
    //! System call definitions for the Syro OS ABI

    /// System call numbers
    #[repr(usize)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SyscallNumber {
        // Process management (0-9)
        /// Create a process.
        ProcessSpawn = 0,
        /// Terminate the current process.
        ProcessExit = 1,
        /// Wait for a child process.
        ProcessWait = 2,
        /// Request termination of a process.
        ProcessKill = 3,
        /// Query process information.
        ProcessInfo = 4,
        /// Yield the processor.
        ProcessYield = 5,
        /// Sleep the current process.
        ProcessSleep = 6,
        /// Query the current process identifier.
        ProcessGetPid = 7,
        /// Query the current thread identifier.
        ProcessGetTid = 8,
        /// Set a process scheduling priority.
        ProcessSetPriority = 9,

        // Thread management (10-19)
        /// Create a thread.
        ThreadCreate = 10,
        /// Terminate the current thread.
        ThreadExit = 11,
        /// Wait for a thread to terminate.
        ThreadJoin = 12,
        /// Yield the current thread's time slice.
        ThreadYield = 13,
        /// Sleep the current thread.
        ThreadSleep = 14,

        // Memory management (20-29)
        /// Map virtual memory.
        MemoryMap = 20,
        /// Unmap virtual memory.
        MemoryUnmap = 21,
        /// Change virtual-memory protection.
        MemoryProtect = 22,
        /// Allocate anonymous memory.
        MemoryAlloc = 23,
        /// Free anonymous memory.
        MemoryFree = 24,
        /// Create a shared-memory object.
        MemorySharedCreate = 25,
        /// Map a shared-memory object.
        MemorySharedMap = 26,
        /// Unmap a shared-memory object.
        MemorySharedUnmap = 27,

        // File system (30-49)
        /// Open a file or directory.
        FileOpen = 30,
        /// Close a file handle.
        FileClose = 31,
        /// Read from a file handle.
        FileRead = 32,
        /// Write to a file handle.
        FileWrite = 33,
        /// Change a file offset.
        FileSeek = 34,
        /// Query file metadata.
        FileStat = 35,
        /// Change a file length.
        FileTruncate = 36,
        /// Synchronize file data.
        FileSync = 37,
        /// Create a directory.
        FileMkdir = 38,
        /// Remove an empty directory.
        FileRmdir = 39,
        /// Remove a directory entry.
        FileUnlink = 40,
        /// Rename a directory entry.
        FileRename = 41,
        /// Read directory entries.
        FileReadDir = 42,
        /// Change file permissions.
        FileChmod = 43,
        /// Change file ownership.
        FileChown = 44,
        /// Mount a filesystem.
        FileMount = 45,
        /// Unmount a filesystem.
        FileUnmount = 46,

        // IPC (50-59)
        /// Create an IPC channel.
        IpcChannelCreate = 50,
        /// Destroy an IPC channel.
        IpcChannelDestroy = 51,
        /// Send on an IPC channel.
        IpcChannelSend = 52,
        /// Receive from an IPC channel.
        IpcChannelReceive = 53,
        /// Create an IPC port.
        IpcPortCreate = 54,
        /// Destroy an IPC port.
        IpcPortDestroy = 55,
        /// Send to an IPC port.
        IpcPortSend = 56,
        /// Receive from an IPC port.
        IpcPortReceive = 57,
        /// Process pending IPC port messages.
        IpcPortProcess = 58,

        // Networking (60-69)
        /// Create a network socket.
        NetSocket = 60,
        /// Bind a socket address.
        NetBind = 61,
        /// Connect a socket.
        NetConnect = 62,
        /// Listen for socket connections.
        NetListen = 63,
        /// Accept a socket connection.
        NetAccept = 64,
        /// Send socket data.
        NetSend = 65,
        /// Receive socket data.
        NetReceive = 66,
        /// Send a datagram to an address.
        NetSendTo = 67,
        /// Receive a datagram and its source address.
        NetReceiveFrom = 68,
        /// Close a network socket.
        NetClose = 69,

        // Security (70-79)
        /// Query a capability grant.
        SecurityCapabilityQuery = 70,
        /// Request a capability grant.
        SecurityCapabilityRequest = 71,
        /// Emit an audit event.
        SecurityAuditEmit = 72,
        /// Query the current security context.
        SecurityGetContext = 73,
        /// Set a security context.
        SecuritySetContext = 74,

        // Time (80-89)
        /// Read a clock.
        TimeClockGet = 80,
        /// Create a timer.
        TimeTimerCreate = 81,
        /// Configure a timer.
        TimeTimerSet = 82,
        /// Delete a timer.
        TimeTimerDelete = 83,
        /// Sleep until a time deadline.
        TimeSleep = 84,

        // Process control (90-99)
        /// Replace the current process image.
        Exec = 90,
        /// Create a child process by copying the current process.
        Fork = 91,
        /// Create a process or thread with explicit sharing flags.
        Clone = 92,
        /// Wait for a process identifier.
        WaitPid = 93,
        /// Query the parent process identifier.
        GetPpid = 94,
        /// Query the user identifier.
        GetUid = 95,
        /// Query the group identifier.
        GetGid = 96,
        /// Set the user identifier.
        SetUid = 97,
        /// Set the group identifier.
        SetGid = 98,

        // Device (100-109)
        /// Open a device handle.
        DeviceOpen = 100,
        /// Close a device handle.
        DeviceClose = 101,
        /// Read from a device handle.
        DeviceRead = 102,
        /// Write to a device handle.
        DeviceWrite = 103,
        /// Issue a device-specific control operation.
        DeviceIoctl = 104,

        // System (110-119)
        /// Query system information.
        SystemInfo = 110,
        /// Reboot the system.
        SystemReboot = 111,
        /// Shut down the system.
        SystemShutdown = 112,
        /// Query system uptime.
        SystemUptime = 113,

        // Debug (120-129)
        /// Emit a debug trace event.
        DebugTrace = 120,
        /// Request a debugger break.
        DebugBreak = 121,
        /// Print a debug message.
        DebugPrint = 122,

        /// Unknown syscall
        Unknown = 999,
    }

    impl SyscallNumber {
        /// Get the syscall name
        pub fn name(&self) -> &'static str {
            match self {
                Self::ProcessSpawn => "process_spawn",
                Self::ProcessExit => "process_exit",
                Self::ProcessWait => "process_wait",
                Self::ProcessKill => "process_kill",
                Self::ProcessInfo => "process_info",
                Self::ProcessYield => "process_yield",
                Self::ProcessSleep => "process_sleep",
                Self::ProcessGetPid => "process_get_pid",
                Self::ProcessGetTid => "process_get_tid",
                Self::ProcessSetPriority => "process_set_priority",
                Self::ThreadCreate => "thread_create",
                Self::ThreadExit => "thread_exit",
                Self::ThreadJoin => "thread_join",
                Self::ThreadYield => "thread_yield",
                Self::ThreadSleep => "thread_sleep",
                Self::MemoryMap => "memory_map",
                Self::MemoryUnmap => "memory_unmap",
                Self::MemoryProtect => "memory_protect",
                Self::MemoryAlloc => "memory_alloc",
                Self::MemoryFree => "memory_free",
                Self::MemorySharedCreate => "memory_shared_create",
                Self::MemorySharedMap => "memory_shared_map",
                Self::MemorySharedUnmap => "memory_shared_unmap",
                Self::FileOpen => "file_open",
                Self::FileClose => "file_close",
                Self::FileRead => "file_read",
                Self::FileWrite => "file_write",
                Self::FileSeek => "file_seek",
                Self::FileStat => "file_stat",
                Self::FileTruncate => "file_truncate",
                Self::FileSync => "file_sync",
                Self::FileMkdir => "file_mkdir",
                Self::FileRmdir => "file_rmdir",
                Self::FileUnlink => "file_unlink",
                Self::FileRename => "file_rename",
                Self::FileReadDir => "file_read_dir",
                Self::FileChmod => "file_chmod",
                Self::FileChown => "file_chown",
                Self::FileMount => "file_mount",
                Self::FileUnmount => "file_unmount",
                Self::IpcChannelCreate => "ipc_channel_create",
                Self::IpcChannelDestroy => "ipc_channel_destroy",
                Self::IpcChannelSend => "ipc_channel_send",
                Self::IpcChannelReceive => "ipc_channel_receive",
                Self::IpcPortCreate => "ipc_port_create",
                Self::IpcPortDestroy => "ipc_port_destroy",
                Self::IpcPortSend => "ipc_port_send",
                Self::IpcPortReceive => "ipc_port_receive",
                Self::IpcPortProcess => "ipc_port_process",
                Self::NetSocket => "net_socket",
                Self::NetBind => "net_bind",
                Self::NetConnect => "net_connect",
                Self::NetListen => "net_listen",
                Self::NetAccept => "net_accept",
                Self::NetSend => "net_send",
                Self::NetReceive => "net_receive",
                Self::NetSendTo => "net_send_to",
                Self::NetReceiveFrom => "net_receive_from",
                Self::NetClose => "net_close",
                Self::SecurityCapabilityQuery => "security_capability_query",
                Self::SecurityCapabilityRequest => "security_capability_request",
                Self::SecurityAuditEmit => "security_audit_emit",
                Self::SecurityGetContext => "security_get_context",
                Self::SecuritySetContext => "security_set_context",
                Self::TimeClockGet => "time_clock_get",
                Self::TimeTimerCreate => "time_timer_create",
                Self::TimeTimerSet => "time_timer_set",
                Self::TimeTimerDelete => "time_timer_delete",
                Self::TimeSleep => "time_sleep",
                Self::Exec => "exec",
                Self::Fork => "fork",
                Self::Clone => "clone",
                Self::WaitPid => "wait_pid",
                Self::GetPpid => "get_ppid",
                Self::GetUid => "get_uid",
                Self::GetGid => "get_gid",
                Self::SetUid => "set_uid",
                Self::SetGid => "set_gid",
                Self::DeviceOpen => "device_open",
                Self::DeviceClose => "device_close",
                Self::DeviceRead => "device_read",
                Self::DeviceWrite => "device_write",
                Self::DeviceIoctl => "device_ioctl",
                Self::SystemInfo => "system_info",
                Self::SystemReboot => "system_reboot",
                Self::SystemShutdown => "system_shutdown",
                Self::SystemUptime => "system_uptime",
                Self::DebugTrace => "debug_trace",
                Self::DebugBreak => "debug_break",
                Self::DebugPrint => "debug_print",
                Self::Unknown => "unknown",
            }
        }

        /// Get the syscall number
        pub fn as_usize(&self) -> usize {
            *self as usize
        }

        /// Get the syscall from a number
        pub fn from_usize(n: usize) -> Self {
            match n {
                0 => Self::ProcessSpawn,
                1 => Self::ProcessExit,
                2 => Self::ProcessWait,
                3 => Self::ProcessKill,
                4 => Self::ProcessInfo,
                5 => Self::ProcessYield,
                6 => Self::ProcessSleep,
                7 => Self::ProcessGetPid,
                8 => Self::ProcessGetTid,
                9 => Self::ProcessSetPriority,
                10 => Self::ThreadCreate,
                11 => Self::ThreadExit,
                12 => Self::ThreadJoin,
                13 => Self::ThreadYield,
                14 => Self::ThreadSleep,
                20 => Self::MemoryMap,
                21 => Self::MemoryUnmap,
                22 => Self::MemoryProtect,
                23 => Self::MemoryAlloc,
                24 => Self::MemoryFree,
                25 => Self::MemorySharedCreate,
                26 => Self::MemorySharedMap,
                27 => Self::MemorySharedUnmap,
                30 => Self::FileOpen,
                31 => Self::FileClose,
                32 => Self::FileRead,
                33 => Self::FileWrite,
                34 => Self::FileSeek,
                35 => Self::FileStat,
                36 => Self::FileTruncate,
                37 => Self::FileSync,
                38 => Self::FileMkdir,
                39 => Self::FileRmdir,
                40 => Self::FileUnlink,
                41 => Self::FileRename,
                42 => Self::FileReadDir,
                43 => Self::FileChmod,
                44 => Self::FileChown,
                45 => Self::FileMount,
                46 => Self::FileUnmount,
                50 => Self::IpcChannelCreate,
                51 => Self::IpcChannelDestroy,
                52 => Self::IpcChannelSend,
                53 => Self::IpcChannelReceive,
                54 => Self::IpcPortCreate,
                55 => Self::IpcPortDestroy,
                56 => Self::IpcPortSend,
                57 => Self::IpcPortReceive,
                58 => Self::IpcPortProcess,
                60 => Self::NetSocket,
                61 => Self::NetBind,
                62 => Self::NetConnect,
                63 => Self::NetListen,
                64 => Self::NetAccept,
                65 => Self::NetSend,
                66 => Self::NetReceive,
                67 => Self::NetSendTo,
                68 => Self::NetReceiveFrom,
                69 => Self::NetClose,
                70 => Self::SecurityCapabilityQuery,
                71 => Self::SecurityCapabilityRequest,
                72 => Self::SecurityAuditEmit,
                73 => Self::SecurityGetContext,
                74 => Self::SecuritySetContext,
                80 => Self::TimeClockGet,
                81 => Self::TimeTimerCreate,
                82 => Self::TimeTimerSet,
                83 => Self::TimeTimerDelete,
                84 => Self::TimeSleep,
                90 => Self::Exec,
                91 => Self::Fork,
                92 => Self::Clone,
                93 => Self::WaitPid,
                94 => Self::GetPpid,
                95 => Self::GetUid,
                96 => Self::GetGid,
                97 => Self::SetUid,
                98 => Self::SetGid,
                100 => Self::DeviceOpen,
                101 => Self::DeviceClose,
                102 => Self::DeviceRead,
                103 => Self::DeviceWrite,
                104 => Self::DeviceIoctl,
                110 => Self::SystemInfo,
                111 => Self::SystemReboot,
                112 => Self::SystemShutdown,
                113 => Self::SystemUptime,
                120 => Self::DebugTrace,
                121 => Self::DebugBreak,
                122 => Self::DebugPrint,
                _ => Self::Unknown,
            }
        }
    }

    /// System call context
    #[repr(C)]
    #[derive(Debug, Clone, Copy)]
    pub struct SyscallContext {
        /// Process ID
        pub pid: u32,
        /// Thread ID
        pub tid: u32,
        /// User stack pointer
        pub user_sp: usize,
        /// User instruction pointer
        pub user_ip: usize,
        /// Syscall arguments (max 6)
        pub args: [usize; 6],
    }

    impl SyscallContext {
        /// Create a new syscall context
        pub fn new(pid: u32, tid: u32, user_sp: usize, user_ip: usize, args: [usize; 6]) -> Self {
            Self {
                pid,
                tid,
                user_sp,
                user_ip,
                args,
            }
        }

        /// Get an argument by index
        pub fn arg(&self, index: usize) -> Option<usize> {
            if index < 6 {
                Some(self.args[index])
            } else {
                None
            }
        }
    }

    /// System call result
    #[repr(C)]
    #[derive(Debug, Clone, Copy)]
    pub struct SyscallResult {
        /// Return value
        pub ret: usize,
        /// Error code (0 = success)
        pub errno: i32,
    }

    impl SyscallResult {
        /// Create a successful result
        pub const fn success(ret: usize) -> Self {
            Self { ret, errno: 0 }
        }

        /// Create an error result
        pub const fn error(errno: i32) -> Self {
            Self { ret: 0, errno }
        }

        /// Check if the result is successful
        pub fn is_success(&self) -> bool {
            self.errno == 0
        }

        /// Get the error code
        pub fn errno(&self) -> i32 {
            self.errno
        }

        /// Get the return value
        pub fn ret(&self) -> usize {
            self.ret
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syscall::{SyscallContext, SyscallNumber, SyscallResult};

    #[test]
    fn test_abi_version() {
        let version = AbiVersion::CURRENT;
        assert_eq!(version.major, 1);
        assert_eq!(version.minor, 0);
        assert_eq!(version.patch, 0);

        let v1 = AbiVersion::new(1, 2, 3);
        let v2 = AbiVersion::new(1, 2, 3);
        assert!(v1.compatible_with(&v2));
        assert!(!v1.compatible_with(&AbiVersion::new(2, 0, 0)));
    }

    #[test]
    fn test_abi_name() {
        let name = AbiName::new();
        assert!(name.is_valid());
        assert_eq!(name.name_str(), "syro-abi");
        assert_eq!(name.version.major, 1);
    }

    #[test]
    fn test_abi_features() {
        let mut features = AbiFeatures::empty();
        assert!(!features.has(AbiFeatures::SYSCALL));

        features.add(AbiFeatures::SYSCALL);
        assert!(features.has(AbiFeatures::SYSCALL));

        features.remove(AbiFeatures::SYSCALL);
        assert!(!features.has(AbiFeatures::SYSCALL));
    }

    #[test]
    fn test_syscall_number() {
        assert_eq!(SyscallNumber::ProcessGetPid.name(), "process_get_pid");
        assert_eq!(SyscallNumber::FileOpen.name(), "file_open");
        assert_eq!(SyscallNumber::Unknown.name(), "unknown");

        assert_eq!(SyscallNumber::from_usize(7), SyscallNumber::ProcessGetPid);
        assert_eq!(SyscallNumber::from_usize(30), SyscallNumber::FileOpen);
        assert_eq!(SyscallNumber::from_usize(999), SyscallNumber::Unknown);
    }

    #[test]
    fn test_syscall_context() {
        let ctx = SyscallContext::new(1, 2, 0x1000, 0x2000, [10, 20, 30, 40, 50, 60]);
        assert_eq!(ctx.pid, 1);
        assert_eq!(ctx.tid, 2);
        assert_eq!(ctx.user_sp, 0x1000);
        assert_eq!(ctx.user_ip, 0x2000);
        assert_eq!(ctx.arg(0), Some(10));
        assert_eq!(ctx.arg(5), Some(60));
        assert_eq!(ctx.arg(6), None);
    }

    #[test]
    fn test_syscall_result() {
        let result = SyscallResult::success(42);
        assert!(result.is_success());
        assert_eq!(result.ret(), 42);
        assert_eq!(result.errno(), 0);

        let error = SyscallResult::error(12);
        assert!(!error.is_success());
        assert_eq!(error.errno(), 12);
    }
}
