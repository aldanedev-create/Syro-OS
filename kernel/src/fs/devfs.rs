//! Device filesystem (DEVFS)
//!
//! This module provides a virtual filesystem for device files,
//! allowing access to hardware devices through the VFS.

use crate::fs::vnode::{VNode, VNodeOps, VNodeId};
use crate::fs::vfs::{VFS, VfsResult};
use crate::fs::{FileType, FilePermissions, FsResult, FsError, FileInfo};
use crate::fs::vfs::FileSystem;
use crate::fs::mount::MountPoint;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use spin::Mutex;
use lazy_static::lazy_static;
use core::any::Any;

/// Device type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
    /// Character device (byte-oriented)
    CharDevice,
    /// Block device (block-oriented)
    BlockDevice,
}

/// Device information
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    /// Device type
    pub dev_type: DeviceType,
    /// Major number
    pub major: u32,
    /// Minor number
    pub minor: u32,
    /// Device name
    pub name: String,
    /// Device description
    pub description: String,
    /// Device size in bytes
    pub size: u64,
    /// Block size (for block devices)
    pub block_size: u32,
}

/// Device operations trait
pub trait DeviceOps: Send + Sync {
    /// Read from the device
    fn read(&self, offset: u64, buffer: &mut [u8]) -> FsResult<usize>;

    /// Write to the device
    fn write(&self, offset: u64, buffer: &[u8]) -> FsResult<usize>;

    /// Get device info
    fn info(&self) -> DeviceInfo;

    /// IO control
    fn ioctl(&self, cmd: u32, arg: usize) -> FsResult<usize>;

    /// Check if device is ready
    fn is_ready(&self) -> bool;

    /// Poll the device for events
    fn poll(&self, events: u32) -> u32;
}

/// Device node
pub struct DeviceNode {
    /// Device info
    pub info: DeviceInfo,
    /// Device operations
    pub ops: Arc<dyn DeviceOps>,
}

impl DeviceNode {
    /// Create a new device node
    pub fn new(ops: Arc<dyn DeviceOps>) -> Self {
        let info = ops.info();
        Self {
            info,
            ops,
        }
    }

    /// Get the device name
    pub fn name(&self) -> &str {
        &self.info.name
    }

    /// Get the device type
    pub fn dev_type(&self) -> DeviceType {
        self.info.dev_type
    }
}

/// DEVFS filesystem
pub struct DevFS {
    /// Device nodes
    devices: BTreeMap<String, DeviceNode>,
    /// Device nodes by major/minor
    devices_by_id: BTreeMap<(u32, u32), String>,
    /// Next minor number for dynamic devices
    next_minor: u32,
}

impl DevFS {
    /// Create a new DEVFS
    pub const fn new() -> Self {
        Self {
            devices: BTreeMap::new(),
            devices_by_id: BTreeMap::new(),
            next_minor: 0,
        }
    }

    /// Register a new device
    pub fn register_device(&mut self, ops: Arc<dyn DeviceOps>) -> FsResult<()> {
        let info = ops.info();
        let name = info.name.clone();

        // Check if device already exists
        if self.devices.contains_key(&name) {
            return Err(FsError::AlreadyExists);
        }

        // Check if major/minor already exists
        let key = (info.major, info.minor);
        if self.devices_by_id.contains_key(&key) {
            return Err(FsError::AlreadyExists);
        }

        let node = DeviceNode::new(ops);
        self.devices.insert(name.clone(), node);
        self.devices_by_id.insert(key, name);

        Ok(())
    }

    /// Unregister a device
    pub fn unregister_device(&mut self, name: &str) -> FsResult<()> {
        let node = self.devices.remove(name)
            .ok_or(FsError::NotFound)?;

        let key = (node.info.major, node.info.minor);
        self.devices_by_id.remove(&key);

        Ok(())
    }

    /// Get a device by name
    pub fn get_device(&self, name: &str) -> Option<&DeviceNode> {
        self.devices.get(name)
    }

    /// Get a device by major/minor
    pub fn get_device_by_id(&self, major: u32, minor: u32) -> Option<&DeviceNode> {
        let name = self.devices_by_id.get(&(major, minor))?;
        self.devices.get(name)
    }

    /// List all devices
    pub fn list_devices(&self) -> Vec<&str> {
        self.devices.keys().map(|s| s.as_str()).collect()
    }

