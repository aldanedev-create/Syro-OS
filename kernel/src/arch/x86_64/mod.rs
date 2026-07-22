//! x86_64 architecture support for Syro OS
//!
//! This module provides architecture-specific implementations
//! for the x86_64 platform including:
//! - Boot and initialization
//! - Global Descriptor Table (GDT)
//! - Interrupt Descriptor Table (IDT)
//! - Interrupt handling
//! - Serial I/O
//! - CPU features
//! - Memory management

pub mod boot;
pub mod gdt;
pub mod idt;
pub mod interrupts;
pub mod serial;

use core::arch::asm;
use core::sync::atomic::{AtomicBool, Ordering};

/// Architecture initialization
pub unsafe fn init() {
    // Initialize GDT
    gdt::init();
    
    // Initialize IDT
    idt::init();
    
    // Initialize interrupts
    interrupts::init();
    
    // Enable SSE
    enable_sse();
    
    // Enable interrupts
    x86_64::instructions::interrupts::enable();
}

/// Halt the CPU
pub unsafe fn halt() -> ! {
    loop {
        asm!("hlt", options(nomem, nostack));
    }
}

/// Enable SSE instructions
unsafe fn enable_sse() {
    let cr4 = read_cr4();
    write_cr4(cr4 | 0x600); // Set OSFXSR and OSXMMEXCPT bits
}

/// Read CR4 register
unsafe fn read_cr4() -> u64 {
    let cr4: u64;
    asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack));
    cr4
}

/// Write CR4 register
unsafe fn write_cr4(value: u64) {
    asm!("mov cr4, {}", in(reg) value, options(nomem, nostack));
}

/// Read CR3 register (page table base)
unsafe fn read_cr3() -> u64 {
    let cr3: u64;
    asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack));
    cr3
}

/// Write CR3 register (page table base)
unsafe fn write_cr3(value: u64) {
    asm!("mov cr3, {}", in(reg) value, options(nomem, nostack));
}

/// Invalidate TLB entry
pub unsafe fn invlpg(addr: *const u8) {
    asm!("invlpg [{}]", in(reg) addr, options(nomem, nostack));
}

/// CPU information structure
#[derive(Debug, Clone, Copy)]
pub struct CpuInfo {
    /// CPU vendor string
    pub vendor: [u8; 12],
    /// CPU model
    pub model: u32,
    /// CPU family
    pub family: u32,
    /// CPU stepping
    pub stepping: u32,
    /// Number of cores
    pub cores: u32,
    /// CPU features (from CPUID)
    pub features: u64,
}

impl CpuInfo {
    /// Check if the CPU supports a feature
    pub fn has_feature(&self, feature: CpuFeature) -> bool {
        (self.features & feature.mask()) != 0
    }
}

/// CPU feature flags
#[derive(Debug, Clone, Copy)]
pub enum CpuFeature {
    /// FPU on chip
    Fpu,
    /// Virtual Mode Extension
    Vme,
    /// Debugging Extension
    De,
    /// Page Size Extension
    Pse,
    /// Time Stamp Counter
    Tsc,
    /// Model Specific Registers
    Msr,
    /// Physical Address Extension
    Pae,
    /// Machine Check Exception
    Mce,
    /// CMPXCHG8B instruction
    Cx8,
    /// APIC on chip
    Apic,
    /// SEP (SYSENTER/SYSEXIT)
    Sep,
    /// MTRR
    Mtrr,
    /// PGE
    Pge,
    /// MCA
    Mca,
    /// CMOV
    Cmov,
    /// PAT
    Pat,
    /// PSE-36
    Pse36,
    /// PSN (Processor Serial Number)
    Psn,
    /// CLFLUSH
    Clflush,
    /// DS
    Ds,
    /// ACPI
    Acpi,
    /// MMX
    Mmx,
    /// FXSR
    Fxsr,
    /// SSE
    Sse,
    /// SSE2
    Sse2,
    /// Self Snoop
    Ss,
    /// HTT
    Htt,
    /// TM
    Tm,
    /// PBE
    Pbe,
    /// SSE3
    Sse3,
    /// PCLMULQDQ
    Pclmulqdq,
    /// DTES64
    Dtes64,
    /// MONITOR
    Monitor,
    /// DS-CPL
    DsCpl,
    /// VMX
    Vmx,
    /// SMX
    Smx,
    /// Enhanced SpeedStep
    Est,
    /// TM2
    Tm2,
    /// SSSE3
    Ssse3,
    /// CNXT-ID
    CnxtId,
    /// SDBG
    Sdbg,
    /// FMA
    Fma,
    /// CMPXCHG16B
    Cx16,
    /// xTPR Update Control
    Xtpr,
    /// PDCM
    Pdcm,
    /// POPCNT
    Popcnt,
    /// SSE4.1
    Sse41,
    /// SSE4.2
    Sse42,
    /// SSE4a (AMD)
    Sse4a,
    /// AES
    Aes,
    /// SHA
    Sha,
    /// AVX
    Avx,
    /// AVX2
    Avx2,
    /// BMI1
    Bmi1,
    /// BMI2
    Bmi2,
    /// F16C
    F16c,
    /// FMA3
    Fma3,
    /// FMA4 (AMD)
    Fma4,
    /// XOP (AMD)
    Xop,
    /// LWP (AMD)
    Lwp,
    /// TBM (AMD)
    Tbm,
    /// ABM (AMD)
    Abm,
    /// RDRAND
    Rdrand,
    /// RDSEED
    Rdseed,
    /// SMEP
    Smep,
    /// SMAP
    Smap,
    /// MPX
    Mpx,
    /// PCOMMIT
    Pcommit,
    /// CLFLUSHOPT
    Clflushopt,
    /// CLWB
    Clwb,
    /// PT
    Pt,
    /// PKU
    Pku,
    /// OSPKE
    Ospke,
    /// RDPID
    RdpId,
    /// SGX
    Sgx,
    /// CET
    Cet,
    /// ENCLV
    Enclv,
    /// LA57
    La57,
    /// INVPCID
    Invpcid,
    /// WAITPKG
    Waitpkg,
}

