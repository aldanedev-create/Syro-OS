//! Syro OS Storage Service
//!
//! This service manages storage devices and filesystems including:
//! - Device discovery and enumeration
//! - Partition management
//! - Filesystem mounting and unmounting
//! - Disk usage monitoring
//! - Filesystem checking and repair

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

/// Storage device type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
    /// Hard disk drive
    Hdd,
    /// Solid state drive
    Ssd,
    /// USB drive
    Usb,
    /// NVMe drive
    Nvme,
    /// Virtual device
    Virtual,
    /// Unknown
    Unknown,
}

impl DeviceType {
    /// Get the device type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Hdd => "hdd",
            Self::Ssd => "ssd",
            Self::Usb => "usb",
            Self::Nvme => "nvme",
            Self::Virtual => "virtual",
            Self::Unknown => "unknown",
        }
    }
}

/// Storage device
#[derive(Debug, Clone)]
pub struct StorageDevice {
    /// Device path
    pub path: String,
    /// Device name
    pub name: String,
    /// Device type
    pub device_type: DeviceType,
    /// Size in bytes
    pub size: u64,
    /// Block size
    pub block_size: u32,
    /// Partition table type
    pub partition_table: Option<String>,
    /// Removable flag
    pub removable: bool,
    /// Read-only flag
    pub read_only: bool,
    /// Mounted flag
    pub mounted: bool,
    /// Mount point (if mounted)
    pub mount_point: Option<String>,
    /// Filesystem type (if mounted)
    pub fs_type: Option<String>,
}

/// Partition information
#[derive(Debug, Clone)]
pub struct PartitionInfo {
    /// Partition path
    pub path: String,
    /// Partition number
    pub number: u32,
    /// Start offset
    pub start: u64,
    /// Size in bytes
    pub size: u64,
    /// Partition type
    pub partition_type: String,
    /// Filesystem type
    pub fs_type: Option<String>,
    /// Mounted flag
    pub mounted: bool,
    /// Mount point (if mounted)
    pub mount_point: Option<String>,
}

/// Mount point information
#[derive(Debug, Clone)]
pub struct MountInfo {
    /// Device path
    pub device: String,
    /// Mount point path
    pub mount_point: String,
    /// Filesystem type
    pub fs_type: String,
    /// Mount options
    pub options: String,
    /// Total size in bytes
    pub total: u64,
    /// Used size in bytes
    pub used: u64,
    /// Free size in bytes
    pub free: u64,
}

/// Disk usage information
#[derive(Debug, Clone)]
pub struct DiskUsage {
    /// Total size in bytes
    pub total: u64,
    /// Used size in bytes
    pub used: u64,
    /// Free size in bytes
    pub free: u64,
    /// Used percentage
    pub used_percent: u32,
}

/// Storage service configuration
#[derive(Debug, Clone)]
pub struct StorageConfig {
    /// Auto-mount devices
    pub auto_mount: bool,
    /// Mount directory
    pub mount_dir: String,
    /// Scan interval in seconds
    pub scan_interval: u64,
    /// Mount timeout in milliseconds
    pub mount_timeout: u64,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            auto_mount: true,
            mount_dir: "/mnt".to_string(),
            scan_interval: 30,
            mount_timeout: 5000,
        }
    }
}

/// Storage service implementation
pub struct StorageService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Storage configuration
    storage_config: StorageConfig,
    /// Devices
    devices: syro_service_common::service::Mutex<BTreeMap<String, StorageDevice>>,
    /// Mount points
    mounts: syro_service_common::service::Mutex<BTreeMap<String, MountInfo>>,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
    /// Device scan counter
    scan_counter: AtomicU64,
}

