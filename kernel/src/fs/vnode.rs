//! Virtual Node (VNode) for the VFS
//!
//! This module provides the VNode abstraction that represents
//! files, directories, and other filesystem objects.

use crate::fs::{FileType, FilePermissions, FsResult, FsError, FileInfo, OpenFlags};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use spin::Mutex;

/// VNode ID type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VNodeId(u64);

impl VNodeId {
    /// Create a new VNode ID from a u64
    pub const fn from_id(id: u64) -> Self {
        Self(id)
    }

    /// Create a VNode ID from a hash value
    pub fn from_hash(hash: u64) -> Self {
        Self(hash)
    }

    /// Get the raw ID value
    pub fn raw(&self) -> u64 {
        self.0
    }
}

impl core::fmt::Display for VNodeId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// VNode operations trait
pub trait VNodeOps: Send + Sync {
    /// Read from the VNode
    fn read(&self, vnode: &VNode, offset: u64, buffer: &mut [u8]) -> FsResult<usize>;

    /// Write to the VNode
    fn write(&self, vnode: &VNode, offset: u64, buffer: &[u8]) -> FsResult<usize>;

    /// Get VNode information
    fn info(&self, vnode: &VNode) -> FsResult<FileInfo>;

    /// Read directory entries
    fn read_dir(&self, vnode: &VNode) -> FsResult<Vec<Arc<VNode>>>;

    /// Create a new file in this directory
    fn create(&self, vnode: &VNode, name: &str) -> FsResult<Arc<VNode>>;

    /// Create a new directory in this directory
    fn mkdir(&self, vnode: &VNode, name: &str) -> FsResult<Arc<VNode>>;

    /// Remove a file/directory from this directory
    fn remove(&self, vnode: &VNode, name: &str) -> FsResult<()>;

    /// Rename a file/directory in this directory
    fn rename(&self, vnode: &VNode, old_name: &str, new_name: &str) -> FsResult<()>;

    /// Sync the VNode
    fn sync(&self, vnode: &VNode) -> FsResult<()>;

    /// Truncate the VNode to a size
    fn truncate(&self, vnode: &VNode, size: u64) -> FsResult<()>;

    /// Get the VNode size
    fn size(&self, vnode: &VNode) -> usize {
        vnode.size()
    }
}

/// Virtual Node
pub struct VNode {
    /// Unique identifier
    pub id: VNodeId,
    /// File name
    pub name: String,
    /// File type
    file_type: FileType,
    /// File permissions
    permissions: FilePermissions,
    /// File size
    size: AtomicUsize,
    /// Hard link count
    link_count: AtomicU64,
    /// Owner ID
    owner: u32,
    /// Group ID
    group: u32,
    /// Operations
    ops: Option<Arc<dyn VNodeOps>>,
    /// Private data
    data: Mutex<Option<Arc<dyn Send + Sync>>>,
    /// Creation time
    created_at: u64,
    /// Modification time
    modified_at: AtomicU64,
    /// Access time
    accessed_at: AtomicU64,
}

impl VNode {
    /// Create a new VNode
    pub fn new(
        id: VNodeId,
        name: String,
        file_type: FileType,
        permissions: FilePermissions,
        size: usize,
    ) -> Arc<Self> {
        let now = crate::arch::rdtsc();
        Arc::new(Self {
            id,
            name,
            file_type,
            permissions,
            size: AtomicUsize::new(size),
            link_count: AtomicU64::new(1),
            owner: 0,
            group: 0,
            ops: None,
            data: Mutex::new(None),
            created_at: now,
            modified_at: AtomicU64::new(now),
            accessed_at: AtomicU64::new(now),
        })
    }

    /// Set the VNode operations
    pub fn set_ops(&self, ops: Arc<dyn VNodeOps>) {
        // We need to store the ops in a way that's accessible
        // This is a simplified version - in a real implementation,
        // we'd use interior mutability
        unsafe {
            let ptr = self as *const Self as *mut Self;
            (*ptr).ops = Some(ops);
        }
    }

