//! Physical frame allocator, paging and kernel heap.

use core::alloc::{GlobalAlloc, Layout};
use core::arch::asm;
use core::ptr;

use crate::cpu;
use crate::sync::Global;

pub const PAGE_SIZE: usize = 4096;
pub const PAGE_MASK: usize = !(PAGE_SIZE - 1);
/// Physical address bits of a PTE (bits 12..51), stripping flags such as NX.
pub const PTE_PHYS_MASK: usize = 0x000F_FFFF_FFFF_F000;
pub const HUGE_SIZE: usize = 2 * 1024 * 1024;

pub const PTE_PRESENT: u64 = 1 << 0;
pub const PTE_WRITE: u64 = 1 << 1;
pub const PTE_USER: u64 = 1 << 2;
pub const PTE_PWT: u64 = 1 << 3;
pub const PTE_PCD: u64 = 1 << 4;
pub const PTE_HUGE: u64 = 1 << 7;
pub const PTE_NX: u64 = 1 << 63;

pub const USER_BASE: usize = 0x0000_0400_0000_0000;
pub const USER_LIMIT: usize = 0x0000_0400_8000_0000;
pub const USER_STACK_TOP: usize = 0x0000_0400_1000_0000;
pub const USER_STACK_SIZE: usize = 0x20000;
pub const USER_FB_BASE: usize = 0x0000_0400_2000_0000;
pub const USER_SHM_BASE: usize = 0x0000_0400_4000_0000;
pub const USER_SHM_STRIDE: usize = 0x0100_0000;

// ---- Frame allocator -------------------------------------------------------

const MAX_FRAMES: usize = 4 * 1024 * 1024; // 16 GiB of 4K frames
const BITMAP_BYTES: usize = MAX_FRAMES / 8;

static mut BITMAP: [u8; BITMAP_BYTES] = [0xFF; BITMAP_BYTES];

#[derive(Clone, Copy)]
pub struct Region {
    pub base: u64,
    pub len: u64,
    pub kind: u32,
}

static REGIONS: Global<[Region; 128]> = Global::new([Region { base: 0, len: 0, kind: 0 }; 128]);
static NREGIONS: Global<usize> = Global::new(0);
static MAX_PHYS: Global<u64> = Global::new(0);
static TOTAL_FRAMES: Global<u64> = Global::new(0);
static FREE_FRAMES: Global<u64> = Global::new(0);
static ALLOC_HINT: Global<usize> = Global::new(0);
static KERNEL_PML4: Global<u64> = Global::new(0);
static HEAP_INIT: Global<bool> = Global::new(false);

#[inline]
fn bit_used(frame: usize) -> bool {
    unsafe { (BITMAP[frame / 8] & (1 << (frame % 8))) != 0 }
}

#[inline]
fn bit_set(frame: usize, used: bool) {
    unsafe {
        if used {
            BITMAP[frame / 8] |= 1 << (frame % 8);
        } else {
            BITMAP[frame / 8] &= !(1 << (frame % 8));
        }
    }
}

pub fn init(regions: &[Region]) -> u64 {
    unsafe {
        let n = regions.len().min(128);
        let store = REGIONS.m();
        let mut max_phys = 0u64;
        for (i, r) in regions.iter().take(n).enumerate() {
            store[i] = *r;
            let end = r.base.saturating_add(r.len);
            if end > max_phys {
                max_phys = end;
            }
        }
        *NREGIONS.m() = n;
        *MAX_PHYS.m() = max_phys;

        // Mark all frames used, then free usable regions above 1 MiB.
        let max_frames = ((max_phys as usize) / PAGE_SIZE).min(MAX_FRAMES);
        for i in 0..max_frames {
            bit_set(i, true);
        }
        let mut free = 0u64;
        for r in regions.iter().take(n) {
            // kind 1 = Usable
            if r.kind != 1 {
                continue;
            }
            let start = ((r.base as usize + PAGE_SIZE - 1) & PAGE_MASK).max(0x10_0000);
            let end = ((r.base + r.len) as usize) & PAGE_MASK;
            let mut a = start;
            while a + PAGE_SIZE <= end {
                let f = a / PAGE_SIZE;
                if f < max_frames && bit_used(f) {
                    bit_set(f, false);
                    free += 1;
                }
                a += PAGE_SIZE;
            }
        }
        // Total must describe the frames the allocator actually manages (from
        // usable UEFI regions), not the whole physical address space bound.
        // Otherwise `free` and `sysinfo` report almost all RAM as "used".
        *TOTAL_FRAMES.m() = free;
        *FREE_FRAMES.m() = free;
        *ALLOC_HINT.m() = 0x100;
        free
    }
}

