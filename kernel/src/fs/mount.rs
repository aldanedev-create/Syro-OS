//! Filesystem mounting and management
//!
//! This module handles mounting of different filesystem types
//! and manages the mount tree.

use crate::fs::vnode::{VNode, VNodeId};
use crate::fs::vfs::{FileSystem, VFS, VfsResult};
use crate::fs::{FsResult, FsError};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use spin::Mutex;
use lazy_static::lazy_static;

/// Mount point structure
#[derive(Debug)]
pub struct MountPoint {
    /// Mount point path
    pub path: String,
    /// Filesystem mounted at this point
    pub filesystem: Arc<dyn FileSystem>,
    /// Root node of the mounted filesystem
    pub root: Arc<VNode>,
    /// Parent mount point (if any)
    pub parent: Option<Arc<MountPoint>>,
    /// Child mount points
    pub children: Vec<Arc<MountPoint>>,
    /// Mount flags
    pub flags: MountFlags,
}

/// Mount flags
#[derive(Debug, Clone, Copy)]
pub struct MountFlags {
    bits: u32,
}

impl MountFlags {
    /// Empty flags
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Read-only mount
    pub const READ_ONLY: Self = Self { bits: 1 << 0 };
    /// No device access
    pub const NO_DEV: Self = Self { bits: 1 << 1 };
    /// No exec
    pub const NO_EXEC: Self = Self { bits: 1 << 2 };
    /// No suid
    pub const NO_SUID: Self = Self { bits: 1 << 3 };
    /// Remount
    pub const REMOUNT: Self = Self { bits: 1 << 4 };
    /// Bind mount
    pub const BIND: Self = Self { bits: 1 << 5 };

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

    /// Check if read-only
    pub fn is_read_only(&self) -> bool {
        self.contains(Self::READ_ONLY)
    }
}

impl Default for MountFlags {
    fn default() -> Self {
        Self::empty()
    }
}

/// Mount manager
pub struct MountManager {
    /// All mount points
    mounts: Vec<Arc<MountPoint>>,
    /// Mount point by path
    mounts_by_path: BTreeMap<String, Arc<MountPoint>>,
    /// Root mount point
    root_mount: Option<Arc<MountPoint>>,
}

impl MountManager {
    /// Create a new mount manager
    pub const fn new() -> Self {
        Self {
            mounts: Vec::new(),
            mounts_by_path: BTreeMap::new(),
            root_mount: None,
        }
    }

    /// Mount a filesystem
    pub fn mount(
        &mut self,
        path: &str,
        filesystem: Arc<dyn FileSystem>,
        flags: MountFlags,
    ) -> FsResult<Arc<MountPoint>> {
        // Check if path is already mounted
        if self.mounts_by_path.contains_key(path) {
            return Err(FsError::MountPointInUse);
        }

        // Get the root node
        let root = filesystem.root()?;

        // Create the mount point
        let mount_point = Arc::new(MountPoint {
            path: path.to_string(),
            filesystem,
            root,
            parent: None,
            children: Vec::new(),
            flags,
        });

        // Store the mount point
        self.mounts.push(mount_point.clone());
        self.mounts_by_path.insert(path.to_string(), mount_point.clone());

        // If this is the root mount, store it
        if path == "/" {
            self.root_mount = Some(mount_point.clone());
        }

        // TODO: Update parent/child relationships

        Ok(mount_point)
    }

    /// Unmount a filesystem
    pub fn unmount(&mut self, path: &str) -> FsResult<()> {
        let mount = self.mounts_by_path.remove(path)
            .ok_or(FsError::NotMounted)?;

        // Remove from mounts list
        let index = self.mounts.iter().position(|m| m.path == path)
            .ok_or(FsError::NotFound)?;
        self.mounts.remove(index);

        // If it was the root mount, clear it
        if path == "/" {
            self.root_mount = None;
        }

        // TODO: Update parent/child relationships

        Ok(())
    }

    /// Get a mount point by path
    pub fn get_mount(&self, path: &str) -> Option<Arc<MountPoint>> {
        self.mounts_by_path.get(path).cloned()
    }

    /// Get the root mount point
    pub fn root_mount(&self) -> Option<Arc<MountPoint>> {
        self.root_mount.clone()
    }

    /// Get all mount points
    pub fn mounts(&self) -> &Vec<Arc<MountPoint>> {
        &self.mounts
    }

    /// Find the mount point for a path
    pub fn find_mount(&self, path: &str) -> Option<Arc<MountPoint>> {
        // Find the longest matching path
        let mut best_match: Option<Arc<MountPoint>> = None;
        let mut best_len = 0;

        for mount in &self.mounts {
            if path.starts_with(&mount.path) && mount.path.len() >= best_len {
                best_match = Some(mount.clone());
                best_len = mount.path.len();
            }
        }

        best_match
    }
}

/// Global mount manager
lazy_static! {
    static ref MOUNT_MANAGER: Mutex<MountManager> =
        Mutex::new(MountManager::new());
}

/// Mount a filesystem
pub fn mount(
    path: &str,
    filesystem: Arc<dyn FileSystem>,
    flags: MountFlags,
) -> FsResult<Arc<MountPoint>> {
    MOUNT_MANAGER.lock().mount(path, filesystem, flags)
}

/// Unmount a filesystem
pub fn unmount(path: &str) -> FsResult<()> {
    MOUNT_MANAGER.lock().unmount(path)
}

/// Get a mount point by path
pub fn get_mount(path: &str) -> Option<Arc<MountPoint>> {
    MOUNT_MANAGER.lock().get_mount(path)
}

/// Get the root mount point
pub fn root_mount() -> Option<Arc<MountPoint>> {
    MOUNT_MANAGER.lock().root_mount()
}

/// Find the mount point for a path
pub fn find_mount(path: &str) -> Option<Arc<MountPoint>> {
    MOUNT_MANAGER.lock().find_mount(path)
}

/// Mount the root filesystem
pub fn mount_root() {
    use crate::fs::initfs::InitFSOps;
    use crate::fs::initfs::get_initfs;

    // Mount INITFS as root
    let initfs = get_initfs();
    let ops = Arc::new(InitFSOps::new(initfs));

    let flags = MountFlags::empty();

    match mount("/", ops, flags) {
        Ok(mount) => {
            log::debug!("Root filesystem mounted: {:?}", mount.path);
        }
        Err(e) => {
            panic!("Failed to mount root filesystem: {:?}", e);
        }
    }

    // Mount DEVFS at /dev
    // TODO: Mount DEVFS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::ramfs::RamFSOps;

    #[test]
    fn test_mount_manager_new() {
        let manager = MountManager::new();
        assert_eq!(manager.mounts.len(), 0);
        assert!(manager.root_mount.is_none());
    }

    #[test]
    fn test_mount_flags() {
        let flags = MountFlags::READ_ONLY | MountFlags::NO_DEV;
        assert!(flags.contains(MountFlags::READ_ONLY));
        assert!(flags.contains(MountFlags::NO_DEV));
        assert!(!flags.contains(MountFlags::NO_EXEC));

        let mut flags = MountFlags::empty();
        flags.add(MountFlags::READ_ONLY);
        assert!(flags.contains(MountFlags::READ_ONLY));

        flags.remove(MountFlags::READ_ONLY);
        assert!(!flags.contains(MountFlags::READ_ONLY));
    }
}