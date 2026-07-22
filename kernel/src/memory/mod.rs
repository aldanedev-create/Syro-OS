//! Memory management for the Syro OS kernel
//!
//! This module provides comprehensive memory management including:
//! - Physical memory (frame allocation)
//! - Virtual memory (page allocation and mapping)
//! - Kernel heap (dynamic allocation)
//! - Address spaces (process isolation)
//! - Paging (page tables and translation)

pub mod address_space;
pub mod frame_allocator;
pub mod heap;
pub mod page_allocator;
pub mod paging;

use core::alloc::Layout;
use syro_boot_protocol::BootInfoV1;
use linked_list_allocator::LockedHeap;

/// Kernel allocator for dynamic memory
pub struct KernelAllocator {
    inner: LockedHeap,
}

impl KernelAllocator {
    /// Create a new kernel allocator
    pub const fn new() -> Self {
        Self {
            inner: LockedHeap::empty(),
        }
    }

    /// Initialize the kernel allocator with a heap
    pub unsafe fn init(&self, heap_start: usize, heap_size: usize) {
        self.inner.lock().init(heap_start as *mut u8, heap_size);
    }
}

unsafe impl alloc::alloc::GlobalAlloc for KernelAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.inner.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.inner.dealloc(ptr, layout)
    }
}

/// Global kernel allocator
#[global_allocator]
static ALLOCATOR: KernelAllocator = KernelAllocator::new();

/// Initialize all memory management subsystems
pub unsafe fn init(boot_info: &BootInfoV1) {
    // Initialize the frame allocator (physical memory)
    frame_allocator::init(boot_info);

    // Initialize paging (virtual memory)
    paging::init();

    // Initialize the page allocator
    page_allocator::init();

    // Initialize the kernel heap
    heap::init();

    // Initialize address space management
    address_space::init();

    // Log memory statistics
    let total_frames = frame_allocator::total_frames();
    let used_frames = frame_allocator::used_frames();
    let free_frames = frame_allocator::free_frames();
    let total_mem = total_frames * 4096;
    let used_mem = used_frames * 4096;
    let free_mem = free_frames * 4096;

    log::info!("Memory: {} MiB total", total_mem / 1024 / 1024);
    log::info!("Memory: {} MiB free", free_mem / 1024 / 1024);
    log::info!("Memory: {} MiB used", used_mem / 1024 / 1024);
    log::info!("Memory: {} pages free", free_frames);
}

/// Memory statistics
#[derive(Debug, Clone, Copy)]
pub struct MemoryStats {
    /// Total physical memory in bytes
    pub total_memory: u64,
    /// Used physical memory in bytes
    pub used_memory: u64,
    /// Free physical memory in bytes
    pub free_memory: u64,
    /// Total frames
    pub total_frames: usize,
    /// Used frames
    pub used_frames: usize,
    /// Free frames
    pub free_frames: usize,
    /// Kernel heap size
    pub heap_size: usize,
    /// Kernel heap used
    pub heap_used: usize,
}

impl MemoryStats {
    /// Get current memory statistics
    pub fn current() -> Self {
        let total_frames = frame_allocator::total_frames();
        let used_frames = frame_allocator::used_frames();
        let free_frames = frame_allocator::free_frames();

        Self {
            total_memory: (total_frames * 4096) as u64,
            used_memory: (used_frames * 4096) as u64,
            free_memory: (free_frames * 4096) as u64,
            total_frames,
            used_frames,
            free_frames,
            heap_size: heap::heap_size(),
            heap_used: heap::heap_used(),
        }
    }
}

/// Memory protection flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryFlags {
    /// No access
    None,
    /// Read-only
    ReadOnly,
    /// Read-write
    ReadWrite,
    /// Read-execute
    ReadExecute,
    /// Read-write-execute
    ReadWriteExecute,
    /// Write-combining
    WriteCombining,
}

impl MemoryFlags {
    /// Check if readable
    pub fn is_readable(&self) -> bool {
        matches!(
            self,
            Self::ReadOnly
                | Self::ReadWrite
                | Self::ReadExecute
                | Self::ReadWriteExecute
        )
    }

    /// Check if writable
    pub fn is_writable(&self) -> bool {
        matches!(
            self,
            Self::ReadWrite | Self::ReadWriteExecute | Self::WriteCombining
        )
    }

    /// Check if executable
    pub fn is_executable(&self) -> bool {
        matches!(self, Self::ReadExecute | Self::ReadWriteExecute)
    }
}

/// Memory allocation error
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryError {
    /// Out of memory
    OutOfMemory,
    /// Invalid address
    InvalidAddress,
    /// Invalid alignment
    InvalidAlignment,
    /// Permission denied
    PermissionDenied,
    /// Already mapped
    AlreadyMapped,
    /// Not mapped
    NotMapped,
    /// Invalid size
    InvalidSize,
}

impl core::fmt::Display for MemoryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::InvalidAddress => write!(f, "Invalid address"),
            Self::InvalidAlignment => write!(f, "Invalid alignment"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::AlreadyMapped => write!(f, "Already mapped"),
            Self::NotMapped => write!(f, "Not mapped"),
            Self::InvalidSize => write!(f, "Invalid size"),
        }
    }
}

/// Memory result type
pub type MemoryResult<T> = core::result::Result<T, MemoryError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_flags() {
        let ro = MemoryFlags::ReadOnly;
        assert!(ro.is_readable());
        assert!(!ro.is_writable());
        assert!(!ro.is_executable());

        let rw = MemoryFlags::ReadWrite;
        assert!(rw.is_readable());
        assert!(rw.is_writable());
        assert!(!rw.is_executable());

        let rx = MemoryFlags::ReadExecute;
        assert!(rx.is_readable());
        assert!(!rx.is_writable());
        assert!(rx.is_executable());
    }
}