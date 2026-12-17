//! ACPI table parsing (RSDP -> RSDT/XSDT -> FADT/DSDT), power off, reboot and RTC.

use syro_abi::Time;

use crate::serial;
use crate::sync::Global;

struct AcpiState {
    pm1a_cnt: u16,
    pm1b_cnt: u16,
    slp_typ: u8,
    reset_addr: u64,
    reset_val: u8,
    valid: bool,
}

static ACPI: Global<AcpiState> = Global::new(AcpiState {
    pm1a_cnt: 0,
    pm1b_cnt: 0,
    slp_typ: 0,
    reset_addr: 0,
    reset_val: 0,
    valid: false,
});

unsafe fn read_u32(addr: usize) -> u32 {
    unsafe { core::ptr::read_unaligned(addr as *const u32) }
}
unsafe fn read_u64(addr: usize) -> u64 {
    unsafe { core::ptr::read_unaligned(addr as *const u64) }
}
unsafe fn read_u16(addr: usize) -> u16 {
    unsafe { core::ptr::read_unaligned(addr as *const u16) }
}
unsafe fn read_u8(addr: usize) -> u8 {
    unsafe { core::ptr::read_unaligned(addr as *const u8) }
}

fn sig_eq(addr: usize, sig: &[u8]) -> bool {
    unsafe {
        let p = addr as *const u8;
        for (i, b) in sig.iter().enumerate() {
            if *p.add(i) != *b {
                return false;
            }
        }
        true
    }
}

pub fn init(rsdp: usize) -> bool {
    if rsdp == 0 {
        return false;
    }
    unsafe {
        if !sig_eq(rsdp, b"RSD PTR ") {
            crate::kprintln!("[acpi] bad RSDP signature");
            return false;
        }
        let revision = read_u8(rsdp + 15);
        let (root, entry_size, is_xsdt) = if revision >= 2 {
            (read_u64(rsdp + 24) as usize, 8usize, true)
        } else {
            (read_u32(rsdp + 16) as usize, 4usize, false)
        };
        if root == 0 {
            return false;
        }
        let len = read_u32(root + 4) as usize;
        let count = (len.saturating_sub(36)) / entry_size;
        let mut fadt = 0usize;
        let mut dsdt = 0usize;
        for i in 0..count {
            let entry_addr = root + 36 + i * entry_size;
            let tbl = if is_xsdt {
                read_u64(entry_addr) as usize
            } else {
                read_u32(entry_addr) as usize
            };
            if tbl == 0 {
                continue;
            }
            if sig_eq(tbl, b"FACP") {
                fadt = tbl;
            }
        }
        if fadt == 0 {
            crate::kprintln!("[acpi] FADT not found");
            return false;
        }
        let pm1a = read_u32(fadt + 64) as u16;
        let pm1b = read_u32(fadt + 68) as u16;
        dsdt = read_u32(fadt + 40) as usize;
        let reset_addr = if read_u8(fadt + 116) != 0 {
            read_u64(fadt + 116 + 4)
        } else {
            0
        };
        let reset_val = read_u8(fadt + 128);

        // Find S5 sleep type in DSDT AML.
        let mut slp_typ = 0u8;
        if dsdt != 0 {
            if let Some(v) = find_s5_sleep_type(dsdt) {
                slp_typ = v;
            }
        }
        let st = ACPI.m();
        st.pm1a_cnt = pm1a;
        st.pm1b_cnt = pm1b;
        st.slp_typ = slp_typ;
        st.reset_addr = reset_addr;
        st.reset_val = reset_val;
        st.valid = true;
        crate::kprintln!(
            "[acpi] FADT pm1a={:#x} pm1b={:#x} slp_typ={} dsdt={:#x}",
            pm1a, pm1b, slp_typ, dsdt
        );
        true
    }
}