    /// Create a device file vnode
    pub fn create_vnode(&self, name: &str) -> FsResult<Arc<VNode>> {
        let node = self.get_device(name)
            .ok_or(FsError::NotFound)?;

        let file_type = match node.dev_type() {
            DeviceType::CharDevice => FileType::CharDevice,
            DeviceType::BlockDevice => FileType::BlockDevice,
        };

        let vnode = VNode::new(
            VNodeId::from_hash(name.hash()),
            node.name().to_string(),
            file_type,
            FilePermissions::default(),
            0,
        );

        // Set device-specific operations
        // TODO: Implement device VNodeOps

        Ok(vnode)
    }
}

/// DEVFS operations
pub struct DevFSOps;

impl FileSystem for DevFSOps {
    fn name(&self) -> &str {
        "devfs"
    }

    fn root(&self) -> FsResult<Arc<VNode>> {
        // Create root directory
        let root = VNode::new(
            VNodeId::from_hash(0),
            "/".to_string(),
            FileType::Directory,
            FilePermissions::default(),
            0,
        );
        Ok(root)
    }

    fn lookup(&self, parent: &VNode, name: &str) -> FsResult<Arc<VNode>> {
        let devfs = DEVFS.lock();
        devfs.create_vnode(name)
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

/// Global DEVFS instance
lazy_static! {
    static ref DEVFS: Mutex<DevFS> = Mutex::new(DevFS::new());
    static ref DEVFS_MOUNT: Mutex<Option<MountPoint>> = Mutex::new(None);
}

/// Initialize DEVFS
pub fn init() {
    // Register standard devices
    let mut devfs = DEVFS.lock();

    // Register null device
    devfs.register_device(Arc::new(NullDevice)).unwrap();

    // Register zero device
    devfs.register_device(Arc::new(ZeroDevice)).unwrap();

    // Register full device
    devfs.register_device(Arc::new(FullDevice)).unwrap();

    // Register random device
    devfs.register_device(Arc::new(RandomDevice)).unwrap();

    // Register urandom device
    devfs.register_device(Arc::new(UrandomDevice)).unwrap();

    log::debug!("DEVFS initialized with standard devices");
}

/// Mount DEVFS at /dev
pub fn mount() -> FsResult<()> {
    use crate::fs::vfs::register_filesystem;

    let devfs_ops = Arc::new(DevFSOps);
    register_filesystem(devfs_ops);

    // TODO: Actually mount DEVFS at /dev
    // This will be done when mount system is fully implemented

    Ok(())
}

/// Register a device
pub fn register_device(ops: Arc<dyn DeviceOps>) -> FsResult<()> {
    DEVFS.lock().register_device(ops)
}

/// Unregister a device
pub fn unregister_device(name: &str) -> FsResult<()> {
    DEVFS.lock().unregister_device(name)
}

/// Get a device by name
pub fn get_device(name: &str) -> Option<DeviceInfo> {
    DEVFS
        .lock()
        .get_device(name)
        .map(|node| node.info.clone())
}

/// Get a device by major/minor
pub fn get_device_by_id(major: u32, minor: u32) -> Option<DeviceInfo> {
    DEVFS
        .lock()
        .get_device_by_id(major, minor)
        .map(|node| node.info.clone())
}

/// List all devices
pub fn list_devices() -> Vec<String> {
    DEVFS
        .lock()
        .list_devices()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

// Standard device implementations

/// Null device (/dev/null)
struct NullDevice;

impl DeviceOps for NullDevice {
    fn read(&self, _offset: u64, buffer: &mut [u8]) -> FsResult<usize> {
        // Read returns EOF (0 bytes)
        Ok(0)
    }

    fn write(&self, _offset: u64, buffer: &[u8]) -> FsResult<usize> {
        // Write discards all data
        Ok(buffer.len())
    }

    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            dev_type: DeviceType::CharDevice,
            major: 1,
            minor: 3,
            name: "null".to_string(),
            description: "Null device".to_string(),
            size: 0,
            block_size: 0,
        }
    }

    fn ioctl(&self, _cmd: u32, _arg: usize) -> FsResult<usize> {
        Err(FsError::InvalidOperation)
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn poll(&self, _events: u32) -> u32 {
        0
    }
}

/// Zero device (/dev/zero)
struct ZeroDevice;

impl DeviceOps for ZeroDevice {
    fn read(&self, _offset: u64, buffer: &mut [u8]) -> FsResult<usize> {
        // Fill buffer with zeros
        for byte in buffer.iter_mut() {
            *byte = 0;
        }
        Ok(buffer.len())
    }

    fn write(&self, _offset: u64, buffer: &[u8]) -> FsResult<usize> {
        // Write discards all data
        Ok(buffer.len())
    }

    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            dev_type: DeviceType::CharDevice,
            major: 1,
            minor: 5,
            name: "zero".to_string(),
            description: "Zero device".to_string(),
            size: 0,
            block_size: 0,
        }
    }