pub fn max_phys() -> u64 {
    unsafe { *MAX_PHYS.r() }
}

pub fn stats() -> (u64, u64) {
    unsafe { (*TOTAL_FRAMES.r(), *FREE_FRAMES.r()) }
}

fn alloc_scan(count: usize) -> Option<usize> {
    unsafe {
        let max_frames = ((*MAX_PHYS.r() as usize) / PAGE_SIZE).min(MAX_FRAMES);
        if count == 0 || count > max_frames {
            return None;
        }
        let mut hint = *ALLOC_HINT.r();
        let start = hint;
        let mut run = 0usize;
        let mut i = start;
        loop {
            if i + count > max_frames {
                i = 0;
                run = 0;
                if start == 0 {
                    return None;
                }
                // second pass from 0 up to start
                let mut j = 0;
                while j + count <= start {
                    let mut ok = true;
                    for k in 0..count {
                        if bit_used(j + k) {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        for k in 0..count {
                            bit_set(j + k, true);
                        }
                        *FREE_FRAMES.m() -= count as u64;
                        *ALLOC_HINT.m() = (j + count) % max_frames;
                        return Some(j * PAGE_SIZE);
                    }
                    j += 1;
                }
                return None;
            }
            if bit_used(i) {
                run = 0;
                i += 1;
                continue;
            }
            run += 1;
            if run == count {
                let base = i + 1 - count;
                for k in 0..count {
                    bit_set(base + k, true);
                }
                *FREE_FRAMES.m() -= count as u64;
                *ALLOC_HINT.m() = (base + count) % max_frames;
                return Some(base * PAGE_SIZE);
            }
            i += 1;
        }
    }
}

pub fn alloc_frame() -> usize {
    match alloc_scan(1) {
        Some(p) => {
            zero_page(p);
            p
        }
        None => panic!("out of physical memory"),
    }
}

pub fn try_alloc_frame() -> Option<usize> {
    alloc_scan(1).map(|p| {
        zero_page(p);
        p
    })
}

pub fn alloc_frames(n: usize) -> usize {
    match alloc_scan(n) {
        Some(p) => {
            unsafe {
                ptr::write_bytes(p as *mut u8, 0, n * PAGE_SIZE);
            }
            p
        }
        None => panic!("out of contiguous physical memory"),
    }
}

pub fn free_frame(p: usize) {
    if p == 0 || (p & (PAGE_SIZE - 1)) != 0 {
        return;
    }
    let f = p / PAGE_SIZE;
    let max_frames = unsafe { ((*MAX_PHYS.r() as usize) / PAGE_SIZE).min(MAX_FRAMES) };
    if f < max_frames && bit_used(f) {
        bit_set(f, false);
        unsafe {
            *FREE_FRAMES.m() += 1;
        }
    }
}

pub fn free_frames(p: usize, n: usize) {
    for i in 0..n {
        free_frame(p + i * PAGE_SIZE);
    }
}

fn zero_page(p: usize) {
    unsafe {
        ptr::write_bytes(p as *mut u8, 0, PAGE_SIZE);
    }
}

// ---- Paging ----------------------------------------------------------------

pub fn pml4_index(v: usize) -> usize {
    (v >> 39) & 0x1FF
}
pub fn pdpt_index(v: usize) -> usize {
    (v >> 30) & 0x1FF
}
pub fn pd_index(v: usize) -> usize {
    (v >> 21) & 0x1FF
}
pub fn pt_index(v: usize) -> usize {
    (v >> 12) & 0x1FF
}

unsafe fn table_entry(table: usize, idx: usize) -> *mut u64 {
    unsafe { (table as *mut u64).add(idx) }
}

/// Map a 2 MiB huge page in the given PML4.
pub fn map_huge(pml4: usize, vaddr: usize, paddr: usize, flags: u64) {
    unsafe {
        let e4 = table_entry(pml4, pml4_index(vaddr));
        if (*e4 & PTE_PRESENT) == 0 {
            let t = alloc_frame();
            *e4 = (t as u64) | PTE_PRESENT | PTE_WRITE;
        }
        let pdpt = (*e4 as usize) & PTE_PHYS_MASK;
        let e3 = table_entry(pdpt, pdpt_index(vaddr));
        if (*e3 & PTE_PRESENT) == 0 {
            let t = alloc_frame();
            *e3 = (t as u64) | PTE_PRESENT | PTE_WRITE;
        }
        let pd = (*e3 as usize) & PTE_PHYS_MASK;
        let e2 = table_entry(pd, pd_index(vaddr));
        *e2 = (paddr as u64) | PTE_PRESENT | PTE_HUGE | flags;
    }
}

/// Map a 4 KiB page. Intermediate tables are allocated as needed.
pub fn map_page(pml4: usize, vaddr: usize, paddr: usize, flags: u64) {
    unsafe {
        let e4 = table_entry(pml4, pml4_index(vaddr));
        if (*e4 & PTE_PRESENT) == 0 {
            let t = alloc_frame();
            *e4 = (t as u64) | PTE_PRESENT | PTE_WRITE | PTE_USER;
        } else if flags & PTE_USER != 0 {
            *e4 |= PTE_USER;
        }
        let pdpt = (*e4 as usize) & PTE_PHYS_MASK;
        let e3 = table_entry(pdpt, pdpt_index(vaddr));
        if (*e3 & PTE_PRESENT) == 0 {
            let t = alloc_frame();
            *e3 = (t as u64) | PTE_PRESENT | PTE_WRITE | PTE_USER;
        } else if flags & PTE_USER != 0 {
            *e3 |= PTE_USER;
        }
        let pd = (*e3 as usize) & PTE_PHYS_MASK;
        let e2 = table_entry(pd, pd_index(vaddr));
        if (*e2 & PTE_PRESENT) == 0 {
            let t = alloc_frame();
            *e2 = (t as u64) | PTE_PRESENT | PTE_WRITE | PTE_USER;
        } else if flags & PTE_USER != 0 {
            *e2 |= PTE_USER;
        }
        let pt = (*e2 as usize) & PTE_PHYS_MASK;
        let e1 = table_entry(pt, pt_index(vaddr));
        *e1 = (paddr as u64) | flags;
    }
}

pub fn get_pte(pml4: usize, vaddr: usize) -> Option<u64> {
    unsafe {
        let e4 = *table_entry(pml4, pml4_index(vaddr));
        if (e4 & PTE_PRESENT) == 0 {
            return None;
        }
        let pdpt = (e4 as usize) & PAGE_MASK;
        let e3 = *table_entry(pdpt, pdpt_index(vaddr));
        if (e3 & PTE_PRESENT) == 0 {
            return None;
        }
        if (e3 & PTE_HUGE) != 0 {
            return Some(e3);
        }
        let pd = (e3 as usize) & PAGE_MASK;
        let e2 = *table_entry(pd, pd_index(vaddr));
        if (e2 & PTE_PRESENT) == 0 {
            return None;
        }
        if (e2 & PTE_HUGE) != 0 {
            return Some(e2);
        }
        let pt = (e2 as usize) & PAGE_MASK;
        let e1 = *table_entry(pt, pt_index(vaddr));
        if (e1 & PTE_PRESENT) == 0 {
            return None;
        }
        Some(e1)
    }
}

pub fn unmap_page(pml4: usize, vaddr: usize) -> Option<usize> {
    unsafe {
        let e4 = *table_entry(pml4, pml4_index(vaddr));
        if (e4 & PTE_PRESENT) == 0 {
            return None;
        }
        let pdpt = (e4 as usize) & PAGE_MASK;
        let e3 = *table_entry(pdpt, pdpt_index(vaddr));
        if (e3 & PTE_PRESENT) == 0 {
            return None;
        }
        let pd = (e3 as usize) & PAGE_MASK;
        let e2 = *table_entry(pd, pd_index(vaddr));
        if (e2 & PTE_PRESENT) == 0 {
            return None;
        }
        let pt = (e2 as usize) & PAGE_MASK;
        let e1 = table_entry(pt, pt_index(vaddr));
        if (*e1 & PTE_PRESENT) == 0 {
            return None;
        }
        let phys = (*e1 as usize) & PTE_PHYS_MASK;
        *e1 = 0;
        Some(phys)
    }
}

pub fn kernel_pml4() -> usize {
    unsafe { *KERNEL_PML4.r() as usize }
}

pub fn init_paging() -> usize {
    let pml4 = alloc_frame();
    let map_end = {
        let mp = max_phys() as usize;
        let fb_end = crate::BOOT_FB_END.load(core::sync::atomic::Ordering::Relaxed) as usize;
        mp.max(fb_end).max(0x1000_0000)
    };
    let map_end = (map_end + HUGE_SIZE - 1) & !(HUGE_SIZE - 1);
    let mut a = 0usize;
    while a < map_end {
        map_huge(pml4, a, a, PTE_WRITE);
        a += HUGE_SIZE;
    }
    unsafe {
        *KERNEL_PML4.m() = pml4 as u64;
    }
    cpu::write_cr3(pml4 as u64);
    pml4
}

pub fn new_user_pml4() -> usize {
    let pml4 = alloc_frame();
    unsafe {
        let src = kernel_pml4() as *const u64;
        let dst = pml4 as *mut u64;
        // Copy kernel identity map entries (PML4 0..4 covers 2 TiB).
        for i in 0..4 {
            *dst.add(i) = *src.add(i);
        }
        // User slots (PML4 8..) start empty.
    }
    pml4
}

pub fn map_user_page(pml4: usize, vaddr: usize, paddr: usize, writable: bool, executable: bool) {
    let mut flags = PTE_PRESENT | PTE_USER;
    if writable {
        flags |= PTE_WRITE;
    }
    if !executable {
        flags |= PTE_NX;
    }
    map_page(pml4, vaddr, paddr, flags);
}

/// Free all user-space pages and user page tables of a process address space.
pub fn free_user_space(pml4: usize) {
    unsafe {
        for i4 in 8..512 {
            let e4 = *table_entry(pml4, i4);
            if (e4 & PTE_PRESENT) == 0 {
                continue;
            }
            let pdpt = (e4 as usize) & PAGE_MASK;
            for i3 in 0..512 {
                let e3 = *table_entry(pdpt, i3);
                if (e3 & PTE_PRESENT) == 0 {
                    continue;
                }
                let pd = (e3 as usize) & PAGE_MASK;
                for i2 in 0..512 {
                    let e2 = *table_entry(pd, i2);
                    if (e2 & PTE_PRESENT) == 0 {
                        continue;
                    }
                    let pt = (e2 as usize) & PAGE_MASK;
                    for i1 in 0..512 {
                        let e1 = *table_entry(pt, i1);
                        if (e1 & PTE_PRESENT) != 0 {
                            free_frame((e1 as usize) & PTE_PHYS_MASK);
                        }
                    }
                    free_frame(pt);
                }
                free_frame(pd);
            }
            free_frame(pdpt);
        }
        free_frame(pml4);
    }
}

// ---- Kernel heap -----------------------------------------------------------

#[repr(C)]
#[repr(C)]
struct Block {
    /// Total block size in bytes (header + payload); low bit is the used flag.
    size: usize,
    next: *mut Block,
}

const BLOCK_HDR: usize = core::mem::size_of::<Block>();
const USED_BIT: usize = 1;

impl Block {
    unsafe fn is_used(b: *mut Block) -> bool {
        unsafe { ((*b).size & USED_BIT) != 0 }
    }
    unsafe fn raw_size(b: *mut Block) -> usize {
        unsafe { (*b).size & !USED_BIT }
    }
    unsafe fn set_used(b: *mut Block, used: bool) {
        unsafe {
            let raw = (*b).size & !USED_BIT;
            (*b).size = raw | if used { USED_BIT } else { 0 };
        }
    }
    unsafe fn set_size(b: *mut Block, size: usize) {
        unsafe {
            let used = (*b).size & USED_BIT;
            (*b).size = size | used;
        }
    }
}

struct HeapAlloc;

unsafe impl GlobalAlloc for HeapAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { heap_alloc(layout.size(), layout.align()) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        unsafe { heap_free(ptr) }
    }
}

