//! Capability-based security
//!
//! This module provides capability-based access control for
//! processes and resources.

use crate::process::Pid;
use crate::security::SecurityResult;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Capability types
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    /// System administration
    SysAdmin = 0,
    /// Process management
    ProcessAdmin = 1,
    /// Memory management
    MemoryAdmin = 2,
    /// Filesystem management
    FsAdmin = 3,
    /// Device management
    DeviceAdmin = 4,
    /// Network management
    NetAdmin = 5,
    /// User management
    UserAdmin = 6,
    /// Security management
    SecurityAdmin = 7,
    /// Audit management
    AuditAdmin = 8,
    /// Mount filesystem
    Mount = 9,
    /// Unmount filesystem
    Unmount = 10,
    /// Create device
    CreateDevice = 11,
    /// Control device
    ControlDevice = 12,
    /// Raw I/O
    RawIo = 13,
    /// Raw memory access
    RawMemory = 14,
    /// Process tracing
    ProcessTrace = 15,
    /// Process scheduling
    ProcessSchedule = 16,
    /// Signal delivery
    Signal = 17,
    /// IPC communication
    Ipc = 18,
    /// IPC administration
    IpcAdmin = 19,
    /// Create process
    CreateProcess = 20,
    /// Terminate process
    TerminateProcess = 21,
    /// Create thread
    CreateThread = 22,
    /// Terminate thread
    TerminateThread = 23,
    /// Create file
    CreateFile = 24,
    /// Delete file
    DeleteFile = 25,
    /// Write file
    WriteFile = 26,
    /// Read file
    ReadFile = 27,
    /// Execute file
    ExecuteFile = 28,
    /// Change permissions
    ChangePermissions = 29,
    /// Change ownership
    ChangeOwnership = 30,
    /// Create socket
    CreateSocket = 31,
    /// Connect socket
    ConnectSocket = 32,
    /// Bind socket
    BindSocket = 33,
    /// Listen socket
    ListenSocket = 34,
    /// Send on socket
    SendSocket = 35,
    /// Receive on socket
    ReceiveSocket = 36,
    /// Manage user
    ManageUser = 37,
    /// Manage group
    ManageGroup = 38,
    /// Create session
    CreateSession = 39,
    /// Manage session
    ManageSession = 40,
}

impl Capability {
    /// Get the capability mask
    pub const fn mask(self) -> u64 {
        1 << (self as u64)
    }

    /// Get the capability name
    pub fn name(&self) -> &'static str {
        match self {
            Self::SysAdmin => "sys_admin",
            Self::ProcessAdmin => "process_admin",
            Self::MemoryAdmin => "memory_admin",
            Self::FsAdmin => "fs_admin",
            Self::DeviceAdmin => "device_admin",
            Self::NetAdmin => "net_admin",
            Self::UserAdmin => "user_admin",
            Self::SecurityAdmin => "security_admin",
            Self::AuditAdmin => "audit_admin",
            Self::Mount => "mount",
            Self::Unmount => "unmount",
            Self::CreateDevice => "create_device",
            Self::ControlDevice => "control_device",
            Self::RawIo => "raw_io",
            Self::RawMemory => "raw_memory",
            Self::ProcessTrace => "process_trace",
            Self::ProcessSchedule => "process_schedule",
            Self::Signal => "signal",
            Self::Ipc => "ipc",
            Self::IpcAdmin => "ipc_admin",
            Self::CreateProcess => "create_process",
            Self::TerminateProcess => "terminate_process",
            Self::CreateThread => "create_thread",
            Self::TerminateThread => "terminate_thread",
            Self::CreateFile => "create_file",
            Self::DeleteFile => "delete_file",
            Self::WriteFile => "write_file",
            Self::ReadFile => "read_file",
            Self::ExecuteFile => "execute_file",
            Self::ChangePermissions => "change_permissions",
            Self::ChangeOwnership => "change_ownership",
            Self::CreateSocket => "create_socket",
            Self::ConnectSocket => "connect_socket",
            Self::BindSocket => "bind_socket",
            Self::ListenSocket => "listen_socket",
            Self::SendSocket => "send_socket",
            Self::ReceiveSocket => "receive_socket",
            Self::ManageUser => "manage_user",
            Self::ManageGroup => "manage_group",
            Self::CreateSession => "create_session",
            Self::ManageSession => "manage_session",
        }
    }

    /// Get all capabilities
    pub fn all() -> Vec<Self> {
        vec![
            Self::SysAdmin,
            Self::ProcessAdmin,
            Self::MemoryAdmin,
            Self::FsAdmin,
            Self::DeviceAdmin,
            Self::NetAdmin,
            Self::UserAdmin,
            Self::SecurityAdmin,
            Self::AuditAdmin,
            Self::Mount,
            Self::Unmount,
            Self::CreateDevice,
            Self::ControlDevice,
            Self::RawIo,
            Self::RawMemory,
            Self::ProcessTrace,
            Self::ProcessSchedule,
            Self::Signal,
            Self::Ipc,
            Self::IpcAdmin,
            Self::CreateProcess,
            Self::TerminateProcess,
            Self::CreateThread,
            Self::TerminateThread,
            Self::CreateFile,
            Self::DeleteFile,
            Self::WriteFile,
            Self::ReadFile,
            Self::ExecuteFile,
            Self::ChangePermissions,
            Self::ChangeOwnership,
            Self::CreateSocket,
            Self::ConnectSocket,
            Self::BindSocket,
            Self::ListenSocket,
            Self::SendSocket,
            Self::ReceiveSocket,
            Self::ManageUser,
            Self::ManageGroup,
            Self::CreateSession,
            Self::ManageSession,
        ]
    }
}

