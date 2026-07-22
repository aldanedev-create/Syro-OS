//! Handle types for the Syro OS ABI
//!
//! This module defines handle types and permissions for
//! referencing kernel objects.

/// Handle type
pub type Handle = u64;

/// Invalid handle constant
pub const INVALID_HANDLE: Handle = 0;

/// Handle types
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleType {
    /// Process handle
    Process = 0,
    /// Thread handle
    Thread = 1,
    /// Memory handle
    Memory = 2,
    /// File handle
    File = 3,
    /// Socket handle
    Socket = 4,
    /// Channel handle
    Channel = 5,
    /// Port handle
    Port = 6,
    /// Device handle
    Device = 7,
    /// Event handle
    Event = 8,
    /// Timer handle
    Timer = 9,
    /// Semaphore handle
    Semaphore = 10,
    /// Mutex handle
    Mutex = 11,
    /// Pipe handle
    Pipe = 12,
    /// Unknown handle
    Unknown = 0xFFFFFFFF,
}

impl HandleType {
    /// Get the handle type name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Process => "process",
            Self::Thread => "thread",
            Self::Memory => "memory",
            Self::File => "file",
            Self::Socket => "socket",
            Self::Channel => "channel",
            Self::Port => "port",
            Self::Device => "device",
            Self::Event => "event",
            Self::Timer => "timer",
            Self::Semaphore => "semaphore",
            Self::Mutex => "mutex",
            Self::Pipe => "pipe",
            Self::Unknown => "unknown",
        }
    }

    /// Get the handle type from a u32
    pub fn from_u32(value: u32) -> Self {
        match value {
            0 => Self::Process,
            1 => Self::Thread,
            2 => Self::Memory,
            3 => Self::File,
            4 => Self::Socket,
            5 => Self::Channel,
            6 => Self::Port,
            7 => Self::Device,
            8 => Self::Event,
            9 => Self::Timer,
            10 => Self::Semaphore,
            11 => Self::Mutex,
            12 => Self::Pipe,
            _ => Self::Unknown,
        }
    }
}

/// Handle permissions
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandlePermissions {
    bits: u32,
}

impl HandlePermissions {
    /// Empty permissions
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Read permission
    pub const READ: Self = Self { bits: 1 << 0 };
    /// Write permission
    pub const WRITE: Self = Self { bits: 1 << 1 };
    /// Execute permission
    pub const EXECUTE: Self = Self { bits: 1 << 2 };
    /// Close permission
    pub const CLOSE: Self = Self { bits: 1 << 3 };
    /// Duplicate permission
    pub const DUPLICATE: Self = Self { bits: 1 << 4 };
    /// Wait permission
    pub const WAIT: Self = Self { bits: 1 << 5 };
    /// Signal permission
    pub const SIGNAL: Self = Self { bits: 1 << 6 };

    /// Check if a permission is present
    pub fn has(&self, perm: Self) -> bool {
        (self.bits & perm.bits) != 0
    }

    /// Add a permission
    pub fn add(&mut self, perm: Self) {
        self.bits |= perm.bits;
    }

    /// Remove a permission
    pub fn remove(&mut self, perm: Self) {
        self.bits &= !perm.bits;
    }

    /// Check if read permission is granted
    pub fn can_read(&self) -> bool {
        self.has(Self::READ)
    }

    /// Check if write permission is granted
    pub fn can_write(&self) -> bool {
        self.has(Self::WRITE)
    }

    /// Check if execute permission is granted
    pub fn can_execute(&self) -> bool {
        self.has(Self::EXECUTE)
    }

    /// Check if close permission is granted
    pub fn can_close(&self) -> bool {
        self.has(Self::CLOSE)
    }

    /// Check if duplicate permission is granted
    pub fn can_duplicate(&self) -> bool {
        self.has(Self::DUPLICATE)
    }

    /// Check if wait permission is granted
    pub fn can_wait(&self) -> bool {
        self.has(Self::WAIT)
    }

