//! Disk management for the installer

use alloc::string::String;
use alloc::vec::Vec;

/// Disk information
#[derive(Debug, Clone)]
pub struct DiskInfo {
    /// Device path (e.g., /dev/sda)
    pub device: String,
    /// Disk name
    pub name: String,
    /// Disk model
    pub model: String,
    /// Disk size in bytes
    pub size: u64,
    /// Sector size
    pub sector_size: u32,
    /// Is removable
    pub removable: bool,
    /// Is SSD
    pub ssd: bool,
    /// Partition table type
    pub partition_table: String,
}

/// Disk manager
pub struct DiskManager;

impl DiskManager {
    /// Get all disks
    pub fn get_disks() -> Vec<DiskInfo> {
        // TODO: Actually detect disks from the system
        // For now, return simulated disks

        vec![
            DiskInfo {
                device: "/dev/sda".to_string(),
                name: "sda".to_string(),
                model: "Samsung SSD 970 EVO".to_string(),
                size: 512 * 1024 * 1024 * 1024, // 512 GB
                sector_size: 512,
                removable: false,
                ssd: true,
                partition_table: "GPT".to_string(),
            },
            DiskInfo {
                device: "/dev/sdb".to_string(),
                name: "sdb".to_string(),
                model: "Seagate HDD 1TB".to_string(),
                size: 1024 * 1024 * 1024 * 1024, // 1 TB
                sector_size: 512,
                removable: false,
                ssd: false,
                partition_table: "MBR".to_string(),
            },
            DiskInfo {
                device: "/dev/sdc".to_string(),
                name: "sdc".to_string(),
                model: "USB Flash Drive".to_string(),
                size: 32 * 1024 * 1024 * 1024, // 32 GB
                sector_size: 512,
                removable: true,
                ssd: false,
                partition_table: "MBR".to_string(),
            },
        ]
    }

    /// Get disk by device path
    pub fn get_disk(device: &str) -> Option<DiskInfo> {
        Self::get_disks().into_iter().find(|d| d.device == device)
    }

    /// Check if disk exists
    pub fn disk_exists(device: &str) -> bool {
        Self::get_disk(device).is_some()
    }

    /// Get disk size in human-readable format
    pub fn format_size(size: u64) -> String {
        const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
        let mut s = size as f64;
        let mut unit = 0;

        while s >= 1024.0 && unit < UNITS.len() - 1 {
            s /= 1024.0;
            unit += 1;
        }

        format!("{:.1} {}", s, UNITS[unit])
    }

    /// Check if disk has enough free space
    pub fn has_free_space(device: &str, required: u64) -> bool {
        if let Some(disk) = Self::get_disk(device) {
            disk.size >= required
        } else {
            false
        }
    }
}