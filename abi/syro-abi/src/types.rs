//! Core type definitions for the Syro OS ABI
//!
//! This module defines the fundamental types used throughout
//! the Syro OS system including process IDs, user IDs, file types,
//! and other basic data types.

/// Process ID
pub type Pid = u32;

/// Thread ID
pub type Tid = u32;

/// User ID
pub type Uid = u32;

/// Group ID
pub type Gid = u32;

/// File descriptor
pub type Fd = i32;

/// Device ID
pub type DevId = u64;

/// Inode number
pub type Ino = u64;

/// Time value (nanoseconds)
pub type Time = u64;

/// Size in bytes
pub type Size = u64;

/// Offset in bytes
pub type Offset = i64;

/// Mode bits
pub type Mode = u32;

/// Process state
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    /// Process is being created
    Created = 0,
    /// Process is ready to run
    Ready = 1,
    /// Process is currently running
    Running = 2,
    /// Process is blocked (waiting for I/O, etc.)
    Blocked = 3,
    /// Process is sleeping
    Sleeping = 4,
    /// Process has been terminated
    Terminated = 5,
    /// Process is a zombie (waiting for parent to reap)
    Zombie = 6,
}

impl ProcessState {
    /// Check if the process is alive
    pub fn is_alive(&self) -> bool {
        !matches!(self, Self::Terminated | Self::Zombie)
    }

    /// Check if the process is schedulable
    pub fn is_schedulable(&self) -> bool {
        matches!(self, Self::Ready | Self::Running)
    }
}

/// Process priority
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProcessPriority {
    /// Idle priority (background tasks)
    Idle = 0,
    /// Low priority
    Low = 1,
    /// Normal priority (default)
    Normal = 2,
    /// High priority
    High = 3,
    /// Real-time priority
    Realtime = 4,
}

impl Default for ProcessPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// File type
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    /// Regular file
    Regular = 0,
    /// Directory
    Directory = 1,
    /// Character device
    CharDevice = 2,
    /// Block device
    BlockDevice = 3,
    /// Named pipe (FIFO)
    Fifo = 4,
    /// Socket
    Socket = 5,
    /// Symlink
    Symlink = 6,
    /// Special file
    Special = 7,
}

impl core::fmt::Display for FileType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Regular => write!(f, "regular"),
            Self::Directory => write!(f, "directory"),
            Self::CharDevice => write!(f, "char device"),
            Self::BlockDevice => write!(f, "block device"),
            Self::Fifo => write!(f, "fifo"),
            Self::Socket => write!(f, "socket"),
            Self::Symlink => write!(f, "symlink"),
            Self::Special => write!(f, "special"),
        }
    }
}

/// File permissions
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilePermissions {
    /// Owner read
    pub owner_read: bool,
    /// Owner write
    pub owner_write: bool,
    /// Owner execute
    pub owner_execute: bool,
    /// Group read
    pub group_read: bool,
    /// Group write
    pub group_write: bool,
    /// Group execute
    pub group_execute: bool,
    /// Others read
    pub others_read: bool,
    /// Others write
    pub others_write: bool,
    /// Others execute
    pub others_execute: bool,
}

impl FilePermissions {
    /// Create default permissions (rwx r-x r-x)
    pub const fn default() -> Self {
        Self {
            owner_read: true,
            owner_write: true,
            owner_execute: true,
            group_read: true,
            group_write: false,
            group_execute: true,
            others_read: true,
            others_write: false,
            others_execute: true,
        }
    }

    /// Create read-only permissions (r-- r-- r--)
    pub const fn read_only() -> Self {
        Self {
            owner_read: true,
            owner_write: false,
            owner_execute: false,
            group_read: true,
            group_write: false,
            group_execute: false,
            others_read: true,
            others_write: false,
            others_execute: false,
        }
    }

