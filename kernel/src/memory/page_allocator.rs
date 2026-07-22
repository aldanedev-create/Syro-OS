//! Virtual page allocator
//!
//! This module manages virtual memory pages for the kernel and processes.

use crate::memory::frame_allocator;
use crate::memory::paging;
use crate::memory::MemoryResult;
use x86_64::structures::paging::{Page, PageTableFlags, PhysFrame, Size4KiB};
use x86_64::VirtAddr;
use spin::Mutex;
use lazy_static::lazy_static;

/// Page allocator
pub struct PageAllocator {
    /// Next address to allocate from
    next_address: u64,
    /// End of the address space
    end_address: u64,
    /// Whether the allocator is initialized
    initialized: bool,
}

impl PageAllocator {
    /// Create a new page allocator
    pub const fn new() -> Self {
        Self {
            next_address: 0,
            end_address: 0,
            initialized: false,
        }
    }

    /// Initialize the page allocator
    pub fn init(&mut self) {
        // Start allocating from a high address (kernel space)
        // 0x_ffff_8000_0000_0000 (kernel base in x86_64)
        self.next_address = 0x_ffff_8000_0000_0000;
        self.end_address = 0x_ffff_ffff_ffff_ffff;
        self.initialized = true;

        log::debug!("Page allocator initialized");
    }

    /// Allocate a virtual page
    pub fn allocate_page(&mut self) -> MemoryResult<Page<Size4KiB>> {
        if !self.initialized {
            return Err(crate::memory::MemoryError::OutOfMemory);
        }

        // Allocate a physical frame
        let frame = frame_allocator::allocate_frame()
            .ok_or(crate::memory::MemoryError::OutOfMemory)?;

        // Get the next virtual address
        let addr = VirtAddr::new(self.next_address);

        // Map the frame to the virtual address
        paging::map_frame(
            addr,
            frame,
            PageTableFlags::PRESENT | PageTableFlags::WRITABLE,
        ).map_err(|_| crate::memory::MemoryError::OutOfMemory)?;

        // Update next address
        self.next_address += 4096;

        Ok(Page::<Size4KiB>::from_start_address(addr)
            .map_err(|_| crate::memory::MemoryError::InvalidAddress)?)
    }

    /// Allocate multiple pages
    pub fn allocate_pages(&mut self, count: usize) -> MemoryResult<Vec<Page<Size4KiB>>> {
        let mut pages = Vec::with_capacity(count);

        for _ in 0..count {
            pages.push(self.allocate_page()?);
        }

        Ok(pages)
    }

    /// Free a virtual page
    pub fn free_page(&mut self, page: Page<Size4KiB>) {
        // Get the physical frame
        if let Some(frame) = paging::translate_page(page) {
            // Unmap the page
            paging::unmap_page(page.start_address())
                .expect("Failed to unmap page");

            // Free the physical frame
            frame_allocator::deallocate_frame(frame);
        }
    }

    /// Allocate a page at a specific address
    pub fn allocate_at(&mut self, addr: VirtAddr) -> MemoryResult<Page<Size4KiB>> {
        // Allocate a physical frame
        let frame = frame_allocator::allocate_frame()
            .ok_or(crate::memory::MemoryError::OutOfMemory)?;

        // Map the frame to the specified address
        paging::map_frame(
            addr,
            frame,
            PageTableFlags::PRESENT | PageTableFlags::WRITABLE,
        ).map_err(|_| crate::memory::MemoryError::OutOfMemory)?;

        Ok(Page::<Size4KiB>::from_start_address(addr)
            .map_err(|_| crate::memory::MemoryError::InvalidAddress)?)
    }

    /// Get the next allocatable address
    pub fn next_address(&self) -> u64 {
        self.next_address
    }

    /// Check if the allocator is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
}

/// Global page allocator
lazy_static! {
    static ref PAGE_ALLOCATOR: Mutex<PageAllocator> =
        Mutex::new(PageAllocator::new());
}

/// Initialize the page allocator
pub fn init() {
    PAGE_ALLOCATOR.lock().init();
}

/// Allocate a virtual page
pub fn allocate_page() -> MemoryResult<Page<Size4KiB>> {
    PAGE_ALLOCATOR.lock().allocate_page()
}

/// Allocate multiple pages
pub fn allocate_pages(count: usize) -> MemoryResult<Vec<Page<Size4KiB>>> {
    PAGE_ALLOCATOR.lock().allocate_pages(count)
}

/// Free a virtual page
pub fn free_page(page: Page<Size4KiB>) {
    PAGE_ALLOCATOR.lock().free_page(page);
}

/// Allocate a page at a specific address
pub fn allocate_at(addr: VirtAddr) -> MemoryResult<Page<Size4KiB>> {
    PAGE_ALLOCATOR.lock().allocate_at(addr)
}

/// Get the next allocatable address
pub fn next_address() -> u64 {
    PAGE_ALLOCATOR.lock().next_address()
}

/// Check if the allocator is initialized
pub fn is_initialized() -> bool {
    PAGE_ALLOCATOR.lock().is_initialized()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_allocator_new() {
        let allocator = PageAllocator::new();
        assert!(!allocator.initialized);
        assert_eq!(allocator.next_address, 0);
    }
}