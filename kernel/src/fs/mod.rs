//! Filesystem subsystem for the Syro OS kernel
//!
//! This module provides a complete virtual filesystem (VFS) with
//! support for multiple filesystem types including:
//! - RAMFS (memory-based)
//! - INITFS (initial ramdisk)
//! - DEVFS (device filesystem)
//! - Mount management
//! - VFS operations and vnodes

pub mod devfs;
pub mod initfs;
pub mod mount;
pub mod ramfs;
pub mod vfs;
pub mod vnode;

use crate::process::Pid;
use alloc::string::String;
use alloc::vec::Vec;

/// Filesystem error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsError {
    /// File not found
    NotFound,
    /// Permission denied
    PermissionDenied,
    /// Invalid path
    InvalidPath,
    /// Already exists
    AlreadyExists,
    /// Is a directory
    IsDirectory,
    /// Not a directory
    NotDirectory,
    /// Read-only filesystem
    ReadOnly,
    /// Invalid operation
    InvalidOperation,
    /// Out of memory
    OutOfMemory,
    /// I/O error
    IoError,
    /// Filesystem full
    FilesystemFull,
    /// Invalid argument
    InvalidArgument,
    /// Not implemented
    NotImplemented,
    /// Too many open files
    TooManyOpenFiles,
    /// Device not found
    DeviceNotFound,
    /// Mount point in use
    MountPointInUse,
    /// Not mounted
    NotMounted,
    /// Invalid filesystem
    InvalidFilesystem,
    /// Data corrupted
    Corrupted,
    /// Timeout
    Timeout,
    /// Interrupted
    Interrupted,
}

impl core::fmt::Display for FsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotFound => write!(f, "File not found"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::InvalidPath => write!(f, "Invalid path"),
            Self::AlreadyExists => write!(f, "Already exists"),
            Self::IsDirectory => write!(f, "Is a directory"),
            Self::NotDirectory => write!(f, "Not a directory"),
            Self::ReadOnly => write!(f, "Read-only filesystem"),
            Self::InvalidOperation => write!(f, "Invalid operation"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::IoError => write!(f, "I/O error"),
            Self::FilesystemFull => write!(f, "Filesystem is full"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::TooManyOpenFiles => write!(f, "Too many open files"),
            Self::DeviceNotFound => write!(f, "Device not found"),
            Self::MountPointInUse => write!(f, "Mount point in use"),
            Self::NotMounted => write!(f, "Not mounted"),
            Self::InvalidFilesystem => write!(f, "Invalid filesystem"),
            Self::Corrupted => write!(f, "Filesystem data corrupted"),
            Self::Timeout => write!(f, "Operation timed out"),
            Self::Interrupted => write!(f, "Operation interrupted"),
        }
    }
}

/// Filesystem result type
pub type FsResult<T> = core::result::Result<T, FsError>;

/// File open flags
#[derive(Debug, Clone, Copy)]
pub struct OpenFlags {
    bits: u32,
}

impl OpenFlags {
    /// Empty flags
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Read-only
    pub const READ: Self = Self { bits: 1 << 0 };
    /// Write-only
    pub const WRITE: Self = Self { bits: 1 << 1 };
    /// Read-write
    pub const READ_WRITE: Self = Self { bits: Self::READ.bits | Self::WRITE.bits };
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
    /// Direct I/O (no caching)
    pub const DIRECT: Self = Self { bits: 1 << 8 };

    /// Check if a flag is set
    pub fn contains(&self, flag: Self) -> bool {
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
        self.contains(Self::READ)
    }

    /// Check if write is enabled
    pub fn can_write(&self) -> bool {
        self.contains(Self::WRITE)
    }

    /// Check if create is enabled
    pub fn can_create(&self) -> bool {
        self.contains(Self::CREATE)
    }

    /// Check if truncate is enabled
    pub fn can_truncate(&self) -> bool {
        self.contains(Self::TRUNCATE)
    }
}

impl core::ops::BitOr for OpenFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self {
            bits: self.bits | rhs.bits,
        }
    }
}

impl Default for OpenFlags {
    fn default() -> Self {
        Self::empty()
    }
}

