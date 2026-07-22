//! ELF (Executable and Linkable Format) loader for UEFI
//!
//! This module provides functionality to load and parse ELF binaries
//! for the Syro OS kernel.

use core::slice;
use core::mem;
use core::ptr;

use uefi::prelude::*;
use uefi::table::boot::{BootServices, MemoryType};
use uefi::proto::media::file::File;

/// ELF header (64-bit)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Elf64Header {
    /// Magic number and ELF identification
    pub ident: [u8; 16],
    /// ELF file type
    pub e_type: u16,
    /// Target architecture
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

impl Elf64Header {
    /// Check if the ELF header is valid
    pub fn is_valid(&self) -> bool {
        // Check magic number
        self.ident[0] == 0x7f
            && self.ident[1] == b'E'
            && self.ident[2] == b'L'
            && self.ident[3] == b'F'
            // Check ELF class (64-bit)
            && self.ident[4] == 2
            // Check data encoding (little-endian)
            && self.ident[5] == 1
            // Check ELF version
            && self.ident[6] == 1
            // Check ABI
            && self.ident[7] == 0
    }

    /// Get the entry point address
    pub fn entry_point(&self) -> u64 {
        self.e_entry
    }

    /// Get the number of program headers
    pub fn program_header_count(&self) -> usize {
        self.e_phnum as usize
    }

    /// Get the program header offset
    pub fn program_header_offset(&self) -> usize {
        self.e_phoff as usize
    }

    /// Get the program header entry size
    pub fn program_header_entry_size(&self) -> usize {
        self.e_phentsize as usize
    }
}

/// ELF program header (64-bit)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Elf64ProgramHeader {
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

impl Elf64ProgramHeader {
    /// Check if this is a loadable segment
    pub fn is_loadable(&self) -> bool {
        self.p_type == 1 // PT_LOAD
    }

    /// Check if the segment is executable
    pub fn is_executable(&self) -> bool {
        (self.p_flags & 0x1) != 0 // PF_X
    }

    /// Check if the segment is writable
    pub fn is_writable(&self) -> bool {
        (self.p_flags & 0x2) != 0 // PF_W
    }

    /// Check if the segment is readable
    pub fn is_readable(&self) -> bool {
        (self.p_flags & 0x4) != 0 // PF_R
    }
}

/// Loaded kernel image
#[derive(Debug)]
pub struct LoadedKernel {
    /// Entry point address
    pub entry_point: u64,
    /// Physical address where kernel is loaded
    pub physical_address: u64,
    /// Size of the loaded kernel
    pub size: usize,
    /// Kernel memory type
    pub memory_type: MemoryType,
}

