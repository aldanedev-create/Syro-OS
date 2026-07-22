//! Architecture-specific code for the Syro OS kernel
//!
//! This module provides architecture-dependent implementations
//! for CPU, memory management, interrupt handling, and I/O.
//!
//! Currently supported architectures:
//! - x86_64 (primary)
//! - aarch64 (planned)
//! - riscv64 (planned)

#[cfg(target_arch = "x86_64")]
pub mod x86_64;

#[cfg(target_arch = "x86_64")]
pub use x86_64::*;

// Future architecture support
// #[cfg(target_arch = "aarch64")]
// pub mod aarch64;
// #[cfg(target_arch = "aarch64")]
// pub use aarch64::*;

// #[cfg(target_arch = "riscv64")]
// pub mod riscv64;
// #[cfg(target_arch = "riscv64")]
// pub use riscv64::*;

/// Architecture initialization
///
/// This function performs early architecture-specific initialization
/// including:
/// - Setting up descriptor tables (GDT, IDT)
/// - Enabling CPU features (SSE, FPU)
/// - Initializing interrupt handling
/// - Setting up memory management
///
/// # Safety
///
/// This function is unsafe because it performs low-level
/// architecture-specific operations that must be done with
/// proper context.
pub unsafe fn init() {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::init();
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // For unsupported architectures, we panic
        panic!("Unsupported architecture");
    }
}

/// Halt the CPU
///
/// This function halts the CPU until the next interrupt.
/// It is used when the kernel has nothing to do or has panicked.
///
/// # Safety
///
/// This function is unsafe because it halts the CPU
/// and may not return.
pub unsafe fn halt() -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::halt();
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        loop {
            core::hint::spin_loop();
        }
    }
}

/// Reset the system
///
/// This function performs a system reset.
///
/// # Safety
///
/// This function is unsafe because it resets the system.
pub unsafe fn reset() -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        // Keyboard controller reset
        x86_64::outb(0x64, 0xFE);
        
        // If that fails, triple fault
        unsafe {
            let ptr: *mut u8 = core::ptr::null_mut();
            ptr.write_volatile(0);
        }
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // For unsupported architectures, we just halt
        halt();
    }
}

/// Shutdown the system
///
/// This function performs a system shutdown (ACPI power off).
///
/// # Safety
///
/// This function is unsafe because it shuts down the system.
pub unsafe fn shutdown() -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        // Try ACPI shutdown
        // For now, just halt
        halt();
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        halt();
    }
}

/// Get CPU information
///
/// This function returns architecture-specific CPU information
/// including vendor, model, cores, and features.
pub fn cpu_info() -> CpuInfo {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::cpu_info()
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        CpuInfo {
            vendor: [0; 12],
            model: 0,
            family: 0,
            stepping: 0,
            cores: 1,
            features: 0,
        }
    }
}

/// CPU information structure
#[derive(Debug, Clone, Copy)]
pub struct CpuInfo {
    /// CPU vendor string (ASCII)
    pub vendor: [u8; 12],
    /// CPU model number
    pub model: u32,
    /// CPU family
    pub family: u32,
    /// CPU stepping
    pub stepping: u32,
    /// Number of cores
    pub cores: u32,
    /// CPU feature flags
    pub features: u64,
}

impl CpuInfo {
    /// Get the vendor as a string
    pub fn vendor_str(&self) -> &str {
        // Convert vendor bytes to string
        let vendor_bytes = &self.vendor;
        let end = vendor_bytes.iter().position(|&b| b == 0).unwrap_or(vendor_bytes.len());
        core::str::from_utf8(&vendor_bytes[..end]).unwrap_or("Unknown")
    }
    
    /// Check if a feature is supported
    pub fn has_feature(&self, feature: CpuFeature) -> bool {
        (self.features & feature.mask()) != 0
    }
}

/// CPU feature flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    /// SYSENTER/SYSEXIT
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

/// Architecture-specific memory barrier
///
/// This function ensures that all memory operations are completed
/// before proceeding. This is important for synchronizing between
/// CPUs and with hardware.
pub unsafe fn memory_barrier() {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::memory_barrier();
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    }
}

