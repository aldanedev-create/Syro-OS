//! ELF (Executable and Linkable Format) parsing
//!
//! This module provides functionality to parse and validate ELF files.

use crate::LoaderResult;
use crate::LoaderError;
use core::mem;
use core::ptr;
use core::slice;

/// ELF magic number
pub const ELF_MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];

/// ELF class (64-bit)
pub const ELFCLASS64: u8 = 2;

/// ELF data encoding (little-endian)
pub const ELFDATA2LSB: u8 = 1;

/// ELF version
pub const EV_CURRENT: u32 = 1;

/// ELF machine types
pub const EM_X86_64: u16 = 0x3E;
pub const EM_AARCH64: u16 = 0xB7;
pub const EM_RISCV: u16 = 0xF3;

/// ELF program header types
pub const PT_NULL: u32 = 0;
pub const PT_LOAD: u32 = 1;
pub const PT_DYNAMIC: u32 = 2;
pub const PT_INTERP: u32 = 3;
pub const PT_NOTE: u32 = 4;
pub const PT_PHDR: u32 = 6;
pub const PT_TLS: u32 = 7;

/// ELF program header flags
pub const PF_X: u32 = 0x1;
pub const PF_W: u32 = 0x2;
pub const PF_R: u32 = 0x4;

/// ELF dynamic tags
pub const DT_NULL: i64 = 0;
pub const DT_NEEDED: i64 = 1;
pub const DT_PLTRELSZ: i64 = 2;
pub const DT_PLTGOT: i64 = 3;
pub const DT_HASH: i64 = 4;
pub const DT_STRTAB: i64 = 5;
pub const DT_SYMTAB: i64 = 6;
pub const DT_RELA: i64 = 7;
pub const DT_RELASZ: i64 = 8;
pub const DT_RELAENT: i64 = 9;
pub const DT_STRSZ: i64 = 10;
pub const DT_SYMENT: i64 = 11;
pub const DT_INIT: i64 = 12;
pub const DT_FINI: i64 = 13;
pub const DT_SONAME: i64 = 14;
pub const DT_RPATH: i64 = 15;
pub const DT_SYMBOLIC: i64 = 16;
pub const DT_REL: i64 = 17;
pub const DT_RELSZ: i64 = 18;
pub const DT_RELENT: i64 = 19;
pub const DT_PLTREL: i64 = 20;
pub const DT_DEBUG: i64 = 21;
pub const DT_TEXTREL: i64 = 22;
pub const DT_JMPREL: i64 = 23;
pub const DT_BIND_NOW: i64 = 24;
pub const DT_INIT_ARRAY: i64 = 25;
pub const DT_FINI_ARRAY: i64 = 26;
pub const DT_INIT_ARRAYSZ: i64 = 27;
pub const DT_FINI_ARRAYSZ: i64 = 28;
pub const DT_RUNPATH: i64 = 29;
pub const DT_FLAGS: i64 = 30;
pub const DT_ENCODING: i64 = 32;
pub const DT_PREINIT_ARRAY: i64 = 32;
pub const DT_PREINIT_ARRAYSZ: i64 = 33;

/// ELF header (64-bit)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ElfHeader {
    /// ELF identification
    pub e_ident: [u8; 16],
    /// File type
    pub e_type: u16,
    /// Machine architecture
    pub e_machine: u16,
    /// ELF version
    pub e_version: u32,
    /// Entry point address
    pub e_entry: u64,
    /// Program header offset
    pub e_phoff: u64,
    /// Section header offset
    pub e_shoff: u64,
    /// ELF flags
    pub e_flags: u32,
    /// ELF header size
    pub e_ehsize: u16,
    /// Program header entry size
    pub e_phentsize: u16,
    /// Number of program headers
    pub e_phnum: u16,
    /// Section header entry size
    pub e_shentsize: u16,
    /// Number of section headers
    pub e_shnum: u16,
    /// Section name string table index
    pub e_shstrndx: u16,
}

