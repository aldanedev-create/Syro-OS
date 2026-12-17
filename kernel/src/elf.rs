//! ELF64 static executable loader and user stack setup.

use alloc::string::String;
use alloc::vec::Vec;

use syro_abi::errno;

use crate::fs;
use crate::mem;

pub struct LoadedElf {
    pub entry: usize,
    pub brk_start: usize,
}

fn rd16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn rd64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([
        b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7],
    ])
}

pub fn load_elf(pml4: usize, data: &[u8]) -> Result<LoadedElf, i64> {
    if data.len() < 64 || &data[0..4] != b"\x7fELF" || data[4] != 2 || data[5] != 1 {
        return Err(-errno::INVAL);
    }
    let e_type = rd16(data, 16);
    let e_machine = rd16(data, 18);
    if e_type != 2 || e_machine != 62 {
        return Err(-errno::INVAL);
    }
    let entry = rd64(data, 24) as usize;
    let phoff = rd64(data, 32) as usize;
    let phentsize = rd16(data, 54) as usize;
    let phnum = rd16(data, 56) as usize;
    if phentsize < 56 || phoff + phnum * phentsize > data.len() {
        return Err(-errno::INVAL);
    }
    let mut max_end = 0usize;
    let mut mapped_pages = 0u32;
    for i in 0..phnum {
        let ph = phoff + i * phentsize;
        let p_type = rd32(data, ph);
        if p_type != 1 {
            continue;
        }
        let p_flags = rd32(data, ph + 4);
        let p_offset = rd64(data, ph + 8) as usize;
        let p_vaddr = rd64(data, ph + 16) as usize;
        let p_filesz = rd64(data, ph + 32) as usize;
        let p_memsz = rd64(data, ph + 40) as usize;
        if p_memsz == 0 {
            continue;
        }
        if p_vaddr < mem::USER_BASE || p_vaddr + p_memsz >= mem::USER_LIMIT {
            return Err(-errno::INVAL);
        }
        if p_offset + p_filesz > data.len() {
            return Err(-errno::INVAL);
        }
        let writable = (p_flags & 2) != 0;
        let executable = (p_flags & 1) != 0;
        let start = p_vaddr & mem::PAGE_MASK;
        let end = (p_vaddr + p_memsz + mem::PAGE_SIZE - 1) & mem::PAGE_MASK;
        let mut va = start;
        while va < end {
            match mem::get_pte(pml4, va) {
                Some(pte) => {
                    // Page already mapped by an adjacent segment: merge permissions.
                    let existing_w = (pte & mem::PTE_WRITE) != 0;
                    let existing_x = (pte & mem::PTE_NX) == 0;
                    let phys = (pte as usize) & mem::PTE_PHYS_MASK;
                    mem::map_user_page(
                        pml4,
                        va,
                        phys,
                        writable || existing_w,
                        executable || existing_x,
                    );
                }
                None => {
                    let frame = mem::alloc_frame();
                    mem::map_user_page(pml4, va, frame, writable, executable);
                    mapped_pages += 1;
                }
            }
            va += mem::PAGE_SIZE;
        }
        // Copy file bytes into the mapped pages (identity-mapped frames).
        let mut copied = 0usize;
        while copied < p_filesz {
            let va = p_vaddr + copied;
            let page = va & mem::PAGE_MASK;
            let off_in_page = va & (mem::PAGE_SIZE - 1);
            let pte = mem::get_pte(pml4, page).ok_or(-errno::FAULT)?;
            let phys = (pte as usize) & mem::PTE_PHYS_MASK;
            let n = (mem::PAGE_SIZE - off_in_page).min(p_filesz - copied);
            unsafe {
                core::ptr::copy_nonoverlapping(
                    data.as_ptr().add(p_offset + copied),
                    (phys + off_in_page) as *mut u8,
                    n,
                );
            }
            copied += n;
        }
        if p_vaddr + p_memsz > max_end {
            max_end = p_vaddr + p_memsz;
        }
    }
    if mapped_pages == 0 {
        return Err(-errno::INVAL);
    }
    let brk_start = (max_end + mem::PAGE_SIZE - 1) & mem::PAGE_MASK;
    Ok(LoadedElf { entry, brk_start })
}

