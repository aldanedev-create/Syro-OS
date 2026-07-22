//! Interrupt Descriptor Table management
//!
//! This module handles the Interrupt Descriptor Table (IDT)
//! for interrupt and exception handling.

use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};
use x86_64::structures::idt::{HandlerFunc, HandlerFuncWithErr};
use x86_64::instructions::interrupts;

use spin::Mutex;
use lazy_static::lazy_static;

/// CPU exception vector numbers
pub const DIVIDE_ERROR: u8 = 0;
pub const DEBUG: u8 = 1;
pub const NMI: u8 = 2;
pub const BREAKPOINT: u8 = 3;
pub const OVERFLOW: u8 = 4;
pub const BOUND_RANGE_EXCEEDED: u8 = 5;
pub const INVALID_OPCODE: u8 = 6;
pub const DEVICE_NOT_AVAILABLE: u8 = 7;
pub const DOUBLE_FAULT: u8 = 8;
pub const COPROCESSOR_SEGMENT_OVERRUN: u8 = 9;
pub const INVALID_TSS: u8 = 10;
pub const SEGMENT_NOT_PRESENT: u8 = 11;
pub const STACK_SEGMENT_FAULT: u8 = 12;
pub const GENERAL_PROTECTION: u8 = 13;
pub const PAGE_FAULT: u8 = 14;
pub const RESERVED_15: u8 = 15;
pub const X87_FPU_FLOATING_POINT: u8 = 16;
pub const ALIGNMENT_CHECK: u8 = 17;
pub const MACHINE_CHECK: u8 = 18;
pub const SIMD_FLOATING_POINT: u8 = 19;
pub const VIRTUALIZATION: u8 = 20;
pub const CONTROL_PROTECTION: u8 = 21;

/// IRQ vector numbers
pub const IRQ_BASE: u8 = 32;
pub const IRQ_TIMER: u8 = IRQ_BASE + 0;
pub const IRQ_KEYBOARD: u8 = IRQ_BASE + 1;
pub const IRQ_SERIAL: u8 = IRQ_BASE + 3;
pub const IRQ_SERIAL2: u8 = IRQ_BASE + 4;
pub const IRQ_MOUSE: u8 = IRQ_BASE + 12;
pub const IRQ_IDE: u8 = IRQ_BASE + 14;
pub const IRQ_IDE2: u8 = IRQ_BASE + 15;

lazy_static! {
    /// The Interrupt Descriptor Table
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        
        // Set up exception handlers
        idt.divide_error.set_handler_fn(divide_error_handler);
        idt.debug.set_handler_fn(debug_handler);
        idt.non_maskable_interrupt.set_handler_fn(nmi_handler);
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.overflow.set_handler_fn(overflow_handler);
        idt.bound_range_exceeded.set_handler_fn(bound_range_exceeded_handler);
        idt.invalid_opcode.set_handler_fn(invalid_opcode_handler);
        idt.device_not_available.set_handler_fn(device_not_available_handler);
        idt.double_fault.set_handler_fn(double_fault_handler);
        idt.coprocessor_segment_overrun.set_handler_fn(coprocessor_segment_overrun_handler);
        idt.invalid_tss.set_handler_fn(invalid_tss_handler);
        idt.segment_not_present.set_handler_fn(segment_not_present_handler);
        idt.stack_segment_fault.set_handler_fn(stack_segment_fault_handler);
        idt.general_protection_fault.set_handler_fn(general_protection_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        idt.x87_floating_point.set_handler_fn(x87_fpu_handler);
        idt.alignment_check.set_handler_fn(alignment_check_handler);
        idt.machine_check.set_handler_fn(machine_check_handler);
        idt.simd_floating_point.set_handler_fn(simd_fp_handler);
        idt.virtualization.set_handler_fn(virtualization_handler);
        
        // Set up IRQ handlers
        idt[IRQ_TIMER as usize].set_handler_fn(timer_interrupt_handler);
        idt[IRQ_KEYBOARD as usize].set_handler_fn(keyboard_interrupt_handler);
        
        idt
    };
}

/// Initialize the IDT
pub unsafe fn init() {
    // Load the IDT
    IDT.load();
    
    log::debug!("IDT initialized");
}

// Exception handlers

/// Divide error handler
extern "x86-interrupt" fn divide_error_handler(stack_frame: InterruptStackFrame) {
    log::error!("Divide Error: {:?}", stack_frame);
    panic!("Divide Error");
}

/// Debug handler
extern "x86-interrupt" fn debug_handler(stack_frame: InterruptStackFrame) {
    log::debug!("Debug exception: {:?}", stack_frame);
    // Continue execution
}

/// Non-Maskable Interrupt handler
extern "x86-interrupt" fn nmi_handler(stack_frame: InterruptStackFrame) {
    log::error!("Non-Maskable Interrupt: {:?}", stack_frame);
    panic!("NMI");
}

/// Breakpoint handler
extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    log::debug!("Breakpoint: {:?}", stack_frame);
    // Continue execution
}