    /// Get the VNode operations
    pub fn ops(&self) -> Arc<dyn VNodeOps> {
        self.ops.as_ref().unwrap().clone()
    }

    /// Get the file type
    pub fn file_type(&self) -> FileType {
        self.file_type
    }

    /// Get the file permissions
    pub fn permissions(&self) -> FilePermissions {
        self.permissions
    }

    /// Set the file permissions
    pub fn set_permissions(&self, permissions: FilePermissions) {
        unsafe {
            let ptr = self as *const Self as *mut Self;
            (*ptr).permissions = permissions;
        }
    }

    /// Get the file size
    pub fn size(&self) -> usize {
        self.size.load(Ordering::Acquire)
    }

    /// Set the file size
    pub fn set_size(&self, size: usize) {
        self.size.store(size, Ordering::Release);
        self.update_modified_time();
    }

    /// Get the link count
    pub fn link_count(&self) -> u64 {
        self.link_count.load(Ordering::Acquire)
    }

    /// Increment the link count
    pub fn increment_link_count(&self) {
        self.link_count.fetch_add(1, Ordering::SeqCst);
    }

    /// Decrement the link count
    pub fn decrement_link_count(&self) -> u64 {
        self.link_count.fetch_sub(1, Ordering::SeqCst) - 1
    }

    /// Get the owner ID
    pub fn owner(&self) -> u32 {
        self.owner
    }

    /// Set the owner ID
    pub fn set_owner(&self, owner: u32) {
        unsafe {
            let ptr = self as *const Self as *mut Self;
            (*ptr).owner = owner;
        }
    }

    /// Get the group ID
    pub fn group(&self) -> u32 {
        self.group
    }

    /// Set the group ID
    pub fn set_group(&self, group: u32) {
        unsafe {
            let ptr = self as *const Self as *mut Self;
            (*ptr).group = group;
        }
    }

    /// Get the creation time
    pub fn created_at(&self) -> u64 {
        self.created_at
    }

    /// Get the modification time
    pub fn modified_at(&self) -> u64 {
        self.modified_at.load(Ordering::Acquire)
    }

    /// Update the modification time
    pub fn update_modified_time(&self) {
        self.modified_at.store(crate::arch::rdtsc(), Ordering::Release);
    }

    /// Get the access time
    pub fn accessed_at(&self) -> u64 {
        self.accessed_at.load(Ordering::Acquire)
    }

    /// Update the access time
    pub fn update_accessed_time(&self) {
        self.accessed_at.store(crate::arch::rdtsc(), Ordering::Release);
    }

    /// Check if the VNode is readable
    pub fn is_readable(&self) -> bool {
        self.permissions.owner_can_read()
    }

    /// Check if the VNode is writable
    pub fn is_writable(&self) -> bool {
        self.permissions.owner_can_write()
    }

    /// Check if the VNode is executable
    pub fn is_executable(&self) -> bool {
        self.permissions.owner_can_execute()
    }

    /// Check if the VNode is a directory
    pub fn is_dir(&self) -> bool {
        self.file_type == FileType::Directory
    }

    /// Check if the VNode is a regular file
    pub fn is_file(&self) -> bool {
        self.file_type == FileType::Regular
    }

    /// Check if the VNode is a symlink
    pub fn is_symlink(&self) -> bool {
        self.file_type == FileType::Symlink
    }

    /// Get the VNode as a directory
    pub fn as_dir(&self) -> FsResult<&Self> {
        if self.is_dir() {
            Ok(self)
        } else {
            Err(FsError::NotDirectory)
        }
    }

    /// Get the VNode as a file
    pub fn as_file(&self) -> FsResult<&Self> {
        if self.is_file() {
            Ok(self)
        } else {
            Err(FsError::InvalidOperation)
        }
    }

