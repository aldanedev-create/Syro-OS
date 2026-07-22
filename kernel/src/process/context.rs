//! Process and thread context management
//!
//! This module provides context switching functionality including:
//! - Saving and restoring CPU context
//! - Context switch between threads
//! - Interrupt handling context

use core::mem;
use core::ptr;

/// CPU register context
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Context {
    /// General purpose registers
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub rsp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,

    /// Instruction pointer
    pub rip: u64,

    /// Segment registers
    pub cs: u64,
    pub ds: u64,
    pub es: u64,
    pub fs: u64,
    pub gs: u64,
    pub ss: u64,

    /// Flags register
    pub rflags: u64,

    /// FPU/SSE state
    pub fpu_state: [u8; 512],
}

impl Context {
    /// Create a new empty context
    pub const fn new() -> Self {
        Self {
            rax: 0,
            rbx: 0,
            rcx: 0,
            rdx: 0,
            rsi: 0,
            rdi: 0,
            rbp: 0,
            rsp: 0,
            r8: 0,
            r9: 0,
            r10: 0,
            r11: 0,
            r12: 0,
            r13: 0,
            r14: 0,
            r15: 0,
            rip: 0,
            cs: 0,
            ds: 0,
            es: 0,
            fs: 0,
            gs: 0,
            ss: 0,
            rflags: 0,
            fpu_state: [0; 512],
        }
    }

    /// Create a new context for a thread entry point
    pub fn new_thread(entry: usize, stack: usize, arg: usize) -> Self {
        let mut ctx = Self::new();

        // Set instruction pointer to entry point
        ctx.rip = entry as u64;

        // Set stack pointer
        ctx.rsp = stack as u64;

        // Set argument register (rdi on x86_64)
        ctx.rdi = arg as u64;

        // Set segment registers (kernel context)
        ctx.cs = 0x8; // Kernel code segment
        ctx.ds = 0x10; // Kernel data segment
        ctx.es = 0x10;
        ctx.fs = 0x10;
        ctx.gs = 0x10;
        ctx.ss = 0x10;

        // Enable interrupts in rflags
        ctx.rflags = 0x202; // IF bit set

        ctx
    }

    /// Create a new context for a user thread entry point
    pub fn new_user_thread(entry: usize, stack: usize, arg: usize) -> Self {
        let mut ctx = Self::new();

        // Set instruction pointer to entry point
        ctx.rip = entry as u64;

        // Set stack pointer (user stack)
        ctx.rsp = stack as u64;

        // Set argument register (rdi on x86_64)
        ctx.rdi = arg as u64;

        // Set segment registers (user context)
        ctx.cs = 0x1B; // User code segment
        ctx.ds = 0x23; // User data segment
        ctx.es = 0x23;
        ctx.fs = 0x23;
        ctx.gs = 0x23;
        ctx.ss = 0x23;

        // Enable interrupts in rflags
        ctx.rflags = 0x202; // IF bit set

        ctx
    }

    /// Save the current context
    #[cfg(target_arch = "x86_64")]
    pub unsafe fn save(&mut self) {
        // Save general purpose registers
        asm!(
            "mov [{}], rax",
            "mov [{} + 8], rbx",
            "mov [{} + 16], rcx",
            "mov [{} + 24], rdx",
            "mov [{} + 32], rsi",
            "mov [{} + 40], rdi",
            "mov [{} + 48], rbp",
            "mov [{} + 56], rsp",
            "mov [{} + 64], r8",
            "mov [{} + 72], r9",
            "mov [{} + 80], r10",
            "mov [{} + 88], r11",
            "mov [{} + 96], r12",
            "mov [{} + 104], r13",
            "mov [{} + 112], r14",
            "mov [{} + 120], r15",
            in(reg) self,
            options(nomem, nostack)
        );

        // Save instruction pointer
        self.rip = 0; // Will be set by the caller

        // Save segment registers
        asm!(
            "mov {}, cs",
            "mov {}, ds",
            "mov {}, es",
            "mov {}, fs",
            "mov {}, gs",
            "mov {}, ss",
            "pushf",
            "pop {}",
            out(reg) self.cs,
            out(reg) self.ds,
            out(reg) self.es,
            out(reg) self.fs,
            out(reg) self.gs,
            out(reg) self.ss,
            out(reg) self.rflags,
            options(nomem, nostack)
        );

        // Save FPU state
        asm!(
            "fxsave [{}]",
            in(reg) self.fpu_state.as_ptr(),
            options(nomem, nostack)
        );
    }