impl StorageService {
    /// Create a new storage service
    pub fn new() -> Self {
        let config = ServiceConfig::new("storage")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Storage Service")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(10000)
            .shutdown_timeout(5000);

        Self {
            id: "storage".to_string(),
            name: "Storage Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            storage_config: StorageConfig::default(),
            devices: syro_service_common::service::Mutex::new(BTreeMap::new()),
            mounts: syro_service_common::service::Mutex::new(BTreeMap::new()),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
            scan_counter: AtomicU64::new(0),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/storage.toml
        self.storage_config = StorageConfig::default();
        Ok(())
    }

    /// Scan for storage devices
    pub fn scan_devices(&self) -> ServiceResult<Vec<StorageDevice>> {
        let mut devices = Vec::new();

        // TODO: Actually scan for devices using the kernel device subsystem
        // For now, we simulate device detection

        // Check /dev/sd* (SCSI/SATA)
        // Check /dev/nvme* (NVMe)
        // Check /dev/mmcblk* (MMC/SD)

        // Simulate finding some devices
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        let count = self.scan_counter.fetch_add(1, Ordering::SeqCst) % 3 + 1;

        for i in 0..count {
            let device = StorageDevice {
                path: format!("/dev/sd{}", (97 + i as u8) as char),
                name: format!("Disk {}", i + 1),
                device_type: match i % 3 {
                    0 => DeviceType::Hdd,
                    1 => DeviceType::Ssd,
                    _ => DeviceType::Usb,
                },
                size: 1024 * 1024 * 1024 * (i + 1) as u64 * 8, // 8GB, 16GB, 24GB
                block_size: 512,
                partition_table: Some("GPT".to_string()),
                removable: i == 2,
                read_only: false,
                mounted: false,
                mount_point: None,
                fs_type: None,
            };
            devices.push(device);
        }

        // Update device list
        let mut device_map = self.devices.lock();
        device_map.clear();
        for dev in &devices {
            device_map.insert(dev.path.clone(), dev.clone());
        }

        log::info!("Scanned {} storage devices", devices.len());
        Ok(devices)
    }

    /// Get a device by path
    pub fn get_device(&self, path: &str) -> Option<StorageDevice> {
        self.devices.lock().get(path).cloned()
    }

    /// Get all devices
    pub fn get_devices(&self) -> Vec<StorageDevice> {
        self.devices.lock().values().cloned().collect()
    }

    /// Get device partitions
    pub fn get_partitions(&self, device_path: &str) -> ServiceResult<Vec<PartitionInfo>> {
        // TODO: Actually read partition table
        // For now, simulate partitions
        let mut partitions = Vec::new();

        for i in 1..=3 {
            partitions.push(PartitionInfo {
                path: format!("{}p{}", device_path, i),
                number: i,
                start: i as u64 * 1024 * 1024 * 1024,
                size: 1024 * 1024 * 1024 * 2,
                partition_type: "Linux".to_string(),
                fs_type: Some("ext4".to_string()),
                mounted: false,
                mount_point: None,
            });
        }

        Ok(partitions)
    }

    /// Mount a device
    pub fn mount(&self, device_path: &str, mount_point: &str, fs_type: &str) -> ServiceResult<()> {
        // Check if device exists
        let mut devices = self.devices.lock();
        let device = devices.get_mut(device_path)
            .ok_or(ServiceError::NotFound)?;

        // Check if already mounted
        if device.mounted {
            return Err(ServiceError::AlreadyRunning);
        }

        // TODO: Actually mount the filesystem
        // This would use the kernel's mount syscall

        // Create mount point directory
        // TODO: Use VFS to create directory

        device.mounted = true;
        device.mount_point = Some(mount_point.to_string());
        device.fs_type = Some(fs_type.to_string());

        // Add to mounts
        let mut mounts = self.mounts.lock();
        mounts.insert(mount_point.to_string(), MountInfo {
            device: device_path.to_string(),
            mount_point: mount_point.to_string(),
            fs_type: fs_type.to_string(),
            options: "defaults".to_string(),
            total: device.size,
            used: device.size / 2,
            free: device.size / 2,
        });

        log::info!("Mounted {} at {} ({})", device_path, mount_point, fs_type);
        Ok(())
    }

    /// Unmount a device
    pub fn unmount(&self, mount_point: &str) -> ServiceResult<()> {
        let mut mounts = self.mounts.lock();
        let mount = mounts.remove(mount_point)
            .ok_or(ServiceError::NotFound)?;

        // Update device
        let mut devices = self.devices.lock();
        if let Some(device) = devices.get_mut(&mount.device) {
            device.mounted = false;
            device.mount_point = None;
            device.fs_type = None;
        }

        log::info!("Unmounted {} from {}", mount.device, mount_point);
        Ok(())
    }

    /// Get mount points
    pub fn get_mounts(&self) -> Vec<MountInfo> {
        self.mounts.lock().values().cloned().collect()
    }

    /// Get disk usage for a path
    pub fn get_disk_usage(&self, path: &str) -> ServiceResult<DiskUsage> {
        // Check if path is a mount point
        let mounts = self.mounts.lock();
        if let Some(mount) = mounts.get(path) {
            return Ok(DiskUsage {
                total: mount.total,
                used: mount.used,
                free: mount.free,
                used_percent: ((mount.used as f64 / mount.total as f64) * 100.0) as u32,
            });
        }

        // Check if path is a device
        let devices = self.devices.lock();
        if let Some(device) = devices.get(path) {
            return Ok(DiskUsage {
                total: device.size,
                used: device.size / 2,
                free: device.size / 2,
                used_percent: 50,
            });
        }

        Err(ServiceError::NotFound)
    }

    /// Check filesystem
    pub fn check_filesystem(&self, device_path: &str) -> ServiceResult<()> {
        // TODO: Actually check filesystem
        log::info!("Checking filesystem on {}", device_path);
        Ok(())
    }

    /// Repair filesystem
    pub fn repair_filesystem(&self, device_path: &str) -> ServiceResult<()> {
        // TODO: Actually repair filesystem
        log::info!("Repairing filesystem on {}", device_path);
        Ok(())
    }

    /// Run the storage service main loop
    pub fn run(&self) {
        log::info!("Storage service running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Scan for devices
            if let Err(e) = self.scan_devices() {
                log::error!("Device scan failed: {:?}", e);
            }

            // Check for auto-mount
            if self.storage_config.auto_mount {
                // TODO: Auto-mount newly detected devices
            }

            syro_std::thread::sleep(self.storage_config.scan_interval * 1000);
        }

        log::info!("Storage service stopping");
    }
}

impl Service for StorageService {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn service_type(&self) -> ServiceType {
        ServiceType::System
    }

