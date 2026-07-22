//! Boot services termination for UEFI
//!
//! This module handles the transition from boot services to runtime services.

use uefi::prelude::*;
use uefi::table::boot::{BootServices, MemoryType};
use uefi::table::runtime::RuntimeServices;
use uefi::table::{Boot, Runtime, SystemTable};
use uefi::Status;

use core::ptr;
use core::mem;

/// Boot services state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootServicesState {
    /// Boot services are still active
    Active,
    /// Boot services have been terminated
    Terminated,
    /// Boot services are in the process of terminating
    Terminating,
}

/// Boot services termination context
pub struct ExitBootContext {
    /// Boot services state
    pub state: BootServicesState,
    /// Memory map key
    pub memory_map_key: usize,
    /// Memory map descriptor size
    pub descriptor_size: usize,
    /// Number of memory map entries
    pub map_entries: usize,
}

impl ExitBootContext {
    /// Create a new exit boot context
    pub const fn new() -> Self {
        Self {
            state: BootServicesState::Active,
            memory_map_key: 0,
            descriptor_size: 0,
            map_entries: 0,
        }
    }

    /// Check if boot services are active
    pub fn is_active(&self) -> bool {
        self.state == BootServicesState::Active
    }

    /// Check if boot services are terminated
    pub fn is_terminated(&self) -> bool {
        self.state == BootServicesState::Terminated
    }
}

/// Exit boot services and transition to runtime
pub fn exit_boot_services(
    boot_services: &BootServices,
    runtime_services: &RuntimeServices,
    image_handle: Handle,
) -> Result<SystemTable<Runtime>, Status> {
    log::info!("Exiting boot services...");

    // Get the current memory map
    let mut map_buffer = [0u8; 8192];
    let (map, map_key) = boot_services
        .memory_map(&mut map_buffer)
        .map_err(|_| Status::BUFFER_TOO_SMALL)?;

    // Store the memory map key for later verification
    let memory_map_key = map_key;

    // Prepare for exit boot services
    log::debug!("Memory map key: {}", memory_map_key);
    log::debug!("Memory map entries: {}", map.entries());
    log::debug!("Descriptor size: {} bytes", map.descriptor_size());

    // Shutdown UEFI services
    // Close any open protocols we may have
    log::debug!("Closing open protocols...");
    close_open_protocols(boot_services);

    // Stop the boot services timer
    log::debug!("Stopping boot services timer...");
    stop_boot_timer(boot_services);

    // Disable interrupts
    log::debug!("Disabling interrupts...");
    disable_interrupts();

    // Exit boot services
    let status = boot_services.exit_boot_services(image_handle, map_key);

    if status.is_err() {
        log::error!("Failed to exit boot services: {:?}", status);
        return Err(status);
    }

    log::info!("Boot services terminated successfully");

    // Create the runtime system table
    let runtime_table = SystemTable {
        header: boot_services.header(),
        boot_services: unsafe { &*(ptr::null()) }, // Boot services are no longer valid
        runtime_services,
        configuration_table: boot_services.configuration_table(),
    };

    Ok(runtime_table)
}

/// Close all open protocols
fn close_open_protocols(boot_services: &BootServices) {
    // Find all handles
    let handles = boot_services
        .find_handles::<()>()
        .unwrap_or_default();

    log::debug!("Found {} handles", handles.len());

    // Close protocols on each handle
    for handle in handles {
        // This is a simplified version - in practice, we'd need to
        // close specific protocols that we opened
        let _ = boot_services.close_protocol_exclusive::<()>(handle);
    }
}

/// Stop the boot services timer
fn stop_boot_timer(boot_services: &BootServices) {
    // The timer is stopped as part of exit_boot_services
    // This is just a placeholder for any cleanup needed
}

/// Disable interrupts
fn disable_interrupts() {
    // Disable interrupts on x86_64
    unsafe {
        core::arch::x86_64::cli();
    }
}

/// Get the current memory map before exiting boot services
pub fn get_memory_map(
    boot_services: &BootServices,
) -> Result<MemoryMapInfo, Status> {
    let mut buffer = [0u8; 8192];
    let (map, map_key) = boot_services
        .memory_map(&mut buffer)
        .map_err(|_| Status::BUFFER_TOO_SMALL)?;

    // Create a copy of the memory map for the kernel
    let entries = map.entries();
    let descriptor_size = map.descriptor_size();
    let map_size = entries * descriptor_size;

    // Allocate memory for the kernel's memory map
    let map_address = boot_services
        .allocate_pages(
            uefi::table::boot::AllocateType::AnyPages,
            MemoryType::LOADER_DATA,
            (map_size + 0x1000 - 1) / 0x1000,
        )
        .map_err(|_| Status::OUT_OF_RESOURCES)?;

    // Copy the memory map
    let src_ptr = map.as_ptr();
    let dst_ptr = map_address as *mut u8;

    unsafe {
        ptr::copy_nonoverlapping(src_ptr, dst_ptr, map_size);
    }

    Ok(MemoryMapInfo {
        address: map_address,
        size: map_size,
        entries,
        descriptor_size,
        map_key,
    })
}

