//! Physical memory frame allocator
//!
//! This module manages physical memory frames (4KB pages) for the kernel.

use core::sync::atomic::{AtomicUsize, AtomicBool, Ordering};
use core::ptr;
use spin::Mutex;
use lazy_static::lazy_static;
use syro_boot_protocol::{BootInfoV1, MemoryRegionType};
use x86_64::structures::paging::PhysFrame;

/// Memory frame allocator
pub struct FrameAllocator {
    /// Total number of frames
    total_frames: usize,
    /// Number of free frames
    free_frames: AtomicUsize,
    /// Frame bitmap (1 = used, 0 = free)
    bitmap: &'static mut [u8],
    /// Base address of physical memory
    base_address: u64,
    /// Whether the allocator is initialized
    initialized: bool,
}

impl FrameAllocator {
    /// Create a new frame allocator
    pub const fn new() -> Self {
        Self {
            total_frames: 0,
            free_frames: AtomicUsize::new(0),
            bitmap: &mut [],
            base_address: 0,
            initialized: false,
        }
    }

    /// Initialize the frame allocator from boot info
    pub unsafe fn init(&mut self, boot_info: &BootInfoV1) {
        if self.initialized {
            return;
        }

        // Get the memory map
        let memory_map = boot_info.memory_map();
        if memory_map.is_none() {
            panic!("No memory map provided by bootloader");
        }

        let memory_map = memory_map.unwrap();

        // Find the highest memory address
        let mut max_addr = 0;
        let mut memory_start = u64::MAX;
        let mut memory_end = 0;

        for region in memory_map {
            let region_type = MemoryRegionType::try_from(region.region_type)
                .unwrap_or(MemoryRegionType::Reserved);

            if region_type == MemoryRegionType::Usable {
                let start = region.base;
                let end = region.base + region.length;

                if start < memory_start {
                    memory_start = start;
                }
                if end > memory_end {
                    memory_end = end;
                }
                if end > max_addr {
                    max_addr = end;
                }
            }
        }

        // Calculate total frames
        self.total_frames = (max_addr / 4096) as usize;
        self.base_address = 0;

        // Allocate and initialize bitmap
        let bitmap_size = (self.total_frames + 7) / 8;
        let bitmap_frames = (bitmap_size + 4095) / 4096;

        // Find space for the bitmap in usable memory
        let bitmap_start = self.find_bitmap_space(memory_map, bitmap_frames);
        if bitmap_start.is_none() {
            panic!("Failed to find space for frame bitmap");
        }

        let bitmap_start = bitmap_start.unwrap();
        self.bitmap = core::slice::from_raw_parts_mut(
            bitmap_start as *mut u8,
            bitmap_size,
        );

        // Initialize bitmap to all used
        self.bitmap.fill(0xFF);

        // Mark usable memory as free
        for region in memory_map {
            let region_type = MemoryRegionType::try_from(region.region_type)
                .unwrap_or(MemoryRegionType::Reserved);

            if region_type == MemoryRegionType::Usable {
                let start_frame = (region.base / 4096) as usize;
                let end_frame = ((region.base + region.length + 4095) / 4096) as usize;

                for frame in start_frame..end_frame {
                    if frame < self.total_frames {
                        self.clear_bit(frame);
                    }
                }
            }
        }

        // Mark the bitmap as used
        let bitmap_start_frame = (bitmap_start / 4096) as usize;
        let bitmap_end_frame = bitmap_start_frame + bitmap_frames;
        for frame in bitmap_start_frame..bitmap_end_frame {
            if frame < self.total_frames {
                self.set_bit(frame);
            }
        }

        // Update free frame count
        let mut free = 0;
        for frame in 0..self.total_frames {
            if !self.is_bit_set(frame) {
                free += 1;
            }
        }
        self.free_frames.store(free, Ordering::Release);

        self.initialized = true;
        log::debug!("Frame allocator initialized: {} frames total", self.total_frames);
    }

