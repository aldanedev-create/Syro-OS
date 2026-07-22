//! Initial RAM filesystem (INITFS)
//!
//! This module provides an in-memory filesystem for the initial
//! ramdisk, containing essential files needed during early boot.

use crate::fs::vnode::{VNode, VNodeId, VNodeOps};
use crate::fs::vfs::FileSystem;
use crate::fs::{FileType, FilePermissions, FsResult, FsError, FileInfo};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use spin::Mutex;
use lazy_static::lazy_static;

/// INITFS inode
pub struct InitfsInode {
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
}

impl InitfsInode {
    /// Create a new regular file
    pub fn file(id: u64, name: &str, data: Vec<u8>) -> Self {
        Self {
            id,
            name: name.to_string(),
            file_type: FileType::Regular,
            size: data.len(),
            data,
            children: BTreeMap::new(),
            permissions: FilePermissions::default(),
            link_count: 1,
        }
    }

    /// Create a new directory
    pub fn dir(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            file_type: FileType::Directory,
            size: 0,
            data: Vec::new(),
            children: BTreeMap::new(),
            permissions: FilePermissions::default(),
            link_count: 1,
        }
    }

    /// Create a new symlink
    pub fn symlink(id: u64, name: &str, target: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            file_type: FileType::Symlink,
            size: target.len(),
            data: target.as_bytes().to_vec(),
            children: BTreeMap::new(),
            permissions: FilePermissions::default(),
            link_count: 1,
        }
    }

    /// Add a child to a directory
    pub fn add_child(&mut self, name: &str, child_id: u64) -> FsResult<()> {
        if self.file_type != FileType::Directory {
            return Err(FsError::NotDirectory);
        }
        self.children.insert(name.to_string(), child_id);
        Ok(())
    }

    /// Get a child by name
    pub fn get_child(&self, name: &str) -> Option<u64> {
        self.children.get(name).copied()
    }
}

/// INITFS filesystem
pub struct InitFS {
    /// Inodes
    inodes: BTreeMap<u64, InitfsInode>,
    /// Next inode ID
    next_id: u64,
    /// Root inode ID
    root_id: u64,
}

impl InitFS {
    /// Create a new INITFS
    pub fn new() -> Self {
        let mut fs = Self {
            inodes: BTreeMap::new(),
            next_id: 1,
            root_id: 0,
        };

        // Create root directory
        let root = InitfsInode::dir(0, "");
        fs.inodes.insert(0, root);
        fs.root_id = 0;

        fs
    }

    /// Add a file to the filesystem
    pub fn add_file(&mut self, path: &str, data: Vec<u8>) -> FsResult<()> {
        let (dir_path, name) = self.split_path(path);
        let parent = self.lookup_inode_dir(&dir_path)?;
        let id = self.next_id;
        self.next_id += 1;

        let inode = InitfsInode::file(id, name, data);
        self.inodes.insert(id, inode);

        // Add to parent directory
        if let Some(parent_inode) = self.inodes.get_mut(&parent) {
            parent_inode.add_child(name, id)?;
        }

        Ok(())
    }

    /// Add a directory to the filesystem
    pub fn add_directory(&mut self, path: &str) -> FsResult<()> {
        let (dir_path, name) = self.split_path(path);
        let parent = self.lookup_inode_dir(&dir_path)?;
        let id = self.next_id;
        self.next_id += 1;

        let inode = InitfsInode::dir(id, name);
        self.inodes.insert(id, inode);

        // Add to parent directory
        if let Some(parent_inode) = self.inodes.get_mut(&parent) {
            parent_inode.add_child(name, id)?;
        }

        Ok(())
    }

