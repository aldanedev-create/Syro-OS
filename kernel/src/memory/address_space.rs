//! Address space management for process isolation
//!
//! This module provides functionality for creating and managing
//! separate address spaces for processes.

use crate::memory::paging::{PageTable, PageTableFlags, PageMapper};
use crate::memory::page_allocator::PageAllocator;
use crate::memory::frame_allocator::FrameAllocator;
use crate::memory::MemoryResult;
use core::ptr::NonNull;
use spin::Mutex;
use lazy_static::lazy_static;
use x86_64::structures::paging::{PhysFrame, Size4KiB};
use x86_64::VirtAddr;

/// Address space identifier
pub type AddressSpaceId = usize;

/// Address space structure
pub struct AddressSpace {
    /// Unique identifier
    pub id: AddressSpaceId,
    /// Page table root physical address
    pub root: PhysFrame,
    /// Page mapper
    pub mapper: PageMapper,
    /// Allocated pages
    pub allocated_pages: usize,
    /// Memory statistics
    pub stats: AddressSpaceStats,
}

impl AddressSpace {
    /// Create a new address space
    pub fn new(id: AddressSpaceId) -> MemoryResult<Self> {
        // Allocate a page for the root page table
        let root_frame = FrameAllocator::allocate_frame()
            .ok_or(MemoryError::OutOfMemory)?;

        // Zero the page table
        unsafe {
            let ptr = root_frame.start_address().as_mut_ptr();
            core::ptr::write_bytes(ptr, 0, 4096);
        }

        // Create the page mapper
        let mapper = PageMapper::new(root_frame);

        Ok(Self {
            id,
            root: root_frame,
            mapper,
            allocated_pages: 0,
            stats: AddressSpaceStats::default(),
        })
    }

    /// Map a virtual address to a physical frame
    pub fn map_page(
        &mut self,
        virt_addr: VirtAddr,
        phys_frame: PhysFrame,
        flags: PageTableFlags,
    ) -> MemoryResult<()> {
        // Allocate page table pages if needed
        // This is handled by the mapper
        self.mapper.map_page(virt_addr, phys_frame, flags)?;
        self.allocated_pages += 1;
        self.stats.mapped_pages += 1;
        self.stats.used_memory += 4096;

        Ok(())
    }

    /// Unmap a virtual address
    pub fn unmap_page(&mut self, virt_addr: VirtAddr) -> MemoryResult<()> {
        self.mapper.unmap_page(virt_addr)?;
        self.allocated_pages = self.allocated_pages.saturating_sub(1);
        self.stats.mapped_pages = self.stats.mapped_pages.saturating_sub(1);
        self.stats.used_memory = self.stats.used_memory.saturating_sub(4096);

        Ok(())
    }

    /// Map a range of pages
    pub fn map_range(
        &mut self,
        start_virt: VirtAddr,
        start_phys: PhysFrame,
        count: usize,
        flags: PageTableFlags,
    ) -> MemoryResult<()> {
        for i in 0..count {
            let virt = start_virt + (i * 4096) as u64;
            let phys = start_phys + i;
            self.map_page(virt, phys, flags)?;
        }

        Ok(())
    }

    /// Translate a virtual address to a physical address
    pub fn translate(&self, virt_addr: VirtAddr) -> Option<PhysFrame> {
        self.mapper.translate(virt_addr)
    }

    /// Get the page table root
    pub fn root(&self) -> PhysFrame {
        self.root
    }

    /// Get memory statistics
    pub fn stats(&self) -> &AddressSpaceStats {
        &self.stats
    }

    /// Check if an address is mapped
    pub fn is_mapped(&self, virt_addr: VirtAddr) -> bool {
        self.mapper.is_mapped(virt_addr)
    }
}

impl Drop for AddressSpace {
    fn drop(&mut self) {
        // Free all pages in this address space
        // TODO: Walk page tables and free all pages

        // Free the root page table
        FrameAllocator::deallocate_frame(self.root);
    }
}

/// Address space statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct AddressSpaceStats {
    /// Number of mapped pages
    pub mapped_pages: usize,
    /// Total memory used in bytes
    pub used_memory: usize,
    /// Number of page faults
    pub page_faults: usize,
    /// Number of TLB flushes
    pub tlb_flushes: usize,
}