    /// Find space for the bitmap
    unsafe fn find_bitmap_space(
        &self,
        memory_map: &[syro_boot_protocol::MemoryRegion],
        frames_needed: usize,
    ) -> Option<u64> {
        // Find a suitable region at the start of memory
        for region in memory_map {
            let region_type = MemoryRegionType::try_from(region.region_type)
                .unwrap_or(MemoryRegionType::Reserved);

            if region_type == MemoryRegionType::Usable {
                let region_frames = (region.length / 4096) as usize;
                if region_frames >= frames_needed {
                    return Some(region.base);
                }
            }
        }

        None
    }

    /// Set a bit in the bitmap
    fn set_bit(&mut self, frame: usize) {
        if frame < self.total_frames {
            let byte_index = frame / 8;
            let bit_index = frame % 8;
            self.bitmap[byte_index] |= 1 << bit_index;
        }
    }

    /// Clear a bit in the bitmap
    fn clear_bit(&mut self, frame: usize) {
        if frame < self.total_frames {
            let byte_index = frame / 8;
            let bit_index = frame % 8;
            self.bitmap[byte_index] &= !(1 << bit_index);
        }
    }

    /// Check if a bit is set
    fn is_bit_set(&self, frame: usize) -> bool {
        if frame < self.total_frames {
            let byte_index = frame / 8;
            let bit_index = frame % 8;
            (self.bitmap[byte_index] & (1 << bit_index)) != 0
        } else {
            true
        }
    }

    /// Allocate a physical frame
    pub fn allocate_frame(&mut self) -> Option<PhysFrame> {
        // Find a free frame
        for frame in 0..self.total_frames {
            if !self.is_bit_set(frame) {
                self.set_bit(frame);
                self.free_frames.fetch_sub(1, Ordering::AcqRel);

                let addr = self.base_address + (frame as u64 * 4096);
                return Some(PhysFrame::from_start_address(
                    x86_64::VirtAddr::new(addr),
                ).unwrap());
            }
        }

        None
    }

    /// Deallocate a physical frame
    pub fn deallocate_frame(&mut self, frame: PhysFrame) {
        let addr = frame.start_address().as_u64();
        let frame_index = ((addr - self.base_address) / 4096) as usize;

        if frame_index < self.total_frames {
            self.clear_bit(frame_index);
            self.free_frames.fetch_add(1, Ordering::AcqRel);
        }
    }

    /// Get the total number of frames
    pub fn total_frames(&self) -> usize {
        self.total_frames
    }

    /// Get the number of free frames
    pub fn free_frames(&self) -> usize {
        self.free_frames.load(Ordering::Acquire)
    }

    /// Get the number of used frames
    pub fn used_frames(&self) -> usize {
        self.total_frames - self.free_frames.load(Ordering::Acquire)
    }

    /// Check if the allocator is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
}

/// Global frame allocator
lazy_static! {
    static ref FRAME_ALLOCATOR: Mutex<FrameAllocator> =
        Mutex::new(FrameAllocator::new());
}

/// Initialize the frame allocator
pub unsafe fn init(boot_info: &BootInfoV1) {
    FRAME_ALLOCATOR.lock().init(boot_info);
}

/// Allocate a physical frame
pub fn allocate_frame() -> Option<PhysFrame> {
    FRAME_ALLOCATOR.lock().allocate_frame()
}

/// Deallocate a physical frame
pub fn deallocate_frame(frame: PhysFrame) {
    FRAME_ALLOCATOR.lock().deallocate_frame(frame);
}

/// Get the total number of frames
pub fn total_frames() -> usize {
    FRAME_ALLOCATOR.lock().total_frames()
}

/// Get the number of free frames
pub fn free_frames() -> usize {
    FRAME_ALLOCATOR.lock().free_frames()
}

/// Get the number of used frames
pub fn used_frames() -> usize {
    FRAME_ALLOCATOR.lock().used_frames()
}

/// Check if the allocator is initialized
pub fn is_initialized() -> bool {
    FRAME_ALLOCATOR.lock().is_initialized()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_allocator_new() {
        let allocator = FrameAllocator::new();
        assert_eq!(allocator.total_frames, 0);
        assert_eq!(allocator.free_frames.load(Ordering::Acquire), 0);
        assert!(!allocator.initialized);
    }
}