impl CpuFeature {
    /// Get the feature mask
    pub const fn mask(&self) -> u64 {
        match self {
            Self::Fpu => 1 << 0,
            Self::Vme => 1 << 1,
            Self::De => 1 << 2,
            Self::Pse => 1 << 3,
            Self::Tsc => 1 << 4,
            Self::Msr => 1 << 5,
            Self::Pae => 1 << 6,
            Self::Mce => 1 << 7,
            Self::Cx8 => 1 << 8,
            Self::Apic => 1 << 9,
            Self::Sep => 1 << 11,
            Self::Mtrr => 1 << 12,
            Self::Pge => 1 << 13,
            Self::Mca => 1 << 14,
            Self::Cmov => 1 << 15,
            Self::Pat => 1 << 16,
            Self::Pse36 => 1 << 17,
            Self::Psn => 1 << 18,
            Self::Clflush => 1 << 19,
            Self::Ds => 1 << 21,
            Self::Acpi => 1 << 22,
            Self::Mmx => 1 << 23,
            Self::Fxsr => 1 << 24,
            Self::Sse => 1 << 25,
            Self::Sse2 => 1 << 26,
            Self::Ss => 1 << 27,
            Self::Htt => 1 << 28,
            Self::Tm => 1 << 29,
            Self::Pbe => 1 << 31,
            Self::Sse3 => 1 << 32,
            Self::Pclmulqdq => 1 << 33,
            Self::Dtes64 => 1 << 34,
            Self::Monitor => 1 << 35,
            Self::DsCpl => 1 << 36,
            Self::Vmx => 1 << 37,
            Self::Smx => 1 << 38,
            Self::Est => 1 << 39,
            Self::Tm2 => 1 << 40,
            Self::Ssse3 => 1 << 41,
            Self::CnxtId => 1 << 42,
            Self::Sdbg => 1 << 43,
            Self::Fma => 1 << 44,
            Self::Cx16 => 1 << 45,
            Self::Xtpr => 1 << 46,
            Self::Pdcm => 1 << 47,
            Self::Popcnt => 1 << 48,
            Self::Sse41 => 1 << 49,
            Self::Sse42 => 1 << 50,
            Self::Sse4a => 1 << 51,
            Self::Aes => 1 << 52,
            Self::Sha => 1 << 53,
            Self::Avx => 1 << 54,
            Self::Avx2 => 1 << 55,
            Self::Bmi1 => 1 << 56,
            Self::Bmi2 => 1 << 57,
            Self::F16c => 1 << 58,
            Self::Fma3 => 1 << 59,
            Self::Fma4 => 1 << 60,
            Self::Xop => 1 << 61,
            Self::Lwp => 1 << 62,
            Self::Tbm => 1 << 63,
            _ => 0,
        }
    }
}

