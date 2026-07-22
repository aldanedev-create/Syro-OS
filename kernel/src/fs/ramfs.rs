//! RAM filesystem (RAMFS)
//!
//! This module provides a simple in-memory filesystem that can be
//! used for temporary storage and as a scratch filesystem.

use crate::fs::vnode::{VNode, VNodeId, VNodeOps};
use crate::fs::vfs::FileSystem;
use crate::fs::{FileType, FilePermissions, FsResult, FsError, FileInfo};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// RAMFS inode
pub struct RamfsInode {
    /// Inode ID
    pub id: u64,
    /// File name
    pub name: String,
    /// File type
    pub file_type: FileType,
    /// File size
    pub size: usize,
    /// File data (for regular files)
    pub data: Vec<u8>,
    /// Children (for directories)
    pub children: BTreeMap<String, u64>,
    /// Permissions
    pub permissions: FilePermissions,
    /// Hard link count
    pub link_count: u32,
    /// Owner ID
    pub owner: u32,
    /// Group ID
    pub group: u32,
    /// Creation time
    pub created_at: u64,
    /// Modification time
    pub modified_at: u64,
    /// Access time
    pub accessed_at: u64,
}

impl RamfsInode {
    /// Create a new regular file
    pub fn file(id: u64, name: &str, data: Vec<u8>, permissions: FilePermissions) -> Self {
        let now = crate::arch::rdtsc();
        Self {
            id,
            name: name.to_string(),
            file_type: FileType::Regular,
            size: data.len(),
            data,
            children: BTreeMap::new(),
            permissions,
            link_count: 1,
            owner: 0,
            group: 0,
            created_at: now,
            modified_at: now,
            accessed_at: now,
        }
    }

    /// Create a new directory
    pub fn dir(id: u64, name: &str, permissions: FilePermissions) -> Self {
        let now = crate::arch::rdtsc();
        Self {
            id,
            name: name.to_string(),
            file_type: FileType::Directory,
            size: 0,
            data: Vec::new(),
            children: BTreeMap::new(),
            permissions,
            link_count: 1,
            owner: 0,
            group: 0,
            created_at: now,
            modified_at: now,
            accessed_at: now,
        }
    }

    /// Create a new symlink
    pub fn symlink(id: u64, name: &str, target: &str, permissions: FilePermissions) -> Self {
        let now = crate::arch::rdtsc();
        Self {
            id,
            name: name.to_string(),
            file_type: FileType::Symlink,
            size: target.len(),
            data: target.as_bytes().to_vec(),
            children: BTreeMap::new(),
            permissions,
            link_count: 1,
            owner: 0,
            group: 0,
            created_at: now,
            modified_at: now,
            accessed_at: now,
        }
    }

    /// Add a child to a directory
    pub fn add_child(&mut self, name: &str, child_id: u64) -> FsResult<()> {
        if self.file_type != FileType::Directory {
            return Err(FsError::NotDirectory);
        }
        self.children.insert(name.to_string(), child_id);
        self.size = self.children.len() * 64; // Approximate directory size
        self.modified_at = crate::arch::rdtsc();
        Ok(())
    }

    /// Remove a child from a directory
    pub fn remove_child(&mut self, name: &str) -> FsResult<()> {
        if self.file_type != FileType::Directory {
            return Err(FsError::NotDirectory);
        }
        self.children.remove(name);
        self.size = self.children.len() * 64;
        self.modified_at = crate::arch::rdtsc();
        Ok(())
    }

    /// Get a child by name
    pub fn get_child(&self, name: &str) -> Option<u64> {
        self.children.get(name).copied()
    }

    /// Update file data
    pub fn set_data(&mut self, data: Vec<u8>) {
        self.data = data;
        self.size = self.data.len();
        self.modified_at = crate::arch::rdtsc();
    }

    /// Get file information
    pub fn info(&self) -> FileInfo {
        FileInfo {
            file_type: self.file_type,
            size: self.size,
            block_size: 4096,
            blocks: (self.size + 4095) / 4096,
            permissions: self.permissions,
            owner: self.owner,
            group: self.group,
            hard_links: self.link_count,
            created_at: self.created_at,
            modified_at: self.modified_at,
            accessed_at: self.accessed_at,
        }
    }
}

/// RAMFS filesystem
pub struct RamFS {
    /// Inodes
    inodes: BTreeMap<u64, RamfsInode>,
    /// Next inode ID
    next_id: u64,
    /// Root inode ID
    root_id: u64,
    /// Filesystem name
    name: String,
}

impl RamFS {
    /// Create a new RAMFS
    pub fn new(name: &str) -> Self {
        let mut fs = Self {
            inodes: BTreeMap::new(),
            next_id: 1,
            root_id: 0,
            name: name.to_string(),
        };

        // Create root directory
        let root = RamfsInode::dir(0, "", FilePermissions::default());
        fs.inodes.insert(0, root);
        fs.root_id = 0;

        fs
    }

