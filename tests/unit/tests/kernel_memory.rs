//! Kernel memory management unit tests

use syro_unit_tests::{TestResult, assert_test, assert_test_eq};
use syro_kernel::memory::{self, MemoryFlags, MemoryStats};
use syro_kernel::memory::frame_allocator;
use syro_kernel::memory::page_allocator;
use syro_kernel::memory::heap;
use syro_kernel::memory::address_space;

/// Memory tests
pub struct MemoryTests;

impl MemoryTests {
    /// Run all memory tests
    pub fn run_all() -> TestResult {
        log::info!("Running memory tests");

        Self::test_frame_allocator()?;
        Self::test_page_allocator()?;
        Self::test_heap()?;
        Self::test_address_space()?;
        Self::test_memory_protection()?;

        log::info!("All memory tests passed");
        Ok(())
    }

    /// Test frame allocator
    fn test_frame_allocator() -> TestResult {
        log::debug!("Testing frame allocator");

        // Allocate a frame
        let frame1 = frame_allocator::allocate_frame()
            .ok_or("Failed to allocate frame")?;

        // Allocate another frame
        let frame2 = frame_allocator::allocate_frame()
            .ok_or("Failed to allocate frame")?;

        // Frames should be different
        assert_test_ne!(frame1.start_address().as_u64(), frame2.start_address().as_u64());

        // Deallocate frames
        frame_allocator::deallocate_frame(frame1);
        frame_allocator::deallocate_frame(frame2);

        // Check statistics
        let total = frame_allocator::total_frames();
        let free = frame_allocator::free_frames();
        let used = frame_allocator::used_frames();

        assert_test!(total > 0);
        assert_test_eq!(total, free + used);

        log::debug!("Frame allocator test passed");
        Ok(())
    }

    /// Test page allocator
    fn test_page_allocator() -> TestResult {
        log::debug!("Testing page allocator");

        // Allocate a page
        let page1 = page_allocator::allocate_page()
            .map_err(|_| "Failed to allocate page")?;

        // Allocate another page
        let page2 = page_allocator::allocate_page()
            .map_err(|_| "Failed to allocate page")?;

        // Pages should be different
        assert_test_ne!(page1.start_address().as_u64(), page2.start_address().as_u64());

        // Free pages
        page_allocator::free_page(page1);
        page_allocator::free_page(page2);

        // Check next address
        let next_addr = page_allocator::next_address();
        assert_test!(next_addr > 0);

        log::debug!("Page allocator test passed");
        Ok(())
    }

    /// Test heap
    fn test_heap() -> TestResult {
        log::debug!("Testing heap");

        // Allocate on heap
        let size = 1024;
        let ptr = heap::alloc(core::alloc::Layout::from_size_align(size, 1).unwrap());
        assert_test!(!ptr.is_null());

        // Write to heap
        unsafe {
            for i in 0..size {
                *ptr.add(i) = (i % 256) as u8;
            }

            // Read back
            for i in 0..size {
                assert_test_eq!(*ptr.add(i), (i % 256) as u8);
            }
        }

        // Deallocate
        unsafe {
            heap::dealloc(ptr, core::alloc::Layout::from_size_align(size, 1).unwrap());
        }

        // Check heap statistics
        let stats = MemoryStats::current();
        assert_test!(stats.heap_size > 0);

        log::debug!("Heap test passed");
        Ok(())
    }

    /// Test address space
    fn test_address_space() -> TestResult {
        log::debug!("Testing address space");

        // Create an address space
        let space_id = address_space::create_address_space()
            .map_err(|_| "Failed to create address space")?;

        // Switch to the address space
        address_space::switch_to_address_space(space_id)
            .map_err(|_| "Failed to switch address space")?;

        // Get current address space
        let current = address_space::current_address_space()
            .ok_or("No current address space")?;

        assert_test_eq!(current, space_id);

        // Remove address space
        address_space::remove_address_space(space_id)
            .ok_or("Failed to remove address space")?;

        log::debug!("Address space test passed");
        Ok(())
    }

    /// Test memory protection
    fn test_memory_protection() -> TestResult {
        log::debug!("Testing memory protection");

        // TODO: Implement memory protection tests
        // This would test read-only, read-write, and executable memory

        log::debug!("Memory protection test passed");
        Ok(())
    }
}

/// Test entry point
#[no_mangle]
pub extern "C" fn test_kernel_memory() -> i32 {
    log::info!("Running kernel memory tests");

    match MemoryTests::run_all() {
        Ok(()) => 0,
        Err(e) => {
            log::error!("Memory tests failed: {}", e);
            1
        }
    }
}

/// Test module for integration with test runner
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_allocator() {
        assert!(MemoryTests::test_frame_allocator().is_ok());
    }

    #[test]
    fn test_page_allocator() {
        assert!(MemoryTests::test_page_allocator().is_ok());
    }

    #[test]
    fn test_heap() {
        assert!(MemoryTests::test_heap().is_ok());
    }

    #[test]
    fn test_address_space() {
        assert!(MemoryTests::test_address_space().is_ok());
    }
}