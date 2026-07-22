//! Capability-based security for IPC
//!
//! This module provides capability-based access control for IPC,
//! ensuring that processes can only access resources they have
//! been granted permission to use.

use crate::process::Pid;
use crate::ipc::IpcResult;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Capability type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityType {
    /// Send messages to a channel
    ChannelSend,
    /// Receive messages from a channel
    ChannelReceive,
    /// Send messages to a port
    PortSend,
    /// Receive messages from a port
    PortReceive,
    /// Create new channels
    ChannelCreate,
    /// Create new ports
    PortCreate,
    /// Manage IPC resources
    IpcManage,
    /// System administration
    SystemAdmin,
}

impl core::fmt::Display for CapabilityType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ChannelSend => write!(f, "channel_send"),
            Self::ChannelReceive => write!(f, "channel_receive"),
            Self::PortSend => write!(f, "port_send"),
            Self::PortReceive => write!(f, "port_receive"),
            Self::ChannelCreate => write!(f, "channel_create"),
            Self::PortCreate => write!(f, "port_create"),
            Self::IpcManage => write!(f, "ipc_manage"),
            Self::SystemAdmin => write!(f, "system_admin"),
        }
    }
}

/// Capability for IPC access
#[derive(Debug, Clone)]
pub struct Capability {
    /// Capability ID
    pub id: u64,
    /// Capability type
    pub cap_type: CapabilityType,
    /// Target process ID (if applicable)
    pub target_pid: Option<Pid>,
    /// Target endpoint ID (if applicable)
    pub target_endpoint: Option<u64>,
    /// Permission flags
    pub permissions: CapabilityPermissions,
}

/// Capability permissions
#[derive(Debug, Clone, Copy)]
pub struct CapabilityPermissions {
    /// Can read from the resource
    pub read: bool,
    /// Can write to the resource
    pub write: bool,
    /// Can execute operations
    pub execute: bool,
    /// Can delete the resource
    pub delete: bool,
    /// Can transfer the capability
    pub transfer: bool,
}

impl CapabilityPermissions {
    /// Create new permissions with no access
    pub const fn none() -> Self {
        Self {
            read: false,
            write: false,
            execute: false,
            delete: false,
            transfer: false,
        }
    }

    /// Create new permissions with read access
    pub const fn read() -> Self {
        Self {
            read: true,
            write: false,
            execute: false,
            delete: false,
            transfer: false,
        }
    }

    /// Create new permissions with write access
    pub const fn write() -> Self {
        Self {
            read: false,
            write: true,
            execute: false,
            delete: false,
            transfer: false,
        }
    }

    /// Create new permissions with read/write access
    pub const fn read_write() -> Self {
        Self {
            read: true,
            write: true,
            execute: false,
            delete: false,
            transfer: false,
        }
    }

    /// Create new permissions with full access
    pub const fn full() -> Self {
        Self {
            read: true,
            write: true,
            execute: true,
            delete: true,
            transfer: true,
        }
    }

    /// Check if read permission is granted
    pub fn can_read(&self) -> bool {
        self.read
    }

    /// Check if write permission is granted
    pub fn can_write(&self) -> bool {
        self.write
    }

    /// Check if execute permission is granted
    pub fn can_execute(&self) -> bool {
        self.execute
    }

    /// Check if delete permission is granted
    pub fn can_delete(&self) -> bool {
        self.delete
    }

    /// Check if transfer permission is granted
    pub fn can_transfer(&self) -> bool {
        self.transfer
    }
}

/// Capability manager
pub struct CapabilityManager {
    /// Capabilities by process
    capabilities: BTreeMap<Pid, Vec<Capability>>,
    /// Next capability ID
    next_id: u64,
}

impl CapabilityManager {
    /// Create a new capability manager
    pub const fn new() -> Self {
        Self {
            capabilities: BTreeMap::new(),
            next_id: 1,
        }
    }

    /// Add a capability to a process
    pub fn add_capability(&mut self, pid: Pid, cap_type: CapabilityType) -> Capability {
        let id = self.next_id;
        self.next_id += 1;

        let capability = Capability {
            id,
            cap_type,
            target_pid: None,
            target_endpoint: None,
            permissions: CapabilityPermissions::full(),
        };

        self.capabilities.entry(pid).or_insert_with(Vec::new).push(capability.clone());
        capability
    }

    /// Add a capability with target
    pub fn add_capability_with_target(
        &mut self,
        pid: Pid,
        cap_type: CapabilityType,
        target_pid: Pid,
        target_endpoint: u64,
        permissions: CapabilityPermissions,
    ) -> Capability {
        let id = self.next_id;
        self.next_id += 1;

        let capability = Capability {
            id,
            cap_type,
            target_pid: Some(target_pid),
            target_endpoint: Some(target_endpoint),
            permissions,
        };

        self.capabilities.entry(pid).or_insert_with(Vec::new).push(capability.clone());
        capability
    }

    /// Remove a capability
    pub fn remove_capability(&mut self, pid: Pid, id: u64) -> Option<Capability> {
        if let Some(caps) = self.capabilities.get_mut(&pid) {
            let index = caps.iter().position(|c| c.id == id)?;
            Some(caps.remove(index))
        } else {
            None
        }
    }

    /// Check if a process has a capability
    pub fn has_capability(&self, pid: Pid, cap_type: CapabilityType) -> bool {
        if let Some(caps) = self.capabilities.get(&pid) {
            caps.iter().any(|c| c.cap_type == cap_type)
        } else {
            false
        }
    }

