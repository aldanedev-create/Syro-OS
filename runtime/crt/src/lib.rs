//! Syro OS freestanding userland runtime (syro-crt).
//!
//! Provides `_start`, a bump allocator backed by `brk`, syscall wrappers and
//! small helpers shared by all user-space programs.

#![no_std]
#![allow(unsafe_op_in_unsafe_fn)]

extern crate alloc;

pub use alloc::boxed::Box;
pub use alloc::format;
pub use alloc::string::{String, ToString};
pub use alloc::vec;
pub use alloc::vec::Vec;

use core::alloc::{GlobalAlloc, Layout};
use core::arch::{asm, global_asm};
use core::fmt::{self, Write};
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicUsize, Ordering};

pub use syro_abi::*;

// ---- Syscall entry ---------------------------------------------------------

#[inline(always)]
pub fn syscall6(nr: u64, a: u64, b: u64, c: u64, d: u64, e: u64, f: u64) -> i64 {
    let ret: i64;
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") nr as i64 => ret,
            in("rdi") a as u64,
            in("rsi") b as u64,
            in("rdx") c as u64,
            in("r10") d as u64,
            in("r8") e as u64,
            in("r9") f as u64,
            out("rcx") _,
            out("r11") _,
            options(nostack)
        );
    }
    ret
}

#[inline(always)]
pub fn syscall3(nr: u64, a: u64, b: u64, c: u64) -> i64 {
    syscall6(nr, a, b, c, 0, 0, 0)
}

#[inline(always)]
pub fn syscall2(nr: u64, a: u64, b: u64) -> i64 {
    syscall6(nr, a, b, 0, 0, 0, 0)
}

#[inline(always)]
pub fn syscall1(nr: u64, a: u64) -> i64 {
    syscall6(nr, a, 0, 0, 0, 0, 0)
}

#[inline(always)]
pub fn syscall0(nr: u64) -> i64 {
    syscall6(nr, 0, 0, 0, 0, 0, 0)
}

global_asm!(
    r#"
.global _start
_start:
  xor rbp, rbp
  call syro_main
  mov rdi, rax
  mov rax, 0
  syscall
1:
  jmp 1b
"#
);

// ---- Allocator (bump, backed by brk) ---------------------------------------

static HEAP_CUR: AtomicUsize = AtomicUsize::new(0);

struct BumpAlloc;

unsafe impl GlobalAlloc for BumpAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align = layout.align().max(16);
        let size = layout.size();
        let mut cur = HEAP_CUR.load(Ordering::Relaxed);
        if cur == 0 {
            let base = sys_brk(0);
            if base <= 0 {
                return core::ptr::null_mut();
            }
            cur = base as usize;
        }
        let aligned = (cur + align - 1) & !(align - 1);
        let new_end = aligned + size;
        // Grow brk in 64 KiB chunks to reduce syscalls.
        let need = (new_end + 0xFFFF) & !0xFFFF;
        if sys_brk(need) < 0 {
            return core::ptr::null_mut();
        }
        HEAP_CUR.store(new_end, Ordering::Relaxed);
        aligned as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

#[global_allocator]
static ALLOC: BumpAlloc = BumpAlloc;

// ---- Panic / printing ------------------------------------------------------

struct FdWriter(i32);

