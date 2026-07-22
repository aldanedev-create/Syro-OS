//! Block device drivers
//!
//! This module provides block device driver support for storage devices.

use crate::drivers::{Driver, Device, DeviceId, DeviceType, DriverResult, DriverError};
use crate::drivers::manager::DriverManager;
use crate::fs::devfs::DeviceInfo;
use alloc::string::String;
use alloc::sync::Arc;
use spin::Mutex;

/// Block device trait
pub trait BlockDevice: Device {
    /// Read a block from the device
    fn read_block(&self, block: u64, buffer: &mut [u8]) -> DriverResult<usize>;

    /// Write a block to the device
    fn write_block(&self, block: u64, buffer: &[u8]) -> DriverResult<usize>;

    /// Get the block size
    fn block_size(&self) -> u32;

    /// Get the total number of blocks
    fn num_blocks(&self) -> u64;

    /// Flush any cached data
    fn flush(&self) -> DriverResult<()>;

    /// Synchronize the device
    fn sync(&self) -> DriverResult<()>;
}

/// Block device information
#[derive(Debug, Clone)]
pub struct BlockDeviceInfo {
    /// Device name
    pub name: String,
    /// Block size in bytes
    pub block_size: u32,
    /// Total number of blocks
    pub num_blocks: u64,
    /// Total size in bytes
    pub total_size: u64,
    /// Device is read-only
    pub read_only: bool,
    /// Device is removable
    pub removable: bool,
}

impl BlockDeviceInfo {
    /// Create a new block device info
    pub fn new(name: &str, block_size: u32, num_blocks: u64) -> Self {
        Self {
            name: name.to_string(),
            block_size,
            num_blocks,
            total_size: block_size as u64 * num_blocks,
            read_only: false,
            removable: false,
        }
    }

    /// Set read-only flag
    pub fn with_read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// Set removable flag
    pub fn with_removable(mut self) -> Self {
        self.removable = true;
        self
    }
}

/// Block device driver trait
pub trait BlockDriver: Driver {
    /// Probe a block device
    fn probe_block(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn BlockDevice>>>;

    /// Get block device information
    fn device_info(&self) -> BlockDeviceInfo;
}

/// VirtIO block driver
pub struct VirtioBlockDriver;

impl Driver for VirtioBlockDriver {
    fn name(&self) -> &str {
        "virtio-block"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // VirtIO block device: vendor 0x1AF4, device 0x1001 (block)
        id.vendor_id == 0x1AF4 && id.device_id == 0x1001
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("VirtIO block driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        // Check if the device is a VirtIO block device
        if !self.supports(device.id()) {
            return Ok(false);
        }

        // TODO: Probe the device
        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Block
    }
}

impl BlockDriver for VirtioBlockDriver {
    fn probe_block(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn BlockDevice>>> {
        // Check if the device is a VirtIO block device
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a block device
        Ok(None)
    }

    fn device_info(&self) -> BlockDeviceInfo {
        BlockDeviceInfo::new("virtio-block", 512, 1024 * 1024 * 8) // 4GB
    }
}

/// IDE/ATA block driver
pub struct IdeBlockDriver;

impl Driver for IdeBlockDriver {
    fn name(&self) -> &str {
        "ide-block"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // IDE device class: 0x01
        id.class == 0x01
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("IDE block driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        if !self.supports(device.id()) {
            return Ok(false);
        }

        // TODO: Probe the device
        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Block
    }
}

impl BlockDriver for IdeBlockDriver {
    fn probe_block(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn BlockDevice>>> {
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a block device
        Ok(None)
    }

    fn device_info(&self) -> BlockDeviceInfo {
        BlockDeviceInfo::new("ide-block", 512, 1024 * 1024 * 4) // 2GB
    }
}

/// NVMe block driver
pub struct NvmeBlockDriver;

impl Driver for NvmeBlockDriver {
    fn name(&self) -> &str {
        "nvme-block"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // NVMe device class: 0x01, subclass: 0x08, interface: 0x02
        id.class == 0x01 && id.subclass == 0x08 && id.interface == 0x02
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("NVMe block driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        if !self.supports(device.id()) {
            return Ok(false);
        }

        // TODO: Probe the device
        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Block
    }
}

impl BlockDriver for NvmeBlockDriver {
    fn probe_block(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn BlockDevice>>> {
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a block device
        Ok(None)
    }

    fn device_info(&self) -> BlockDeviceInfo {
        BlockDeviceInfo::new("nvme-block", 512, 1024 * 1024 * 16) // 8GB
    }
}

/// Block device manager
pub struct BlockDeviceManager {
    /// Registered block drivers
    drivers: Vec<Arc<dyn BlockDriver>>,
    /// Found block devices
    devices: Vec<Arc<dyn BlockDevice>>,
}

impl BlockDeviceManager {
    /// Create a new block device manager
    pub const fn new() -> Self {
        Self {
            drivers: Vec::new(),
            devices: Vec::new(),
        }
    }

    /// Register a block driver
    pub fn register_driver(&mut self, driver: Arc<dyn BlockDriver>) {
        self.drivers.push(driver);
    }

    /// Probe all drivers
    pub fn probe_all(&mut self, device: Arc<dyn Device>) {
        for driver in &self.drivers {
            if let Ok(Some(block_dev)) = driver.probe_block(device.as_ref()) {
                self.devices.push(block_dev);
                log::debug!("Block device attached: {}", driver.name());
            }
        }
    }

    /// Get all block devices
    pub fn devices(&self) -> &Vec<Arc<dyn BlockDevice>> {
        &self.devices
    }

    /// Get a block device by name
    pub fn get_device(&self, name: &str) -> Option<Arc<dyn BlockDevice>> {
        self.devices.iter().find(|d| d.name() == name).cloned()
    }
}

/// Global block device manager
static mut BLOCK_MANAGER: BlockDeviceManager = BlockDeviceManager::new();

/// Initialize block drivers
pub fn init() {
    let manager = unsafe { &mut BLOCK_MANAGER };

    // Register block drivers
    manager.register_driver(Arc::new(VirtioBlockDriver));
    manager.register_driver(Arc::new(IdeBlockDriver));
    manager.register_driver(Arc::new(NvmeBlockDriver));

    log::debug!("Block drivers initialized");
}

/// Get the block device manager
pub fn manager() -> &'static mut BlockDeviceManager {
    unsafe { &mut BLOCK_MANAGER }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_device_info() {
        let info = BlockDeviceInfo::new("test", 512, 1024);
        assert_eq!(info.name, "test");
        assert_eq!(info.block_size, 512);
        assert_eq!(info.num_blocks, 1024);
        assert_eq!(info.total_size, 512 * 1024);
        assert!(!info.read_only);
        assert!(!info.removable);
    }

    #[test]
    fn test_virtio_block_driver() {
        let driver = VirtioBlockDriver;
        assert_eq!(driver.name(), "virtio-block");

        let id = DeviceId::new(0x1AF4, 0x1001, 0, 0);
        assert!(driver.supports(&id));

        let id2 = DeviceId::new(0x1234, 0x5678, 0, 0);
        assert!(!driver.supports(&id2));
    }
}