impl ElfHeader {
    /// Check if the ELF header is valid
    pub fn is_valid(&self) -> bool {
        // Check magic
        self.e_ident[0] == ELF_MAGIC[0]
            && self.e_ident[1] == ELF_MAGIC[1]
            && self.e_ident[2] == ELF_MAGIC[2]
            && self.e_ident[3] == ELF_MAGIC[3]
            // Check class (64-bit)
            && self.e_ident[4] == ELFCLASS64
            // Check data encoding (little-endian)
            && self.e_ident[5] == ELFDATA2LSB
            // Check version
            && self.e_ident[6] == EV_CURRENT as u8
            // Check ABI (0 = System V)
            && self.e_ident[7] == 0
    }

    /// Get the entry point address
    pub fn entry(&self) -> u64 {
        self.e_entry
    }

    /// Get the number of program headers
    pub fn phnum(&self) -> u16 {
        self.e_phnum
    }

    /// Get the program header offset
    pub fn phoff(&self) -> u64 {
        self.e_phoff
    }

    /// Get the program header entry size
    pub fn phentsize(&self) -> u16 {
        self.e_phentsize
    }
}

/// ELF program header (64-bit)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ProgramHeader {
    /// Segment type
    pub p_type: u32,
    /// Segment flags
    pub p_flags: u32,
    /// Segment offset in file
    pub p_offset: u64,
    /// Segment virtual address
    pub p_vaddr: u64,
    /// Segment physical address
    pub p_paddr: u64,
    /// Segment size in file
    pub p_filesz: u64,
    /// Segment size in memory
    pub p_memsz: u64,
    /// Segment alignment
    pub p_align: u64,
}

impl ProgramHeader {
    /// Check if this is a loadable segment
    pub fn is_loadable(&self) -> bool {
        self.p_type == PT_LOAD
    }

    /// Check if this is the dynamic segment
    pub fn is_dynamic(&self) -> bool {
        self.p_type == PT_DYNAMIC
    }

    /// Check if this is the interpreter segment
    pub fn is_interp(&self) -> bool {
        self.p_type == PT_INTERP
    }

    /// Check if the segment is executable
    pub fn is_executable(&self) -> bool {
        (self.p_flags & PF_X) != 0
    }

    /// Check if the segment is writable
    pub fn is_writable(&self) -> bool {
        (self.p_flags & PF_W) != 0
    }

    /// Check if the segment is readable
    pub fn is_readable(&self) -> bool {
        (self.p_flags & PF_R) != 0
    }
}

/// ELF dynamic entry
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DynamicEntry {
    /// Dynamic tag
    pub d_tag: i64,
    /// Dynamic value
    pub d_val: u64,
}

impl DynamicEntry {
    /// Check if this is the null terminator
    pub fn is_null(&self) -> bool {
        self.d_tag == DT_NULL
    }

    /// Get the dynamic tag name
    pub fn tag_name(&self) -> &'static str {
        match self.d_tag {
            DT_NULL => "DT_NULL",
            DT_NEEDED => "DT_NEEDED",
            DT_PLTRELSZ => "DT_PLTRELSZ",
            DT_PLTGOT => "DT_PLTGOT",
            DT_HASH => "DT_HASH",
            DT_STRTAB => "DT_STRTAB",
            DT_SYMTAB => "DT_SYMTAB",
            DT_RELA => "DT_RELA",
            DT_RELASZ => "DT_RELASZ",
            DT_RELAENT => "DT_RELAENT",
            DT_STRSZ => "DT_STRSZ",
            DT_SYMENT => "DT_SYMENT",
            DT_INIT => "DT_INIT",
            DT_FINI => "DT_FINI",
            DT_SONAME => "DT_SONAME",
            DT_RPATH => "DT_RPATH",
            DT_SYMBOLIC => "DT_SYMBOLIC",
            DT_REL => "DT_REL",
            DT_RELSZ => "DT_RELSZ",
            DT_RELENT => "DT_RELENT",
            DT_PLTREL => "DT_PLTREL",
            DT_DEBUG => "DT_DEBUG",
            DT_TEXTREL => "DT_TEXTREL",
            DT_JMPREL => "DT_JMPREL",
            DT_BIND_NOW => "DT_BIND_NOW",
            DT_INIT_ARRAY => "DT_INIT_ARRAY",
            DT_FINI_ARRAY => "DT_FINI_ARRAY",
            DT_INIT_ARRAYSZ => "DT_INIT_ARRAYSZ",
            DT_FINI_ARRAYSZ => "DT_FINI_ARRAYSZ",
            DT_RUNPATH => "DT_RUNPATH",
            DT_FLAGS => "DT_FLAGS",
            DT_PREINIT_ARRAY => "DT_PREINIT_ARRAY",
            DT_PREINIT_ARRAYSZ => "DT_PREINIT_ARRAYSZ",
            _ => "DT_UNKNOWN",
        }
    }
}

