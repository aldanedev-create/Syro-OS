//! ELF relocation processing
//!
//! This module handles relocations for dynamically linked executables.

use crate::{LoadedExecutable, LoaderResult, LoaderError};
use crate::elf::{DynamicEntry, ProgramHeader, DT_NULL, DT_RELA, DT_RELASZ, DT_RELAENT};
use core::mem;
use core::ptr;
use core::slice;

/// ELF relocation entry (R_X86_64_*)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RelocationEntry {
    /// Offset to relocate
    pub r_offset: u64,
    /// Info (symbol index and relocation type)
    pub r_info: u64,
    /// Addend
    pub r_addend: i64,
}

impl RelocationEntry {
    /// Get the relocation type
    pub fn r_type(&self) -> u32 {
        (self.r_info & 0xFFFFFFFF) as u32
    }

    /// Get the symbol index
    pub fn r_sym(&self) -> u32 {
        (self.r_info >> 32) as u32
    }

    /// Check if this is a relative relocation
    pub fn is_relative(&self) -> bool {
        self.r_type() == R_X86_64_RELATIVE
    }

    /// Check if this is a global offset table relocation
    pub fn is_got(&self) -> bool {
        matches!(self.r_type(), R_X86_64_GLOB_DAT | R_X86_64_JUMP_SLOT)
    }
}

/// Relocation types for x86_64
pub const R_X86_64_NONE: u32 = 0;
pub const R_X86_64_64: u32 = 1;
pub const R_X86_64_PC32: u32 = 2;
pub const R_X86_64_GOT32: u32 = 3;
pub const R_X86_64_PLT32: u32 = 4;
pub const R_X86_64_COPY: u32 = 5;
pub const R_X86_64_GLOB_DAT: u32 = 6;
pub const R_X86_64_JUMP_SLOT: u32 = 7;
pub const R_X86_64_RELATIVE: u32 = 8;
pub const R_X86_64_GOTPCREL: u32 = 9;
pub const R_X86_64_32: u32 = 10;
pub const R_X86_64_32S: u32 = 11;
pub const R_X86_64_16: u32 = 12;
pub const R_X86_64_PC16: u32 = 13;
pub const R_X86_64_8: u32 = 14;
pub const R_X86_64_PC8: u32 = 15;
pub const R_X86_64_DTPMOD64: u32 = 16;
pub const R_X86_64_DTPOFF64: u32 = 17;
pub const R_X86_64_TPOFF64: u32 = 18;
pub const R_X86_64_TLSGD: u32 = 19;
pub const R_X86_64_TLSLD: u32 = 20;
pub const R_X86_64_DTPOFF32: u32 = 21;
pub const R_X86_64_GOTTPOFF: u32 = 22;
pub const R_X86_64_TPOFF32: u32 = 23;
pub const R_X86_64_PC64: u32 = 24;
pub const R_X86_64_GOTOFF64: u32 = 25;
pub const R_X86_64_GOTPC32: u32 = 26;
pub const R_X86_64_GOT64: u32 = 27;
pub const R_X86_64_GOTPCREL64: u32 = 28;
pub const R_X86_64_GOTPC64: u32 = 29;
pub const R_X86_64_GOTPLT64: u32 = 30;
pub const R_X86_64_PLTOFF64: u32 = 31;

/// Process relocations for the loaded executable
pub fn process_relocations(
    loaded: &LoadedExecutable,
    dyn_entries: &[DynamicEntry],
) -> LoaderResult<()> {
    log::debug!("Processing relocations");

    // Find the relocation table
    let mut rela_addr: u64 = 0;
    let mut rela_size: u64 = 0;
    let mut rela_ent: u64 = mem::size_of::<RelocationEntry>() as u64;

    for entry in dyn_entries {
        match entry.d_tag {
            DT_RELA => rela_addr = entry.d_val,
            DT_RELASZ => rela_size = entry.d_val,
            DT_RELAENT => rela_ent = entry.d_val,
            DT_NULL => break,
            _ => {}
        }
    }

    if rela_addr == 0 || rela_size == 0 {
        // No relocations to process
        return Ok(());
    }

    // Calculate the base address for relocation
    let base = loaded.base;

    // Process each relocation
    let count = (rela_size / rela_ent) as usize;
    let relocs = unsafe {
        let ptr = (base + (rela_addr - loaded.base)) as *const RelocationEntry;
        slice::from_raw_parts(ptr, count)
    };

    for reloc in relocs {
        apply_relocation(reloc, base)?;
    }

    log::debug!("Processed {} relocations", count);
    Ok(())
}

