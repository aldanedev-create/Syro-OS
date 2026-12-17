//! GDT/TSS/IDT, PIC/PIT, exception and IRQ dispatch, syscall MSR setup.

use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicU64, Ordering};

use crate::sync::Global;
use crate::{console, input, net, sched, serial, syscall};

global_asm!(
    include_str!("isr.inc"),
    isr_dispatch = sym isr_dispatch,
    syscall_dispatch = sym syscall_dispatch_entry,
);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TrapFrame {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rbp: u64,
    pub rbx: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rax: u64,
    pub vector: u64,
    pub error: u64,
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

impl TrapFrame {
    pub fn is_user(&self) -> bool {
        (self.cs & 3) == 3
    }
}

pub static TICKS: AtomicU64 = AtomicU64::new(0);
pub const TICK_HZ: u64 = 100;

/// Per-CPU data pointed to by GS base while in kernel mode.
#[repr(C)]
pub struct PerCpu {
    pub kernel_stack_top: u64,
    pub scratch_user_rsp: u64,
}

static PERCPU: Global<PerCpu> = Global::new(PerCpu {
    kernel_stack_top: 0,
    scratch_user_rsp: 0,
});

#[repr(C, packed)]
struct Tss {
    reserved0: u32,
    rsp0: u64,
    rsp1: u64,
    rsp2: u64,
    reserved_ist: u64,
    ist: [u64; 7],
    reserved1: u64,
    reserved2: u16,
    iomap_base: u16,
}

static mut TSS: Tss = Tss {
    reserved0: 0,
    rsp0: 0,
    rsp1: 0,
    rsp2: 0,
    reserved_ist: 0,
    ist: [0; 7],
    reserved1: 0,
    reserved2: 0,
    iomap_base: 104,
};

static mut GDT: [u64; 8] = [0; 8];

#[repr(C, packed)]
struct DescriptorTablePtr {
    limit: u16,
    base: u64,
}

#[repr(C, align(16))]
struct Idt {
    entries: [IdtEntry; 256],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    type_attr: u8,
    offset_mid: u16,
    offset_high: u32,
    zero: u32,
}

static mut IDT: Idt = Idt {
    entries: [IdtEntry {
        offset_low: 0,
        selector: 0,
        ist: 0,
        type_attr: 0,
        offset_mid: 0,
        offset_high: 0,
        zero: 0,
    }; 256],
};

unsafe extern "C" {
    static isr_table: [u64; 48];
    fn trap_return();
    fn syscall_entry();
    fn switch_context(prev: *mut u64, next: u64);
    fn syro_reload_cs();
}

pub fn set_kernel_stack(top: u64) {
    unsafe {
        (*PERCPU.ptr()).kernel_stack_top = top;
        core::ptr::addr_of_mut!(TSS).cast::<u8>().add(4).cast::<u64>().write_unaligned(top);
    }
}

pub fn tss_base() -> u64 {
    core::ptr::addr_of!(TSS) as u64
}

pub fn tss_rsp0() -> u64 {
    unsafe { core::ptr::addr_of!(TSS).cast::<u8>().add(4).cast::<u64>().read_unaligned() }
}

pub fn init_gdt() {
    unsafe {
        let gdt = core::ptr::addr_of_mut!(GDT) as *mut u64;
        // 0: null
        *gdt.add(0) = 0;
        // 1: 0x08 kernel code (64-bit)
        *gdt.add(1) = 0x00AF_9A00_0000_FFFF;
        // 2: 0x10 kernel data
        *gdt.add(2) = 0x00CF_9200_0000_FFFF;
        // 3: 0x18 user code (DPL 3) -> selector 0x1B
        *gdt.add(3) = 0x00AF_FA00_0000_FFFF;
        // 4: 0x20 user data (DPL 3) -> selector 0x23
        *gdt.add(4) = 0x00CF_F200_0000_FFFF;
        // 5-6: TSS descriptor at 0x28
        let tss_addr = core::ptr::addr_of!(TSS) as u64;
        let limit = (core::mem::size_of::<Tss>() - 1) as u64;
        let base = tss_addr;
        let low = (limit & 0xFFFF)
            | ((base & 0xFFFFFF) << 16)
            | (0x89u64 << 40) // present, type=9 (available 64-bit TSS)
            | (((limit >> 16) & 0xF) << 48)
            | (((base >> 24) & 0xFF) << 56);
        let high = (base >> 32) & 0xFFFF_FFFF;
        *gdt.add(5) = low;
        *gdt.add(6) = high;

        let gdtr = DescriptorTablePtr {
            limit: (core::mem::size_of::<[u64; 8]>() - 1) as u16,
            base: gdt as u64,
        };
        asm!(
            "lgdt [{p}]",
            "mov ax, 0x10",
            "mov ds, ax",
            "mov es, ax",
            "mov ss, ax",
            "mov fs, ax",
            "mov gs, ax",
            p = in(reg) &gdtr,
            out("ax") _,
            options(nostack),
        );
        syro_reload_cs();
        asm!("mov ax, 0x28", "ltr ax", out("ax") _);
    }
}

fn idt_set(vector: usize, handler: u64, dpl: u8) {
    unsafe {
        let e = &mut IDT.entries[vector];
        e.offset_low = (handler & 0xFFFF) as u16;
        e.selector = 0x08;
        e.ist = 0;
        e.type_attr = 0x8E | (dpl << 5);
        e.offset_mid = ((handler >> 16) & 0xFFFF) as u16;
        e.offset_high = (handler >> 32) as u32;
        e.zero = 0;
    }
}

pub fn init_idt() {
    unsafe {
        let table = core::ptr::addr_of!(isr_table) as *const u64;
        for i in 0..48 {
            idt_set(i, *table.add(i), 0);
        }
        let idtr = DescriptorTablePtr {
            limit: (core::mem::size_of::<Idt>() - 1) as u16,
            base: core::ptr::addr_of!(IDT) as u64,
        };
        asm!("lidt [{p}]", p = in(reg) &idtr, options(readonly, nostack));
    }
}

pub fn init_syscall() {
    unsafe {
        let percpu = PERCPU.ptr() as u64;
        wrmsr(0xC000_0081, (0x18u64 << 48) | (0x08u64 << 32)); // STAR
        wrmsr(0xC000_0082, syscall_entry as usize as u64); // LSTAR
        wrmsr(0xC000_0084, 0x700); // FMASK: clear IF, DF, TF
        // EFER.SCE
        let efer = rdmsr(0xC000_0080);
        wrmsr(0xC000_0080, efer | 1);
        // GS base = 0 (user), kernel GS base = percpu
        wrmsr(0xC000_0101, 0);
        wrmsr(0xC000_0102, percpu);
        // Enter kernel mode with GS pointing at the per-CPU block.
        asm!("swapgs");
    }
}

pub fn syscall_entry_addr() -> u64 {
    syscall_entry as usize as u64
}

pub fn trap_return_addr() -> u64 {
    trap_return as usize as u64
}

pub fn switch_context_fn() -> unsafe extern "C" fn(*mut u64, u64) {
    unsafe { core::mem::transmute(switch_context as *const ()) }
}

#[inline]
pub unsafe fn rdmsr(msr: u32) -> u64 {
    let (lo, hi): (u32, u32);
    unsafe {
        asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi, options(nomem, nostack));
    }
    ((hi as u64) << 32) | lo as u64
}

