//! Device drivers subsystem for the Syro OS kernel
//!
//! This module provides a unified driver framework including:
//! - Driver manager
//! - Block device drivers
//! - Display/framebuffer drivers
//! - Input device drivers
//! - VirtIO drivers
//! - Device discovery and enumeration

pub mod block;
pub mod framebuffer;
pub mod input;
pub mod manager;
pub mod virtio;

use crate::fs::devfs::DeviceInfo;
use alloc::string::String;
use alloc::vec::Vec;

/// Driver error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverError {
    /// Device not found
    DeviceNotFound,
    /// Device not supported
    DeviceNotSupported,
    /// Driver already registered
    DriverAlreadyRegistered,
    /// Driver not found
    DriverNotFound,
    /// I/O error
    IoError,
    /// Invalid parameter
    InvalidParameter,
    /// Out of memory
    OutOfMemory,
    /// Device busy
    DeviceBusy,
    /// Device timeout
    DeviceTimeout,
    /// Device reset required
    DeviceResetRequired,
    /// Power management error
    PowerError,
    /// Interrupt error
    InterruptError,
    /// DMA error
    DmaError,
    /// PCI error
    PciError,
    /// USB error
    UsbError,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for DriverError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::DeviceNotFound => write!(f, "Device not found"),
            Self::DeviceNotSupported => write!(f, "Device not supported"),
            Self::DriverAlreadyRegistered => write!(f, "Driver already registered"),
            Self::DriverNotFound => write!(f, "Driver not found"),
            Self::IoError => write!(f, "I/O error"),
            Self::InvalidParameter => write!(f, "Invalid parameter"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::DeviceBusy => write!(f, "Device busy"),
            Self::DeviceTimeout => write!(f, "Device timeout"),
            Self::DeviceResetRequired => write!(f, "Device reset required"),
            Self::PowerError => write!(f, "Power management error"),
            Self::InterruptError => write!(f, "Interrupt error"),
            Self::DmaError => write!(f, "DMA error"),
            Self::PciError => write!(f, "PCI error"),
            Self::UsbError => write!(f, "USB error"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

/// Driver result type
pub type DriverResult<T> = core::result::Result<T, DriverError>;

/// Device type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
    /// Block device (storage)
    Block,
    /// Character device
    Char,
    /// Network device
    Network,
    /// Display device
    Display,
    /// Input device
    Input,
    /// Audio device
    Audio,
    /// USB device
    Usb,
    /// PCI device
    Pci,
    /// VirtIO device
    Virtio,
    /// Other device
    Other,
}

impl core::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Block => write!(f, "block"),
            Self::Char => write!(f, "char"),
            Self::Network => write!(f, "network"),
            Self::Display => write!(f, "display"),
            Self::Input => write!(f, "input"),
            Self::Audio => write!(f, "audio"),
            Self::Usb => write!(f, "usb"),
            Self::Pci => write!(f, "pci"),
            Self::Virtio => write!(f, "virtio"),
            Self::Other => write!(f, "other"),
        }
    }
}

/// Device state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    /// Device is inactive
    Inactive,
    /// Device is active
    Active,
    /// Device is suspended
    Suspended,
    /// Device is in error state
    Error,
    /// Device is being reset
    Resetting,
    /// Device is initializing
    Initializing,
    /// Device is shutting down
    ShuttingDown,
}

/// Device capability flags
#[derive(Debug, Clone, Copy)]
pub struct DeviceCapabilities {
    bits: u32,
}

impl DeviceCapabilities {
    /// Empty capabilities
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// DMA capable
    pub const DMA: Self = Self { bits: 1 << 0 };
    /// Interrupt capable
    pub const INTERRUPT: Self = Self { bits: 1 << 1 };
    /// Power management capable
    pub const POWER_MANAGEMENT: Self = Self { bits: 1 << 2 };
    /// Hotplug capable
    pub const HOTPLUG: Self = Self { bits: 1 << 3 };
    /// DMA 64-bit capable
    pub const DMA_64BIT: Self = Self { bits: 1 << 4 };
    /// MSI capable
    pub const MSI: Self = Self { bits: 1 << 5 };
    /// MSI-X capable
    pub const MSIX: Self = Self { bits: 1 << 6 };

    /// Check if a capability is present
    pub fn has(&self, cap: Self) -> bool {
        (self.bits & cap.bits) != 0
    }

    /// Add a capability
    pub fn add(&mut self, cap: Self) {
        self.bits |= cap.bits;
    }

    /// Remove a capability
    pub fn remove(&mut self, cap: Self) {
        self.bits &= !cap.bits;
    }
}

impl Default for DeviceCapabilities {
    fn default() -> Self {
        Self::empty()
    }
}

/// Device identification
#[derive(Debug, Clone)]
pub struct DeviceId {
    /// Device vendor ID
    pub vendor_id: u16,
    /// Device ID
    pub device_id: u16,
    /// Subsystem vendor ID
    pub subsystem_vendor: u16,
    /// Subsystem ID
    pub subsystem_id: u16,
    /// Device class
    pub class: u32,
    /// Device subclass
    pub subclass: u32,
    /// Device interface
    pub interface: u32,
    /// Device revision
    pub revision: u32,
}