/// Get CPU information
pub fn cpu_info() -> CpuInfo {
    unsafe {
        let cpuid = _cpuid(0);
        let mut vendor = [0u8; 12];
        vendor[0..4].copy_from_slice(&cpuid.ebx.to_le_bytes());
        vendor[4..8].copy_from_slice(&cpuid.edx.to_le_bytes());
        vendor[8..12].copy_from_slice(&cpuid.ecx.to_le_bytes());
        
        let cpuid1 = _cpuid(1);
        let model = (cpuid1.eax >> 4) & 0xf;
        let family = (cpuid1.eax >> 8) & 0xf;
        let stepping = cpuid1.eax & 0xf;
        
        // Get cores from CPUID
        let cpuid4 = _cpuid(4);
        let cores = ((cpuid4.eax >> 26) & 0x3f) + 1;
        
        let features = ((cpuid1.edx as u64) << 32) | (cpuid1.ecx as u64);
        
        CpuInfo {
            vendor,
            model,
            family,
            stepping,
            cores,
            features,
        }
    }
}

/// CPUID result
#[repr(C)]
pub struct CpuidResult {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
}

/// Execute CPUID instruction
pub unsafe fn _cpuid(function: u32) -> CpuidResult {
    let eax: u32;
    let ebx: u32;
    let ecx: u32;
    let edx: u32;
    
    asm!(
        "cpuid",
        in("eax") function,
        in("ecx") 0,
        out("eax") eax,
        out("ebx") ebx,
        out("ecx") ecx,
        out("edx") edx,
        options(nostack, preserves_flags)
    );
    
    CpuidResult { eax, ebx, ecx, edx }
}

/// Execute CPUID instruction with subleaf
pub unsafe fn _cpuid_subleaf(function: u32, subleaf: u32) -> CpuidResult {
    let eax: u32;
    let ebx: u32;
    let ecx: u32;
    let edx: u32;
    
    asm!(
        "cpuid",
        in("eax") function,
        in("ecx") subleaf,
        out("eax") eax,
        out("ebx") ebx,
        out("ecx") ecx,
        out("edx") edx,
        options(nostack, preserves_flags)
    );
    
    CpuidResult { eax, ebx, ecx, edx }
}

/// Read Time Stamp Counter
pub fn rdtsc() -> u64 {
    unsafe {
        let high: u32;
        let low: u32;
        
        asm!(
            "rdtsc",
            out("eax") low,
            out("edx") high,
            options(nostack)
        );
        
        ((high as u64) << 32) | (low as u64)
    }
}

/// Read Model Specific Register
pub unsafe fn rdmsr(msr: u32) -> u64 {
    let high: u32;
    let low: u32;
    
    asm!(
        "rdmsr",
        in("ecx") msr,
        out("eax") low,
        out("edx") high,
        options(nostack)
    );
    
    ((high as u64) << 32) | (low as u64)
}

/// Write Model Specific Register
pub unsafe fn wrmsr(msr: u32, value: u64) {
    let low = value as u32;
    let high = (value >> 32) as u32;
    
    asm!(
        "wrmsr",
        in("ecx") msr,
        in("eax") low,
        in("edx") high,
        options(nostack)
    );
}

/// Disable interrupts
pub unsafe fn cli() {
    asm!("cli", options(nomem, nostack));
}

/// Enable interrupts
pub unsafe fn sti() {
    asm!("sti", options(nomem, nostack));
}

/// Are interrupts enabled?
pub fn are_interrupts_enabled() -> bool {
    let flags: u64;
    unsafe {
        asm!("pushf; pop {}", out(reg) flags, options(nostack));
    }
    (flags & 0x200) != 0
}

/// NOP instruction (for delays)
pub fn nop() {
    unsafe {
        asm!("nop", options(nomem, nostack));
    }
}

/// Memory barrier
pub unsafe fn memory_barrier() {
    asm!("mfence", options(nomem, nostack));
}

/// I/O port read
pub unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    asm!("in al, dx", in("dx") port, out("al") value, options(nomem, nostack));
    value
}

/// I/O port write
pub unsafe fn outb(port: u16, value: u8) {
    asm!("out dx, al", in("dx") port, in("al") value, options(nomem, nostack));
}

/// I/O port read (word)
pub unsafe fn inw(port: u16) -> u16 {
    let value: u16;
    asm!("in ax, dx", in("dx") port, out("ax") value, options(nomem, nostack));
    value
}

/// I/O port write (word)
pub unsafe fn outw(port: u16, value: u16) {
    asm!("out dx, ax", in("dx") port, in("ax") value, options(nomem, nostack));
}

/// I/O port read (double word)
pub unsafe fn inl(port: u16) -> u32 {
    let value: u32;
    asm!("in eax, dx", in("dx") port, out("eax") value, options(nomem, nostack));
    value
}

/// I/O port write (double word)
pub unsafe fn outl(port: u16, value: u32) {
    asm!("out dx, eax", in("dx") port, in("eax") value, options(nomem, nostack));
}