/// Capability set
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilitySet {
    bits: u64,
}

impl CapabilitySet {
    /// Create an empty capability set
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Create a full capability set
    pub const fn full() -> Self {
        Self { bits: 0xFFFFFFFFFFFFFFFF }
    }

    /// Check if a capability is present
    pub fn has(&self, cap: Capability) -> bool {
        (self.bits & cap.mask()) != 0
    }

    /// Add a capability
    pub fn add(&mut self, cap: Capability) {
        self.bits |= cap.mask();
    }

    /// Remove a capability
    pub fn remove(&mut self, cap: Capability) {
        self.bits &= !cap.mask();
    }

    /// Check if this set is a superset of another
    pub fn superset(&self, other: &Self) -> bool {
        (self.bits & other.bits) == other.bits
    }

    /// Get the raw bits
    pub fn bits(&self) -> u64 {
        self.bits
    }

    /// Create from raw bits
    pub fn from_bits(bits: u64) -> Self {
        Self { bits }
    }

    /// Get all capabilities in this set
    pub fn capabilities(&self) -> Vec<Capability> {
        let mut caps = Vec::new();
        for cap in Capability::all() {
            if self.has(cap) {
                caps.push(cap);
            }
        }
        caps
    }
}

impl Default for CapabilitySet {
    fn default() -> Self {
        Self::empty()
    }
}

/// Capability manager
pub struct CapabilityManager {
    /// Capability sets by process
    process_caps: BTreeMap<Pid, CapabilitySet>,
    /// Required capabilities for operations
    required_caps: BTreeMap<&'static str, CapabilitySet>,
}

impl CapabilityManager {
    /// Create a new capability manager
    pub const fn new() -> Self {
        Self {
            process_caps: BTreeMap::new(),
            required_caps: BTreeMap::new(),
        }
    }

    /// Initialize the capability manager
    pub fn init(&mut self) {
        // Set default capabilities for kernel (PID 0)
        self.process_caps.insert(0, CapabilitySet::full());

        // Set default capabilities for init (PID 1)
        let mut init_caps = CapabilitySet::empty();
        init_caps.add(Capability::CreateProcess);
        init_caps.add(Capability::CreateThread);
        init_caps.add(Capability::CreateFile);
        init_caps.add(Capability::ReadFile);
        init_caps.add(Capability::WriteFile);
        init_caps.add(Capability::Ipc);
        init_caps.add(Capability::IpcAdmin);
        self.process_caps.insert(1, init_caps);

        // Register required capabilities
        self.required_caps.insert("sys_admin", CapabilitySet::full());
        self.required_caps.insert("file_read", CapabilitySet::from_bits(Capability::ReadFile.mask()));
        self.required_caps.insert("file_write", CapabilitySet::from_bits(Capability::WriteFile.mask()));
        self.required_caps.insert("file_execute", CapabilitySet::from_bits(Capability::ExecuteFile.mask()));
        self.required_caps.insert("process_manage", CapabilitySet::from_bits(
            Capability::CreateProcess.mask() |
            Capability::TerminateProcess.mask() |
            Capability::ProcessTrace.mask()
        ));
        self.required_caps.insert("ipc_manage", CapabilitySet::from_bits(
            Capability::Ipc.mask() |
            Capability::IpcAdmin.mask()
        ));
        self.required_caps.insert("security_manage", CapabilitySet::from_bits(
            Capability::SecurityAdmin.mask() |
            Capability::AuditAdmin.mask()
        ));
    }