/// Address space manager
pub struct AddressSpaceManager {
    /// Current address space
    current: Option<AddressSpaceId>,
    /// All address spaces
    spaces: Vec<AddressSpace>,
    /// Next available ID
    next_id: AddressSpaceId,
}

impl AddressSpaceManager {
    /// Create a new address space manager
    pub const fn new() -> Self {
        Self {
            current: None,
            spaces: Vec::new(),
            next_id: 0,
        }
    }

    /// Create a new address space
    pub fn create_address_space(&mut self) -> MemoryResult<AddressSpaceId> {
        let id = self.next_id;
        self.next_id += 1;

        let space = AddressSpace::new(id)?;
        self.spaces.push(space);

        Ok(id)
    }

    /// Switch to an address space
    pub fn switch_to(&mut self, id: AddressSpaceId) -> MemoryResult<()> {
        let space = self
            .spaces
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(MemoryError::InvalidAddress)?;

        unsafe {
            // Load the new page table
            x86_64::registers::control::Cr3::write(space.root());
        }

        self.current = Some(id);
        Ok(())
    }

    /// Get the current address space
    pub fn current(&self) -> Option<AddressSpaceId> {
        self.current
    }

    /// Get an address space by ID
    pub fn get_address_space(&self, id: AddressSpaceId) -> Option<&AddressSpace> {
        self.spaces.iter().find(|s| s.id == id)
    }

    /// Get a mutable address space by ID
    pub fn get_address_space_mut(&mut self, id: AddressSpaceId) -> Option<&mut AddressSpace> {
        self.spaces.iter_mut().find(|s| s.id == id)
    }

    /// Remove an address space
    pub fn remove_address_space(&mut self, id: AddressSpaceId) -> Option<AddressSpace> {
        let index = self.spaces.iter().position(|s| s.id == id)?;

        if self.current == Some(id) {
            self.current = None;
        }

        Some(self.spaces.remove(index))
    }

    /// Get the number of address spaces
    pub fn count(&self) -> usize {
        self.spaces.len()
    }

    /// Iterate over all address spaces
    pub fn iter(&self) -> core::slice::Iter<'_, AddressSpace> {
        self.spaces.iter()
    }
}

/// Global address space manager
lazy_static! {
    static ref ADDRESS_SPACE_MANAGER: Mutex<AddressSpaceManager> =
        Mutex::new(AddressSpaceManager::new());
}

/// Initialize address space management
pub fn init() {
    // Create the kernel address space
    let mut manager = ADDRESS_SPACE_MANAGER.lock();
    let kernel_id = manager.create_address_space()
        .expect("Failed to create kernel address space");
    manager.switch_to(kernel_id)
        .expect("Failed to switch to kernel address space");

    log::debug!("Address space management initialized");
}

/// Create a new address space
pub fn create_address_space() -> MemoryResult<AddressSpaceId> {
    ADDRESS_SPACE_MANAGER
        .lock()
        .create_address_space()
}

/// Switch to an address space
pub fn switch_to_address_space(id: AddressSpaceId) -> MemoryResult<()> {
    ADDRESS_SPACE_MANAGER
        .lock()
        .switch_to(id)
}

/// Get the current address space ID
pub fn current_address_space() -> Option<AddressSpaceId> {
    ADDRESS_SPACE_MANAGER
        .lock()
        .current()
}

/// Get an address space
pub fn get_address_space(id: AddressSpaceId) -> Option<AddressSpace> {
    ADDRESS_SPACE_MANAGER
        .lock()
        .get_address_space(id)
        .map(|s| AddressSpace {
            id: s.id,
            root: s.root,
            mapper: PageMapper::new(s.root),
            allocated_pages: s.allocated_pages,
            stats: s.stats,
        })
}

/// Remove an address space
pub fn remove_address_space(id: AddressSpaceId) -> Option<AddressSpace> {
    ADDRESS_SPACE_MANAGER
        .lock()
        .remove_address_space(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_address_space_manager() {
        let mut manager = AddressSpaceManager::new();
        let id1 = manager.create_address_space().unwrap();
        let id2 = manager.create_address_space().unwrap();

        assert_eq!(manager.count(), 2);
        assert!(manager.get_address_space(id1).is_some());
        assert!(manager.get_address_space(id2).is_some());
    }
}