#[global_allocator]
static GLOBAL_ALLOC: HeapAlloc = HeapAlloc;

static HEAP_START: Global<usize> = Global::new(0);
static HEAP_SIZE: Global<usize> = Global::new(0);

pub fn init_heap() {
    unsafe {
        let mut size = 32 * 1024 * 1024usize;
        let mut base = 0usize;
        loop {
            if let Some(p) = alloc_scan(size / PAGE_SIZE) {
                base = p;
                break;
            }
            size /= 2;
            if size < 256 * 1024 {
                panic!("cannot allocate kernel heap");
            }
        }
        *HEAP_START.m() = base;
        *HEAP_SIZE.m() = size;
        let b = base as *mut Block;
        (*b).size = size;
        (*b).next = ptr::null_mut();
        *HEAP_INIT.m() = true;
    }
}

unsafe fn heap_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe {
        if !*HEAP_INIT.r() {
            return ptr::null_mut();
        }
        let align = align.max(16);
        let size = (size.max(1) + 15) & !15;
        let mut cur = *HEAP_START.r() as *mut Block;
        while !cur.is_null() {
            if !Block::is_used(cur) {
                let block_size = Block::raw_size(cur);
                let data = cur as usize + BLOCK_HDR;
                let aligned = (data + align - 1) & !(align - 1);
                let overhead = aligned - data;
                let need = overhead + size;
                let total = BLOCK_HDR + need;
                if block_size >= total + BLOCK_HDR + 32 {
                    // Split off a new free block at the tail.
                    let new_block = cur as usize + total;
                    let nb = new_block as *mut Block;
                    Block::set_size(nb, block_size - total);
                    Block::set_used(nb, false);
                    (*nb).next = (*cur).next;
                    (*cur).next = nb;
                    Block::set_size(cur, total);
                    Block::set_used(cur, true);
                    return aligned as *mut u8;
                }
                if block_size >= total {
                    Block::set_used(cur, true);
                    return aligned as *mut u8;
                }
            }
            cur = (*cur).next;
        }
        ptr::null_mut()
    }
}