    /// Restore the context
    #[cfg(target_arch = "x86_64")]
    pub unsafe fn restore(&self) -> ! {
        // Restore FPU state
        asm!(
            "fxrstor [{}]",
            in(reg) self.fpu_state.as_ptr(),
            options(nomem, nostack)
        );

        // Restore general purpose registers
        asm!(
            "mov rax, [{}]",
            "mov rbx, [{} + 8]",
            "mov rcx, [{} + 16]",
            "mov rdx, [{} + 24]",
            "mov rsi, [{} + 32]",
            "mov rdi, [{} + 40]",
            "mov rbp, [{} + 48]",
            "mov rsp, [{} + 56]",
            "mov r8, [{} + 64]",
            "mov r9, [{} + 72]",
            "mov r10, [{} + 80]",
            "mov r11, [{} + 88]",
            "mov r12, [{} + 96]",
            "mov r13, [{} + 104]",
            "mov r14, [{} + 112]",
            "mov r15, [{} + 120]",
            in(reg) self,
            options(nomem, nostack)
        );

        // Restore segment registers
        asm!(
            "mov ds, [{} + 144]",
            "mov es, [{} + 152]",
            "mov fs, [{} + 160]",
            "mov gs, [{} + 168]",
            "mov ss, [{} + 176]",
            in(reg) self,
            options(nomem, nostack)
        );

        // Restore flags and jump to rip
        asm!(
            "push [{} + 184]",
            "push [{} + 136]",
            "push [{} + 128]",
            "iretq",
            in(reg) self,
            options(nomem, nostack)
        );

        loop {}
    }

    /// Get the stack pointer
    pub fn stack_pointer(&self) -> usize {
        self.rsp as usize
    }

    /// Get the instruction pointer
    pub fn instruction_pointer(&self) -> usize {
        self.rip as usize
    }

    /// Get the frame pointer
    pub fn frame_pointer(&self) -> usize {
        self.rbp as usize
    }

    /// Set the stack pointer
    pub fn set_stack_pointer(&mut self, sp: usize) {
        self.rsp = sp as u64;
    }

    /// Set the instruction pointer
    pub fn set_instruction_pointer(&mut self, ip: usize) {
        self.rip = ip as u64;
    }

    /// Set the frame pointer
    pub fn set_frame_pointer(&mut self, fp: usize) {
        self.rbp = fp as u64;
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

/// Interrupt context (saved during interrupt handling)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct InterruptContext {
    /// General purpose registers
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,

    /// Segment registers
    pub ds: u64,
    pub es: u64,
    pub fs: u64,
    pub gs: u64,

    /// Interrupt number
    pub vector: u64,
    pub error_code: u64,

    /// Instruction pointer
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

impl InterruptContext {
    /// Create a new interrupt context
    pub const fn new() -> Self {
        Self {
            rax: 0,
            rbx: 0,
            rcx: 0,
            rdx: 0,
            rsi: 0,
            rdi: 0,
            rbp: 0,
            ds: 0,
            es: 0,
            fs: 0,
            gs: 0,
            vector: 0,
            error_code: 0,
            rip: 0,
            cs: 0,
            rflags: 0,
            rsp: 0,
            ss: 0,
        }
    }
}

impl Default for InterruptContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Context switch function
pub unsafe fn switch_context(current: &mut Context, next: &Context) {
    // Save current context
    current.save();

    // Restore next context
    next.restore();
}

/// Context switch function with return value
pub unsafe fn switch_context_with_return(
    current: &mut Context,
    next: &Context,
    value: usize,
) -> usize {
    // Save current context
    current.save();

    // Set the return value in rax
    asm!(
        "mov rax, [{}]",
        in(reg) &value,
        options(nomem, nostack)
    );

    // Restore next context
    next.restore();

    // This should not be reached
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_new() {
        let ctx = Context::new();
        assert_eq!(ctx.rip, 0);
        assert_eq!(ctx.rsp, 0);
        assert_eq!(ctx.rflags, 0);
    }

    #[test]
    fn test_context_size() {
        // Context should be properly sized for x86_64
        assert!(mem::size_of::<Context>() >= 512);
    }
}