    /// Add a symlink to the filesystem
    pub fn add_symlink(&mut self, path: &str, target: &str) -> FsResult<()> {
        let (dir_path, name) = self.split_path(path);
        let parent = self.lookup_inode_dir(&dir_path)?;
        let id = self.next_id;
        self.next_id += 1;

        let inode = InitfsInode::symlink(id, name, target);
        self.inodes.insert(id, inode);

        // Add to parent directory
        if let Some(parent_inode) = self.inodes.get_mut(&parent) {
            parent_inode.add_child(name, id)?;
        }

        Ok(())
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

    /// Look up an inode by path (returning directory)
    fn lookup_inode_dir(&self, path: &str) -> FsResult<u64> {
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
    pub fn get_inode(&self, id: u64) -> Option<&InitfsInode> {
        self.inodes.get(&id)
    }

    /// Create a VNode from an inode
    pub fn create_vnode(&self, id: u64) -> FsResult<Arc<VNode>> {
        let inode = self.inodes.get(&id)
            .ok_or(FsError::NotFound)?;

        let vnode = VNode::new(
            VNodeId::from_id(id),
            inode.name.clone(),
            inode.file_type,
            inode.permissions,
            inode.size,
        );

        // Store inode ID in vnode data
        // TODO: Store inode ID in vnode

        Ok(vnode)
    }
}

/// INITFS operations
pub struct InitFSOps {
    fs: Arc<InitFS>,
}

impl InitFSOps {
    /// Create a new INITFS operations
    pub fn new(fs: Arc<InitFS>) -> Self {
        Self { fs }
    }
}

impl FileSystem for InitFSOps {
    fn name(&self) -> &str {
        "initfs"
    }

    fn root(&self) -> FsResult<Arc<VNode>> {
        self.fs.create_vnode(self.fs.root_id)
    }

    fn lookup(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>> {
        // Get the inode ID from the parent VNode
        // TODO: Store inode ID in VNode
        let parent_id = 0;

        let inode = self.fs.get_inode(parent_id)
            .ok_or(FsError::NotFound)?;

        let child_id = inode.get_child(name)
            .ok_or(FsError::NotFound)?;

        self.fs.create_vnode(child_id)
    }

    fn mkdir(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::ReadOnly)
    }

    fn create(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>> {
        Err(FsError::ReadOnly)
    }

    fn remove(&self, parent: &VNode, name: &str) -> FsResult<()> {
        Err(FsError::ReadOnly)
    }

    fn rename(&self, old_parent: &VNode, old_name: &str, new_parent: &VNode, new_name: &str) -> FsResult<()> {
        Err(FsError::ReadOnly)
    }
}

/// Global INITFS instance
lazy_static! {
    static ref INITFS: Arc<InitFS> = Arc::new(InitFS::new());
}

/// Initialize INITFS
pub fn init() {
    // Create basic filesystem structure
    let mut fs = INITFS.as_ref().clone();

    // Create root directories
    fs.add_directory("/bin").unwrap();
    fs.add_directory("/boot").unwrap();
    fs.add_directory("/dev").unwrap();
    fs.add_directory("/etc").unwrap();
    fs.add_directory("/lib").unwrap();
    fs.add_directory("/proc").unwrap();
    fs.add_directory("/sbin").unwrap();
    fs.add_directory("/sys").unwrap();
    fs.add_directory("/tmp").unwrap();
    fs.add_directory("/usr").unwrap();
    fs.add_directory("/var").unwrap();

    // Add essential files
    fs.add_file("/etc/hostname", b"syro\n".to_vec()).unwrap();
    fs.add_file("/etc/version", b"0.1.0\n".to_vec()).unwrap();
    fs.add_file("/etc/motd", b"Welcome to Syro OS\n".to_vec()).unwrap();

    log::debug!("INITFS initialized with basic structure");
}

/// Get the INITFS instance
pub fn get_initfs() -> Arc<InitFS> {
    INITFS.clone()
}

/// Create a VNode from an INITFS path
pub fn lookup_path(path: &str) -> FsResult<Arc<VNode>> {
    let id = INITFS.lookup(path)?;
    INITFS.create_vnode(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initfs_new() {
        let fs = InitFS::new();
        assert_eq!(fs.root_id, 0);
        assert_eq!(fs.inodes.len(), 1);
    }

    #[test]
    fn test_initfs_add_file() {
        let mut fs = InitFS::new();
        fs.add_file("/test.txt", b"hello".to_vec()).unwrap();

        let id = fs.lookup("/test.txt").unwrap();
        let inode = fs.get_inode(id).unwrap();
        assert_eq!(inode.name, "test.txt");
        assert_eq!(inode.file_type, FileType::Regular);
        assert_eq!(inode.data, b"hello");
    }

    #[test]
    fn test_initfs_add_directory() {
        let mut fs = InitFS::new();
        fs.add_directory("/test").unwrap();

        let id = fs.lookup("/test").unwrap();
        let inode = fs.get_inode(id).unwrap();
        assert_eq!(inode.name, "test");
        assert_eq!(inode.file_type, FileType::Directory);
    }

    #[test]
    fn test_initfs_add_symlink() {
        let mut fs = InitFS::new();
        fs.add_symlink("/link", "/target").unwrap();

        let id = fs.lookup("/link").unwrap();
        let inode = fs.get_inode(id).unwrap();
        assert_eq!(inode.name, "link");
        assert_eq!(inode.file_type, FileType::Symlink);
        assert_eq!(inode.data, b"/target");
    }
}