    /// Get the capability set for a process
    pub fn get_capabilities(&self, pid: Pid) -> Option<CapabilitySet> {
        self.process_caps.get(&pid).copied()
    }

    /// Set the capability set for a process
    pub fn set_capabilities(&mut self, pid: Pid, caps: CapabilitySet) {
        self.process_caps.insert(pid, caps);
    }

    /// Add a capability to a process
    pub fn add_capability(&mut self, pid: Pid, cap: Capability) {
        let caps = self.process_caps.entry(pid).or_insert_with(CapabilitySet::empty);
        caps.add(cap);
    }

    /// Remove a capability from a process
    pub fn remove_capability(&mut self, pid: Pid, cap: Capability) {
        if let Some(caps) = self.process_caps.get_mut(&pid) {
            caps.remove(cap);
        }
    }

    /// Check if a process has a capability
    pub fn has_capability(&self, pid: Pid, cap: Capability) -> bool {
        self.process_caps
            .get(&pid)
            .map(|caps| caps.has(cap))
            .unwrap_or(false)
    }

    /// Check if a process has all required capabilities for an operation
    pub fn check_required(&self, pid: Pid, operation: &str) -> bool {
        let required = self.required_caps.get(operation);
        if let Some(required) = required {
            let caps = self.process_caps.get(&pid).unwrap_or(&CapabilitySet::empty());
            caps.superset(required)
        } else {
            false
        }
    }

    /// Remove all capabilities from a process
    pub fn clear_capabilities(&mut self, pid: Pid) {
        self.process_caps.remove(&pid);
    }
}

/// Global capability manager
lazy_static! {
    static ref CAPABILITY_MANAGER: Mutex<CapabilityManager> =
        Mutex::new(CapabilityManager::new());
}

/// Initialize capability system
pub fn init() {
    CAPABILITY_MANAGER.lock().init();
    log::debug!("Capability system initialized");
}

/// Get the capability set for a process
pub fn get_capabilities(pid: Pid) -> Option<CapabilitySet> {
    CAPABILITY_MANAGER.lock().get_capabilities(pid)
}

/// Set the capability set for a process
pub fn set_capabilities(pid: Pid, caps: CapabilitySet) {
    CAPABILITY_MANAGER.lock().set_capabilities(pid, caps);
}

/// Add a capability to a process
pub fn add_capability(pid: Pid, cap: Capability) {
    CAPABILITY_MANAGER.lock().add_capability(pid, cap);
}

/// Remove a capability from a process
pub fn remove_capability(pid: Pid, cap: Capability) {
    CAPABILITY_MANAGER.lock().remove_capability(pid, cap);
}

/// Check if a process has a capability
pub fn has_capability(pid: Pid, cap: Capability) -> bool {
    CAPABILITY_MANAGER.lock().has_capability(pid, cap)
}

/// Check if a process has required capabilities
pub fn check_required(pid: Pid, operation: &str) -> bool {
    CAPABILITY_MANAGER.lock().check_required(pid, operation)
}

/// Clear all capabilities from a process
pub fn clear_capabilities(pid: Pid) {
    CAPABILITY_MANAGER.lock().clear_capabilities(pid);
}

/// Get all capabilities as a list
pub fn list_capabilities(pid: Pid) -> Vec<Capability> {
    CAPABILITY_MANAGER
        .lock()
        .get_capabilities(pid)
        .map(|caps| caps.capabilities())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capability_set() {
        let mut caps = CapabilitySet::empty();
        assert!(!caps.has(Capability::SysAdmin));

        caps.add(Capability::SysAdmin);
        assert!(caps.has(Capability::SysAdmin));

        caps.remove(Capability::SysAdmin);
        assert!(!caps.has(Capability::SysAdmin));
    }

    #[test]
    fn test_capability_manager() {
        let mut manager = CapabilityManager::new();
        manager.init();

        // Kernel gets full capabilities
        assert!(manager.has_capability(0, Capability::SysAdmin));
        assert!(manager.has_capability(0, Capability::ProcessAdmin));

        // Init gets limited capabilities
        assert!(manager.has_capability(1, Capability::CreateProcess));
        assert!(!manager.has_capability(1, Capability::SysAdmin));

        // Add capability to init
        manager.add_capability(1, Capability::SysAdmin);
        assert!(manager.has_capability(1, Capability::SysAdmin));
    }

    #[test]
    fn test_capability_name() {
        assert_eq!(Capability::SysAdmin.name(), "sys_admin");
        assert_eq!(Capability::ProcessAdmin.name(), "process_admin");
        assert_eq!(Capability::CreateFile.name(), "create_file");
    }
}