    /// Get mode bits (Unix-style)
    pub fn mode(&self) -> u16 {
        let mut mode = 0;
        if self.owner_read {
            mode |= 0o400;
        }
        if self.owner_write {
            mode |= 0o200;
        }
        if self.owner_execute {
            mode |= 0o100;
        }
        if self.group_read {
            mode |= 0o040;
        }
        if self.group_write {
            mode |= 0o020;
        }
        if self.group_execute {
            mode |= 0o010;
        }
        if self.others_read {
            mode |= 0o004;
        }
        if self.others_write {
            mode |= 0o002;
        }
        if self.others_execute {
            mode |= 0o001;
        }
        mode
    }

    /// Create from mode bits (Unix-style)
    pub fn from_mode(mode: u16) -> Self {
        Self {
            owner_read: (mode & 0o400) != 0,
            owner_write: (mode & 0o200) != 0,
            owner_execute: (mode & 0o100) != 0,
            group_read: (mode & 0o040) != 0,
            group_write: (mode & 0o020) != 0,
            group_execute: (mode & 0o010) != 0,
            others_read: (mode & 0o004) != 0,
            others_write: (mode & 0o002) != 0,
            others_execute: (mode & 0o001) != 0,
        }
    }
}

/// Open flags
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenFlags {
    bits: u32,
}

impl OpenFlags {
    /// Empty flags
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Return the ABI representation of these flags.
    pub const fn bits(self) -> u32 {
        self.bits
    }

    /// Read-only
    pub const READ: Self = Self { bits: 1 << 0 };
    /// Write-only
    pub const WRITE: Self = Self { bits: 1 << 1 };
    /// Read-write
    pub const READ_WRITE: Self = Self {
        bits: Self::READ.bits | Self::WRITE.bits,
    };
    /// Create if not exists
    pub const CREATE: Self = Self { bits: 1 << 2 };
    /// Truncate existing file
    pub const TRUNCATE: Self = Self { bits: 1 << 3 };
    /// Append to file
    pub const APPEND: Self = Self { bits: 1 << 4 };
    /// Exclusive create (fail if exists)
    pub const EXCLUSIVE: Self = Self { bits: 1 << 5 };
    /// Non-blocking
    pub const NON_BLOCKING: Self = Self { bits: 1 << 6 };
    /// Synchronous writes
    pub const SYNC: Self = Self { bits: 1 << 7 };

    /// Check if a flag is set
    pub fn has(&self, flag: Self) -> bool {
        (self.bits & flag.bits) != 0
    }

    /// Add a flag
    pub fn add(&mut self, flag: Self) {
        self.bits |= flag.bits;
    }

    /// Remove a flag
    pub fn remove(&mut self, flag: Self) {
        self.bits &= !flag.bits;
    }

    /// Check if read is enabled
    pub fn can_read(&self) -> bool {
        self.has(Self::READ)
    }

    /// Check if write is enabled
    pub fn can_write(&self) -> bool {
        self.has(Self::WRITE)
    }

    /// Check if create is enabled
    pub fn can_create(&self) -> bool {
        self.has(Self::CREATE)
    }

    /// Check if truncate is enabled
    pub fn can_truncate(&self) -> bool {
        self.has(Self::TRUNCATE)
    }
}

impl core::ops::BitOr for OpenFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            bits: self.bits | rhs.bits,
        }
    }
}

impl core::ops::BitOrAssign for OpenFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.bits |= rhs.bits;
    }
}

/// Socket address
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocketAddress {
    /// Address family
    pub family: AddressFamily,
    /// Port number
    pub port: u16,
    /// IP address data
    pub addr: [u8; 16],
}

impl SocketAddress {
    /// Create an IPv4 address
    pub fn ipv4(a: u8, b: u8, c: u8, d: u8, port: u16) -> Self {
        let mut addr = [0; 16];
        addr[0] = a;
        addr[1] = b;
        addr[2] = c;
        addr[3] = d;
        Self {
            family: AddressFamily::IPv4,
            port,
            addr,
        }
    }

    /// Create an IPv6 address
    pub fn ipv6(addr: [u8; 16], port: u16) -> Self {
        Self {
            family: AddressFamily::IPv6,
            port,
            addr,
        }
    }