    /// Get private data
    pub fn data(&self) -> core::sync::MutexGuard<'_, Option<Arc<dyn Send + Sync>>> {
        self.data.lock()
    }

    /// Set private data
    pub fn set_data(&self, data: Arc<dyn Send + Sync>) {
        *self.data.lock() = Some(data);
    }
}

/// Directory VNode operations (default implementation)
pub struct DirOps;

impl VNodeOps for DirOps {
    fn read(&self, _vnode: &VNode, _offset: u64, _buffer: &mut [u8]) -> FsResult<usize> {
        Err(FsError::IsDirectory)
    }

    fn write(&self, _vnode: &VNode, _offset: u64, _buffer: &[u8]) -> FsResult<usize> {
        Err(FsError::IsDirectory)
    }

    fn info(&self, vnode: &VNode) -> FsResult<FileInfo> {
        Ok(FileInfo {
            file_type: vnode.file_type(),
            size: vnode.size(),
            block_size: 4096,
            blocks: (vnode.size() + 4095) / 4096,
            permissions: vnode.permissions(),
            owner: vnode.owner(),
            group: vnode.group(),
            hard_links: vnode.link_count() as u32,
            created_at: vnode.created_at(),
            modified_at: vnode.modified_at(),
            accessed_at: vnode.accessed_at(),
        })
    }

    fn read_dir(&self, _vnode: &VNode) -> FsResult<Vec<Arc<VNode>>> {
        // Default implementation - should be overridden
        Ok(Vec::new())
    }

    fn create(&self, _vnode: &VNode, _name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::ReadOnly)
    }

    fn mkdir(&self, _vnode: &VNode, _name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::ReadOnly)
    }

    fn remove(&self, _vnode: &VNode, _name: &str) -> FsResult<()> {
        Err(FsError::ReadOnly)
    }

    fn rename(&self, _vnode: &VNode, _old_name: &str, _new_name: &str) -> FsResult<()> {
        Err(FsError::ReadOnly)
    }

    fn sync(&self, _vnode: &VNode) -> FsResult<()> {
        Ok(())
    }

    fn truncate(&self, _vnode: &VNode, _size: u64) -> FsResult<()> {
        Err(FsError::IsDirectory)
    }
}

/// File VNode operations (default implementation)
pub struct FileOps;

impl VNodeOps for FileOps {
    fn read(&self, vnode: &VNode, offset: u64, buffer: &mut [u8]) -> FsResult<usize> {
        // Default implementation - should be overridden
        vnode.update_accessed_time();
        let size = vnode.size() as u64;
        if offset >= size {
            return Ok(0);
        }
        let bytes_available = (size - offset) as usize;
        let bytes_to_read = buffer.len().min(bytes_available);
        Ok(bytes_to_read)
    }

    fn write(&self, vnode: &VNode, offset: u64, buffer: &[u8]) -> FsResult<usize> {
        // Default implementation - should be overridden
        vnode.update_modified_time();
        let new_size = (offset + buffer.len() as u64) as usize;
        if new_size > vnode.size() {
            vnode.set_size(new_size);
        }
        Ok(buffer.len())
    }

    fn info(&self, vnode: &VNode) -> FsResult<FileInfo> {
        Ok(FileInfo {
            file_type: vnode.file_type(),
            size: vnode.size(),
            block_size: 4096,
            blocks: (vnode.size() + 4095) / 4096,
            permissions: vnode.permissions(),
            owner: vnode.owner(),
            group: vnode.group(),
            hard_links: vnode.link_count() as u32,
            created_at: vnode.created_at(),
            modified_at: vnode.modified_at(),
            accessed_at: vnode.accessed_at(),
        })
    }

    fn read_dir(&self, _vnode: &VNode) -> FsResult<Vec<Arc<VNode>>> {
        Err(FsError::NotDirectory)
    }