    /// Create a new file
    pub fn create_file(&mut self, path: &str, data: Vec<u8>) -> FsResult<u64> {
        let (dir_path, name) = self.split_path(path);
        let parent_id = self.lookup_dir(&dir_path)?;
        let id = self.next_id;
        self.next_id += 1;

        let inode = RamfsInode::file(id, name, data, FilePermissions::default());
        self.inodes.insert(id, inode);

        // Add to parent directory
        if let Some(parent) = self.inodes.get_mut(&parent_id) {
            parent.add_child(name, id)?;
        }

        Ok(id)
    }

    /// Create a new directory
    pub fn create_dir(&mut self, path: &str) -> FsResult<u64> {
        let (dir_path, name) = self.split_path(path);
        let parent_id = self.lookup_dir(&dir_path)?;
        let id = self.next_id;
        self.next_id += 1;

        let inode = RamfsInode::dir(id, name, FilePermissions::default());
        self.inodes.insert(id, inode);

        // Add to parent directory
        if let Some(parent) = self.inodes.get_mut(&parent_id) {
            parent.add_child(name, id)?;
        }

        Ok(id)
    }

    /// Create a new symlink
    pub fn create_symlink(&mut self, path: &str, target: &str) -> FsResult<u64> {
        let (dir_path, name) = self.split_path(path);
        let parent_id = self.lookup_dir(&dir_path)?;
        let id = self.next_id;
        self.next_id += 1;

        let inode = RamfsInode::symlink(id, name, target, FilePermissions::default());
        self.inodes.insert(id, inode);

        // Add to parent directory
        if let Some(parent) = self.inodes.get_mut(&parent_id) {
            parent.add_child(name, id)?;
        }

        Ok(id)
    }

    /// Look up an inode by path
    pub fn lookup(&self, path: &str) -> FsResult<u64> {
        if path == "/" || path == "" {
            return Ok(self.root_id);
        }

        let path = path.trim_start_matches('/');
        let mut current = self.root_id;

        for component in path.split('/') {
            if component.is_empty() {
                continue;
            }

            let inode = self.inodes.get(&current)
                .ok_or(FsError::NotFound)?;

            if inode.file_type != FileType::Directory {
                return Err(FsError::NotDirectory);
            }

            let child_id = inode.get_child(component)
                .ok_or(FsError::NotFound)?;

            current = child_id;
        }

        Ok(current)
    }

    /// Look up a directory by path
    fn lookup_dir(&self, path: &str) -> FsResult<u64> {
        let inode_id = self.lookup(path)?;
        let inode = self.inodes.get(&inode_id)
            .ok_or(FsError::NotFound)?;

        if inode.file_type != FileType::Directory {
            return Err(FsError::NotDirectory);
        }

        Ok(inode_id)
    }

    /// Split a path into directory and filename
    fn split_path(&self, path: &str) -> (&str, &str) {
        let path = path.trim_start_matches('/');
        if let Some(last_slash) = path.rfind('/') {
            let dir = &path[..last_slash];
            let name = &path[last_slash + 1..];
            (if dir.is_empty() { "/" } else { dir }, name)
        } else {
            ("/", path)
        }
    }

    /// Get an inode
    pub fn get_inode(&self, id: u64) -> Option<&RamfsInode> {
        self.inodes.get(&id)
    }

    /// Get a mutable inode
    pub fn get_inode_mut(&mut self, id: u64) -> Option<&mut RamfsInode> {
        self.inodes.get_mut(&id)
    }

    /// Remove a file/directory
    pub fn remove(&mut self, path: &str) -> FsResult<()> {
        let (dir_path, name) = self.split_path(path);
        let parent_id = self.lookup_dir(dir_path)?;

        let inode_id = self.lookup(path)?;
        if inode_id == self.root_id {
            return Err(FsError::InvalidOperation);
        }

        // Remove from parent directory
        if let Some(parent) = self.inodes.get_mut(&parent_id) {
            parent.remove_child(name)?;
        }

        // Remove the inode
        self.inodes.remove(&inode_id);

        Ok(())
    }

    /// Create a VNode from an inode
    pub fn create_vnode(&self, id: u64) -> FsResult<Arc<VNode>> {
        let inode = self.inodes.get(&id)
            .ok_or(FsError::NotFound)?;

        let mut vnode = VNode::new(
            VNodeId::from_id(id),
            inode.name.clone(),
            inode.file_type,
            inode.permissions,
            inode.size,
        );

        // TODO: Store inode ID in vnode

        Ok(vnode)
    }