/// Parse the ELF header
pub fn parse_header(data: &[u8]) -> LoaderResult<ElfHeader> {
    if data.len() < mem::size_of::<ElfHeader>() {
        return Err(LoaderError::InvalidElf);
    }

    let header = unsafe {
        ptr::read_unaligned(data.as_ptr() as *const ElfHeader)
    };

    if !header.is_valid() {
        return Err(LoaderError::InvalidElf);
    }

    Ok(header)
}

/// Validate the ELF header
pub fn validate_header(header: &ElfHeader) -> LoaderResult<()> {
    if !header.is_valid() {
        return Err(LoaderError::InvalidElf);
    }

    // Check architecture
    match header.e_machine {
        EM_X86_64 | EM_AARCH64 | EM_RISCV => Ok(()),
        _ => Err(LoaderError::UnsupportedArch),
    }
}

/// Parse program headers
pub fn parse_program_headers(data: &[u8], header: &ElfHeader) -> LoaderResult<Vec<ProgramHeader>> {
    let phnum = header.phnum() as usize;
    let phoff = header.phoff() as usize;
    let phentsize = header.phentsize() as usize;

    if phnum == 0 {
        return Ok(Vec::new());
    }

    let phdr_size = phnum * phentsize;
    if data.len() < phoff + phdr_size {
        return Err(LoaderError::InvalidElf);
    }

    let phdr_data = &data[phoff..phoff + phdr_size];
    let mut headers = Vec::with_capacity(phnum);

    for i in 0..phnum {
        let offset = i * phentsize;
        if offset + mem::size_of::<ProgramHeader>() > phdr_data.len() {
            return Err(LoaderError::InvalidElf);
        }

        let phdr = unsafe {
            ptr::read_unaligned(phdr_data[offset..].as_ptr() as *const ProgramHeader)
        };
        headers.push(phdr);
    }

    Ok(headers)
}

/// Find the dynamic section
pub fn find_dynamic_section(phdrs: &[ProgramHeader]) -> Option<usize> {
    phdrs.iter()
        .position(|phdr| phdr.is_dynamic())
}

/// Find the interpreter path
pub fn find_interpreter<'a>(data: &'a [u8], phdrs: &[ProgramHeader]) -> Option<&'a str> {
    for phdr in phdrs {
        if phdr.is_interp() {
            let offset = phdr.p_offset as usize;
            let size = phdr.p_filesz as usize;
            if offset + size <= data.len() {
                let interp_data = &data[offset..offset + size];
                if let Ok(path) = core::str::from_utf8(interp_data) {
                    // Remove null terminator
                    return Some(path.trim_end_matches('\0'));
                }
            }
        }
    }
    None
}

/// Parse dynamic entries
pub fn parse_dynamic_entries(data: &[u8], phdr: &ProgramHeader) -> LoaderResult<Vec<DynamicEntry>> {
    let offset = phdr.p_offset as usize;
    let size = phdr.p_filesz as usize;

    if offset + size > data.len() {
        return Err(LoaderError::InvalidElf);
    }

    let dyn_data = &data[offset..offset + size];
    let entry_size = mem::size_of::<DynamicEntry>();
    let count = size / entry_size;

    let mut entries = Vec::with_capacity(count);
    let mut pos = 0;

    while pos + entry_size <= dyn_data.len() {
        let entry = unsafe {
            ptr::read_unaligned(dyn_data[pos..].as_ptr() as *const DynamicEntry)
        };
        entries.push(entry);
        if entry.is_null() {
            break;
        }
        pos += entry_size;
    }

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_elf_header_size() {
        assert_eq!(mem::size_of::<ElfHeader>(), 64);
    }

    #[test]
    fn test_program_header_size() {
        assert_eq!(mem::size_of::<ProgramHeader>(), 56);
    }

    #[test]
    fn test_dynamic_entry_size() {
        assert_eq!(mem::size_of::<DynamicEntry>(), 16);
    }
}