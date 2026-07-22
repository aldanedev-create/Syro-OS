//! Device driver manager
//!
//! This module provides management of device drivers and devices.

use crate::drivers::{Driver, Device, DeviceId, DeviceType, DriverResult, DriverError};
use crate::drivers::block::BlockDriver;
use crate::drivers::framebuffer::FramebufferDriver;
use crate::drivers::input::InputDriver;
use crate::drivers::virtio::VirtioDriver;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Driver registration information
#[derive(Debug, Clone)]
pub struct DriverEntry {
    /// Driver name
    pub name: String,
    /// Driver instance
    pub driver: Arc<dyn Driver>,
    /// Driver type
    pub driver_type: DriverType,
    /// Supported devices
    pub supported_devices: Vec<DeviceId>,
}

/// Driver type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverType {
    /// Block driver
    Block,
    /// Framebuffer driver
    Framebuffer,
    /// Input driver
    Input,
    /// VirtIO driver
    Virtio,
    /// Network driver
    Network,
    /// Audio driver
    Audio,
    /// USB driver
    Usb,
    /// PCI driver
    Pci,
    /// Other driver
    Other,
}

/// Device discovery interface
pub trait DeviceDiscovery: Send + Sync {
    /// Discover devices
    fn discover(&self) -> DriverResult<Vec<Arc<dyn Device>>>;
}

/// PCI device discovery
pub struct PciDiscovery;

impl DeviceDiscovery for PciDiscovery {
    fn discover(&self) -> DriverResult<Vec<Arc<dyn Device>>> {
        // TODO: Implement PCI device discovery
        Ok(Vec::new())
    }
}

/// USB device discovery
pub struct UsbDiscovery;

impl DeviceDiscovery for UsbDiscovery {
    fn discover(&self) -> DriverResult<Vec<Arc<dyn Device>>> {
        // TODO: Implement USB device discovery
        Ok(Vec::new())
    }
}

/// Driver manager
pub struct DriverManager {
    /// Registered drivers
    drivers: BTreeMap<String, DriverEntry>,
    /// Active devices
    devices: Vec<Arc<dyn Device>>,
    /// Device discovery mechanisms
    discovery: Vec<Arc<dyn DeviceDiscovery>>,
    /// Driver statistics
    stats: DriverManagerStats,
}

/// Driver manager statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct DriverManagerStats {
    /// Total drivers registered
    pub drivers_registered: u32,
    /// Total devices discovered
    pub devices_discovered: u32,
    /// Total devices attached
    pub devices_attached: u32,
    /// Total driver probes
    pub driver_probes: u32,
    /// Successful probes
    pub probes_successful: u32,
    /// Failed probes
    pub probes_failed: u32,
}

impl DriverManager {
    /// Create a new driver manager
    pub const fn new() -> Self {
        Self {
            drivers: BTreeMap::new(),
            devices: Vec::new(),
            discovery: Vec::new(),
            stats: DriverManagerStats {
                drivers_registered: 0,
                devices_discovered: 0,
                devices_attached: 0,
                driver_probes: 0,
                probes_successful: 0,
                probes_failed: 0,
            },
        }
    }

    /// Register a driver
    pub fn register_driver(&mut self, driver: Arc<dyn Driver>) -> DriverResult<()> {
        let name = driver.name();
        if self.drivers.contains_key(name) {
            return Err(DriverError::DriverAlreadyRegistered);
        }

        let driver_type = match driver.device_type() {
            DeviceType::Block => DriverType::Block,
            DeviceType::Display => DriverType::Framebuffer,
            DeviceType::Input => DriverType::Input,
            DeviceType::Virtio => DriverType::Virtio,
            _ => DriverType::Other,
        };

        let entry = DriverEntry {
            name: name.to_string(),
            driver,
            driver_type,
            supported_devices: Vec::new(),
        };

        self.drivers.insert(name.to_string(), entry);
        self.stats.drivers_registered += 1;

        log::debug!("Driver registered: {}", name);
        Ok(())
    }

    /// Unregister a driver
    pub fn unregister_driver(&mut self, name: &str) -> DriverResult<()> {
        if self.drivers.remove(name).is_some() {
            log::debug!("Driver unregistered: {}", name);
            Ok(())
        } else {
            Err(DriverError::DriverNotFound)
        }
    }

    /// Add a device discovery mechanism
    pub fn add_discovery(&mut self, discovery: Arc<dyn DeviceDiscovery>) {
        self.discovery.push(discovery);
    }

    /// Discover devices
    pub fn discover_devices(&mut self) -> DriverResult<()> {
        for discovery in &self.discovery {
            let devices = discovery.discover()?;
            for device in devices {
                self.devices.push(device);
                self.stats.devices_discovered += 1;
            }
        }

        log::debug!("Discovered {} devices", self.stats.devices_discovered);
        Ok(())
    }