    fn create(&self, _vnode: &VNode, _name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::NotDirectory)
    }

    fn mkdir(&self, _vnode: &VNode, _name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::NotDirectory)
    }

    fn remove(&self, _vnode: &VNode, _name: &str) -> FsResult<()> {
        Err(FsError::NotDirectory)
    }

    fn rename(&self, _vnode: &VNode, _old_name: &str, _new_name: &str) -> FsResult<()> {
        Err(FsError::NotDirectory)
    }

    fn sync(&self, _vnode: &VNode) -> FsResult<()> {
        Ok(())
    }

    fn truncate(&self, vnode: &VNode, size: u64) -> FsResult<()> {
        vnode.set_size(size as usize);
        vnode.update_modified_time();
        Ok(())
    }
}

/// Symlink VNode operations
pub struct SymlinkOps;

impl VNodeOps for SymlinkOps {
    fn read(&self, vnode: &VNode, _offset: u64, _buffer: &mut [u8]) -> FsResult<usize> {
        // Symlinks are read through their target
        Err(FsError::InvalidOperation)
    }

    fn write(&self, _vnode: &VNode, _offset: u64, _buffer: &[u8]) -> FsResult<usize> {
        Err(FsError::InvalidOperation)
    }

    fn info(&self, vnode: &VNode) -> FsResult<FileInfo> {
        Ok(FileInfo {
            file_type: vnode.file_type(),
            size: vnode.size(),
            block_size: 4096,
            blocks: (vnode.size() + 4095) / 4096,
            permissions: vnode.permissions(),
            owner: vnode.owner(),
            group: vnode.group(),
            hard_links: vnode.link_count() as u32,
            created_at: vnode.created_at(),
            modified_at: vnode.modified_at(),
            accessed_at: vnode.accessed_at(),
        })
    }

    fn read_dir(&self, _vnode: &VNode) -> FsResult<Vec<Arc<VNode>>> {
        Err(FsError::NotDirectory)
    }

    fn create(&self, _vnode: &VNode, _name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::NotDirectory)
    }

    fn mkdir(&self, _vnode: &VNode, _name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::NotDirectory)
    }

    fn remove(&self, _vnode: &VNode, _name: &str) -> FsResult<()> {
        Err(FsError::NotDirectory)
    }

    fn rename(&self, _vnode: &VNode, _old_name: &str, _new_name: &str) -> FsResult<()> {
        Err(FsError::NotDirectory)
    }

    fn sync(&self, _vnode: &VNode) -> FsResult<()> {
        Ok(())
    }

    fn truncate(&self, _vnode: &VNode, _size: u64) -> FsResult<()> {
        Err(FsError::InvalidOperation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vnode_new() {
        let vnode = VNode::new(
            VNodeId::from_id(1),
            "test".to_string(),
            FileType::Regular,
            FilePermissions::default(),
            1024,
        );

        assert_eq!(vnode.id.raw(), 1);
        assert_eq!(vnode.name, "test");
        assert_eq!(vnode.file_type(), FileType::Regular);
        assert_eq!(vnode.size(), 1024);
        assert_eq!(vnode.link_count(), 1);
    }

    #[test]
    fn test_vnode_ops() {
        let vnode = VNode::new(
            VNodeId::from_id(1),
            "test".to_string(),
            FileType::Regular,
            FilePermissions::default(),
            1024,
        );

        vnode.set_ops(Arc::new(FileOps));

        // Should have ops
        let ops = vnode.ops();
        // Just verify it works
        assert!(ops.info(&vnode).is_ok());
    }

    #[test]
    fn test_vnode_permissions() {
        let vnode = VNode::new(
            VNodeId::from_id(1),
            "test".to_string(),
            FileType::Regular,
            FilePermissions::default(),
            1024,
        );

        assert!(vnode.is_readable());
        assert!(vnode.is_writable());
        assert!(vnode.is_executable());
    }
}