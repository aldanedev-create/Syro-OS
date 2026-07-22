//! Syro OS Executable Loader
//!
//! This module loads and executes ELF binaries for the Syro OS kernel.
//! It handles:
//! - ELF parsing and validation
//! - Memory allocation for segments
//! - Relocation processing
//! - Process creation and startup

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![feature(asm_const)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use core::ptr;
use core::slice;
use core::mem;
use core::ffi::c_void;

use alloc::vec::Vec;
use alloc::string::String;

use syro_abi::{
    Pid, ProcessInfo, ProcessState, ProcessPriority,
    Errno, Result,
};
use syro_syscall::syscall;

// Module imports
mod elf;
mod process;
mod relocations;

/// Loader error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaderError {
    /// Invalid ELF file
    InvalidElf,
    /// Unsupported architecture
    UnsupportedArch,
    /// Out of memory
    OutOfMemory,
    /// Invalid segment
    InvalidSegment,
    /// Invalid relocation
    InvalidRelocation,
    /// Invalid entry point
    InvalidEntry,
    /// Permission denied
    PermissionDenied,
    /// File not found
    FileNotFound,
    /// Invalid argument
    InvalidArgument,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for LoaderError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidElf => write!(f, "Invalid ELF file"),
            Self::UnsupportedArch => write!(f, "Unsupported architecture"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::InvalidSegment => write!(f, "Invalid segment"),
            Self::InvalidRelocation => write!(f, "Invalid relocation"),
            Self::InvalidEntry => write!(f, "Invalid entry point"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::FileNotFound => write!(f, "File not found"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

/// Loader result type
pub type LoaderResult<T> = core::result::Result<T, LoaderError>;

/// Convert LoaderError to Errno
impl From<LoaderError> for Errno {
    fn from(err: LoaderError) -> Self {
        match err {
            LoaderError::InvalidElf => Errno::ENOEXEC,
            LoaderError::UnsupportedArch => Errno::ENOEXEC,
            LoaderError::OutOfMemory => Errno::ENOMEM,
            LoaderError::InvalidSegment => Errno::EINVAL,
            LoaderError::InvalidRelocation => Errno::EINVAL,
            LoaderError::InvalidEntry => Errno::EINVAL,
            LoaderError::PermissionDenied => Errno::EACCES,
            LoaderError::FileNotFound => Errno::ENOENT,
            LoaderError::InvalidArgument => Errno::EINVAL,
            LoaderError::NotImplemented => Errno::ENOSYS,
        }
    }
}

/// Loaded executable information
#[derive(Debug, Clone)]
pub struct LoadedExecutable {
    /// Entry point address
    pub entry: u64,
    /// Base address
    pub base: u64,
    /// Memory regions
    pub regions: Vec<MemoryRegion>,
    /// Program header count
    pub ph_count: usize,
    /// Dynamic section address
    pub dynamic_addr: u64,
    /// Dynamic section size
    pub dynamic_size: u64,
}

/// Memory region for loaded segments
#[derive(Debug, Clone)]
pub struct MemoryRegion {
    /// Virtual address
    pub vaddr: u64,
    /// Physical address
    pub paddr: u64,
    /// Size in memory
    pub memsz: u64,
    /// Size in file
    pub filesz: u64,
    /// Protection flags
    pub flags: u32,
    /// Segment type
    pub seg_type: SegmentType,
}

/// Segment type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentType {
    /// Loadable segment
    Load,
    /// Dynamic segment
    Dynamic,
    /// Interpreter segment
    Interp,
    /// Note segment
    Note,
    /// Program header segment
    Phdr,
    /// TLS segment
    Tls,
    /// Unknown
    Unknown,
}

/// Global loader state
pub struct LoaderState {
    /// Page size
    pub page_size: u64,
    /// Base address for loading
    pub base_addr: u64,
    /// Current process ID
    pub current_pid: Pid,
    /// Debug enabled
    pub debug: bool,
}

impl LoaderState {
    /// Create a new loader state
    pub const fn new() -> Self {
        Self {
            page_size: 4096,
            base_addr: 0x400000,
            current_pid: 0,
            debug: false,
        }
    }

    /// Align address to page boundary
    pub fn page_align(&self, addr: u64) -> u64 {
        (addr + self.page_size - 1) & !(self.page_size - 1)
    }

    /// Check if address is page aligned
    pub fn is_page_aligned(&self, addr: u64) -> bool {
        (addr & (self.page_size - 1)) == 0
    }
}

/// Global loader state
static mut LOADER_STATE: LoaderState = LoaderState::new();

/// Initialize the loader
pub fn init() {
    unsafe {
        LOADER_STATE.current_pid = syro_syscall::user::getpid().unwrap_or(0);
        LOADER_STATE.debug = true;
    }
    log::debug!("Loader initialized");
}

/// Load and execute an ELF binary
pub fn load_and_execute(path: &str, args: &[*mut u8], envp: &[*mut u8]) -> LoaderResult<()> {
    log::debug!("Loading executable: {}", path);

    // Read the ELF file
    let elf_data = read_elf_file(path)?;

    // Parse the ELF header
    let header = elf::parse_header(&elf_data)?;

    // Validate the ELF file
    elf::validate_header(&header)?;

    // Check architecture
    if header.e_machine != elf::EM_X86_64 {
        return Err(LoaderError::UnsupportedArch);
    }

    // Parse program headers
    let phdrs = elf::parse_program_headers(&elf_data, &header)?;

    // Load segments
    let loaded = load_segments(&elf_data, &phdrs)?;

    // Process relocations
    process_relocations(&elf_data, &loaded)?;

    // Create process
    let pid = process::create_process(&loaded, path, args, envp)?;

    // Start the process
    process::start_process(pid, loaded.entry)?;

    log::debug!("Process {} started successfully", pid);
    Ok(())
}

/// Read an ELF file from the filesystem
fn read_elf_file(path: &str) -> LoaderResult<Vec<u8>> {
    // Open the file
    let fd = match syro_syscall::user::open(path, syro_abi::OpenFlags::READ) {
        Ok(fd) => fd,
        Err(e) => {
            log::error!("Failed to open {}: {:?}", path, e);
            return Err(LoaderError::FileNotFound);
        }
    };

    // Get file size
    let stat = match syro_syscall::user::stat(fd) {
        Ok(s) => s,
        Err(e) => {
            syro_syscall::user::close(fd).ok();
            log::error!("Failed to stat {}: {:?}", path, e);
            return Err(LoaderError::InvalidElf);
        }
    };

    let size = stat.size as usize;

    // Allocate buffer
    let mut buffer = Vec::with_capacity(size);
    unsafe { buffer.set_len(size); }

    // Read the file
    match syro_syscall::user::read(fd, &mut buffer) {
        Ok(bytes_read) if bytes_read == size => {
            syro_syscall::user::close(fd).ok();
            Ok(buffer)
        }
        Ok(_) => {
            syro_syscall::user::close(fd).ok();
            Err(LoaderError::InvalidElf)
        }
        Err(e) => {
            syro_syscall::user::close(fd).ok();
            log::error!("Failed to read {}: {:?}", path, e);
            Err(LoaderError::InvalidElf)
        }
    }
}

/// Load ELF segments into memory
fn load_segments(elf_data: &[u8], phdrs: &[elf::ProgramHeader]) -> LoaderResult<LoadedExecutable> {
    let mut regions = Vec::new();
    let mut entry = 0;
    let mut base = 0;

    for phdr in phdrs {
        if phdr.p_type == elf::PT_LOAD {
            // Calculate aligned addresses
            let vaddr = phdr.p_vaddr;
            let memsz = phdr.p_memsz;
            let filesz = phdr.p_filesz;

            // Allocate memory for the segment
            // TODO: Use proper memory allocation
            let alloc_addr = unsafe {
                // Allocate page-aligned memory
                let size = (memsz + 4095) & !4095;
                let addr = crate::syscall::syscall(
                    syro_abi::syscall::SyscallNumber::MemoryAlloc,
                    &[size as usize]
                );
                if (addr as i64) < 0 {
                    return Err(LoaderError::OutOfMemory);
                }
                addr
            };

            if base == 0 {
                base = alloc_addr;
            }

            // Copy segment data
            let offset = phdr.p_offset as usize;
            let file_data = &elf_data[offset..offset + filesz as usize];
            unsafe {
                let dest = (alloc_addr + (vaddr & 0xFFF)) as *mut u8;
                ptr::copy_nonoverlapping(file_data.as_ptr(), dest, filesz as usize);

                // Zero out BSS
                if memsz > filesz {
                    let bss_start = dest.add(filesz as usize);
                    ptr::write_bytes(bss_start, 0, (memsz - filesz) as usize);
                }
            }

            // Add region
            regions.push(MemoryRegion {
                vaddr: vaddr,
                paddr: alloc_addr + (vaddr & 0xFFF),
                memsz: memsz,
                filesz: filesz,
                flags: phdr.p_flags,
                seg_type: SegmentType::Load,
            });

            // Save entry point
            entry = phdr.p_vaddr + base;
        }
    }

    Ok(LoadedExecutable {
        entry,
        base,
        regions,
        ph_count: phdrs.len(),
        dynamic_addr: 0,
        dynamic_size: 0,
    })
}

/// Process relocations for the loaded executable
fn process_relocations(elf_data: &[u8], loaded: &LoadedExecutable) -> LoaderResult<()> {
    // Find the dynamic section
    let mut dynamic_addr = 0;
    let mut dynamic_size = 0;

    // TODO: Parse dynamic section from PT_DYNAMIC

    if dynamic_addr == 0 {
        // No dynamic section - static executable
        return Ok(());
    }

    // Process dynamic relocations
    // TODO: Implement relocation processing

    Ok(())
}

/// Get the loader state
pub fn state() -> &'static mut LoaderState {
    unsafe { &mut LOADER_STATE }
}

/// Panic handler for the loader
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Loader panic at {}:{}:{}", 
            location.file(), 
            location.line(), 
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Loader out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Loader out of memory");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loader_state() {
        let state = LoaderState::new();
        assert_eq!(state.page_size, 4096);
        assert_eq!(state.base_addr, 0x400000);
    }

    #[test]
    fn test_page_align() {
        let state = LoaderState::new();
        assert_eq!(state.page_align(0), 0);
        assert_eq!(state.page_align(4096), 4096);
        assert_eq!(state.page_align(4097), 8192);
        assert_eq!(state.page_align(8191), 8192);
        assert!(state.is_page_aligned(4096));
        assert!(!state.is_page_aligned(4097));
    }
}