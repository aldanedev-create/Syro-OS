//! Process and thread handle management
//!
//! This module provides handle-based access to processes and threads
//! with capability checking.

use crate::process::{Pid, Tid};
use crate::process::ProcessError;
use spin::Mutex;
use lazy_static::lazy_static;
use alloc::collections::BTreeMap;

/// Handle type
pub type Handle = usize;

/// Invalid handle constant
pub const INVALID_HANDLE: Handle = 0;

/// Handle types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleType {
    /// Process handle
    Process,
    /// Thread handle
    Thread,
    /// Memory handle
    Memory,
    /// File handle
    File,
    /// Socket handle
    Socket,
    /// IPC handle
    Ipc,
    /// Device handle
    Device,
    /// Event handle
    Event,
    /// Timer handle
    Timer,
    /// Semaphore handle
    Semaphore,
    /// Mutex handle
    Mutex,
    /// Pipe handle
    Pipe,
}

/// Handle permissions
#[derive(Debug, Clone, Copy)]
pub struct HandlePermissions {
    /// Can read from the handle
    pub read: bool,
    /// Can write to the handle
    pub write: bool,
    /// Can execute from the handle
    pub execute: bool,
    /// Can close the handle
    pub close: bool,
    /// Can duplicate the handle
    pub duplicate: bool,
    /// Can wait on the handle
    pub wait: bool,
    /// Can signal the handle
    pub signal: bool,
}

impl HandlePermissions {
    /// Create new permissions with no access
    pub const fn none() -> Self {
        Self {
            read: false,
            write: false,
            execute: false,
            close: false,
            duplicate: false,
            wait: false,
            signal: false,
        }
    }

    /// Create new permissions with read access
    pub const fn read() -> Self {
        Self {
            read: true,
            write: false,
            execute: false,
            close: false,
            duplicate: false,
            wait: false,
            signal: false,
        }
    }

    /// Create new permissions with read/write access
    pub const fn read_write() -> Self {
        Self {
            read: true,
            write: true,
            execute: false,
            close: false,
            duplicate: false,
            wait: false,
            signal: false,
        }
    }

    /// Create new permissions with full access
    pub const fn full() -> Self {
        Self {
            read: true,
            write: true,
            execute: true,
            close: true,
            duplicate: true,
            wait: true,
            signal: true,
        }
    }

    /// Check if the handle can be read
    pub fn can_read(&self) -> bool {
        self.read
    }

    /// Check if the handle can be written
    pub fn can_write(&self) -> bool {
        self.write
    }

    /// Check if the handle can be executed
    pub fn can_execute(&self) -> bool {
        self.execute
    }

    /// Check if the handle can be closed
    pub fn can_close(&self) -> bool {
        self.close
    }

    /// Check if the handle can be duplicated
    pub fn can_duplicate(&self) -> bool {
        self.duplicate
    }

    /// Check if the handle can be waited on
    pub fn can_wait(&self) -> bool {
        self.wait
    }

    /// Check if the handle can be signaled
    pub fn can_signal(&self) -> bool {
        self.signal
    }
}

/// Handle entry
pub struct HandleEntry {
    /// Handle type
    pub handle_type: HandleType,
    /// Process ID (if applicable)
    pub pid: Option<Pid>,
    /// Thread ID (if applicable)
    pub tid: Option<Tid>,
    /// Permissions
    pub permissions: HandlePermissions,
    /// Internal data pointer
    pub data: *mut core::ffi::c_void,
}

impl HandleEntry {
    /// Create a new handle entry
    pub fn new(
        handle_type: HandleType,
        permissions: HandlePermissions,
    ) -> Self {
        Self {
            handle_type,
            pid: None,
            tid: None,
            permissions,
            data: core::ptr::null_mut(),
        }
    }

    /// Set the process ID
    pub fn with_pid(mut self, pid: Pid) -> Self {
        self.pid = Some(pid);
        self
    }

    /// Set the thread ID
    pub fn with_tid(mut self, tid: Tid) -> Self {
        self.tid = Some(tid);
        self
    }

    /// Set the data pointer
    pub fn with_data(mut self, data: *mut core::ffi::c_void) -> Self {
        self.data = data;
        self
    }
}

/// Handle table for a process
pub struct HandleTable {
    /// Handles mapping
    handles: BTreeMap<Handle, HandleEntry>,
    /// Next available handle
    next_handle: Handle,
}

impl HandleTable {
    /// Create a new handle table
    pub const fn new() -> Self {
        Self {
            handles: BTreeMap::new(),
            next_handle: 1, // 0 is invalid
        }
    }

    /// Add a handle to the table
    pub fn add_handle(&mut self, entry: HandleEntry) -> Handle {
        let handle = self.next_handle;
        self.next_handle += 1;
        self.handles.insert(handle, entry);
        handle
    }

    /// Get a handle entry
    pub fn get_handle(&self, handle: Handle) -> Option<&HandleEntry> {
        self.handles.get(&handle)
    }

    /// Get a mutable handle entry
    pub fn get_handle_mut(&mut self, handle: Handle) -> Option<&mut HandleEntry> {
        self.handles.get_mut(&handle)
    }

    /// Remove a handle from the table
    pub fn remove_handle(&mut self, handle: Handle) -> Option<HandleEntry> {
        self.handles.remove(&handle)
    }

    /// Check if a handle exists
    pub fn has_handle(&self, handle: Handle) -> bool {
        self.handles.contains_key(&handle)
    }