    /// Probe all drivers for a device
    pub fn probe_device(&mut self, device: Arc<dyn Device>) -> DriverResult<bool> {
        self.stats.driver_probes += 1;

        for entry in self.drivers.values() {
            if entry.driver.probe(device.as_ref())? {
                // Device attached to this driver
                self.stats.devices_attached += 1;
                self.stats.probes_successful += 1;

                // If it's a block device, attach to block manager
                if entry.driver_type == DriverType::Block {
                    if let Some(block_driver) = entry.driver.as_ref() as Option<&dyn BlockDriver> {
                        // TODO: Add to block manager
                    }
                }

                // If it's a framebuffer, attach to framebuffer manager
                if entry.driver_type == DriverType::Framebuffer {
                    if let Some(fb_driver) = entry.driver.as_ref() as Option<&dyn FramebufferDriver> {
                        // TODO: Add to framebuffer manager
                    }
                }

                // If it's an input device, attach to input manager
                if entry.driver_type == DriverType::Input {
                    if let Some(input_driver) = entry.driver.as_ref() as Option<&dyn InputDriver> {
                        // TODO: Add to input manager
                    }
                }

                log::debug!("Device attached to driver: {}", entry.name);
                return Ok(true);
            }
        }

        self.stats.probes_failed += 1;
        Ok(false)
    }

    /// Probe all devices
    pub fn probe_all(&mut self) -> DriverResult<()> {
        let devices: Vec<_> = self.devices.clone();
        for device in devices {
            self.probe_device(device)?;
        }

        log::debug!("Probed all devices");
        Ok(())
    }

    /// Get a driver by name
    pub fn get_driver(&self, name: &str) -> Option<&DriverEntry> {
        self.drivers.get(name)
    }

    /// Get all drivers
    pub fn drivers(&self) -> &BTreeMap<String, DriverEntry> {
        &self.drivers
    }

    /// Get all devices
    pub fn devices(&self) -> &Vec<Arc<dyn Device>> {
        &self.devices
    }

    /// Get driver statistics
    pub fn stats(&self) -> &DriverManagerStats {
        &self.stats
    }
}

/// Global driver manager
lazy_static! {
    static ref DRIVER_MANAGER: Mutex<DriverManager> =
        Mutex::new(DriverManager::new());
}

/// Initialize driver manager
pub fn init() {
    let mut manager = DRIVER_MANAGER.lock();

    // Add device discovery mechanisms
    manager.add_discovery(Arc::new(PciDiscovery));
    manager.add_discovery(Arc::new(UsbDiscovery));

    log::debug!("Driver manager initialized");
}

/// Register a driver
pub fn register_driver(driver: Arc<dyn Driver>) -> DriverResult<()> {
    DRIVER_MANAGER.lock().register_driver(driver)
}

/// Unregister a driver
pub fn unregister_driver(name: &str) -> DriverResult<()> {
    DRIVER_MANAGER.lock().unregister_driver(name)
}

/// Discover devices
pub fn discover_devices() -> DriverResult<()> {
    DRIVER_MANAGER.lock().discover_devices()
}

/// Probe a device
pub fn probe_device(device: Arc<dyn Device>) -> DriverResult<bool> {
    DRIVER_MANAGER.lock().probe_device(device)
}

/// Probe all devices
pub fn probe_all() -> DriverResult<()> {
    DRIVER_MANAGER.lock().probe_all()
}

/// Get a driver by name
pub fn get_driver(name: &str) -> Option<DriverEntry> {
    DRIVER_MANAGER
        .lock()
        .get_driver(name)
        .cloned()
}

/// Get all drivers
pub fn drivers() -> Vec<DriverEntry> {
    DRIVER_MANAGER
        .lock()
        .drivers()
        .values()
        .cloned()
        .collect()
}

/// Get all devices
pub fn devices() -> Vec<Arc<dyn Device>> {
    DRIVER_MANAGER
        .lock()
        .devices()
        .clone()
}

/// Get driver statistics
pub fn stats() -> DriverManagerStats {
    *DRIVER_MANAGER.lock().stats()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::block::VirtioBlockDriver;

    #[test]
    fn test_driver_manager() {
        let mut manager = DriverManager::new();

        let driver = Arc::new(VirtioBlockDriver);
        assert!(manager.register_driver(driver).is_ok());

        assert_eq!(manager.stats().drivers_registered, 1);
        assert!(manager.get_driver("virtio-block").is_some());

        manager.unregister_driver("virtio-block").unwrap();
        assert!(manager.get_driver("virtio-block").is_none());
    }

    #[test]
    fn test_driver_entry() {
        let driver = Arc::new(VirtioBlockDriver);
        let entry = DriverEntry {
            name: "test".to_string(),
            driver,
            driver_type: DriverType::Block,
            supported_devices: Vec::new(),
        };

        assert_eq!(entry.name, "test");
        assert_eq!(entry.driver_type, DriverType::Block);
    }
}