/// Overflow handler
extern "x86-interrupt" fn overflow_handler(stack_frame: InterruptStackFrame) {
    log::error!("Overflow: {:?}", stack_frame);
    panic!("Overflow");
}

/// Bound range exceeded handler
extern "x86-interrupt" fn bound_range_exceeded_handler(stack_frame: InterruptStackFrame) {
    log::error!("Bound Range Exceeded: {:?}", stack_frame);
    panic!("Bound Range Exceeded");
}

/// Invalid opcode handler
extern "x86-interrupt" fn invalid_opcode_handler(stack_frame: InterruptStackFrame) {
    log::error!("Invalid Opcode: {:?}", stack_frame);
    panic!("Invalid Opcode");
}

/// Device not available handler
extern "x86-interrupt" fn device_not_available_handler(stack_frame: InterruptStackFrame) {
    log::error!("Device Not Available: {:?}", stack_frame);
    panic!("Device Not Available");
}

/// Double fault handler
extern "x86-interrupt" fn double_fault_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    log::error!("Double Fault: error=0x{:x}, {:?}", error_code, stack_frame);
    panic!("Double Fault");
}

/// Coprocessor segment overrun handler
extern "x86-interrupt" fn coprocessor_segment_overrun_handler(stack_frame: InterruptStackFrame) {
    log::error!("Coprocessor Segment Overrun: {:?}", stack_frame);
    panic!("Coprocessor Segment Overrun");
}

/// Invalid TSS handler
extern "x86-interrupt" fn invalid_tss_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    log::error!("Invalid TSS: error=0x{:x}, {:?}", error_code, stack_frame);
    panic!("Invalid TSS");
}

/// Segment not present handler
extern "x86-interrupt" fn segment_not_present_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    log::error!("Segment Not Present: error=0x{:x}, {:?}", error_code, stack_frame);
    panic!("Segment Not Present");
}

/// Stack segment fault handler
extern "x86-interrupt" fn stack_segment_fault_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    log::error!("Stack Segment Fault: error=0x{:x}, {:?}", error_code, stack_frame);
    panic!("Stack Segment Fault");
}

/// General protection fault handler
extern "x86-interrupt" fn general_protection_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    log::error!("General Protection Fault: error=0x{:x}, {:?}", error_code, stack_frame);
    panic!("General Protection Fault");
}

/// Page fault handler
extern "x86-interrupt" fn page_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    use x86_64::registers::control::Cr2;
    
    let fault_address = Cr2::read();
    log::error!(
        "Page Fault: address=0x{:x}, error={:?}, {:?}",
        fault_address.as_u64(),
        error_code,
        stack_frame
    );
    
    // Check if it's a kernel page fault
    if fault_address.as_u64() < 0xffff_8000_0000_0000 {
        panic!("Kernel page fault at 0x{:x}", fault_address.as_u64());
    }
    
    // TODO: Handle user page faults
    panic!("Page Fault");
}

/// x87 FPU floating point handler
extern "x86-interrupt" fn x87_fpu_handler(stack_frame: InterruptStackFrame) {
    log::error!("x87 FPU Floating Point Error: {:?}", stack_frame);
    panic!("x87 FPU Error");
}

/// Alignment check handler
extern "x86-interrupt" fn alignment_check_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    log::error!("Alignment Check: error=0x{:x}, {:?}", error_code, stack_frame);
    panic!("Alignment Check");
}

/// Machine check handler
extern "x86-interrupt" fn machine_check_handler(stack_frame: InterruptStackFrame) -> ! {
    log::error!("Machine Check: {:?}", stack_frame);
    panic!("Machine Check");
}

/// SIMD floating point handler
extern "x86-interrupt" fn simd_fp_handler(stack_frame: InterruptStackFrame) {
    log::error!("SIMD Floating Point Exception: {:?}", stack_frame);
    panic!("SIMD FP Exception");
}

/// Virtualization handler
extern "x86-interrupt" fn virtualization_handler(stack_frame: InterruptStackFrame) {
    log::error!("Virtualization Exception: {:?}", stack_frame);
    panic!("Virtualization Exception");
}

// IRQ handlers

/// Timer interrupt handler
extern "x86-interrupt" fn timer_interrupt_handler(stack_frame: InterruptStackFrame) {
    // Call the timer tick function
    super::interrupts::timer_tick();
    
    // Acknowledge the interrupt
    unsafe {
        super::interrupts::ack_irq(0);
    }
}

/// Keyboard interrupt handler
extern "x86-interrupt" fn keyboard_interrupt_handler(stack_frame: InterruptStackFrame) {
    // Read keyboard scancode
    let scancode = unsafe { super::inb(0x60) };
    super::interrupts::keyboard_interrupt(scancode);
    
    // Acknowledge the interrupt
    unsafe {
        super::interrupts::ack_irq(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_idt_irq_base() {
        assert_eq!(IRQ_BASE, 32);
        assert_eq!(IRQ_TIMER, 32);
        assert_eq!(IRQ_KEYBOARD, 33);
    }
}