    /// Create an any address
    pub fn any(port: u16) -> Self {
        Self {
            family: AddressFamily::IPv4,
            port,
            addr: [0; 16],
        }
    }
}

/// Address family
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressFamily {
    /// IPv4
    IPv4 = 0,
    /// IPv6
    IPv6 = 1,
    /// Unix domain socket
    Unix = 2,
}

/// Socket type
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketType {
    /// Stream socket (TCP)
    Stream = 0,
    /// Datagram socket (UDP)
    Datagram = 1,
    /// Raw socket
    Raw = 2,
}

/// Security level
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecurityLevel {
    /// Unrestricted (kernel only)
    Unrestricted = 0,
    /// System level
    System = 1,
    /// High security
    High = 2,
    /// Normal security
    Normal = 3,
    /// Low security
    Low = 4,
    /// Untrusted
    Untrusted = 5,
}

impl Default for SecurityLevel {
    fn default() -> Self {
        Self::Normal
    }
}

/// Security context
#[repr(C)]
#[derive(Debug, Clone)]
pub struct SecurityContext {
    /// Process ID
    pub pid: Pid,
    /// User ID
    pub uid: Uid,
    /// Group ID
    pub gid: Gid,
    /// Security level
    pub level: SecurityLevel,
    /// Capability mask
    pub capabilities: u64,
    /// Labels (comma-separated)
    pub labels: [u8; 256],
}

impl SecurityContext {
    /// Create a new security context
    pub fn new(pid: Pid, uid: Uid, gid: Gid) -> Self {
        Self {
            pid,
            uid,
            gid,
            level: SecurityLevel::Normal,
            capabilities: 0,
            labels: [0; 256],
        }
    }

    /// Get the labels as a string
    pub fn labels_str(&self) -> &str {
        let len = self.labels.iter().position(|&b| b == 0).unwrap_or(256);
        core::str::from_utf8(&self.labels[..len]).unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_permissions() {
        let perms = FilePermissions::default();
        assert!(perms.owner_read);
        assert!(perms.owner_write);
        assert!(perms.owner_execute);
        assert!(perms.group_read);
        assert!(!perms.group_write);
        assert!(perms.group_execute);

        let mode = perms.mode();
        assert_eq!(mode, 0o755);

        let from_mode = FilePermissions::from_mode(0o644);
        assert!(from_mode.owner_read);
        assert!(from_mode.owner_write);
        assert!(!from_mode.owner_execute);
        assert!(from_mode.group_read);
        assert!(!from_mode.group_write);
        assert!(!from_mode.group_execute);
    }

    #[test]
    fn test_open_flags() {
        let flags = OpenFlags::READ | OpenFlags::WRITE;
        assert!(flags.can_read());
        assert!(flags.can_write());

        let mut flags = OpenFlags::empty();
        flags.add(OpenFlags::CREATE);
        assert!(flags.has(OpenFlags::CREATE));
    }

    #[test]
    fn test_socket_address() {
        let addr = SocketAddress::ipv4(192, 168, 1, 1, 8080);
        assert_eq!(addr.family, AddressFamily::IPv4);
        assert_eq!(addr.port, 8080);
        assert_eq!(addr.addr[0], 192);
        assert_eq!(addr.addr[1], 168);
        assert_eq!(addr.addr[2], 1);
        assert_eq!(addr.addr[3], 1);
    }

    #[test]
    fn test_security_context() {
        let ctx = SecurityContext::new(1, 1000, 1000);
        assert_eq!(ctx.pid, 1);
        assert_eq!(ctx.uid, 1000);
        assert_eq!(ctx.gid, 1000);
        assert_eq!(ctx.level, SecurityLevel::Normal);
        assert_eq!(ctx.capabilities, 0);
    }

    #[test]
    fn test_process_state() {
        let state = ProcessState::Ready;
        assert!(state.is_alive());
        assert!(state.is_schedulable());

        let state = ProcessState::Terminated;
        assert!(!state.is_alive());
        assert!(!state.is_schedulable());
    }
}