/// Memory map information for the kernel
#[derive(Debug, Clone)]
pub struct MemoryMapInfo {
    /// Physical address of the memory map
    pub address: usize,
    /// Total size of the memory map
    pub size: usize,
    /// Number of entries
    pub entries: usize,
    /// Descriptor size
    pub descriptor_size: usize,
    /// Memory map key
    pub map_key: usize,
}

impl MemoryMapInfo {
    /// Create a new memory map info
    pub const fn new(
        address: usize,
        size: usize,
        entries: usize,
        descriptor_size: usize,
        map_key: usize,
    ) -> Self {
        Self {
            address,
            size,
            entries,
            descriptor_size,
            map_key,
        }
    }

    /// Get the memory map as a slice
    pub fn as_slice(&self) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(
                self.address as *const u8,
                self.size,
            )
        }
    }

    /// Get the memory map as a mutable slice
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe {
            core::slice::from_raw_parts_mut(
                self.address as *mut u8,
                self.size,
            )
        }
    }
}

/// Boot services termination status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitBootStatus {
    /// Successfully exited boot services
    Success,
    /// Failed to exit boot services
    Failed,
    /// Memory map changed during exit
    MemoryMapChanged,
    /// Inconsistent memory map
    InconsistentMap,
}

/// Exit boot services with verification
pub fn exit_boot_services_with_verification(
    boot_services: &BootServices,
    runtime_services: &RuntimeServices,
    image_handle: Handle,
    expected_map_key: usize,
) -> Result<SystemTable<Runtime>, ExitBootStatus> {
    // Get current memory map to verify it hasn't changed
    let mut buffer = [0u8; 8192];
    let (map, map_key) = boot_services
        .memory_map(&mut buffer)
        .map_err(|_| ExitBootStatus::InconsistentMap)?;

    // Verify the memory map hasn't changed
    if map_key != expected_map_key {
        log::error!("Memory map changed during exit!");
        return Err(ExitBootStatus::MemoryMapChanged);
    }

    // Attempt to exit boot services
    let status = exit_boot_services(boot_services, runtime_services, image_handle);

    match status {
        Ok(table) => {
            log::info!("Successfully transitioned to runtime services");
            Ok(table)
        }
        Err(_) => {
            log::error!("Failed to exit boot services");
            Err(ExitBootStatus::Failed)
        }
    }
}

/// Boot services exit function type
pub type ExitBootServicesFn = unsafe extern "efiapi" fn(
    image_handle: Handle,
    map_key: usize,
) -> Status;

/// Boot services exit event
pub struct ExitBootEvent {
    /// Event handle
    pub event: uefi::Event,
    /// Event notification function
    pub notify_fn: uefi::EventNotify,
}

impl ExitBootEvent {
    /// Create a new exit boot event
    pub fn new(
        boot_services: &BootServices,
        notify_fn: uefi::EventNotify,
    ) -> Result<Self, Status> {
        let event = boot_services
            .create_event(
                uefi::table::boot::EventType::EVT_SIGNAL_EXIT_BOOT_SERVICES,
                uefi::table::boot::EventNotify::new(notify_fn),
            )
            .map_err(|_| Status::OUT_OF_RESOURCES)?;

        Ok(Self { event, notify_fn })
    }

    /// Signal the event
    pub fn signal(&self) -> Result<(), Status> {
        self.event.signal()
    }

    /// Wait for the event
    pub fn wait(&self) -> Result<(), Status> {
        self.event.wait()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exit_boot_context() {
        let context = ExitBootContext::new();
        assert!(context.is_active());
        assert!(!context.is_terminated());
    }

    #[test]
    fn test_memory_map_info() {
        let info = MemoryMapInfo::new(0x1000, 1024, 10, 40, 12345);
        assert_eq!(info.address, 0x1000);
        assert_eq!(info.size, 1024);
        assert_eq!(info.entries, 10);
        assert_eq!(info.descriptor_size, 40);
        assert_eq!(info.map_key, 12345);
    }
}