#[inline]
pub unsafe fn wrmsr(msr: u32, val: u64) {
    unsafe {
        asm!("wrmsr", in("ecx") msr, in("eax") val as u32, in("edx") (val >> 32) as u32, options(nomem, nostack));
    }
}

pub fn cli() {
    unsafe { asm!("cli", options(nomem, nostack)); }
}

pub fn sti() {
    unsafe { asm!("sti", options(nomem, nostack)); }
}

pub fn hlt() {
    unsafe { asm!("hlt", options(nomem, nostack)); }
}

pub fn idle_halt() {
    // Enable interrupts and halt until the next interrupt.
    unsafe {
        asm!("sti; hlt", options(nomem, nostack));
    }
}

// ---- 8259 PIC --------------------------------------------------------------

const PIC1: u16 = 0x20;
const PIC2: u16 = 0xA0;

unsafe fn io_wait() {
    unsafe { serial::outb(0x80, 0); }
}

pub fn init_pic() {
    unsafe {
        serial::outb(PIC1 + 1, 0xFF);
        serial::outb(PIC2 + 1, 0xFF);
        serial::outb(PIC1, 0x11);
        io_wait();
        serial::outb(PIC2, 0x11);
        io_wait();
        serial::outb(PIC1 + 1, 0x20); // master offset 32
        io_wait();
        serial::outb(PIC2 + 1, 0x28); // slave offset 40
        io_wait();
        serial::outb(PIC1 + 1, 0x04);
        io_wait();
        serial::outb(PIC2 + 1, 0x02);
        io_wait();
        serial::outb(PIC1 + 1, 0x01);
        io_wait();
        serial::outb(PIC2 + 1, 0x01);
        io_wait();
        // Unmask: IRQ0 timer, IRQ1 keyboard, IRQ2 cascade, IRQ4 serial
        serial::outb(PIC1 + 1, 0b1110_1000);
        // Unmask: IRQ12 mouse (bit 4 of slave)
        serial::outb(PIC2 + 1, 0b1110_1111);
    }
}