/// Apply a single relocation
fn apply_relocation(reloc: &RelocationEntry, base: u64) -> LoaderResult<()> {
    let offset = (base + (reloc.r_offset - base)) as *mut u64;

    match reloc.r_type() {
        R_X86_64_RELATIVE => {
            // Relative relocation
            unsafe {
                *offset = (base + reloc.r_addend as u64) - base;
            }
        }
        R_X86_64_GLOB_DAT | R_X86_64_JUMP_SLOT => {
            // GOT relocation
            // TODO: Resolve symbol
            unsafe {
                *offset = 0;
            }
        }
        R_X86_64_64 => {
            // 64-bit relocation
            unsafe {
                *offset = reloc.r_addend as u64 + base;
            }
        }
        R_X86_64_PC32 => {
            // PC-relative relocation
            let value = reloc.r_addend as u64 + base;
            let pc = reloc.r_offset;
            let diff = (value as i64).wrapping_sub(pc as i64);
            unsafe {
                *((offset as *mut u32)) = diff as u32;
            }
        }
        R_X86_64_NONE => {
            // No operation
        }
        _ => {
            log::warn!("Unsupported relocation type: {}", reloc.r_type());
            return Err(LoaderError::InvalidRelocation);
        }
    }

    Ok(())
}

/// Resolve a symbol
pub fn resolve_symbol(name: &str) -> Option<u64> {
    // TODO: Implement symbol resolution from dynamic libraries
    log::debug!("Resolving symbol: {}", name);
    None
}

/// Get the relocation type name
pub fn relocation_type_name(r_type: u32) -> &'static str {
    match r_type {
        R_X86_64_NONE => "R_X86_64_NONE",
        R_X86_64_64 => "R_X86_64_64",
        R_X86_64_PC32 => "R_X86_64_PC32",
        R_X86_64_GOT32 => "R_X86_64_GOT32",
        R_X86_64_PLT32 => "R_X86_64_PLT32",
        R_X86_64_COPY => "R_X86_64_COPY",
        R_X86_64_GLOB_DAT => "R_X86_64_GLOB_DAT",
        R_X86_64_JUMP_SLOT => "R_X86_64_JUMP_SLOT",
        R_X86_64_RELATIVE => "R_X86_64_RELATIVE",
        R_X86_64_GOTPCREL => "R_X86_64_GOTPCREL",
        R_X86_64_32 => "R_X86_64_32",
        R_X86_64_32S => "R_X86_64_32S",
        R_X86_64_16 => "R_X86_64_16",
        R_X86_64_PC16 => "R_X86_64_PC16",
        R_X86_64_8 => "R_X86_64_8",
        R_X86_64_PC8 => "R_X86_64_PC8",
        R_X86_64_DTPMOD64 => "R_X86_64_DTPMOD64",
        R_X86_64_DTPOFF64 => "R_X86_64_DTPOFF64",
        R_X86_64_TPOFF64 => "R_X86_64_TPOFF64",
        R_X86_64_TLSGD => "R_X86_64_TLSGD",
        R_X86_64_TLSLD => "R_X86_64_TLSLD",
        R_X86_64_DTPOFF32 => "R_X86_64_DTPOFF32",
        R_X86_64_GOTTPOFF => "R_X86_64_GOTTPOFF",
        R_X86_64_TPOFF32 => "R_X86_64_TPOFF32",
        R_X86_64_PC64 => "R_X86_64_PC64",
        R_X86_64_GOTOFF64 => "R_X86_64_GOTOFF64",
        R_X86_64_GOTPC32 => "R_X86_64_GOTPC32",
        R_X86_64_GOT64 => "R_X86_64_GOT64",
        R_X86_64_GOTPCREL64 => "R_X86_64_GOTPCREL64",
        R_X86_64_GOTPC64 => "R_X86_64_GOTPC64",
        R_X86_64_GOTPLT64 => "R_X86_64_GOTPLT64",
        R_X86_64_PLTOFF64 => "R_X86_64_PLTOFF64",
        _ => "R_X86_64_UNKNOWN",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_relocation_type_name() {
        assert_eq!(relocation_type_name(R_X86_64_NONE), "R_X86_64_NONE");
        assert_eq!(relocation_type_name(R_X86_64_64), "R_X86_64_64");
        assert_eq!(relocation_type_name(R_X86_64_RELATIVE), "R_X86_64_RELATIVE");
        assert_eq!(relocation_type_name(999), "R_X86_64_UNKNOWN");
    }

    #[test]
    fn test_relocation_entry() {
        let reloc = RelocationEntry {
            r_offset: 0x1000,
            r_info: (1 << 32) | R_X86_64_64,
            r_addend: 0,
        };
        assert_eq!(reloc.r_type(), R_X86_64_64);
        assert_eq!(reloc.r_sym(), 1);
        assert!(!reloc.is_relative());
    }
}