    fn ioctl(&self, _cmd: u32, _arg: usize) -> FsResult<usize> {
        Err(FsError::InvalidOperation)
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn poll(&self, _events: u32) -> u32 {
        0
    }
}

/// Full device (/dev/full)
struct FullDevice;

impl DeviceOps for FullDevice {
    fn read(&self, _offset: u64, buffer: &mut [u8]) -> FsResult<usize> {
        // Fill with zeros
        for byte in buffer.iter_mut() {
            *byte = 0;
        }
        Ok(buffer.len())
    }

    fn write(&self, _offset: u64, _buffer: &[u8]) -> FsResult<usize> {
        // Always returns ENOSPC
        Err(FsError::FilesystemFull)
    }

    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            dev_type: DeviceType::CharDevice,
            major: 1,
            minor: 7,
            name: "full".to_string(),
            description: "Full device".to_string(),
            size: 0,
            block_size: 0,
        }
    }

    fn ioctl(&self, _cmd: u32, _arg: usize) -> FsResult<usize> {
        Err(FsError::InvalidOperation)
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn poll(&self, _events: u32) -> u32 {
        0
    }
}

/// Random device (/dev/random)
struct RandomDevice;

impl DeviceOps for RandomDevice {
    fn read(&self, _offset: u64, buffer: &mut [u8]) -> FsResult<usize> {
        // Generate random data
        // Use kernel RNG
        for byte in buffer.iter_mut() {
            *byte = (crate::arch::rdtsc() & 0xFF) as u8;
        }
        Ok(buffer.len())
    }

    fn write(&self, _offset: u64, buffer: &[u8]) -> FsResult<usize> {
        // Write discards data but can contribute to entropy pool
        Ok(buffer.len())
    }

    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            dev_type: DeviceType::CharDevice,
            major: 1,
            minor: 8,
            name: "random".to_string(),
            description: "Random number generator".to_string(),
            size: 0,
            block_size: 0,
        }
    }

    fn ioctl(&self, _cmd: u32, _arg: usize) -> FsResult<usize> {
        Err(FsError::InvalidOperation)
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn poll(&self, _events: u32) -> u32 {
        0
    }
}

/// Urandom device (/dev/urandom)
struct UrandomDevice;

impl DeviceOps for UrandomDevice {
    fn read(&self, _offset: u64, buffer: &mut [u8]) -> FsResult<usize> {
        // Generate random data (non-blocking)
        for byte in buffer.iter_mut() {
            *byte = (crate::arch::rdtsc() & 0xFF) as u8;
        }
        Ok(buffer.len())
    }

    fn write(&self, _offset: u64, buffer: &[u8]) -> FsResult<usize> {
        Ok(buffer.len())
    }

    fn info(&self) -> DeviceInfo {
        DeviceInfo {
            dev_type: DeviceType::CharDevice,
            major: 1,
            minor: 9,
            name: "urandom".to_string(),
            description: "Non-blocking random number generator".to_string(),
            size: 0,
            block_size: 0,
        }
    }

    fn ioctl(&self, _cmd: u32, _arg: usize) -> FsResult<usize> {
        Err(FsError::InvalidOperation)
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn poll(&self, _events: u32) -> u32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_devfs_new() {
        let devfs = DevFS::new();
        assert_eq!(devfs.list_devices().len(), 0);
    }

    #[test]
    fn test_null_device() {
        let device = NullDevice;
        let info = device.info();
        assert_eq!(info.name, "null");
        assert_eq!(info.major, 1);
        assert_eq!(info.minor, 3);

        let mut buffer = [1, 2, 3, 4];
        let read = device.read(0, &mut buffer).unwrap();
        assert_eq!(read, 0);

        let write = device.write(0, &[1, 2, 3]).unwrap();
        assert_eq!(write, 3);
    }

    #[test]
    fn test_zero_device() {
        let device = ZeroDevice;
        let mut buffer = [1, 2, 3, 4];
        let read = device.read(0, &mut buffer).unwrap();
        assert_eq!(read, 4);
        assert_eq!(buffer, [0, 0, 0, 0]);
    }

    #[test]
    fn test_full_device() {
        let device = FullDevice;
        let mut buffer = [1, 2, 3];
        let read = device.read(0, &mut buffer).unwrap();
        assert_eq!(read, 3);
        assert_eq!(buffer, [0, 0, 0]);

        assert!(device.write(0, &[1, 2, 3]).is_err());
    }
}