    /// Check if a process has a capability with target
    pub fn has_capability_with_target(
        &self,
        pid: Pid,
        cap_type: CapabilityType,
        target_pid: Pid,
        target_endpoint: u64,
    ) -> bool {
        if let Some(caps) = self.capabilities.get(&pid) {
            caps.iter().any(|c| {
                c.cap_type == cap_type
                    && c.target_pid == Some(target_pid)
                    && c.target_endpoint == Some(target_endpoint)
            })
        } else {
            false
        }
    }

    /// Get capabilities for a process
    pub fn get_capabilities(&self, pid: Pid) -> Option<&Vec<Capability>> {
        self.capabilities.get(&pid)
    }

    /// Get capabilities for a process (mutable)
    pub fn get_capabilities_mut(&mut self, pid: Pid) -> Option<&mut Vec<Capability>> {
        self.capabilities.get_mut(&pid)
    }

    /// Remove all capabilities for a process
    pub fn remove_all(&mut self, pid: Pid) -> Option<Vec<Capability>> {
        self.capabilities.remove(&pid)
    }

    /// Transfer a capability from one process to another
    pub fn transfer_capability(
        &mut self,
        from_pid: Pid,
        to_pid: Pid,
        cap_id: u64,
    ) -> IpcResult<Capability> {
        // Remove from source
        let capability = self.remove_capability(from_pid, cap_id)
            .ok_or(crate::ipc::IpcError::InvalidCapability)?;

        // Add to destination
        self.capabilities
            .entry(to_pid)
            .or_insert_with(Vec::new)
            .push(capability.clone());

        Ok(capability)
    }
}

/// Global capability manager
lazy_static! {
    static ref CAPABILITY_MANAGER: Mutex<CapabilityManager> =
        Mutex::new(CapabilityManager::new());
}

/// Initialize capability system
pub fn init() {
    // Create initial capabilities for kernel and init processes

    // Kernel process (PID 0) gets all capabilities
    {
        let mut manager = CAPABILITY_MANAGER.lock();
        let kernel_caps = vec![
            CapabilityType::ChannelCreate,
            CapabilityType::PortCreate,
            CapabilityType::IpcManage,
            CapabilityType::SystemAdmin,
        ];

        for cap_type in kernel_caps {
            manager.add_capability(0, cap_type);
        }

        // Init process (PID 1) gets basic capabilities
        manager.add_capability(1, CapabilityType::ChannelCreate);
        manager.add_capability(1, CapabilityType::PortCreate);
        manager.add_capability(1, CapabilityType::ChannelSend);
        manager.add_capability(1, CapabilityType::ChannelReceive);
    }

    log::debug!("Capability system initialized");
}

/// Add a capability to a process
pub fn add_capability(pid: Pid, cap_type: CapabilityType) -> Capability {
    CAPABILITY_MANAGER.lock().add_capability(pid, cap_type)
}

/// Add a capability with target
pub fn add_capability_with_target(
    pid: Pid,
    cap_type: CapabilityType,
    target_pid: Pid,
    target_endpoint: u64,
    permissions: CapabilityPermissions,
) -> Capability {
    CAPABILITY_MANAGER
        .lock()
        .add_capability_with_target(pid, cap_type, target_pid, target_endpoint, permissions)
}

/// Remove a capability
pub fn remove_capability(pid: Pid, id: u64) -> Option<Capability> {
    CAPABILITY_MANAGER.lock().remove_capability(pid, id)
}

/// Check if a process has a capability
pub fn has_capability(pid: Pid, cap_type: CapabilityType) -> bool {
    CAPABILITY_MANAGER.lock().has_capability(pid, cap_type)
}

/// Check if a process has a capability with target
pub fn has_capability_with_target(
    pid: Pid,
    cap_type: CapabilityType,
    target_pid: Pid,
    target_endpoint: u64,
) -> bool {
    CAPABILITY_MANAGER
        .lock()
        .has_capability_with_target(pid, cap_type, target_pid, target_endpoint)
}

/// Get capabilities for a process
pub fn get_capabilities(pid: Pid) -> Option<Vec<Capability>> {
    CAPABILITY_MANAGER
        .lock()
        .get_capabilities(pid)
        .cloned()
}

/// Transfer a capability
pub fn transfer_capability(
    from_pid: Pid,
    to_pid: Pid,
    cap_id: u64,
) -> IpcResult<Capability> {
    CAPABILITY_MANAGER
        .lock()
        .transfer_capability(from_pid, to_pid, cap_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capability_manager() {
        let mut manager = CapabilityManager::new();

        let cap = manager.add_capability(1, CapabilityType::ChannelSend);
        assert_eq!(cap.cap_type, CapabilityType::ChannelSend);

        assert!(manager.has_capability(1, CapabilityType::ChannelSend));
        assert!(!manager.has_capability(1, CapabilityType::ChannelReceive));

        let caps = manager.get_capabilities(1).unwrap();
        assert_eq!(caps.len(), 1);

        manager.remove_capability(1, cap.id);
        assert!(!manager.has_capability(1, CapabilityType::ChannelSend));
    }

    #[test]
    fn test_capability_permissions() {
        let perms = CapabilityPermissions::read_write();
        assert!(perms.can_read());
        assert!(perms.can_write());
        assert!(!perms.can_execute());

        let perms = CapabilityPermissions::full();
        assert!(perms.can_read());
        assert!(perms.can_write());
        assert!(perms.can_execute());
        assert!(perms.can_delete());
        assert!(perms.can_transfer());
    }
}