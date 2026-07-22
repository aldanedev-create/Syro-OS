//! Virtual Filesystem (VFS) core
//!
//! This module provides the core VFS functionality including:
//! - Filesystem registration
//! - File operations
//! - Path resolution
//! - Directory operations

use crate::fs::vnode::{VNode, VNodeOps, VNodeId};
use crate::fs::{FsResult, FsError, FileType, FilePermissions, OpenFlags, FileInfo};
use crate::fs::mount::{MountPoint, MountFlags, find_mount};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Filesystem operations trait
pub trait FileSystem: Send + Sync {
    /// Get the filesystem name
    fn name(&self) -> &str;

    /// Get the root node
    fn root(&self) -> FsResult<Arc<VNode>>;

    /// Look up a file by name in a directory
    fn lookup(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>>;

    /// Create a new directory
    fn mkdir(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>>;

    /// Create a new file
    fn create(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>>;

    /// Remove a file/directory
    fn remove(&self, parent: &VNode, name: &str) -> FsResult<()>;

    /// Rename a file/directory
    fn rename(&self, old_parent: &VNode, old_name: &str, new_parent: &VNode, new_name: &str) -> FsResult<()>;
}

/// VFS manager
pub struct VFSManager {
    /// Registered filesystems
    filesystems: BTreeMap<String, Arc<dyn FileSystem>>,
}

impl VFSManager {
    /// Create a new VFS manager
    pub const fn new() -> Self {
        Self {
            filesystems: BTreeMap::new(),
        }
    }

    /// Register a filesystem
    pub fn register_filesystem(&mut self, fs: Arc<dyn FileSystem>) -> FsResult<()> {
        let name = fs.name();
        if self.filesystems.contains_key(name) {
            return Err(FsError::AlreadyExists);
        }
        self.filesystems.insert(name.to_string(), fs);
        Ok(())
    }

    /// Get a filesystem by name
    pub fn get_filesystem(&self, name: &str) -> Option<Arc<dyn FileSystem>> {
        self.filesystems.get(name).cloned()
    }

    /// List registered filesystems
    pub fn list_filesystems(&self) -> Vec<&str> {
        self.filesystems.keys().map(|s| s.as_str()).collect()
    }
}

/// Global VFS manager
lazy_static! {
    static ref VFS_MANAGER: Mutex<VFSManager> =
        Mutex::new(VFSManager::new());
}

/// File handle for open files
pub struct FileHandle {
    /// VNode of the file
    pub vnode: Arc<VNode>,
    /// Open flags
    pub flags: OpenFlags,
    /// Current file offset
    pub offset: u64,
    /// Process ID that opened the file
    pub owner: u32,
}

impl FileHandle {
    /// Create a new file handle
    pub fn new(vnode: Arc<VNode>, flags: OpenFlags, owner: u32) -> Self {
        Self {
            vnode,
            flags,
            offset: 0,
            owner,
        }
    }

    /// Read from the file
    pub fn read(&mut self, buffer: &mut [u8]) -> FsResult<usize> {
        if !self.flags.can_read() {
            return Err(FsError::PermissionDenied);
        }

        let ops = self.vnode.ops();
        let bytes_read = ops.read(&self.vnode, self.offset, buffer)?;
        self.offset += bytes_read as u64;
        Ok(bytes_read)
    }

    /// Write to the file
    pub fn write(&mut self, buffer: &[u8]) -> FsResult<usize> {
        if !self.flags.can_write() {
            return Err(FsError::PermissionDenied);
        }

        let ops = self.vnode.ops();
        let bytes_written = ops.write(&self.vnode, self.offset, buffer)?;
        self.offset += bytes_written as u64;
        Ok(bytes_written)
    }

    /// Seek to a position
    pub fn seek(&mut self, offset: i64, whence: u32) -> FsResult<u64> {
        let size = self.vnode.size() as u64;

        let new_offset = match whence {
            0 => offset as u64, // SEEK_SET
            1 => self.offset.saturating_add_signed(offset), // SEEK_CUR
            2 => size.saturating_add_signed(offset), // SEEK_END
            _ => return Err(FsError::InvalidArgument),
        };

        if new_offset > size {
            return Err(FsError::InvalidArgument);
        }

        self.offset = new_offset;
        Ok(self.offset)
    }

    /// Get file information
    pub fn info(&self) -> FsResult<FileInfo> {
        let ops = self.vnode.ops();
        ops.info(&self.vnode)
    }

    /// Sync the file
    pub fn sync(&self) -> FsResult<()> {
        let ops = self.vnode.ops();
        ops.sync(&self.vnode)
    }

    /// Truncate the file
    pub fn truncate(&mut self, size: u64) -> FsResult<()> {
        if !self.flags.can_write() {
            return Err(FsError::PermissionDenied);
        }

        let ops = self.vnode.ops();
        ops.truncate(&self.vnode, size)
    }
}

/// VFS operations
impl VFSManager {
    /// Initialize the VFS
    pub fn init(&mut self) {
        // Register built-in filesystems
        // RAMFS, INITFS, DEVFS will be registered when they're initialized
        log::debug!("VFS initialized");
    }

    /// Path resolution
    pub fn resolve_path(&self, path: &str) -> FsResult<Arc<VNode>> {
        // Find the mount point
        let mount = find_mount(path)
            .ok_or(FsError::NotFound)?;

        // Get the path relative to the mount point
        let rel_path = if path == "/" || path == mount.path {
            "/"
        } else {
            path.strip_prefix(&mount.path)
                .unwrap_or("/")
        };

        // Resolve relative path within the mounted filesystem
        self.resolve_relative_path(mount, rel_path)
    }

    /// Resolve a relative path within a mount point
    fn resolve_relative_path(&self, mount: Arc<MountPoint>, path: &str) -> FsResult<Arc<VNode>> {
        if path == "/" || path == "" {
            return Ok(mount.root.clone());
        }

        let mut current = mount.root.clone();
        let path = path.trim_start_matches('/');

        for component in path.split('/') {
            if component.is_empty() {
                continue;
            }

            // Check if we need to cross a mount point
            // TODO: Handle mount point crossing

            // Look up the component in the current directory
            let fs = mount.filesystem.clone();
            current = fs.lookup(&current, component)?;
        }

        Ok(current)
    }

    /// Open a file
    pub fn open_file(&self, path: &str, flags: OpenFlags, owner: u32) -> FsResult<FileHandle> {
        let vnode = self.resolve_path(path)?;

        // Check if file exists and handle creation
        let vnode = if flags.can_create() && vnode.is_null() {
            // Create the file
            let (dir_path, name) = self.split_path(path);
            let parent = self.resolve_path(dir_path)?;

            let mount = find_mount(path)
                .ok_or(FsError::NotFound)?;
            let fs = mount.filesystem.clone();

            fs.create(&parent, name)?
        } else if vnode.is_null() {
            return Err(FsError::NotFound);
        } else {
            vnode
        };

        // Check permissions
        if flags.can_read() && !vnode.is_readable() {
            return Err(FsError::PermissionDenied);
        }
        if flags.can_write() && !vnode.is_writable() {
            return Err(FsError::PermissionDenied);
        }

        // Truncate if requested
        if flags.can_truncate() && vnode.file_type() == FileType::Regular {
            let ops = vnode.ops();
            ops.truncate(&vnode, 0)?;
        }

        Ok(FileHandle::new(vnode, flags, owner))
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
}

/// Global VFS instance
lazy_static! {
    static ref VFS: Mutex<VFSManager> = Mutex::new(VFSManager::new());
}

/// Initialize the VFS
pub fn init() {
    VFS.lock().init();
}

/// Register a filesystem
pub fn register_filesystem(fs: Arc<dyn FileSystem>) -> FsResult<()> {
    VFS.lock().register_filesystem(fs)
}

/// Get a filesystem by name
pub fn get_filesystem(name: &str) -> Option<Arc<dyn FileSystem>> {
    VFS.lock().get_filesystem(name)
}

/// Resolve a path to a VNode
pub fn resolve_path(path: &str) -> FsResult<Arc<VNode>> {
    VFS.lock().resolve_path(path)
}

/// Open a file
pub fn open_file(path: &str, flags: OpenFlags, owner: u32) -> FsResult<FileHandle> {
    VFS.lock().open_file(path, flags, owner)
}

/// Create a directory
pub fn mkdir(path: &str) -> FsResult<()> {
    let (dir_path, name) = {
        let path = path.trim_start_matches('/');
        if let Some(last_slash) = path.rfind('/') {
            let dir = &path[..last_slash];
            let name = &path[last_slash + 1..];
            (if dir.is_empty() { "/" } else { dir }, name)
        } else {
            ("/", path)
        }
    };

    let parent = resolve_path(dir_path)?;
    let mount = find_mount(path)
        .ok_or(FsError::NotFound)?;
    let fs = mount.filesystem.clone();

    fs.mkdir(&parent, name)?;
    Ok(())
}

/// Remove a file or directory
pub fn remove(path: &str) -> FsResult<()> {
    let (dir_path, name) = {
        let path = path.trim_start_matches('/');
        if let Some(last_slash) = path.rfind('/') {
            let dir = &path[..last_slash];
            let name = &path[last_slash + 1..];
            (if dir.is_empty() { "/" } else { dir }, name)
        } else {
            ("/", path)
        }
    };

    let parent = resolve_path(dir_path)?;
    let mount = find_mount(path)
        .ok_or(FsError::NotFound)?;
    let fs = mount.filesystem.clone();

    fs.remove(&parent, name)?;
    Ok(())
}

/// List directory contents
pub fn read_dir(path: &str) -> FsResult<Vec<Arc<VNode>>> {
    let vnode = resolve_path(path)?;

    if vnode.file_type() != FileType::Directory {
        return Err(FsError::NotDirectory);
    }

    let ops = vnode.ops();
    ops.read_dir(&vnode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::ramfs::RamFSOps;

    #[test]
    fn test_vfs_manager_new() {
        let manager = VFSManager::new();
        assert_eq!(manager.list_filesystems().len(), 0);
    }

    #[test]
    fn test_split_path() {
        let manager = VFSManager::new();
        let (dir, name) = manager.split_path("/test/file.txt");
        assert_eq!(dir, "/test");
        assert_eq!(name, "file.txt");

        let (dir, name) = manager.split_path("/file.txt");
        assert_eq!(dir, "/");
        assert_eq!(name, "file.txt");
    }
}