    /// Get the number of handles
    pub fn count(&self) -> usize {
        self.handles.len()
    }

    /// Iterate over handles
    pub fn iter(&self) -> core::iter::Map<
        core::collections::btree_map::Iter<'_, Handle, HandleEntry>,
        fn((&Handle, &HandleEntry)) -> (Handle, &HandleEntry),
    > {
        self.handles.iter().map(|(k, v)| (*k, v))
    }

    /// Clear all handles
    pub fn clear(&mut self) {
        self.handles.clear();
    }
}

/// Global handle manager
pub struct HandleManager {
    /// Handle tables by process ID
    tables: BTreeMap<Pid, HandleTable>,
}

impl HandleManager {
    /// Create a new handle manager
    pub const fn new() -> Self {
        Self {
            tables: BTreeMap::new(),
        }
    }

    /// Create a new handle table for a process
    pub fn create_table(&mut self, pid: Pid) {
        self.tables.insert(pid, HandleTable::new());
    }

    /// Remove a handle table for a process
    pub fn remove_table(&mut self, pid: Pid) -> Option<HandleTable> {
        self.tables.remove(&pid)
    }

    /// Get a handle table for a process
    pub fn get_table(&self, pid: Pid) -> Option<&HandleTable> {
        self.tables.get(&pid)
    }

    /// Get a mutable handle table for a process
    pub fn get_table_mut(&mut self, pid: Pid) -> Option<&mut HandleTable> {
        self.tables.get_mut(&pid)
    }

    /// Add a handle to a process
    pub fn add_handle(&mut self, pid: Pid, entry: HandleEntry) -> Result<Handle, ProcessError> {
        let table = self.tables.get_mut(&pid)
            .ok_or(ProcessError::InvalidPid)?;
        Ok(table.add_handle(entry))
    }

    /// Get a handle entry for a process
    pub fn get_handle(&self, pid: Pid, handle: Handle) -> Option<&HandleEntry> {
        let table = self.tables.get(&pid)?;
        table.get_handle(handle)
    }

    /// Remove a handle from a process
    pub fn remove_handle(&mut self, pid: Pid, handle: Handle) -> Result<HandleEntry, ProcessError> {
        let table = self.tables.get_mut(&pid)
            .ok_or(ProcessError::InvalidPid)?;
        table.remove_handle(handle)
            .ok_or(ProcessError::InvalidOperation)
    }

    /// Check if a process has a handle
    pub fn has_handle(&self, pid: Pid, handle: Handle) -> bool {
        self.tables
            .get(&pid)
            .map(|t| t.has_handle(handle))
            .unwrap_or(false)
    }

    /// Get the number of handles for a process
    pub fn handle_count(&self, pid: Pid) -> Option<usize> {
        self.tables.get(&pid).map(|t| t.count())
    }
}

/// Global handle manager instance
lazy_static! {
    static ref HANDLE_MANAGER: Mutex<HandleManager> =
        Mutex::new(HandleManager::new());
}

/// Initialize handle management
pub fn init() {
    // Create handle table for the kernel process (PID 0)
    HANDLE_MANAGER.lock().create_table(0);

    // Create handle table for the init process (PID 1)
    HANDLE_MANAGER.lock().create_table(1);

    log::debug!("Handle management initialized");
}

/// Create a handle table for a process
pub fn create_table(pid: Pid) {
    HANDLE_MANAGER.lock().create_table(pid);
}

/// Remove a handle table for a process
pub fn remove_table(pid: Pid) {
    HANDLE_MANAGER.lock().remove_table(pid);
}

/// Add a handle to a process
pub fn add_handle(pid: Pid, entry: HandleEntry) -> Result<Handle, ProcessError> {
    HANDLE_MANAGER.lock().add_handle(pid, entry)
}

/// Get a handle entry for a process
pub fn get_handle(pid: Pid, handle: Handle) -> Option<HandleEntry> {
    HANDLE_MANAGER
        .lock()
        .get_handle(pid, handle)
        .map(|e| HandleEntry {
            handle_type: e.handle_type,
            pid: e.pid,
            tid: e.tid,
            permissions: e.permissions,
            data: e.data,
        })
}

/// Remove a handle from a process
pub fn remove_handle(pid: Pid, handle: Handle) -> Result<HandleEntry, ProcessError> {
    HANDLE_MANAGER.lock().remove_handle(pid, handle)
}

/// Check if a process has a handle
pub fn has_handle(pid: Pid, handle: Handle) -> bool {
    HANDLE_MANAGER.lock().has_handle(pid, handle)
}

/// Get the number of handles for a process
pub fn handle_count(pid: Pid) -> Option<usize> {
    HANDLE_MANAGER.lock().handle_count(pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_table() {
        let mut table = HandleTable::new();
        let entry = HandleEntry::new(HandleType::Process, HandlePermissions::read());
        let handle = table.add_handle(entry);

        assert!(table.has_handle(handle));
        assert_eq!(table.count(), 1);

        table.remove_handle(handle);
        assert!(!table.has_handle(handle));
        assert_eq!(table.count(), 0);
    }

    #[test]
    fn test_handle_permissions() {
        let perms = HandlePermissions::read_write();
        assert!(perms.can_read());
        assert!(perms.can_write());
        assert!(!perms.can_execute());

        let perms = HandlePermissions::full();
        assert!(perms.can_read());
        assert!(perms.can_write());
        assert!(perms.can_execute());
        assert!(perms.can_close());
    }
}