    /// Get filesystem name
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// RAMFS operations
pub struct RamFSOps {
    fs: Arc<Mutex<RamFS>>,
}

impl RamFSOps {
    /// Create a new RAMFS operations
    pub fn new(fs: Arc<Mutex<RamFS>>) -> Self {
        Self { fs }
    }
}

impl FileSystem for RamFSOps {
    fn name(&self) -> &str {
        self.fs.lock().name()
    }

    fn root(&self) -> FsResult<Arc<VNode>> {
        let fs = self.fs.lock();
        fs.create_vnode(fs.root_id)
    }

    fn lookup(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>> {
        let fs = self.fs.lock();
        // TODO: Get parent inode ID from VNode
        let parent_id = 0;

        let inode = fs.get_inode(parent_id)
            .ok_or(FsError::NotFound)?;

        let child_id = inode.get_child(name)
            .ok_or(FsError::NotFound)?;

        fs.create_vnode(child_id)
    }

    fn mkdir(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>> {
        let mut fs = self.fs.lock();
        // TODO: Get parent path from VNode
        let path = format!("/{}", name);
        let id = fs.create_dir(&path)?;
        fs.create_vnode(id)
    }

    fn create(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>> {
        let mut fs = self.fs.lock();
        let path = format!("/{}", name);
        let id = fs.create_file(&path, Vec::new())?;
        fs.create_vnode(id)
    }

    fn remove(&self, parent: &VNode, name: &str) -> FsResult<()> {
        let mut fs = self.fs.lock();
        let path = format!("/{}", name);
        fs.remove(&path)
    }

    fn rename(&self, old_parent: &VNode, old_name: &str, new_parent: &VNode, new_name: &str) -> FsResult<()> {
        let mut fs = self.fs.lock();
        let old_path = format!("/{}", old_name);
        let new_path = format!("/{}", new_name);

        // Get old inode
        let old_id = fs.lookup(&old_path)?;
        let inode = fs.get_inode(old_id)
            .ok_or(FsError::NotFound)?;

        // Get old parent
        let (old_dir, _) = fs.split_path(&old_path);
        let old_parent_id = fs.lookup_dir(old_dir)?;

        // Get new parent
        let (new_dir, _) = fs.split_path(&new_path);
        let new_parent_id = fs.lookup_dir(new_dir)?;

        // Remove from old parent
        if let Some(parent) = fs.get_inode_mut(old_parent_id) {
            parent.remove_child(old_name)?;
        }

        // Add to new parent
        if let Some(parent) = fs.get_inode_mut(new_parent_id) {
            parent.add_child(new_name, old_id)?;
        }

        // Update inode name
        if let Some(inode) = fs.get_inode_mut(old_id) {
            inode.name = new_name.to_string();
        }

        Ok(())
    }
}

/// Global RAMFS instance
lazy_static! {
    static ref RAMFS: Arc<Mutex<RamFS>> = Arc::new(Mutex::new(RamFS::new("ramfs")));
}

/// Initialize RAMFS
pub fn init() {
    log::debug!("RAMFS initialized");
}

/// Get the RAMFS instance
pub fn get_ramfs() -> Arc<Mutex<RamFS>> {
    RAMFS.clone()
}

/// Create a new RAMFS instance
pub fn create_ramfs(name: &str) -> Arc<Mutex<RamFS>> {
    Arc::new(Mutex::new(RamFS::new(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ramfs_new() {
        let fs = RamFS::new("test");
        assert_eq!(fs.name(), "test");
        assert_eq!(fs.root_id, 0);
        assert_eq!(fs.inodes.len(), 1);
    }

    #[test]
    fn test_ramfs_create_file() {
        let mut fs = RamFS::new("test");
        let id = fs.create_file("/test.txt", b"hello".to_vec()).unwrap();

        let inode = fs.get_inode(id).unwrap();
        assert_eq!(inode.name, "test.txt");
        assert_eq!(inode.file_type, FileType::Regular);
        assert_eq!(inode.data, b"hello");
    }

    #[test]
    fn test_ramfs_create_dir() {
        let mut fs = RamFS::new("test");
        let id = fs.create_dir("/test").unwrap();

        let inode = fs.get_inode(id).unwrap();
        assert_eq!(inode.name, "test");
        assert_eq!(inode.file_type, FileType::Directory);
    }

    #[test]
    fn test_ramfs_lookup() {
        let mut fs = RamFS::new("test");
        fs.create_file("/test.txt", b"hello".to_vec()).unwrap();

        let id = fs.lookup("/test.txt").unwrap();
        let inode = fs.get_inode(id).unwrap();
        assert_eq!(inode.name, "test.txt");
    }

    #[test]
    fn test_ramfs_remove() {
        let mut fs = RamFS::new("test");
        fs.create_file("/test.txt", b"hello".to_vec()).unwrap();
        fs.remove("/test.txt").unwrap();

        assert!(fs.lookup("/test.txt").is_err());
    }
}