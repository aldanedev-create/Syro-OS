//! Page table management and translation
//!
//! This module provides page table manipulation for virtual memory.

use x86_64::structures::paging::{
    PageTable, PageTableFlags, PhysFrame, Size4KiB,
    Page, PageSize, FrameAllocator as X86FrameAllocator,
    Mapper, OffsetPageTable, PageTableIndex,
};
use x86_64::structures::paging::page_table::FrameError;
use x86_64::VirtAddr;
use x86_64::registers::control::Cr3;
use crate::memory::frame_allocator;
use crate::memory::MemoryResult;

/// Active page mapper
pub struct PageMapper {
    /// The active page table
    pub inner: OffsetPageTable<'static>,
    /// The physical address of the page table root
    pub root: PhysFrame,
}

impl PageMapper {
    /// Create a new page mapper
    pub fn new(root: PhysFrame) -> Self {
        // Create the mapper
        let inner = unsafe {
            OffsetPageTable::new(
                root.start_address().as_u64() as *mut PageTable,
                VirtAddr::new(0xffff_8000_0000_0000),
            )
        };

        Self { inner, root }
    }

    /// Map a virtual address to a physical frame
    pub fn map_page(
        &mut self,
        virt_addr: VirtAddr,
        phys_frame: PhysFrame,
        flags: PageTableFlags,
    ) -> MemoryResult<()> {
        let page = Page::<Size4KiB>::from_start_address(virt_addr)
            .map_err(|_| crate::memory::MemoryError::InvalidAddress)?;

        let frame_allocator = FrameAllocatorWrapper;

        unsafe {
            self.inner
                .map_to(page, phys_frame, flags, &frame_allocator)?
                .flush();
        }

        Ok(())
    }

    /// Unmap a virtual address
    pub fn unmap_page(&mut self, virt_addr: VirtAddr) -> MemoryResult<()> {
        let page = Page::<Size4KiB>::from_start_address(virt_addr)
            .map_err(|_| crate::memory::MemoryError::InvalidAddress)?;

        // Check if the page is mapped
        if !self.is_mapped(virt_addr) {
            return Err(crate::memory::MemoryError::NotMapped);
        }

        let (_, frame) = unsafe {
            self.inner.unmap(page)
                .map_err(|_| crate::memory::MemoryError::NotMapped)?
        };

        // Free the physical frame
        if let Some(frame) = frame {
            frame_allocator::deallocate_frame(frame);
        }

        Ok(())
    }

    /// Translate a virtual address to a physical frame
    pub fn translate(&self, virt_addr: VirtAddr) -> Option<PhysFrame> {
        let page = Page::<Size4KiB>::from_start_address(virt_addr).ok()?;

        unsafe {
            self.inner.translate_page(page)
        }
    }

    /// Check if a virtual address is mapped
    pub fn is_mapped(&self, virt_addr: VirtAddr) -> bool {
        self.translate(virt_addr).is_some()
    }

    /// Get the physical address of the page table root
    pub fn root(&self) -> PhysFrame {
        self.root
    }

    /// Flush the TLB for a virtual address
    pub fn flush_tlb(&self, virt_addr: VirtAddr) {
        unsafe {
            x86_64::instructions::tlb::flush(virt_addr);
        }
    }

    /// Flush the entire TLB
    pub fn flush_tlb_all(&self) {
        unsafe {
            x86_64::instructions::tlb::flush_all();
        }
    }
}

/// Frame allocator wrapper for the page table mapper
struct FrameAllocatorWrapper;

unsafe impl X86FrameAllocator<Size4KiB> for FrameAllocatorWrapper {
    fn allocate_frame(&mut self) -> Option<PhysFrame> {
        frame_allocator::allocate_frame()
    }
}

/// Active page table for the current context
pub struct ActivePageTable {
    /// The active page mapper
    pub mapper: PageMapper,
}

impl ActivePageTable {
    /// Get the current active page table
    pub unsafe fn current() -> Self {
        let (root, _) = Cr3::read();

        Self {
            mapper: PageMapper::new(root),
        }
    }

    /// Switch to a new page table
    pub unsafe fn switch_to(&mut self, new_root: PhysFrame) {
        Cr3::write(new_root, Cr3::read().1);
        self.mapper = PageMapper::new(new_root);
    }

    /// Get the mapper
    pub fn mapper(&mut self) -> &mut PageMapper {
        &mut self.mapper
    }
}

/// Initialize paging
pub unsafe fn init() {
    // Create a new page table for the kernel
    // We use the existing page table set up by the bootloader
    // and extend it as needed

    log::debug!("Paging initialized");
}

/// Map a physical frame to a virtual address
pub unsafe fn map_frame(
    virt_addr: VirtAddr,
    phys_frame: PhysFrame,
    flags: PageTableFlags,
) -> Result<(), FrameError> {
    let mut mapper = ActivePageTable::current();
    mapper
        .mapper()
        .map_page(virt_addr, phys_frame, flags)
        .map_err(|_| FrameError::FrameAllocationFailed)
}

/// Unmap a virtual address
pub unsafe fn unmap_page(virt_addr: VirtAddr) -> Result<(), FrameError> {
    let mut mapper = ActivePageTable::current();
    mapper
        .mapper()
        .unmap_page(virt_addr)
        .map_err(|_| FrameError::FrameAllocationFailed)
}

/// Translate a virtual address to a physical frame
pub unsafe fn translate(virt_addr: VirtAddr) -> Option<PhysFrame> {
    let mapper = ActivePageTable::current();
    mapper.mapper().translate(virt_addr)
}

/// Translate a page to a physical frame
pub unsafe fn translate_page(page: Page<Size4KiB>) -> Option<PhysFrame> {
    translate(page.start_address())
}

/// Check if a virtual address is mapped
pub unsafe fn is_mapped(virt_addr: VirtAddr) -> bool {
    let mapper = ActivePageTable::current();
    mapper.mapper().is_mapped(virt_addr)
}

/// Flush TLB for a virtual address
pub unsafe fn flush_tlb(virt_addr: VirtAddr) {
    let mapper = ActivePageTable::current();
    mapper.mapper().flush_tlb(virt_addr);
}

/// Flush the entire TLB
pub unsafe fn flush_tlb_all() {
    let mapper = ActivePageTable::current();
    mapper.mapper().flush_tlb_all();
}

/// Page table entry flags for user access
pub const USER_FLAGS: PageTableFlags =
    PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::USER_ACCESSIBLE;

/// Page table entry flags for kernel access
pub const KERNEL_FLAGS: PageTableFlags =
    PageTableFlags::PRESENT | PageTableFlags::WRITABLE;

/// Page table entry flags for read-only access
pub const READ_ONLY_FLAGS: PageTableFlags =
    PageTableFlags::PRESENT;

/// Page table entry flags for executable memory
pub const EXECUTABLE_FLAGS: PageTableFlags =
    PageTableFlags::PRESENT | PageTableFlags::EXECUTABLE;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_mapper_new() {
        // Create a dummy frame
        let frame = PhysFrame::from_start_address(VirtAddr::new(0x1000)).unwrap();
        let mapper = PageMapper::new(frame);

        assert_eq!(mapper.root, frame);
    }
}