/// Load an ELF kernel from a file
pub fn load_elf_kernel(
    boot_services: &BootServices,
    file: &mut File,
) -> Result<LoadedKernel, &'static str> {
    // Read the ELF header
    let mut header_data = [0u8; mem::size_of::<Elf64Header>()];
    file.read(&mut header_data)
        .map_err(|_| "Failed to read ELF header")?;

    let header = unsafe {
        ptr::read_unaligned(header_data.as_ptr() as *const Elf64Header)
    };

    // Validate the ELF header
    if !header.is_valid() {
        return Err("Invalid ELF header");
    }

    // Check architecture (x86_64)
    if header.e_machine != 0x3e {
        return Err("Unsupported architecture");
    }

    // Allocate memory for program headers
    let ph_count = header.program_header_count();
    let ph_size = header.program_header_entry_size();
    let ph_offset = header.program_header_offset();

    let mut ph_data = vec![0u8; ph_count * ph_size];
    file.seek(ph_offset as u64)
        .map_err(|_| "Failed to seek to program headers")?;
    file.read(&mut ph_data)
        .map_err(|_| "Failed to read program headers")?;

    // Parse program headers
    let mut max_end = 0u64;
    let mut entry_point = header.entry_point();

    // First pass: find the loadable segments
    let mut segments = Vec::new();
    for i in 0..ph_count {
        let offset = i * ph_size;
        let ph = unsafe {
            ptr::read_unaligned(ph_data[offset..offset + ph_size].as_ptr() as *const Elf64ProgramHeader)
        };

        if ph.is_loadable() {
            let end = ph.p_vaddr + ph.p_memsz;
            if end > max_end {
                max_end = end;
            }
            segments.push(ph);
        }
    }

    // Allocate memory for the kernel
    let kernel_size = max_end as usize;
    let memory_type = MemoryType::LOADER_DATA;

    let kernel_address = boot_services
        .allocate_pages(
            uefi::table::boot::AllocateType::AnyPages,
            memory_type,
            (kernel_size + 0x1000 - 1) / 0x1000,
        )
        .map_err(|_| "Failed to allocate kernel memory")?;

    // Second pass: load segments into memory
    for ph in &segments {
        let dest_addr = (kernel_address + (ph.p_vaddr & !0x1000)) as *mut u8;
        let dest_offset = ph.p_vaddr & 0xfff;

        // Read segment from file
        let mut segment_data = vec![0u8; ph.p_filesz as usize];
        file.seek(ph.p_offset)
            .map_err(|_| "Failed to seek to segment")?;
        file.read(&mut segment_data)
            .map_err(|_| "Failed to read segment")?;

        // Copy segment to destination
        let dest = unsafe {
            slice::from_raw_parts_mut(
                dest_addr.add(dest_offset as usize),
                ph.p_filesz as usize,
            )
        };
        dest.copy_from_slice(&segment_data);

        // Zero out bss section (memory - file size)
        if ph.p_memsz > ph.p_filesz {
            let bss_start = dest_addr.add(dest_offset as usize + ph.p_filesz as usize);
            let bss_size = (ph.p_memsz - ph.p_filesz) as usize;
            unsafe {
                ptr::write_bytes(bss_start, 0, bss_size);
            }
        }
    }

    Ok(LoadedKernel {
        entry_point,
        physical_address: kernel_address,
        size: kernel_size,
        memory_type,
    })
}

/// Verify kernel integrity using SHA-256
#[cfg(feature = "secure-boot")]
pub fn verify_kernel(
    file: &mut File,
    signature: &[u8],
) -> Result<(), &'static str> {
    use sha2::{Sha256, Digest};

    // Read entire kernel
    let file_info = file.get_info::<uefi::proto::media::file::FileInfo>(&mut [0u8; 1024])
        .map_err(|_| "Failed to get file info")?;

    let file_size = file_info.file_size() as usize;
    let mut kernel_data = vec![0u8; file_size];
    file.seek(0).map_err(|_| "Failed to seek to start")?;
    file.read(&mut kernel_data).map_err(|_| "Failed to read kernel")?;

    // Calculate hash
    let mut hasher = Sha256::new();
    hasher.update(&kernel_data);
    let hash = hasher.finalize();

    // Compare with signature
    // Note: This is a simplified verification. Real implementation would use RSA/Ed25519
    if hash.as_slice() != signature {
        return Err("Kernel signature verification failed");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_elf_header_size() {
        assert_eq!(mem::size_of::<Elf64Header>(), 64);
    }

    #[test]
    fn test_program_header_size() {
        assert_eq!(mem::size_of::<Elf64ProgramHeader>(), 56);
    }

    #[test]
    fn test_elf_header_validation() {
        let mut header = Elf64Header {
            ident: [0; 16],
            e_type: 0,
            e_machine: 0,
            e_version: 0,
            e_entry: 0,
            e_phoff: 0,
            e_shoff: 0,
            e_flags: 0,
            e_ehsize: 0,
            e_phentsize: 0,
            e_phnum: 0,
            e_shentsize: 0,
            e_shnum: 0,
            e_shstrndx: 0,
        };

        // Set valid ELF magic
        header.ident[0] = 0x7f;
        header.ident[1] = b'E';
        header.ident[2] = b'L';
        header.ident[3] = b'F';
        header.ident[4] = 2; // 64-bit
        header.ident[5] = 1; // Little-endian
        header.ident[6] = 1; // Version
        header.ident[7] = 0; // System V

        assert!(header.is_valid());

        // Invalid magic
        header.ident[0] = 0x00;
        assert!(!header.is_valid());
    }
}