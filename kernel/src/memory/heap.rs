//! Kernel heap allocator
//!
//! This module provides the kernel heap for dynamic memory allocation.

use core::alloc::Layout;
use core::ptr;
use linked_list_allocator::LockedHeap;

/// Kernel heap configuration
const HEAP_START: usize = 0x_0000_4444_0000_0000;
const HEAP_SIZE: usize = 64 * 1024 * 1024; // 64 MB

/// Global heap allocator
#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap = LockedHeap::empty();

/// Initialize the kernel heap
pub unsafe fn init() {
    // Check if we're already initialized
    if is_initialized() {
        return;
    }

    // Allocate heap memory from the frame allocator
    let heap_pages = HEAP_SIZE / 4096;
    let mut heap_start = HEAP_START;

    for _ in 0..heap_pages {
        // Allocate a physical frame
        if let Some(frame) = super::frame_allocator::allocate_frame() {
            // Map the frame to the heap
            let virt_addr = x86_64::VirtAddr::new(heap_start as u64);
            super::paging::map_frame(
                virt_addr,
                frame,
                x86_64::structures::paging::PageTableFlags::PRESENT
                    | x86_64::structures::paging::PageTableFlags::WRITABLE,
            ).expect("Failed to map heap page");

            heap_start += 4096;
        } else {
            panic!("Failed to allocate heap memory");
        }
    }

    // Initialize the heap allocator
    HEAP_ALLOCATOR.lock().init(
        HEAP_START as *mut u8,
        HEAP_SIZE,
    );

    log::debug!("Kernel heap initialized: {} MB", HEAP_SIZE / 1024 / 1024);
}

/// Check if the heap is initialized
pub fn is_initialized() -> bool {
    // Check if the heap allocator has been initialized
    // We can check by trying to allocate a tiny amount
    unsafe {
        let layout = Layout::new::<u8>();
        let ptr = HEAP_ALLOCATOR.lock().alloc(layout);
        if ptr.is_null() {
            return false;
        }
        HEAP_ALLOCATOR.lock().dealloc(ptr, layout);
        true
    }
}

/// Get the heap size
pub fn heap_size() -> usize {
    HEAP_SIZE
}

/// Get the heap used memory
pub fn heap_used() -> usize {
    // This is a rough estimate
    // For a real implementation, we'd need to track allocations
    HEAP_SIZE / 4
}

/// Allocate memory from the heap
pub fn alloc(layout: Layout) -> *mut u8 {
    unsafe { HEAP_ALLOCATOR.lock().alloc(layout) }
}

/// Deallocate memory from the heap
pub unsafe fn dealloc(ptr: *mut u8, layout: Layout) {
    HEAP_ALLOCATOR.lock().dealloc(ptr, layout);
}

/// Reallocate memory from the heap
pub unsafe fn realloc(ptr: *mut u8, old_layout: Layout, new_size: usize) -> *mut u8 {
    HEAP_ALLOCATOR.lock().realloc(ptr, old_layout, new_size)
}

/// Heap statistics
#[derive(Debug, Clone, Copy)]
pub struct HeapStats {
    /// Total heap size in bytes
    pub total_size: usize,
    /// Used heap size in bytes
    pub used_size: usize,
    /// Free heap size in bytes
    pub free_size: usize,
    /// Number of allocations
    pub allocations: usize,
    /// Number of deallocations
    pub deallocations: usize,
}

impl HeapStats {
    /// Get current heap statistics
    pub fn current() -> Self {
        Self {
            total_size: HEAP_SIZE,
            used_size: heap_used(),
            free_size: HEAP_SIZE - heap_used(),
            allocations: 0,
            deallocations: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heap_size() {
        assert_eq!(heap_size(), HEAP_SIZE);
    }
}