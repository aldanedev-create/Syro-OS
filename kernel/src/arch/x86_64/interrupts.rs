//! Interrupt handling for x86_64
//!
//! This module provides interrupt handling utilities including:
//! - PIC/APIC initialization
//! - Interrupt masking
//! - Acknowledgment
//! - Timer and keyboard handling

use spin::Mutex;
use lazy_static::lazy_static;

/// Are interrupts enabled?
static INTERRUPTS_ENABLED: Mutex<bool> = Mutex::new(false);

/// Timer tick counter
static TICK_COUNTER: Mutex<u64> = Mutex::new(0);

/// Keyboard buffer
static KEYBOARD_BUFFER: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// Initialize interrupt handling
pub unsafe fn init() {
    // Initialize the PIC (Programmable Interrupt Controller)
    init_pic();
    
    // Enable interrupts
    super::sti();
    
    *INTERRUPTS_ENABLED.lock() = true;
    
    log::debug!("Interrupt handling initialized");
}

/// Initialize the PIC
unsafe fn init_pic() {
    // ICW1: Initialize PIC
    super::outb(0x20, 0x11); // Master PIC
    super::outb(0xA0, 0x11); // Slave PIC
    
    // ICW2: Set interrupt vector offsets
    super::outb(0x21, 0x20); // Master: IRQ0-7 -> vectors 32-39
    super::outb(0xA1, 0x28); // Slave: IRQ8-15 -> vectors 40-47
    
    // ICW3: Tell PIC about the other PIC
    super::outb(0x21, 0x04); // Master: IRQ2 is connected to slave
    super::outb(0xA1, 0x02); // Slave: connected to master's IRQ2
    
    // ICW4: Set mode
    super::outb(0x21, 0x01); // 8086 mode
    super::outb(0xA1, 0x01);
    
    // Mask all interrupts initially
    super::outb(0x21, 0xFF); // Master
    super::outb(0xA1, 0xFF); // Slave
    
    // Unmask specific interrupts
    unmask_irq(0); // Timer
    unmask_irq(1); // Keyboard
    unmask_irq(3); // Serial
    unmask_irq(4); // Serial2
}

/// Enable an IRQ
pub unsafe fn unmask_irq(irq: u8) {
    let port = if irq < 8 { 0x21 } else { 0xA1 };
    let mask_irq = if irq < 8 { irq } else { irq - 8 };
    
    let mut mask = super::inb(port);
    mask &= !(1 << mask_irq);
    super::outb(port, mask);
}

/// Disable an IRQ
pub unsafe fn mask_irq(irq: u8) {
    let port = if irq < 8 { 0x21 } else { 0xA1 };
    let mask_irq = if irq < 8 { irq } else { irq - 8 };
    
    let mut mask = super::inb(port);
    mask |= 1 << mask_irq;
    super::outb(port, mask);
}

/// Acknowledge an IRQ
pub unsafe fn ack_irq(irq: u8) {
    // Send EOI to master PIC
    super::outb(0x20, 0x20);
    
    // Send EOI to slave PIC if needed
    if irq >= 8 {
        super::outb(0xA0, 0x20);
    }
}

/// Timer tick handler
pub fn timer_tick() {
    let mut counter = TICK_COUNTER.lock();
    *counter += 1;
    
    // Call scheduler on each tick
    #[cfg(feature = "multitasking")]
    {
        // TODO: Call scheduler
        // scheduler::tick();
    }
}

/// Get the current tick count
pub fn get_tick_count() -> u64 {
    *TICK_COUNTER.lock()
}

/// Keyboard interrupt handler
pub fn keyboard_interrupt(scancode: u8) {
    // Store scancode in buffer
    KEYBOARD_BUFFER.lock().push(scancode);
    
    // TODO: Process keyboard input
    // This should be handled by the keyboard driver
}

/// Get keyboard scancode
pub fn get_keyboard_scancode() -> Option<u8> {
    KEYBOARD_BUFFER.lock().pop()
}

/// Disable interrupts (nested safe)
pub fn disable() {
    unsafe {
        super::cli();
        let mut enabled = INTERRUPTS_ENABLED.lock();
        *enabled = false;
    }
}

/// Enable interrupts (nested safe)
pub fn enable() {
    unsafe {
        let mut enabled = INTERRUPTS_ENABLED.lock();
        if !*enabled {
            super::sti();
            *enabled = true;
        }
    }
}

/// Are interrupts enabled?
pub fn enabled() -> bool {
    *INTERRUPTS_ENABLED.lock()
}

/// Interrupt guard for critical sections
pub struct InterruptGuard {
    was_enabled: bool,
}

impl InterruptGuard {
    /// Create a new interrupt guard
    pub fn new() -> Self {
        let was_enabled = enabled();
        if was_enabled {
            disable();
        }
        Self { was_enabled }
    }
}

impl Drop for InterruptGuard {
    fn drop(&mut self) {
        if self.was_enabled {
            enable();
        }
    }
}

/// Execute a function with interrupts disabled
pub fn without_interrupts<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    let guard = InterruptGuard::new();
    f()
}

/// Critical section that can be nested
pub struct NestedInterruptGuard {
    depth: usize,
}

impl NestedInterruptGuard {
    /// Create a new nested interrupt guard
    pub fn new() -> Self {
        let mut depth = 0;
        // This would use thread-local storage in a real implementation
        // For now, we just use a simple approach
        if enabled() {
            disable();
            depth = 1;
        }
        Self { depth }
    }
}

impl Drop for NestedInterruptGuard {
    fn drop(&mut self) {
        if self.depth > 0 {
            // Only re-enable if this is the outermost guard
            self.depth -= 1;
            if self.depth == 0 {
                enable();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_interrupt_guard() {
        let was_enabled = enabled();
        
        {
            let _guard = InterruptGuard::new();
            assert!(!enabled());
        }
        
        assert_eq!(enabled(), was_enabled);
    }
}