impl DeviceId {
    /// Create a new device ID
    pub const fn new(
        vendor_id: u16,
        device_id: u16,
        subsystem_vendor: u16,
        subsystem_id: u16,
    ) -> Self {
        Self {
            vendor_id,
            device_id,
            subsystem_vendor,
            subsystem_id,
            class: 0,
            subclass: 0,
            interface: 0,
            revision: 0,
        }
    }

    /// Check if this ID matches another
    pub fn matches(&self, other: &Self) -> bool {
        (self.vendor_id == other.vendor_id || other.vendor_id == 0xFFFF)
            && (self.device_id == other.device_id || other.device_id == 0xFFFF)
            && (self.subsystem_vendor == other.subsystem_vendor || other.subsystem_vendor == 0xFFFF)
            && (self.subsystem_id == other.subsystem_id || other.subsystem_id == 0xFFFF)
    }
}

/// Device driver trait
pub trait Driver: Send + Sync {
    /// Get the driver name
    fn name(&self) -> &str;

    /// Get the driver version
    fn version(&self) -> &str;

    /// Check if this driver supports a device
    fn supports(&self, id: &DeviceId) -> bool;

    /// Initialize the driver
    fn init(&self) -> DriverResult<()>;

    /// Probe a device
    fn probe(&self, device: &dyn Device) -> DriverResult<bool>;

    /// Get device type
    fn device_type(&self) -> DeviceType;
}

/// Device trait
pub trait Device: Send + Sync {
    /// Get the device ID
    fn id(&self) -> &DeviceId;

    /// Get the device name
    fn name(&self) -> &str;

    /// Get the device type
    fn device_type(&self) -> DeviceType;

    /// Get the device state
    fn state(&self) -> DeviceState;

    /// Get device capabilities
    fn capabilities(&self) -> DeviceCapabilities;

    /// Read from the device
    fn read(&self, offset: u64, buffer: &mut [u8]) -> DriverResult<usize>;

    /// Write to the device
    fn write(&self, offset: u64, buffer: &[u8]) -> DriverResult<usize>;

    /// IO control
    fn ioctl(&self, cmd: u32, arg: usize) -> DriverResult<usize>;

    /// Reset the device
    fn reset(&self) -> DriverResult<()>;

    /// Suspend the device
    fn suspend(&self) -> DriverResult<()>;

    /// Resume the device
    fn resume(&self) -> DriverResult<()>;

    /// Get device info
    fn info(&self) -> DeviceInfo;
}

/// Initialize drivers subsystem
pub fn init() {
    // Initialize driver manager
    manager::init();

    // Initialize block drivers
    block::init();

    // Initialize framebuffer driver
    framebuffer::init();

    // Initialize input drivers
    input::init();

    // Initialize VirtIO drivers
    virtio::init();

    log::debug!("Drivers subsystem initialized");
}

/// Driver statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct DriverStats {
    /// Total drivers registered
    pub drivers_registered: u32,
    /// Total devices found
    pub devices_found: u32,
    /// Total devices attached
    pub devices_attached: u32,
    /// Total devices active
    pub devices_active: u32,
    /// Total I/O operations
    pub io_operations: u64,
    /// Total bytes read
    pub bytes_read: u64,
    /// Total bytes written
    pub bytes_written: u64,
    /// Total errors
    pub errors: u32,
}

/// Global driver statistics
static mut DRIVER_STATS: DriverStats = DriverStats {
    drivers_registered: 0,
    devices_found: 0,
    devices_attached: 0,
    devices_active: 0,
    io_operations: 0,
    bytes_read: 0,
    bytes_written: 0,
    errors: 0,
};

/// Get driver statistics
pub fn stats() -> DriverStats {
    unsafe { DRIVER_STATS }
}

/// Update driver statistics
pub fn update_stats<F>(f: F)
where
    F: FnOnce(&mut DriverStats),
{
    unsafe {
        f(&mut DRIVER_STATS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_capabilities() {
        let mut caps = DeviceCapabilities::empty();
        assert!(!caps.has(DeviceCapabilities::DMA));

        caps.add(DeviceCapabilities::DMA);
        assert!(caps.has(DeviceCapabilities::DMA));

        caps.remove(DeviceCapabilities::DMA);
        assert!(!caps.has(DeviceCapabilities::DMA));
    }

    #[test]
    fn test_device_id() {
        let id1 = DeviceId::new(0x8086, 0x1234, 0x8086, 0x5678);
        let id2 = DeviceId::new(0x8086, 0x1234, 0x8086, 0x5678);
        assert!(id1.matches(&id2));

        let id3 = DeviceId::new(0x8086, 0x1234, 0xFFFF, 0xFFFF);
        assert!(id1.matches(&id3));
    }
}