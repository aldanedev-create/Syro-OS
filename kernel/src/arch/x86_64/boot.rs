//! Boot initialization for x86_64
//!
//! This module handles early boot initialization including:
//! - Boot information parsing
//! - Early memory setup
//! - CPU initialization
//! - Basic hardware setup

use core::ptr;
use syro_boot_protocol::BootInfoV1;

/// Boot information
pub struct BootInfo {
    /// Bootloader information
    pub bootloader: BootloaderInfo,
    /// Memory map
    pub memory_map: MemoryMap,
    /// Framebuffer info
    pub framebuffer: Option<FramebufferInfo>,
    /// ACPI RSDP pointer
    pub rsdp: Option<usize>,
    /// SMBIOS entry point
    pub smbios: Option<usize>,
    /// Command line
    pub cmdline: Option<&'static str>,
    /// Initrd
    pub initrd: Option<InitrdInfo>,
}

impl BootInfo {
    /// Create boot info from bootloader data
    pub unsafe fn from_boot_info(boot_info: &BootInfoV1) -> Self {
        Self {
            bootloader: BootloaderInfo {
                name: boot_info.bootloader_name(),
                version: boot_info.bootloader_version(),
            },
            memory_map: MemoryMap {
                addr: boot_info.memory_map_addr,
                entries: boot_info.memory_map_entries,
            },
            framebuffer: if boot_info.has_framebuffer() {
                Some(FramebufferInfo {
                    addr: boot_info.framebuffer_addr,
                    width: boot_info.framebuffer_width,
                    height: boot_info.framebuffer_height,
                    pitch: boot_info.framebuffer_pitch,
                    bpp: boot_info.framebuffer_bpp,
                })
            } else {
                None
            },
            rsdp: if boot_info.rsdp_addr != 0 {
                Some(boot_info.rsdp_addr)
            } else {
                None
            },
            smbios: if boot_info.smbios_addr != 0 {
                Some(boot_info.smbios_addr)
            } else {
                None
            },
            cmdline: boot_info.cmdline(),
            initrd: if boot_info.initrd_addr != 0 && boot_info.initrd_size > 0 {
                Some(InitrdInfo {
                    addr: boot_info.initrd_addr,
                    size: boot_info.initrd_size,
                })
            } else {
                None
            },
        }
    }
}

/// Bootloader information
pub struct BootloaderInfo {
    /// Bootloader name
    pub name: Option<&'static str>,
    /// Bootloader version
    pub version: Option<&'static str>,
}

/// Memory map information
pub struct MemoryMap {
    /// Memory map address
    pub addr: usize,
    /// Number of entries
    pub entries: usize,
}

/// Framebuffer information
pub struct FramebufferInfo {
    /// Physical address
    pub addr: usize,
    /// Width in pixels
    pub width: u32,
    /// Height in pixels
    pub height: u32,
    /// Pitch in bytes
    pub pitch: u32,
    /// Bits per pixel
    pub bpp: u8,
}

/// Initrd information
pub struct InitrdInfo {
    /// Physical address
    pub addr: usize,
    /// Size in bytes
    pub size: usize,
}

/// Early boot initialization
pub unsafe fn early_init() {
    // Disable interrupts
    super::cli();
    
    // Clear the BSS (zero-initialized data)
    clear_bss();
    
    // Enable SSE
    super::enable_sse();
    
    // Initialize FPU
    init_fpu();
}

/// Clear the BSS section
unsafe fn clear_bss() {
    extern "C" {
        static mut __bss_start: u8;
        static mut __bss_end: u8;
    }
    
    let start = &mut __bss_start as *mut u8;
    let end = &mut __bss_end as *mut u8;
    ptr::write_bytes(start, 0, end.offset_from(start) as usize);
}

/// Initialize FPU
unsafe fn init_fpu() {
    // Enable FPU
    let cr0 = read_cr0();
    write_cr0(cr0 & !0xe); // Clear EM, TS, MP bits
    
    // Reset FPU
    asm!("finit", options(nomem, nostack));
}

/// Read CR0 register
unsafe fn read_cr0() -> u64 {
    let cr0: u64;
    asm!("mov {}, cr0", out(reg) cr0, options(nomem, nostack));
    cr0
}

/// Write CR0 register
unsafe fn write_cr0(value: u64) {
    asm!("mov cr0, {}", in(reg) value, options(nomem, nostack));
}

/// Setup initial stack
pub unsafe fn setup_stack(stack_top: *mut u8) {
    asm!(
        "mov rsp, {0}",
        "mov rbp, {0}",
        in(reg) stack_top,
        options(nomem, nostack)
    );
}

/// Machine check exception handler
pub unsafe fn machine_check_handler() -> ! {
    // Print machine check info
    log::error!("Machine check exception occurred!");
    
    // Try to get machine check status
    let mci_status = super::rdmsr(0x17A); // IA32_MC0_STATUS
    
    log::error!("Machine check status: 0x{:x}", mci_status);
    
    // Halt
    super::halt()
}

/// Test if boot info is valid
pub fn is_boot_info_valid(boot_info: &BootInfoV1) -> bool {
    boot_info.magic == 0xDEAD_BEEF
        && boot_info.version == 1
        && boot_info.size >= core::mem::size_of::<BootInfoV1>()
        && !(boot_info.memory_map_entries > 0 && boot_info.memory_map_addr == 0)
}