fn find_s5_sleep_type(dsdt: usize) -> Option<u8> {
    unsafe {
        let len = read_u32(dsdt + 4) as usize;
        if len < 64 || len > 2 * 1024 * 1024 {
            return None;
        }
        let bytes = core::slice::from_raw_parts(dsdt as *const u8, len);
        let needle = b"_S5_";
        let mut i = 36;
        while i + 8 < len {
            if &bytes[i..i + 4] == needle {
                // Name(_S5, Package(...)): skip to package opcode 0x12
                let mut j = i + 4;
                let mut steps = 0;
                while j < len && steps < 16 {
                    if bytes[j] == 0x12 {
                        // package: pkglen (PkgLength), num_elements, then first element
                        let mut k = j + 1;
                        // PkgLength: 1-4 bytes; skip based on lead byte top 2 bits
                        let lead = bytes[k];
                        let extra = (lead >> 6) as usize;
                        k += 1 + extra;
                        // num elements
                        let num = bytes[k];
                        k += 1;
                        if num == 0 {
                            return None;
                        }
                        // first element
                        if bytes[k] == 0x0A && k + 1 < len {
                            return Some(bytes[k + 1]);
                        } else if bytes[k] == 0x00 || bytes[k] == 0x01 {
                            return Some(bytes[k]);
                        }
                        return None;
                    }
                    j += 1;
                    steps += 1;
                }
            }
            i += 1;
        }
        None
    }
}

pub fn power_off() -> ! {
    unsafe {
        let st = ACPI.r();
        if st.valid && st.pm1a_cnt != 0 {
            let val = ((st.slp_typ as u16) << 10) | 0x2000;
            serial::outw(st.pm1a_cnt, val);
            if st.pm1b_cnt != 0 {
                serial::outw(st.pm1b_cnt, val);
            }
            for _ in 0..10_000_000 {
                core::hint::spin_loop();
            }
            // Try the alternate SLP_TYPa values QEMU accepts.
            for typ in [5u16, 1, 2, 3, 4, 6, 7] {
                serial::outw(st.pm1a_cnt, (typ << 10) | 0x2000);
                for _ in 0..1_000_000 {
                    core::hint::spin_loop();
                }
            }
        }
        // Fallback: keyboard controller reset
        serial::outb(0x64, 0xFE);
    }
    loop {
        crate::cpu::cli();
        crate::cpu::hlt();
    }
}

pub fn reboot() -> ! {
    unsafe {
        let st = ACPI.r();
        if st.reset_addr != 0 {
            let addr = st.reset_addr;
            if (addr & 0xFFFF_FFFF_0000_0000) == 0 {
                serial::outb(addr as u16, st.reset_val);
            } else {
                core::ptr::write_volatile(addr as *mut u8, st.reset_val);
            }
        }
        // Keyboard controller pulse reset
        serial::outb(0x64, 0xFE);
        // PCI reset control
        serial::outb(0xCF9, 0x06);
    }
    loop {
        crate::cpu::cli();
        crate::cpu::hlt();
    }
}

fn cmos_read(reg: u8) -> u8 {
    unsafe {
        serial::outb(0x70, reg);
        serial::inb(0x71)
    }
}

fn bcd_to_bin(v: u8) -> u8 {
    ((v >> 4) * 10) + (v & 0xF)
}

pub fn rtc_now() -> Time {
    // Wait for update-in-progress to clear.
    for _ in 0..1_000_000 {
        if (cmos_read(0x0A) & 0x80) == 0 {
            break;
        }
    }
    let sec = cmos_read(0x00);
    let min = cmos_read(0x02);
    let hour = cmos_read(0x04);
    let day = cmos_read(0x07);
    let month = cmos_read(0x08);
    let year = cmos_read(0x09);
    let weekday = cmos_read(0x06);
    let regb = cmos_read(0x0B);
    let bcd = (regb & 0x04) == 0;
    let h12 = (regb & 0x02) == 0;
    let (s, m, mut h, d, mo, y) = if bcd {
        (
            bcd_to_bin(sec),
            bcd_to_bin(min),
            bcd_to_bin(hour & 0x7F),
            bcd_to_bin(day),
            bcd_to_bin(month),
            bcd_to_bin(year),
        )
    } else {
        (sec, min, hour & 0x7F, day, month, year)
    };
    if h12 {
        let pm = (hour & 0x80) != 0;
        h %= 12;
        if pm {
            h += 12;
        }
    }
    Time {
        year: 2000 + y as u16,
        month: mo,
        day: d,
        hour: h,
        min: m,
        sec: s,
        wday: weekday,
    }
}