/// File type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    /// Regular file
    Regular,
    /// Directory
    Directory,
    /// Character device
    CharDevice,
    /// Block device
    BlockDevice,
    /// Named pipe (FIFO)
    Fifo,
    /// Socket
    Socket,
    /// Symlink
    Symlink,
    /// Special file
    Special,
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
#[derive(Debug, Clone, Copy)]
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

    /// Check if owner has read permission
    pub fn owner_can_read(&self) -> bool {
        self.owner_read
    }

    /// Check if owner has write permission
    pub fn owner_can_write(&self) -> bool {
        self.owner_write
    }

    /// Check if owner has execute permission
    pub fn owner_can_execute(&self) -> bool {
        self.owner_execute
    }

    /// Check if group has read permission
    pub fn group_can_read(&self) -> bool {
        self.group_read
    }

    /// Check if group has write permission
    pub fn group_can_write(&self) -> bool {
        self.group_write
    }

    /// Check if group has execute permission
    pub fn group_can_execute(&self) -> bool {
        self.group_execute
    }

    /// Check if others have read permission
    pub fn others_can_read(&self) -> bool {
        self.others_read
    }

    /// Check if others have write permission
    pub fn others_can_write(&self) -> bool {
        self.others_write
    }

    /// Check if others have execute permission
    pub fn others_can_execute(&self) -> bool {
        self.others_execute
    }

    /// Get mode bits (Unix-style)
    pub fn mode(&self) -> u16 {
        let mut mode = 0;
        if self.owner_read { mode |= 0o400; }
        if self.owner_write { mode |= 0o200; }
        if self.owner_execute { mode |= 0o100; }
        if self.group_read { mode |= 0o040; }
        if self.group_write { mode |= 0o020; }
        if self.group_execute { mode |= 0o010; }
        if self.others_read { mode |= 0o004; }
        if self.others_write { mode |= 0o002; }
        if self.others_execute { mode |= 0o001; }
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

impl Default for FilePermissions {
    fn default() -> Self {
        Self::default()
    }
}

/// File information (stat)
#[derive(Debug, Clone)]
pub struct FileInfo {
    /// File type
    pub file_type: FileType,
    /// File size in bytes
    pub size: usize,
    /// Block size
    pub block_size: usize,
    /// Number of blocks
    pub blocks: usize,
    /// File permissions
    pub permissions: FilePermissions,
    /// Owner ID
    pub owner: Pid,
    /// Group ID
    pub group: Pid,
    /// Number of hard links
    pub hard_links: u32,
    /// Creation time (in ticks)
    pub created_at: u64,
    /// Modification time (in ticks)
    pub modified_at: u64,
    /// Access time (in ticks)
    pub accessed_at: u64,
}

/// Filesystem statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct FsStats {
    /// Total blocks
    pub total_blocks: u64,
    /// Free blocks
    pub free_blocks: u64,
    /// Available blocks (for non-root)
    pub available_blocks: u64,
    /// Total inodes
    pub total_inodes: u64,
    /// Free inodes
    pub free_inodes: u64,
    /// Total size in bytes
    pub total_size: u64,
    /// Free size in bytes
    pub free_size: u64,
}

/// Initialize filesystem subsystem
pub fn init() {
    // Initialize VFS
    vfs::init();

    // Initialize RAMFS
    ramfs::init();

    // Initialize INITFS
    initfs::init();

    // Initialize DEVFS
    devfs::init();

    // Create root filesystem
    mount::mount_root();

    log::debug!("Filesystem subsystem initialized");
}

/// Get filesystem statistics
pub fn stats() -> FsStats {
    // TODO: Aggregate stats from all mounted filesystems
    FsStats::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_flags() {
        let flags = OpenFlags::READ | OpenFlags::WRITE;
        assert!(flags.contains(OpenFlags::READ));
        assert!(flags.contains(OpenFlags::WRITE));
        assert!(!flags.contains(OpenFlags::CREATE));

        let mut flags = OpenFlags::empty();
        flags.add(OpenFlags::CREATE);
        assert!(flags.contains(OpenFlags::CREATE));

        flags.remove(OpenFlags::CREATE);
        assert!(!flags.contains(OpenFlags::CREATE));
    }

    #[test]
    fn test_file_permissions() {
        let perms = FilePermissions::default();
        assert!(perms.owner_can_read());
        assert!(perms.owner_can_write());
        assert!(perms.owner_can_execute());
        assert!(perms.group_can_read());
        assert!(!perms.group_can_write());
        assert!(perms.group_can_execute());

        let mode = perms.mode();
        assert_eq!(mode, 0o755);

        let from_mode = FilePermissions::from_mode(0o644);
        assert!(from_mode.owner_can_read());
        assert!(from_mode.owner_can_write());
        assert!(!from_mode.owner_can_execute());
        assert!(from_mode.group_can_read());
        assert!(!from_mode.group_can_write());
        assert!(!from_mode.group_can_execute());
        assert!(from_mode.others_can_read());
        assert!(!from_mode.others_can_write());
        assert!(!from_mode.others_can_execute());
    }
}