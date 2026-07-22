//! Global Descriptor Table management
//!
//! This module handles the Global Descriptor Table (GDT) and
//! Task State Segment (TSS) for the x86_64 architecture.

use x86_64::structures::gdt::{Descriptor, GlobalDescriptorTable, SegmentSelector};
use x86_64::structures::tss::TaskStateSegment;
use x86_64::VirtAddr;

use spin::Mutex;
use lazy_static::lazy_static;

/// GDT entry for kernel code segment
pub const KERNEL_CODE_SELECTOR: SegmentSelector = SegmentSelector::new(1);
/// GDT entry for kernel data segment
pub const KERNEL_DATA_SELECTOR: SegmentSelector = SegmentSelector::new(2);
/// GDT entry for user code segment
pub const USER_CODE_SELECTOR: SegmentSelector = SegmentSelector::new(3);
/// GDT entry for user data segment
pub const USER_DATA_SELECTOR: SegmentSelector = SegmentSelector::new(4);
/// GDT entry for TSS segment
pub const TSS_SELECTOR: SegmentSelector = SegmentSelector::new(5);

/// The Task State Segment (TSS) for the kernel
pub static TSS: Mutex<TaskStateSegment> = Mutex::new(TaskStateSegment::new());

lazy_static! {
    /// The Global Descriptor Table
    static ref GDT: (GlobalDescriptorTable, Selectors) = {
        let mut gdt = GlobalDescriptorTable::new();
        let mut tss = TSS.lock();
        
        // Set up TSS stack
        // TODO: Set proper stack pointer
        tss.privilege_stack_table[0] = VirtAddr::new(0);
        tss.privilege_stack_table[1] = VirtAddr::new(0);
        tss.privilege_stack_table[2] = VirtAddr::new(0);
        
        // Kernel code segment
        gdt.add_entry(Descriptor::kernel_code_segment());
        // Kernel data segment
        gdt.add_entry(Descriptor::kernel_data_segment());
        // User code segment
        gdt.add_entry(Descriptor::user_code_segment());
        // User data segment
        gdt.add_entry(Descriptor::user_data_segment());
        // TSS segment
        let tss_selector = gdt.add_entry(Descriptor::tss_segment(&*tss));
        
        let selectors = Selectors {
            kernel_code: KERNEL_CODE_SELECTOR,
            kernel_data: KERNEL_DATA_SELECTOR,
            user_code: USER_CODE_SELECTOR,
            user_data: USER_DATA_SELECTOR,
            tss: tss_selector,
        };
        
        (gdt, selectors)
    };
}

/// GDT selectors
pub struct Selectors {
    /// Kernel code segment selector
    pub kernel_code: SegmentSelector,
    /// Kernel data segment selector
    pub kernel_data: SegmentSelector,
    /// User code segment selector
    pub user_code: SegmentSelector,
    /// User data segment selector
    pub user_data: SegmentSelector,
    /// TSS segment selector
    pub tss: SegmentSelector,
}

/// Initialize the GDT and TSS
pub unsafe fn init() {
    // Load the GDT
    GDT.0.load();
    
    // Load the TSS
    let tss_selector = GDT.1.tss;
    x86_64::instructions::tables::load_tss(tss_selector);
    
    // Set segment registers
    load_segments();
    
    log::debug!("GDT and TSS initialized");
}

/// Load segment registers
unsafe fn load_segments() {
    // Load data segment registers
    let data_sel = KERNEL_DATA_SELECTOR;
    asm!(
        "mov ds, {0:x}",
        "mov es, {0:x}",
        "mov fs, {0:x}",
        "mov gs, {0:x}",
        "mov ss, {0:x}",
        in(reg) data_sel.0,
        options(nomem, nostack)
    );
    
    // Code segment is loaded via far jump
    let code_sel = KERNEL_CODE_SELECTOR;
    let code_addr: u64;
    asm!(
        "lea rax, [2f]",
        "push {0:x}",
        "push rax",
        "retfq",
        "2:",
        out("rax") code_addr,
        in(reg) code_sel.0,
        options(nomem, nostack)
    );
}

/// Get the current segment selector
pub fn get_current_selector() -> SegmentSelector {
    let cs: u16;
    unsafe {
        asm!("mov {}, cs", out(reg) cs, options(nomem, nostack));
    }
    SegmentSelector::new(cs)
}

/// Check if the current privilege level is ring 0 (kernel)
pub fn is_kernel_mode() -> bool {
    let cs = get_current_selector();
    cs.rpl() == 0
}

/// Check if the current privilege level is ring 3 (user)
pub fn is_user_mode() -> bool {
    let cs = get_current_selector();
    cs.rpl() == 3
}

/// Switch to user mode
pub unsafe fn switch_to_user_mode(
    entry: *const u8,
    stack: *mut u8,
) -> ! {
    // Set up user mode environment
    // Push return address and segment selectors for iretq
    asm!(
        "mov rsp, {0}",
        "push {1:x}",      // SS (user data segment)
        "push {0}",        // RSP (user stack)
        "pushfq",          // RFLAGS
        "mov rax, [rsp]",
        "or rax, 0x200",   // Set IF bit in RFLAGS
        "mov [rsp], rax",
        "push {2:x}",      // CS (user code segment)
        "push {3}",        // RIP (entry point)
        "iretq",
        in(reg) stack,
        in(reg) USER_DATA_SELECTOR.0,
        in(reg) USER_CODE_SELECTOR.0,
        in(reg) entry,
        options(nomem, nostack)
    );
    
    loop {}
}

/// Get the TSS stack pointer
pub fn get_tss_stack() -> Option<*mut u8> {
    let tss = TSS.lock();
    Some(tss.privilege_stack_table[0].as_mut_ptr())
}

/// Set the TSS stack pointer
pub fn set_tss_stack(stack: *mut u8) {
    let mut tss = TSS.lock();
    tss.privilege_stack_table[0] = VirtAddr::from_ptr(stack);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_gdt_selectors() {
        assert_eq!(KERNEL_CODE_SELECTOR.0, 0x8);
        assert_eq!(KERNEL_DATA_SELECTOR.0, 0x10);
        assert_eq!(USER_CODE_SELECTOR.0, 0x18);
        assert_eq!(USER_DATA_SELECTOR.0, 0x20);
        assert_eq!(TSS_SELECTOR.0, 0x28);
    }
}