/// Map the user stack and populate argv. Returns (initial_rsp, argv_ptr).
pub fn setup_stack(pml4: usize, argv: &[String]) -> Result<(usize, usize), i64> {
    let stack_bottom = mem::USER_STACK_TOP - mem::USER_STACK_SIZE;
    let mut va = stack_bottom;
    while va < mem::USER_STACK_TOP {
        let frame = mem::alloc_frame();
        mem::map_user_page(pml4, va, frame, true, false);
        va += mem::PAGE_SIZE;
    }
    let mut sp = mem::USER_STACK_TOP - 16;
    let mut ptrs: Vec<u64> = Vec::new();
    for arg in argv {
        let bytes = arg.as_bytes();
        sp -= bytes.len() + 1;
        write_user(pml4, sp, bytes)?;
        write_user(pml4, sp + bytes.len(), &[0])?;
        ptrs.push(sp as u64);
    }
    // argv pointer array, null-terminated
    let array_bytes = (ptrs.len() + 1) * 8;
    sp -= array_bytes;
    sp &= !7;
    for (i, p) in ptrs.iter().enumerate() {
        write_user(pml4, sp + i * 8, &p.to_le_bytes())?;
    }
    write_user(pml4, sp + ptrs.len() * 8, &0u64.to_le_bytes())?;
    let argv_ptr = sp;
    sp &= !0xF;
    Ok((sp, argv_ptr))
}

pub fn write_user(pml4: usize, vaddr: usize, data: &[u8]) -> Result<(), i64> {
    let mut done = 0usize;
    while done < data.len() {
        let va = vaddr + done;
        let page = va & mem::PAGE_MASK;
        let off = va & (mem::PAGE_SIZE - 1);
        let pte = mem::get_pte(pml4, page).ok_or(-errno::FAULT)?;
        if (pte & mem::PTE_USER) == 0 {
            return Err(-errno::FAULT);
        }
        let phys = (pte as usize) & mem::PTE_PHYS_MASK;
        let n = (mem::PAGE_SIZE - off).min(data.len() - done);
        unsafe {
            core::ptr::copy_nonoverlapping(data.as_ptr().add(done), (phys + off) as *mut u8, n);
        }
        done += n;
    }
    Ok(())
}

pub fn read_user(pml4: usize, vaddr: usize, out: &mut [u8]) -> Result<(), i64> {
    let mut done = 0usize;
    while done < out.len() {
        let va = vaddr + done;
        let page = va & mem::PAGE_MASK;
        let off = va & (mem::PAGE_SIZE - 1);
        let pte = mem::get_pte(pml4, page).ok_or(-errno::FAULT)?;
        if (pte & mem::PTE_USER) == 0 {
            return Err(-errno::FAULT);
        }
        let phys = (pte as usize) & mem::PTE_PHYS_MASK;
        let n = (mem::PAGE_SIZE - off).min(out.len() - done);
        unsafe {
            core::ptr::copy_nonoverlapping((phys + off) as *const u8, out.as_mut_ptr().add(done), n);
        }
        done += n;
    }
    Ok(())
}

pub fn read_user_string(pml4: usize, vaddr: usize, max: usize) -> Result<String, i64> {
    if vaddr < mem::USER_BASE || vaddr >= mem::USER_LIMIT {
        return Err(-errno::FAULT);
    }
    let mut out = Vec::new();
    let mut cur = vaddr;
    for _ in 0..max {
        let mut b = [0u8; 1];
        read_user(pml4, cur, &mut b)?;
        if b[0] == 0 {
            return String::from_utf8(out).map_err(|_| -errno::INVAL);
        }
        out.push(b[0]);
        cur += 1;
    }
    Err(-errno::INVAL)
}

/// Validate a user buffer [addr, addr+len) is mapped (and writable if requested).
pub fn user_range_ok(pml4: usize, addr: usize, len: usize, write: bool) -> bool {
    if len == 0 {
        return true;
    }
    if addr < mem::USER_BASE || addr.checked_add(len).map(|e| e > mem::USER_LIMIT).unwrap_or(true) {
        return false;
    }
    let start = addr & mem::PAGE_MASK;
    let end = (addr + len + mem::PAGE_SIZE - 1) & mem::PAGE_MASK;
    let mut va = start;
    while va < end {
        match mem::get_pte(pml4, va) {
            Some(pte) => {
                if (pte & mem::PTE_USER) == 0 {
                    return false;
                }
                if write && (pte & mem::PTE_WRITE) == 0 {
                    return false;
                }
            }
            None => return false,
        }
        va += mem::PAGE_SIZE;
    }
    true
}

pub fn load_file(pml4: usize, path: &str, argv: &[String]) -> Result<(usize, usize, usize, usize), i64> {
    let data = fs::read_file_all(path)?;
    let elf = load_elf(pml4, &data)?;
    let (rsp, argv_ptr) = setup_stack(pml4, argv)?;
    Ok((elf.entry, rsp, argv.len(), argv_ptr))
}