/// Architecture-specific I/O port read (byte)
pub unsafe fn inb(port: u16) -> u8 {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::inb(port)
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("I/O port access not supported on this architecture");
    }
}

/// Architecture-specific I/O port write (byte)
pub unsafe fn outb(port: u16, value: u8) {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::outb(port, value);
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("I/O port access not supported on this architecture");
    }
}

/// Architecture-specific I/O port read (word)
pub unsafe fn inw(port: u16) -> u16 {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::inw(port)
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("I/O port access not supported on this architecture");
    }
}

/// Architecture-specific I/O port write (word)
pub unsafe fn outw(port: u16, value: u16) {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::outw(port, value);
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("I/O port access not supported on this architecture");
    }
}

/// Architecture-specific I/O port read (double word)
pub unsafe fn inl(port: u16) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::inl(port)
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("I/O port access not supported on this architecture");
    }
}

/// Architecture-specific I/O port write (double word)
pub unsafe fn outl(port: u16, value: u32) {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::outl(port, value);
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("I/O port access not supported on this architecture");
    }
}

/// Read the Time Stamp Counter (TSC)
pub fn rdtsc() -> u64 {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::rdtsc()
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // Fallback for unsupported architectures
        0
    }
}

/// Read a Model Specific Register (MSR)
pub unsafe fn rdmsr(msr: u32) -> u64 {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::rdmsr(msr)
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("MSR access not supported on this architecture");
    }
}

/// Write a Model Specific Register (MSR)
pub unsafe fn wrmsr(msr: u32, value: u64) {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::wrmsr(msr, value);
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        panic!("MSR access not supported on this architecture");
    }
}

/// Disable interrupts
pub unsafe fn cli() {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::cli();
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // For unsupported architectures, we use a no-op
        // but this should be implemented properly
    }
}

/// Enable interrupts
pub unsafe fn sti() {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::sti();
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // For unsupported architectures, we use a no-op
        // but this should be implemented properly
    }
}

/// Are interrupts enabled?
pub fn are_interrupts_enabled() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::are_interrupts_enabled()
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // For unsupported architectures, assume disabled
        false
    }
}

/// Architecture-specific NOP instruction (for delays)
pub fn nop() {
    #[cfg(target_arch = "x86_64")]
    {
        x86_64::nop();
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        // For unsupported architectures, we use a spin loop
        core::hint::spin_loop();
    }
}

/// Get the architecture name
pub const fn arch_name() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "riscv64") {
        "riscv64"
    } else {
        "unknown"
    }
}

/// Get the architecture features as a string
pub fn arch_features() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    {
        // Return a simple string of supported features
        "64-bit, SSE, SSE2, SSE3, SSSE3, SSE4.1, SSE4.2, AVX, AVX2"
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        "unknown"
    }
}

/// Check if the architecture supports a specific feature
pub fn supports_feature(_feature: &str) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        let info = cpu_info();
        // Check for specific features by name
        match _feature {
            "sse" => info.has_feature(CpuFeature::Sse),
            "sse2" => info.has_feature(CpuFeature::Sse2),
            "sse3" => info.has_feature(CpuFeature::Sse3),
            "ssse3" => info.has_feature(CpuFeature::Ssse3),
            "sse4.1" => info.has_feature(CpuFeature::Sse41),
            "sse4.2" => info.has_feature(CpuFeature::Sse42),
            "avx" => info.has_feature(CpuFeature::Avx),
            "avx2" => info.has_feature(CpuFeature::Avx2),
            "fpu" => info.has_feature(CpuFeature::Fpu),
            "tsc" => info.has_feature(CpuFeature::Tsc),
            "pae" => info.has_feature(CpuFeature::Pae),
            "apic" => info.has_feature(CpuFeature::Apic),
            "vmx" => info.has_feature(CpuFeature::Vmx),
            "rdrand" => info.has_feature(CpuFeature::Rdrand),
            _ => false,
        }
    }
    
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arch_name() {
        let name = arch_name();
        #[cfg(target_arch = "x86_64")]
        assert_eq!(name, "x86_64");
    }

    #[test]
    fn test_cpu_info() {
        let info = cpu_info();
        #[cfg(target_arch = "x86_64")]
        {
            assert!(info.cores >= 1);
            assert!(info.family > 0);
        }
    }
}