    /// Check if signal permission is granted
    pub fn can_signal(&self) -> bool {
        self.has(Self::SIGNAL)
    }
}

impl Default for HandlePermissions {
    fn default() -> Self {
        Self::empty()
    }
}

/// Handle entry
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HandleEntry {
    /// Handle value
    pub handle: Handle,
    /// Handle type
    pub handle_type: u32,
    /// Permissions
    pub permissions: HandlePermissions,
    /// Process ID that owns this handle
    pub owner: u32,
    /// Reference count
    pub ref_count: u32,
}

impl HandleEntry {
    /// Create a new handle entry
    pub const fn new(
        handle: Handle,
        handle_type: HandleType,
        permissions: HandlePermissions,
        owner: u32,
    ) -> Self {
        Self {
            handle,
            handle_type: handle_type as u32,
            permissions,
            owner,
            ref_count: 1,
        }
    }

    /// Get the handle type
    pub fn handle_type(&self) -> HandleType {
        HandleType::from_u32(self.handle_type)
    }

    /// Increment the reference count
    pub fn increment_ref(&mut self) {
        self.ref_count += 1;
    }

    /// Decrement the reference count
    pub fn decrement_ref(&mut self) -> u32 {
        self.ref_count -= 1;
        self.ref_count
    }

    /// Check if the handle can be read
    pub fn can_read(&self) -> bool {
        self.permissions.can_read()
    }

    /// Check if the handle can be written
    pub fn can_write(&self) -> bool {
        self.permissions.can_write()
    }

    /// Check if the handle can be executed
    pub fn can_execute(&self) -> bool {
        self.permissions.can_execute()
    }
}

/// Handle table (for a process)
#[repr(C)]
#[derive(Debug, Clone)]
pub struct HandleTable {
    /// Number of entries
    pub count: u32,
    /// Maximum entries
    pub max_count: u32,
    /// Entries pointer
    pub entries: *mut HandleEntry,
}

impl HandleTable {
    /// Create an empty handle table
    pub const fn new() -> Self {
        Self {
            count: 0,
            max_count: 0,
            entries: core::ptr::null_mut(),
        }
    }

    /// Check if the table is empty
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Get the number of handles
    pub fn len(&self) -> u32 {
        self.count
    }

    /// Get the maximum number of handles
    pub fn max_len(&self) -> u32 {
        self.max_count
    }

    /// Check if the table is full
    pub fn is_full(&self) -> bool {
        self.count >= self.max_count
    }
}

impl Default for HandleTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_type() {
        assert_eq!(HandleType::Process as u32, 0);
        assert_eq!(HandleType::Thread as u32, 1);
        assert_eq!(HandleType::File as u32, 3);

        assert_eq!(HandleType::Process.name(), "process");
        assert_eq!(HandleType::File.name(), "file");
        assert_eq!(HandleType::Unknown.name(), "unknown");

        assert_eq!(HandleType::from_u32(0), HandleType::Process);
        assert_eq!(HandleType::from_u32(3), HandleType::File);
        assert_eq!(HandleType::from_u32(999), HandleType::Unknown);
    }

    #[test]
    fn test_handle_permissions() {
        let mut perms = HandlePermissions::empty();
        assert!(!perms.can_read());
        assert!(!perms.can_write());

        perms.add(HandlePermissions::READ);
        assert!(perms.can_read());

        perms.remove(HandlePermissions::READ);
        assert!(!perms.can_read());
    }

    #[test]
    fn test_handle_entry() {
        let entry = HandleEntry::new(
            42,
            HandleType::File,
            HandlePermissions::READ,
            1,
        );

        assert_eq!(entry.handle, 42);
        assert_eq!(entry.handle_type(), HandleType::File);
        assert!(entry.can_read());
        assert!(!entry.can_write());
        assert_eq!(entry.ref_count, 1);

        let mut entry2 = entry;
        entry2.increment_ref();
        assert_eq!(entry2.ref_count, 2);
    }

    #[test]
    fn test_handle_table() {
        let table = HandleTable::new();
        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
    }
}