fn pic_eoi(vector: u64) {
    unsafe {
        if vector >= 40 {
            serial::outb(PIC2, 0x20);
        }
        serial::outb(PIC1, 0x20);
    }
}

pub fn init_pit(hz: u32) {
    let divisor = (1_193_182u32 / hz) as u16;
    unsafe {
        serial::outb(0x43, 0x36);
        serial::outb(0x40, (divisor & 0xFF) as u8);
        serial::outb(0x40, (divisor >> 8) as u8);
    }
}

// ---- Dispatch --------------------------------------------------------------

extern "C" fn isr_dispatch(frame: *mut TrapFrame, vector: u64) {
    let f = unsafe { &mut *frame };

    if vector < 32 {
        handle_exception(f, vector);
        return;
    }
    let from_user = f.is_user();
    match vector {
        32 => {
            // Timer
            pic_eoi(vector);
            let t = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
            input::poll_serial();
            net::poll();
            sched::on_tick(t, from_user);
        }
        33 => {
            pic_eoi(vector);
            input::on_keyboard_irq();
        }
        36 => {
            pic_eoi(vector);
            input::on_serial_irq();
        }
        44 => {
            pic_eoi(vector);
            input::on_mouse_irq();
        }
        _ => {
            pic_eoi(vector);
        }
    }
}

extern "C" fn syscall_dispatch_entry(frame: *mut TrapFrame) {
    let f = unsafe { &mut *frame };
    syscall::dispatch(f);
}

fn handle_exception(f: &mut TrapFrame, vector: u64) {
    let cr2 = read_cr2();
    if f.is_user() && (vector == 14 || vector == 13 || vector == 6 || vector == 0) {
        // User-mode fault: kill the faulting process.
        let pid = sched::current_pid();
        crate::kprintln!(
            "[kernel] user fault pid={} vector={} rip={:#x} cr2={:#x} error={:#x}",
            pid,
            vector,
            f.rip,
            cr2,
            f.error
        );
        sched::kill_current(128 + vector as i32);
        return;
    }
    let names = [
        "divide error",
        "debug",
        "NMI",
        "breakpoint",
        "overflow",
        "bound range",
        "invalid opcode",
        "device not available",
        "double fault",
        "coprocessor segment",
        "invalid TSS",
        "segment not present",
        "stack fault",
        "general protection fault",
        "page fault",
        "reserved",
        "x87 FP",
        "alignment check",
        "machine check",
        "SIMD FP",
        "virtualization",
        "control protection",
    ];
    let name = names.get(vector as usize).copied().unwrap_or("unknown exception");
    crate::kprintln!(
        "[kernel] PANIC: {} (vector {}) rip={:#x} rsp={:#x} cr2={:#x} error={:#x}",
        name,
        vector,
        f.rip,
        f.rsp,
        cr2,
        f.error
    );
    crate::kprintln!(
        "  rax={:#x} rbx={:#x} rcx={:#x} rdx={:#x} rsi={:#x} rdi={:#x} rbp={:#x}",
        f.rax, f.rbx, f.rcx, f.rdx, f.rsi, f.rdi, f.rbp
    );
    crate::kprintln!(
        "  r8={:#x} r9={:#x} r10={:#x} r11={:#x} r12={:#x} r13={:#x} r14={:#x} r15={:#x}",
        f.r8, f.r9, f.r10, f.r11, f.r12, f.r13, f.r14, f.r15
    );
    crate::kprintln!("  cs={:#x} ss={:#x} rflags={:#x}", f.cs, f.ss, f.rflags);
    console::panic_screen(name, f.rip, f.rsp, cr2, vector);
    loop {
        cli();
        hlt();
    }
}

pub fn read_cr2() -> u64 {
    let v: u64;
    unsafe {
        asm!("mov {}, cr2", out(reg) v, options(nomem, nostack));
    }
    v
}

pub fn read_cr3() -> u64 {
    let v: u64;
    unsafe {
        asm!("mov {}, cr3", out(reg) v, options(nomem, nostack));
    }
    v
}

pub fn write_cr3(v: u64) {
    unsafe {
        asm!("mov cr3, {}", in(reg) v, options(nostack));
    }
}