unsafe fn heap_free(ptr: *mut u8) {
    unsafe {
        if ptr.is_null() || !*HEAP_INIT.r() {
            return;
        }
        let heap_start = *HEAP_START.r();
        let heap_end = heap_start + *HEAP_SIZE.r();
        let p = ptr as usize;
        if p < heap_start || p >= heap_end {
            return;
        }
        let mut cur = heap_start as *mut Block;
        let mut target: *mut Block = ptr::null_mut();
        while !cur.is_null() {
            let data_start = cur as usize + BLOCK_HDR;
            let block_end = cur as usize + Block::raw_size(cur);
            if p >= data_start && p < block_end {
                target = cur;
                break;
            }
            cur = (*cur).next;
        }
        if target.is_null() {
            return;
        }
        Block::set_used(target, false);
        // Coalesce with the following block if it is free.
        let next = (*target).next;
        if !next.is_null() && !Block::is_used(next) {
            let merged = Block::raw_size(target) + Block::raw_size(next);
            Block::set_size(target, merged);
            (*target).next = (*next).next;
        }
        // Coalesce with the preceding block if it is free.
        let mut prev = heap_start as *mut Block;
        while !prev.is_null() && (*prev).next != target {
            prev = (*prev).next;
        }
        if !prev.is_null() && !Block::is_used(prev) {
            let merged = Block::raw_size(prev) + Block::raw_size(target);
            Block::set_size(prev, merged);
            (*prev).next = (*target).next;
        }
    }
}

pub fn heap_usage() -> (usize, usize) {
    unsafe {
        let mut used = 0usize;
        let mut cur = *HEAP_START.r() as *mut Block;
        while !cur.is_null() {
            if Block::is_used(cur) {
                used += Block::raw_size(cur);
            }
            cur = (*cur).next;
        }
        (used, *HEAP_SIZE.r())
    }
}

pub fn kernel_cr3() -> u64 {
    unsafe { *KERNEL_PML4.r() }
}

pub fn invlpg(vaddr: usize) {
    unsafe {
        asm!("invlpg [{}]", in(reg) vaddr, options(nostack));
    }
}

