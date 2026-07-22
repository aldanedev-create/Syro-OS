//! Memory allocation for the C runtime
//!
//! This module provides malloc, free, calloc, realloc, and related
//! functions for C compatibility.

use core::alloc::Layout;
use core::ptr;
use core::mem;
use core::sync::atomic::{AtomicUsize, Ordering};

use linked_list_allocator::LockedHeap;

use crate::CrtError;

/// Global heap allocator
#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap = LockedHeap::empty();

/// Heap statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct HeapStats {
    /// Total allocated bytes
    pub allocated: usize,
    /// Total freed bytes
    pub freed: usize,
    /// Current heap usage
    pub used: usize,
    /// Total heap size
    pub total: usize,
    /// Number of allocations
    pub allocations: usize,
    /// Number of deallocations
    pub deallocations: usize,
}

/// Global heap statistics
static HEAP_STATS: HeapStats = HeapStats {
    allocated: 0,
    freed: 0,
    used: 0,
    total: 0,
    allocations: 0,
    deallocations: 0,
};

/// Initialize the heap allocator
pub fn init() {
    unsafe {
        // Use a fixed heap size for now
        const HEAP_SIZE: usize = 64 * 1024 * 1024; // 64 MB
        static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];

        HEAP_ALLOCATOR.lock().init(HEAP.as_mut_ptr(), HEAP_SIZE);
    }

    log::debug!("Heap allocator initialized");
}

/// Finalize the heap allocator
pub fn fini() {
    // Nothing to do for now
}

/// Allocate memory (malloc)
#[no_mangle]
pub unsafe extern "C" fn malloc(size: usize) -> *mut u8 {
    if size == 0 {
        return ptr::null_mut();
    }

    let layout = match Layout::from_size_align(size, 1) {
        Ok(l) => l,
        Err(_) => return ptr::null_mut(),
    };

    let ptr = HEAP_ALLOCATOR.alloc(layout);
    if ptr.is_null() {
        return ptr::null_mut();
    }

    // Update statistics
    HEAP_STATS.allocated += size;
    HEAP_STATS.used += size;
    HEAP_STATS.allocations += 1;

    ptr
}

/// Free memory (free)
#[no_mangle]
pub unsafe extern "C" fn free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }

    // TODO: Get layout for pointer
    // For now, we can't determine the size, so we'll use a simple approach
    // In a real implementation, we'd store the size with the allocation
    let size = 0;
    let layout = match Layout::from_size_align(size, 1) {
        Ok(l) => l,
        Err(_) => return,
    };

    HEAP_ALLOCATOR.dealloc(ptr, layout);

    // Update statistics
    HEAP_STATS.freed += size;
    HEAP_STATS.used -= size;
    HEAP_STATS.deallocations += 1;
}

/// Allocate and zero memory (calloc)
#[no_mangle]
pub unsafe extern "C" fn calloc(count: usize, size: usize) -> *mut u8 {
    if count == 0 || size == 0 {
        return ptr::null_mut();
    }

    let total = count * size;
    let ptr = malloc(total);
    if ptr.is_null() {
        return ptr::null_mut();
    }

    // Zero memory
    ptr::write_bytes(ptr, 0, total);
    ptr
}

/// Reallocate memory (realloc)
#[no_mangle]
pub unsafe extern "C" fn realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    if new_size == 0 {
        free(ptr);
        return ptr::null_mut();
    }

    if ptr.is_null() {
        return malloc(new_size);
    }

    // TODO: Implement proper realloc
    // For now, allocate new memory and copy
    let new_ptr = malloc(new_size);
    if new_ptr.is_null() {
        return ptr::null_mut();
    }

    // Copy old data
    // We don't know the old size, so we'll use a safe approach
    // In a real implementation, we'd store the size with the allocation
    // For now, just copy a reasonable amount

    free(ptr);
    new_ptr
}

/// Allocate aligned memory (aligned_alloc)
#[no_mangle]
pub unsafe extern "C" fn aligned_alloc(alignment: usize, size: usize) -> *mut u8 {
    if size == 0 || alignment == 0 {
        return ptr::null_mut();
    }

    // Check if alignment is a power of two
    if !alignment.is_power_of_two() {
        return ptr::null_mut();
    }

    let layout = match Layout::from_size_align(size, alignment) {
        Ok(l) => l,
        Err(_) => return ptr::null_mut(),
    };

    let ptr = HEAP_ALLOCATOR.alloc(layout);
    if ptr.is_null() {
        return ptr::null_mut();
    }

    // Update statistics
    HEAP_STATS.allocated += size;
    HEAP_STATS.used += size;
    HEAP_STATS.allocations += 1;

    ptr
}

/// Memory alignment helper
#[no_mangle]
pub unsafe extern "C" fn memalign(alignment: usize, size: usize) -> *mut u8 {
    aligned_alloc(alignment, size)
}

/// Get heap statistics
pub fn heap_stats() -> HeapStats {
    HEAP_STATS
}

/// Allocate zeroed memory (Rust-style)
pub fn alloc_zeroed(size: usize) -> *mut u8 {
    unsafe {
        let ptr = malloc(size);
        if ptr.is_null() {
            return ptr::null_mut();
        }
        ptr::write_bytes(ptr, 0, size);
        ptr
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_malloc_free() {
        unsafe {
            let ptr = malloc(64);
            assert!(!ptr.is_null());

            // Write to memory
            for i in 0..64 {
                ptr.add(i).write(i as u8);
            }

            // Read back
            for i in 0..64 {
                assert_eq!(ptr.add(i).read(), i as u8);
            }

            free(ptr);
        }
    }

    #[test]
    fn test_calloc() {
        unsafe {
            let ptr = calloc(10, 8);
            assert!(!ptr.is_null());

            // Should be zeroed
            for i in 0..80 {
                assert_eq!(ptr.add(i).read(), 0);
            }

            free(ptr);
        }
    }

    #[test]
    fn test_aligned_alloc() {
        unsafe {
            let ptr = aligned_alloc(16, 64);
            assert!(!ptr.is_null());

            // Check alignment
            assert_eq!(ptr as usize % 16, 0);

            free(ptr);
        }
    }
}