    fn status(&self) -> ServiceStatus {
        *self.status.lock()
    }

    fn start(&self) -> ServiceResult<()> {
        if self.status().is_running() {
            return Err(ServiceError::AlreadyRunning);
        }

        log::info!("Starting storage service...");

        *self.status.lock() = ServiceStatus::Starting;

        // Initial device scan
        if let Err(e) = self.scan_devices() {
            log::error!("Initial device scan failed: {:?}", e);
        }

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping storage service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        // Unmount all devices
        let mounts = self.mounts.lock();
        let mount_points: Vec<String> = mounts.keys().cloned().collect();
        drop(mounts);

        for mp in mount_points {
            let _ = self.unmount(&mp);
        }

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: StorageHealthCheck = StorageHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Storage health check
struct StorageHealthCheck;

impl HealthCheck for StorageHealthCheck {
    fn name(&self) -> &str {
        "storage_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("storage") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Storage service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Storage service is not running")
    }
}

/// Global storage service instance
static STORAGE_SERVICE: StorageService = StorageService::new();

/// Initialize the storage service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(STORAGE_SERVICE))
}

/// Scan devices
pub fn scan_devices() -> ServiceResult<Vec<StorageDevice>> {
    STORAGE_SERVICE.scan_devices()
}

/// Get a device
pub fn get_device(path: &str) -> Option<StorageDevice> {
    STORAGE_SERVICE.get_device(path)
}

/// Get all devices
pub fn get_devices() -> Vec<StorageDevice> {
    STORAGE_SERVICE.get_devices()
}

/// Mount a device
pub fn mount(device_path: &str, mount_point: &str, fs_type: &str) -> ServiceResult<()> {
    STORAGE_SERVICE.mount(device_path, mount_point, fs_type)
}

/// Unmount a device
pub fn unmount(mount_point: &str) -> ServiceResult<()> {
    STORAGE_SERVICE.unmount(mount_point)
}

/// Get mount points
pub fn get_mounts() -> Vec<MountInfo> {
    STORAGE_SERVICE.get_mounts()
}

/// Get disk usage
pub fn get_disk_usage(path: &str) -> ServiceResult<DiskUsage> {
    STORAGE_SERVICE.get_disk_usage(path)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Storage Service v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize storage service: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("storage") {
        log::error!("Failed to start storage service: {:?}", e);
        return 1;
    }

    log::info!("Storage service started successfully");
    0
}

/// Panic handler
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Panic at {}:{}:{}", 
            location.file(), 
            location.line(), 
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}

/// Entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}