impl Write for FdWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut off = 0usize;
        let bytes = s.as_bytes();
        while off < bytes.len() {
            let r = syscall3(sys::WRITE, self.0 as u64, bytes[off..].as_ptr() as u64, (bytes.len() - off) as u64);
            if r <= 0 {
                break;
            }
            off += r as usize;
        }
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print_fd(fd: i32, args: fmt::Arguments) {
    let _ = FdWriter(fd).write_fmt(args);
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::_print_fd(1, format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! println {
    () => {{ $crate::_print_fd(1, format_args!("\n")); }};
    ($($arg:tt)*) => {{
        $crate::_print_fd(1, format_args!("{}\n", format_args!($($arg)*)));
    }};
}

#[macro_export]
macro_rules! eprintln {
    ($($arg:tt)*) => {{
        $crate::_print_fd(2, format_args!("{}\n", format_args!($($arg)*)));
    }};
}

#[panic_handler]
fn panic_handler(info: &PanicInfo) -> ! {
    let _ = FdWriter(2).write_fmt(format_args!("[panic] {}\n", info));
    syscall1(sys::EXIT, 101);
    loop {
        unsafe { asm!("hlt") };
    }
}

// ---- Process / time / memory ----------------------------------------------

pub fn exit(code: i32) -> ! {
    syscall1(sys::EXIT, code as u64);
    loop {}
}

pub fn getpid() -> i32 {
    syscall0(sys::GETPID) as i32
}

pub fn yield_now() {
    syscall0(sys::YIELD);
}

pub fn sleep_ms(ms: u64) {
    syscall1(sys::SLEEP, ms);
}

pub fn uptime_ms() -> u64 {
    syscall0(sys::UPTIME) as u64
}

pub fn sys_brk(addr: usize) -> i64 {
    syscall1(sys::BRK, addr as u64)
}

pub fn sysinfo() -> SysInfo {
    let mut info = SysInfo::default();
    syscall1(sys::SYSINFO, &mut info as *mut SysInfo as u64);
    info
}

pub fn spawn(path: &str, args: &[&str]) -> Result<i32, i64> {
    let cpath = cstring(path);
    let mut ptrs: Vec<u64> = Vec::new();
    let mut keep: Vec<Vec<u8>> = Vec::new();
    for a in args {
        let mut c = cstring(a);
        ptrs.push(c.as_ptr() as u64);
        keep.push(c);
    }
    // Note: push may reallocate; rebuild pointers after all allocations done.
    ptrs.clear();
    for c in keep.iter() {
        ptrs.push(c.as_ptr() as u64);
    }
    ptrs.push(0);
    let r = syscall3(sys::SPAWN, cpath.as_ptr() as u64, ptrs.as_ptr() as u64, 0);
    if r < 0 {
        Err(r)
    } else {
        Ok(r as i32)
    }
}

pub fn wait(pid: i32) -> Result<(i32, i32), i64> {
    let mut status: i32 = 0;
    let r = syscall2(sys::WAIT, pid as i64 as u64, &mut status as *mut i32 as u64);
    if r < 0 {
        Err(r)
    } else {
        Ok((r as i32, status))
    }
}

pub fn kill(pid: i32) -> Result<(), i64> {
    let r = syscall2(sys::KILL, pid as i64 as u64, 9);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn shutdown() -> ! {
    syscall0(sys::SHUTDOWN);
    loop {}
}

pub fn reboot() -> ! {
    syscall0(sys::REBOOT);
    loop {}
}

pub fn rtc_now() -> Time {
    let mut t = Time::default();
    syscall1(sys::RTC, &mut t as *mut Time as u64);
    t
}

pub fn log_line(s: &str) {
    syscall2(sys::LOG, s.as_ptr() as u64, s.len() as u64);
}

// ---- Strings / paths -------------------------------------------------------

pub fn cstring(s: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(s.len() + 1);
    v.extend_from_slice(s.as_bytes());
    v.push(0);
    v
}

pub fn cstr_from_buf(buf: &[u8]) -> &str {
    let mut n = 0;
    while n < buf.len() && buf[n] != 0 {
        n += 1;
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("")
}

// ---- Filesystem ------------------------------------------------------------

pub fn open(path: &str, flags: u64) -> Result<i32, i64> {
    let c = cstring(path);
    let r = syscall2(sys::OPEN, c.as_ptr() as u64, flags);
    if r < 0 { Err(r) } else { Ok(r as i32) }
}

pub fn read(fd: i32, buf: &mut [u8]) -> Result<usize, i64> {
    let r = syscall3(sys::READ, fd as i64 as u64, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r < 0 { Err(r) } else { Ok(r as usize) }
}

pub fn write(fd: i32, buf: &[u8]) -> Result<usize, i64> {
    let r = syscall3(sys::WRITE, fd as i64 as u64, buf.as_ptr() as u64, buf.len() as u64);
    if r < 0 { Err(r) } else { Ok(r as usize) }
}

pub fn close(fd: i32) {
    syscall1(sys::CLOSE, fd as i64 as u64);
}

pub fn readdir(fd: i32, index: usize) -> Option<Dirent> {
    let mut d = Dirent::default();
    let r = syscall3(sys::READDIR, fd as i64 as u64, index as u64, &mut d as *mut Dirent as u64);
    if r == 1 {
        Some(d)
    } else {
        None
    }
}

pub fn stat(path: &str) -> Result<Stat, i64> {
    let c = cstring(path);
    let mut st = Stat::default();
    let r = syscall2(sys::STAT, c.as_ptr() as u64, &mut st as *mut Stat as u64);
    if r < 0 { Err(r) } else { Ok(st) }
}

pub fn mkdir(path: &str) -> Result<(), i64> {
    let c = cstring(path);
    let r = syscall1(sys::MKDIR, c.as_ptr() as u64);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn unlink(path: &str) -> Result<(), i64> {
    let c = cstring(path);
    let r = syscall1(sys::UNLINK, c.as_ptr() as u64);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn rename(old: &str, new: &str) -> Result<(), i64> {
    let co = cstring(old);
    let cn = cstring(new);
    let r = syscall2(sys::RENAME, co.as_ptr() as u64, cn.as_ptr() as u64);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn chdir(path: &str) -> Result<(), i64> {
    let c = cstring(path);
    let r = syscall1(sys::CHDIR, c.as_ptr() as u64);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn getcwd() -> String {
    let mut buf = [0u8; 256];
    let r = syscall2(sys::GETCWD, buf.as_mut_ptr() as u64, buf.len() as u64);
    if r < 0 {
        return String::from("/");
    }
    String::from(cstr_from_buf(&buf))
}

pub fn read_file(path: &str) -> Result<Vec<u8>, i64> {
    let fd = open(path, O_RDONLY)?;
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        match read(fd, &mut buf) {
            Ok(0) => break,
            Ok(n) => out.extend_from_slice(&buf[..n]),
            Err(e) => {
                close(fd);
                return Err(e);
            }
        }
    }
    close(fd);
    Ok(out)
}

pub fn write_file(path: &str, data: &[u8]) -> Result<(), i64> {
    let fd = open(path, O_WRONLY | O_CREAT | O_TRUNC)?;
    let mut off = 0usize;
    while off < data.len() {
        match write(fd, &data[off..]) {
            Ok(0) => break,
            Ok(n) => off += n,
            Err(e) => {
                close(fd);
                return Err(e);
            }
        }
    }
    close(fd);
    Ok(())
}

// ---- IPC -------------------------------------------------------------------

pub fn port_create(name: &str) -> u32 {
    let c = cstring(name);
    syscall1(sys::PORT_CREATE, c.as_ptr() as u64) as u32
}

pub fn port_lookup(name: &str) -> Option<u32> {
    let c = cstring(name);
    let r = syscall1(sys::PORT_LOOKUP, c.as_ptr() as u64);
    if r < 0 { None } else { Some(r as u32) }
}

pub fn msg_send(port: u32, data: &[u8]) -> Result<(), i64> {
    let r = syscall3(sys::MSG_SEND, port as u64, data.as_ptr() as u64, data.len() as u64);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn msg_recv(port: u32, buf: &mut [u8]) -> Result<usize, i64> {
    let r = syscall6(sys::MSG_RECV, port as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 0, 0, 0);
    if r < 0 { Err(r) } else { Ok(r as usize) }
}

pub fn msg_try_recv(port: u32, buf: &mut [u8]) -> Option<usize> {
    let r = syscall6(sys::MSG_RECV, port as u64, buf.as_mut_ptr() as u64, buf.len() as u64, 1, 0, 0);
    if r < 0 { None } else { Some(r as usize) }
}

// ---- Input / framebuffer / shm --------------------------------------------

pub fn input_poll(ev: &mut InputEvent) -> bool {
    syscall1(sys::INPUT_POLL, ev as *mut InputEvent as u64) == 1
}

pub fn fb_info() -> FbInfo {
    let mut info = FbInfo::default();
    syscall1(sys::FB_INFO, &mut info as *mut FbInfo as u64);
    info
}

/// Map the framebuffer into this process. Returns pointer to the first pixel.
pub fn fb_map() -> *mut u32 {
    let r = syscall0(sys::FB_MAP);
    if r < 0 {
        core::ptr::null_mut()
    } else {
        r as usize as *mut u32
    }
}

pub fn shm_create(size: usize) -> Result<u32, i64> {
    let r = syscall1(sys::SHM_CREATE, size as u64);
    if r < 0 { Err(r) } else { Ok(r as u32) }
}

pub fn shm_map(id: u32) -> *mut u8 {
    let r = syscall1(sys::SHM_MAP, id as u64);
    if r < 0 {
        core::ptr::null_mut()
    } else {
        r as usize as *mut u8
    }
}

// ---- Networking ------------------------------------------------------------

pub fn net_config(ip: [u8; 4], mask: [u8; 4], gw: [u8; 4], dns: [u8; 4]) -> i64 {
    let p = |a: [u8; 4]| -> u64 {
        ((a[0] as u64) << 24) | ((a[1] as u64) << 16) | ((a[2] as u64) << 8) | a[3] as u64
    };
    syscall6(sys::NET_CONFIG, p(ip), p(mask), p(gw), p(dns), 0, 0)
}

pub fn net_info() -> NetConfig {
    let mut cfg = NetConfig::default();
    syscall1(sys::NET_INFO, &mut cfg as *mut NetConfig as u64);
    cfg
}

pub fn socket(kind: u64) -> Result<i32, i64> {
    let r = syscall2(sys::SOCKET, AF_INET, kind);
    if r < 0 { Err(r) } else { Ok(r as i32) }
}

pub fn bind(fd: i32, port: u16) -> Result<(), i64> {
    let sa = SockAddrIn {
        family: AF_INET as u16,
        port: port.to_be(),
        addr: [0; 4],
        zero: [0; 8],
    };
    let r = syscall2(sys::BIND, fd as i64 as u64, &sa as *const SockAddrIn as u64);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn sendto(fd: i32, data: &[u8], ip: [u8; 4], port: u16) -> Result<usize, i64> {
    let sa = SockAddrIn {
        family: AF_INET as u16,
        port: port.to_be(),
        addr: ip,
        zero: [0; 8],
    };
    let r = syscall6(
        sys::SENDTO,
        fd as i64 as u64,
        data.as_ptr() as u64,
        data.len() as u64,
        &sa as *const SockAddrIn as u64,
        0,
        0,
    );
    if r < 0 { Err(r) } else { Ok(r as usize) }
}

pub fn recvfrom(fd: i32, buf: &mut [u8], nonblock: bool) -> Result<(usize, [u8; 4], u16), i64> {
    let mut sa = SockAddrIn::default();
    let flags = if nonblock { 1 } else { 0 };
    let r = syscall6(
        sys::RECVFROM,
        fd as i64 as u64,
        buf.as_mut_ptr() as u64,
        buf.len() as u64,
        &mut sa as *mut SockAddrIn as u64,
        flags,
        0,
    );
    if r < 0 { Err(r) } else { Ok((r as usize, sa.addr, u16::from_be(sa.port))) }
}

pub fn connect(fd: i32, ip: [u8; 4], port: u16) -> Result<(), i64> {
    let sa = SockAddrIn {
        family: AF_INET as u16,
        port: port.to_be(),
        addr: ip,
        zero: [0; 8],
    };
    let r = syscall2(sys::CONNECT, fd as i64 as u64, &sa as *const SockAddrIn as u64);
    if r < 0 { Err(r) } else { Ok(()) }
}

pub fn send(fd: i32, data: &[u8]) -> Result<usize, i64> {
    let r = syscall6(sys::SEND, fd as i64 as u64, data.as_ptr() as u64, data.len() as u64, 0, 0, 0);
    if r < 0 { Err(r) } else { Ok(r as usize) }
}

pub fn recv(fd: i32, buf: &mut [u8], nonblock: bool) -> Result<usize, i64> {
    let flags = if nonblock { 1 } else { 0 };
    let r = syscall6(sys::RECV, fd as i64 as u64, buf.as_mut_ptr() as u64, buf.len() as u64, flags, 0, 0);
    if r < 0 { Err(r) } else { Ok(r as usize) }
}

pub fn parse_ip(s: &str) -> Option<[u8; 4]> {
    let mut parts = [0u8; 4];
    let mut idx = 0usize;
    let mut val: u32 = 0;
    let mut any = false;
    for b in s.bytes() {
        if b.is_ascii_digit() {
            val = val * 10 + (b - b'0') as u32;
            if val > 255 {
                return None;
            }
            any = true;
        } else if b == b'.' {
            if !any || idx >= 3 {
                return None;
            }
            parts[idx] = val as u8;
            idx += 1;
            val = 0;
            any = false;
        } else {
            return None;
        }
    }
    if !any || idx != 3 {
        return None;
    }
    parts[3] = val as u8;
    Some(parts)
}

pub fn format_ip(ip: [u8; 4]) -> String {
    format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
}
