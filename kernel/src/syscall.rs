//! Syscall dispatch (called from syscall_entry asm with a synthesized TrapFrame).

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use syro_abi::*;

use crate::cpu::TrapFrame;
use crate::elf;
use crate::fs;
use crate::input;
use crate::ipc;
use crate::mem;
use crate::net::{self, SockKind, TcpState};
use crate::sched::{self, BlockReason, Fd};
use crate::{acpi, console, sched as sched_mod, serial};

fn copy_from_user(pml4: usize, addr: u64, len: usize) -> Result<Vec<u8>, i64> {
    let addr = addr as usize;
    if !elf::user_range_ok(pml4, addr, len, false) {
        return Err(-errno::FAULT);
    }
    let mut buf = vec![0u8; len];
    elf::read_user(pml4, addr, &mut buf)?;
    Ok(buf)
}

fn copy_to_user(pml4: usize, addr: u64, data: &[u8]) -> Result<(), i64> {
    let addr = addr as usize;
    if !elf::user_range_ok(pml4, addr, data.len(), true) {
        return Err(-errno::FAULT);
    }
    elf::write_user(pml4, addr, data)
}

fn user_str(pml4: usize, addr: u64) -> Result<String, i64> {
    elf::read_user_string(pml4, addr as usize, 512)
}

fn pack_ip(v: u32) -> [u8; 4] {
    [(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]
}

pub fn dispatch(f: &mut TrapFrame) {
    let nr = f.rax;
    let pml4 = sched::current_pml4();
    let a1 = f.rdi;
    let a2 = f.rsi;
    let a3 = f.rdx;
    let a4 = f.r10;
    let a5 = f.r8;
    let _a6 = f.r9;
    let ret: i64 = match nr {
        sys::EXIT => {
            sched::exit_current(a1 as i32);
        }
        sys::READ => sys_read(pml4, a1 as i32, a2, a3 as usize),
        sys::WRITE => sys_write(pml4, a1 as i32, a2, a3 as usize),
        sys::OPEN => sys_open(pml4, a1, a2),
        sys::CLOSE => sys_close(a1 as i32),
        sys::READDIR => sys_readdir(pml4, a1 as i32, a2 as usize, a3),
        sys::MKDIR => sys_path_op(pml4, a1, |p| fs::mkdir(p)),
        sys::UNLINK => sys_path_op(pml4, a1, |p| fs::unlink(p)),
        sys::RENAME => sys_rename(pml4, a1, a2),
        sys::CHDIR => sys_chdir(pml4, a1),
        sys::GETCWD => sys_getcwd(pml4, a1, a2 as usize),
        sys::STAT => sys_stat(pml4, a1, a2),
        sys::GETPID => sched::current_pid() as i64,
        sys::SPAWN => sys_spawn(pml4, a1, a2),
        sys::WAIT => sys_wait(pml4, a1 as i32, a2),
        sys::YIELD => {
            sched::schedule();
            0
        }
        sys::SLEEP => sys_sleep(a1),
        sys::UPTIME => (crate::cpu::TICKS.load(core::sync::atomic::Ordering::Relaxed) * 10) as i64,
        sys::BRK => sys_brk(a1 as usize),
        sys::FB_INFO => sys_fb_info(pml4, a1),
        sys::FB_MAP => sys_fb_map(),
        sys::INPUT_POLL => sys_input_poll(pml4, a1),
        sys::PORT_CREATE => sys_port_create(pml4, a1),
        sys::PORT_LOOKUP => sys_port_lookup(pml4, a1),
        sys::MSG_SEND => sys_msg_send(pml4, a1, a2, a3 as usize),
        sys::MSG_RECV => sys_msg_recv(pml4, a1, a2, a3 as usize, a4),
        sys::SOCKET => sys_socket(a1, a2),
        sys::BIND => sys_bind(pml4, a1 as i32, a2),
        sys::SENDTO => sys_sendto(pml4, a1 as i32, a2, a3 as usize, a4),
        sys::RECVFROM => sys_recvfrom(pml4, a1 as i32, a2, a3 as usize, a4, a5),
        sys::CONNECT => sys_connect(pml4, a1 as i32, a2),
        sys::SEND => sys_send(pml4, a1 as i32, a2, a3 as usize),
        sys::RECV => sys_recv(pml4, a1 as i32, a2, a3 as usize, a4),
        sys::SHUTDOWN => acpi::power_off(),
        sys::REBOOT => acpi::reboot(),
        sys::RTC => sys_rtc(pml4, a1),
        sys::SYSINFO => sys_sysinfo(pml4, a1),
        sys::SHM_CREATE => sys_shm_create(a1 as usize),
        sys::SHM_MAP => sys_shm_map(a1),
        sys::NET_CONFIG => {
            net::set_config(pack_ip(a1 as u32), pack_ip(a2 as u32), pack_ip(a3 as u32), pack_ip(a4 as u32));
            0
        }
        sys::NET_INFO => sys_net_info(pml4, a1),
        sys::KILL => match sched::kill(a1 as i32, a2 as i32) {
            Ok(()) => 0,
            Err(e) => e,
        },
        sys::LOG => {
            let len = a2 as usize;
            match copy_from_user(pml4, a1, len) {
                Ok(buf) => {
                    let s = String::from_utf8_lossy(&buf);
                    crate::kprintln!("{}", s);
                    0
                }
                Err(e) => e,
            }
        }
        _ => -errno::NOSYS,
    };
    f.rax = ret as u64;
    f.rflags |= 0x200;
}

fn sys_path_op<F: Fn(&str) -> Result<(), i64>>(pml4: usize, addr: u64, op: F) -> i64 {
    let path = match user_str(pml4, addr) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let full = fs::normalize(&sched::process_cwd(), &path);
    match op(&full) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

fn sys_read(pml4: usize, fd: i32, buf_addr: u64, len: usize) -> i64 {
    if len == 0 {
        return 0;
    }
    let len = len.min(65536);
    match fd {
        0 => {
            loop {
                let mut tmp: Vec<u8> = Vec::new();
                while tmp.len() < len {
                    match input::tty_pop() {
                        Some(b) => tmp.push(b),
                        None => break,
                    }
                }
                if !tmp.is_empty() {
                    return match copy_to_user(pml4, buf_addr, &tmp) {
                        Ok(()) => tmp.len() as i64,
                        Err(e) => e,
                    };
                }
                sched::block(BlockReason::Tty);
            }
        }
        _ => match sched::get_fd(fd as usize) {
            Some(Fd::File(fid)) => {
                let mut tmp = vec![0u8; len];
                match fs::read(fid, &mut tmp) {
                    Ok(n) => match copy_to_user(pml4, buf_addr, &tmp[..n]) {
                        Ok(()) => n as i64,
                        Err(e) => e,
                    },
                    Err(e) => e,
                }
            }
            Some(Fd::Socket(sid)) => sys_recv(pml4, fd, buf_addr, len, 0).min({
                let _ = sid;
                i64::MAX
            }),
            Some(Fd::ConsoleIn) => 0,
            _ => -errno::BADF,
        },
    }
}

fn console_write_bytes(data: &[u8]) {
    for &b in data {
        console::putc(b);
    }
}

fn sys_write(pml4: usize, fd: i32, buf_addr: u64, len: usize) -> i64 {
    let len = len.min(65536);
    let data = match copy_from_user(pml4, buf_addr, len) {
        Ok(d) => d,
        Err(e) => return e,
    };
    match fd {
        1 | 2 => {
            console_write_bytes(&data);
            data.len() as i64
        }
        _ => match sched::get_fd(fd as usize) {
            Some(Fd::File(fid)) => match fs::write(fid, &data) {
                Ok(n) => n as i64,
                Err(e) => e,
            },
            Some(Fd::Socket(sid)) => match net::send(sid, &data) {
                Ok(n) => n as i64,
                Err(e) => e,
            },
            Some(Fd::ConsoleOut) => {
                console_write_bytes(&data);
                data.len() as i64
            }
            _ => -errno::BADF,
        },
    }
}

fn sys_open(pml4: usize, path_addr: u64, flags: u64) -> i64 {
    let path = match user_str(pml4, path_addr) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let full = fs::normalize(&sched::process_cwd(), &path);
    match fs::open(&full, flags) {
        Ok(fid) => match sched::alloc_fd(Fd::File(fid)) {
            Some(fd) => fd as i64,
            None => {
                let _ = fs::close(fid);
                -errno::NOMEM
            }
        },
        Err(e) => e,
    }
}

fn sys_close(fd: i32) -> i64 {
    if fd < 3 {
        return 0;
    }
    match sched::close_fd(fd as usize) {
        Some(Fd::File(fid)) => match fs::close(fid) {
            Ok(()) => 0,
            Err(e) => e,
        },
        Some(Fd::Socket(sid)) => {
            net::socket_close(sid);
            0
        }
        Some(_) => 0,
        None => -errno::BADF,
    }
}

fn sys_readdir(pml4: usize, fd: i32, index: usize, out_addr: u64) -> i64 {
    match sched::get_fd(fd as usize) {
        Some(Fd::File(fid)) => match fs::readdir(fid, index) {
            Ok(d) => {
                let bytes = unsafe {
                    core::slice::from_raw_parts(
                        &d as *const Dirent as *const u8,
                        core::mem::size_of::<Dirent>(),
                    )
                };
                match copy_to_user(pml4, out_addr, bytes) {
                    Ok(()) => 1,
                    Err(e) => e,
                }
            }
            Err(e) => {
                if e == -errno::NOENT {
                    0
                } else {
                    e
                }
            }
        },
        _ => -errno::BADF,
    }
}

fn sys_rename(pml4: usize, old_addr: u64, new_addr: u64) -> i64 {
    let old = match user_str(pml4, old_addr) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let new = match user_str(pml4, new_addr) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let cwd = sched::process_cwd();
    let oldf = fs::normalize(&cwd, &old);
    let newf = fs::normalize(&cwd, &new);
    match fs::rename(&oldf, &newf) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

fn sys_chdir(pml4: usize, addr: u64) -> i64 {
    let path = match user_str(pml4, addr) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let full = fs::normalize(&sched::process_cwd(), &path);
    match fs::stat(&full) {
        Ok(st) => {
            if st.mode != FT_DIR {
                return -errno::NOTDIR;
            }
            sched::set_cwd(full);
            0
        }
        Err(e) => e,
    }
}

fn sys_getcwd(pml4: usize, addr: u64, len: usize) -> i64 {
    let cwd = sched::process_cwd();
    let bytes = cwd.as_bytes();
    if bytes.len() + 1 > len {
        return -errno::INVAL;
    }
    if let Err(e) = copy_to_user(pml4, addr, bytes) {
        return e;
    }
    if let Err(e) = copy_to_user(pml4, addr + bytes.len() as u64, &[0]) {
        return e;
    }
    (bytes.len() + 1) as i64
}

fn sys_stat(pml4: usize, addr: u64, out: u64) -> i64 {
    let path = match user_str(pml4, addr) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let full = fs::normalize(&sched::process_cwd(), &path);
    match fs::stat(&full) {
        Ok(st) => {
            let bytes = unsafe {
                core::slice::from_raw_parts(&st as *const Stat as *const u8, core::mem::size_of::<Stat>())
            };
            match copy_to_user(pml4, out, bytes) {
                Ok(()) => 0,
                Err(e) => e,
            }
        }
        Err(e) => e,
    }
}

fn sys_spawn(pml4: usize, path_addr: u64, argv_addr: u64) -> i64 {
    let path = match user_str(pml4, path_addr) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let full = fs::normalize(&sched::process_cwd(), &path);
    let mut args: Vec<String> = Vec::new();
    if argv_addr != 0 {
        let mut i = 0usize;
        loop {
            let mut ptr_bytes = [0u8; 8];
            if elf::read_user(pml4, argv_addr as usize + i * 8, &mut ptr_bytes).is_err() {
                break;
            }
            let ptr = u64::from_le_bytes(ptr_bytes);
            if ptr == 0 {
                break;
            }
            match user_str(pml4, ptr) {
                Ok(s) => args.push(s),
                Err(_) => break,
            }
            i += 1;
            if i > 32 {
                break;
            }
        }
    }
    let me = sched::current_pid();
    match sched::spawn(&full, &args, me) {
        Ok(pid) => {
            // Note: brk start is derived from the ELF image end; use stack bottom
            // boundary minus heap limit. We compute it lazily on first BRK call.
            pid as i64
        }
        Err(e) => e,
    }
}

fn sys_wait(pml4: usize, pid: i32, status_addr: u64) -> i64 {
    match sched::wait(pid) {
        Ok((child, code)) => {
            if status_addr != 0 {
                let bytes = (code as i32).to_le_bytes();
                if let Err(e) = copy_to_user(pml4, status_addr, &bytes) {
                    return e;
                }
            }
            child as i64
        }
        Err(e) => e,
    }
}

fn sys_sleep(ms: u64) -> i64 {
    let ticks = crate::cpu::TICKS.load(core::sync::atomic::Ordering::Relaxed);
    let target = ticks + (ms / 10).max(1);
    sched::block(BlockReason::Sleep(target));
    0
}

fn sys_brk(addr: usize) -> i64 {
    let pml4 = sched::current_pml4();
    let pid = sched::current_pid();
    let (cwd, brk_start, brk_cur) = match sched::process_info_by_pid(pid) {
        Some(v) => v,
        None => return -errno::INVAL,
    };
    let _ = cwd;
    let (start, cur) = if brk_start == 0 {
        // Initialize brk right after the highest mapped user page below the stack
        // area (binary end). Find the end of the loaded image by scanning mappings
        // upward from USER_BASE.
        let mut top = mem::USER_BASE;
        let mut va = mem::USER_BASE;
        while va < mem::USER_STACK_TOP - mem::USER_STACK_SIZE {
            if mem::get_pte(pml4, va).is_some() {
                top = va + mem::PAGE_SIZE;
            }
            va += mem::PAGE_SIZE;
        }
        let start = top;
        sched::brk_set_start(pid, start);
        (start, start)
    } else {
        (brk_start, brk_cur)
    };
    if addr == 0 {
        return cur as i64;
    }
    let new_end = (addr + mem::PAGE_SIZE - 1) & mem::PAGE_MASK;
    if new_end > mem::USER_STACK_TOP - mem::USER_STACK_SIZE - mem::PAGE_SIZE {
        return -errno::NOMEM;
    }
    if new_end > cur {
        let mut va = cur;
        while va < new_end {
            if mem::get_pte(pml4, va).is_none() {
                let frame = mem::alloc_frame();
                mem::map_user_page(pml4, va, frame, true, false);
            }
            va += mem::PAGE_SIZE;
        }
    }
    sched::set_brk(pid, new_end);
    let _ = start;
    new_end as i64
}

fn sys_fb_info(pml4: usize, addr: u64) -> i64 {
    let (w, h, pitch) = console::dimensions();
    let info = FbInfo {
        addr: crate::BOOT_FB_ADDR.load(core::sync::atomic::Ordering::Relaxed),
        width: w,
        height: h,
        pitch,
        bpp: 32,
    };
    let bytes = unsafe {
        core::slice::from_raw_parts(&info as *const FbInfo as *const u8, core::mem::size_of::<FbInfo>())
    };
    match copy_to_user(pml4, addr, bytes) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

fn sys_fb_map() -> i64 {
    let pml4 = sched::current_pml4();
    let fb = crate::BOOT_FB_ADDR.load(core::sync::atomic::Ordering::Relaxed) as usize;
    let (w, h, pitch) = console::dimensions();
    if fb == 0 || w == 0 {
        return -errno::NOENT;
    }
    let size = (pitch as usize) * (h as usize);
    let base = fb & mem::PAGE_MASK;
    let off = fb & (mem::PAGE_SIZE - 1);
    let pages = (off + size + mem::PAGE_SIZE - 1) / mem::PAGE_SIZE;
    for i in 0..pages {
        let pte_flags = mem::PTE_PRESENT | mem::PTE_WRITE | mem::PTE_USER | mem::PTE_PWT | mem::PTE_PCD;
        // map_page with explicit flags
        map_user_mmio(pml4, mem::USER_FB_BASE + i * mem::PAGE_SIZE, base + i * mem::PAGE_SIZE, pte_flags);
    }
    console::set_fb_enabled(false);
    (mem::USER_FB_BASE + off) as i64
}

fn map_user_mmio(pml4: usize, vaddr: usize, paddr: usize, flags: u64) {
    // Use map_page then rewrite leaf flags (PCD/PWT).
    mem::map_page(pml4, vaddr, paddr, flags);
}

fn sys_input_poll(pml4: usize, addr: u64) -> i64 {
    let mut ev = InputEvent::default();
    if !input::poll_event(&mut ev) {
        return 0;
    }
    let bytes = unsafe {
        core::slice::from_raw_parts(&ev as *const InputEvent as *const u8, core::mem::size_of::<InputEvent>())
    };
    match copy_to_user(pml4, addr, bytes) {
        Ok(()) => 1,
        Err(e) => e,
    }
}

fn sys_port_create(pml4: usize, name_addr: u64) -> i64 {
    let name = match user_str(pml4, name_addr) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let pid = sched::current_pid();
    let id = ipc::port_create(&name, pid);
    sched::add_port(id);
    id as i64
}

fn sys_port_lookup(pml4: usize, name_addr: u64) -> i64 {
    let name = match user_str(pml4, name_addr) {
        Ok(n) => n,
        Err(e) => return e,
    };
    match ipc::port_lookup(&name) {
        Some(id) => id as i64,
        None => -errno::NOENT,
    }
}

fn sys_msg_send(pml4: usize, port: u64, buf_addr: u64, len: usize) -> i64 {
    let data = match copy_from_user(pml4, buf_addr, len) {
        Ok(d) => d,
        Err(e) => return e,
    };
    match ipc::send(port as u32, sched::current_pid(), &data) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

fn sys_msg_recv(pml4: usize, port: u64, buf_addr: u64, maxlen: usize, flags: u64) -> i64 {
    let nonblock = (flags & 1) != 0;
    let mut tmp = vec![0u8; maxlen.min(MSG_MAX)];
    loop {
        match ipc::recv(port as u32, &mut tmp) {
            Ok(Some((_from, len))) => {
                let n = len.min(tmp.len());
                return match copy_to_user(pml4, buf_addr, &tmp[..n]) {
                    Ok(()) => n as i64,
                    Err(e) => e,
                };
            }
            Ok(None) => {
                if nonblock {
                    return -errno::AGAIN;
                }
                sched::block(BlockReason::Port(port as u32));
            }
            Err(e) => return e,
        }
    }
}

fn sys_socket(domain: u64, ty: u64) -> i64 {
    if domain != AF_INET {
        return -errno::INVAL;
    }
    let kind = match ty {
        SOCK_STREAM => SockKind::Tcp,
        SOCK_DGRAM => SockKind::Udp,
        SOCK_RAW => SockKind::Icmp,
        _ => return -errno::INVAL,
    };
    let id = net::socket_create(kind);
    match sched::alloc_fd(Fd::Socket(id)) {
        Some(fd) => fd as i64,
        None => {
            net::socket_close(id);
            -errno::NOMEM
        }
    }
}

fn read_sockaddr(pml4: usize, addr: u64) -> Result<([u8; 4], u16), i64> {
    let bytes = copy_from_user(pml4, addr, core::mem::size_of::<SockAddrIn>())?;
    let sa: SockAddrIn = unsafe { core::ptr::read_unaligned(bytes.as_ptr() as *const SockAddrIn) };
    Ok((sa.addr, u16::from_be(sa.port)))
}

fn write_sockaddr(pml4: usize, addr: u64, ip: [u8; 4], port: u16) -> Result<(), i64> {
    if addr == 0 {
        return Ok(());
    }
    let sa = SockAddrIn {
        family: AF_INET as u16,
        port: port.to_be(),
        addr: ip,
        zero: [0; 8],
    };
    let bytes = unsafe {
        core::slice::from_raw_parts(&sa as *const SockAddrIn as *const u8, core::mem::size_of::<SockAddrIn>())
    };
    copy_to_user(pml4, addr, bytes)
}

fn socket_of(fd: i32) -> Result<u32, i64> {
    match sched::get_fd(fd as usize) {
        Some(Fd::Socket(id)) => Ok(id),
        _ => Err(-errno::BADF),
    }
}

fn sys_bind(pml4: usize, fd: i32, addr: u64) -> i64 {
    let sid = match socket_of(fd) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let (_ip, port) = match read_sockaddr(pml4, addr) {
        Ok(v) => v,
        Err(e) => return e,
    };
    match net::bind(sid, port) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

fn sys_sendto(pml4: usize, fd: i32, buf_addr: u64, len: usize, addr: u64) -> i64 {
    let sid = match socket_of(fd) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let data = match copy_from_user(pml4, buf_addr, len) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let (ip, port) = match read_sockaddr(pml4, addr) {
        Ok(v) => v,
        Err(e) => return e,
    };
    match net::sendto(sid, &data, ip, port) {
        Ok(n) => n as i64,
        Err(e) => e,
    }
}

fn sys_recvfrom(pml4: usize, fd: i32, buf_addr: u64, maxlen: usize, addr: u64, flags: u64) -> i64 {
    let sid = match socket_of(fd) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let nonblock = (flags & 1) != 0;
    let mut tmp = vec![0u8; maxlen.min(65536)];
    loop {
        match net::recvfrom(sid, &mut tmp) {
            Ok(Some((n, ip, port))) => {
                if n > 0 {
                    if let Err(e) = copy_to_user(pml4, buf_addr, &tmp[..n]) {
                        return e;
                    }
                }
                let _ = write_sockaddr(pml4, addr, ip, port);
                return n as i64;
            }
            Ok(None) => {
                if nonblock {
                    return -errno::AGAIN;
                }
                sched::block(BlockReason::Net(sid));
            }
            Err(e) => return e,
        }
    }
}

fn sys_connect(pml4: usize, fd: i32, addr: u64) -> i64 {
    let sid = match socket_of(fd) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let (ip, port) = match read_sockaddr(pml4, addr) {
        Ok(v) => v,
        Err(e) => return e,
    };
    if let Err(e) = net::connect(sid, ip, port) {
        return e;
    }
    loop {
        match net::tcp_state(sid) {
            TcpState::Established | TcpState::CloseWait => return 0,
            TcpState::Closed => {
                if net::tcp_refused(sid) {
                    return -errno::REFUSED;
                }
                return -errno::NOTCONN;
            }
            _ => sched::block(BlockReason::Net(sid)),
        }
    }
}

fn sys_send(pml4: usize, fd: i32, buf_addr: u64, len: usize) -> i64 {
    let sid = match socket_of(fd) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let data = match copy_from_user(pml4, buf_addr, len) {
        Ok(d) => d,
        Err(e) => return e,
    };
    match net::send(sid, &data) {
        Ok(n) => n as i64,
        Err(e) => e,
    }
}

fn sys_recv(pml4: usize, fd: i32, buf_addr: u64, maxlen: usize, flags: u64) -> i64 {
    let sid = match socket_of(fd) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let nonblock = (flags & 1) != 0;
    let mut tmp = vec![0u8; maxlen.min(65536)];
    loop {
        match net::recvfrom(sid, &mut tmp) {
            Ok(Some((n, _ip, _port))) => {
                if n > 0 {
                    if let Err(e) = copy_to_user(pml4, buf_addr, &tmp[..n]) {
                        return e;
                    }
                }
                return n as i64;
            }
            Ok(None) => {
                if nonblock {
                    return -errno::AGAIN;
                }
                if net::tcp_refused(sid) {
                    return -errno::NOTCONN;
                }
                sched::block(BlockReason::Net(sid));
            }
            Err(e) => return e,
        }
    }
}

fn sys_rtc(pml4: usize, addr: u64) -> i64 {
    let t = acpi::rtc_now();
    let bytes = unsafe {
        core::slice::from_raw_parts(&t as *const Time as *const u8, core::mem::size_of::<Time>())
    };
    match copy_to_user(pml4, addr, bytes) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

fn sys_sysinfo(pml4: usize, addr: u64) -> i64 {
    let mut info = SysInfo::default();
    sched::sysinfo(&mut info);
    let bytes = unsafe {
        core::slice::from_raw_parts(&info as *const SysInfo as *const u8, core::mem::size_of::<SysInfo>())
    };
    match copy_to_user(pml4, addr, bytes) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

fn sys_shm_create(size: usize) -> i64 {
    match ipc::shm_create(size) {
        Ok(id) => id as i64,
        Err(e) => e,
    }
}

fn sys_shm_map(id: u64) -> i64 {
    let (size, pages) = match ipc::shm_get(id as u32) {
        Some(v) => v,
        None => return -errno::NOENT,
    };
    let pml4 = sched::current_pml4();
    let base = mem::USER_SHM_BASE + (id as usize) * mem::USER_SHM_STRIDE;
    for (i, p) in pages.iter().enumerate() {
        mem::map_user_page(pml4, base + i * mem::PAGE_SIZE, *p, true, false);
    }
    sched::add_shm(id as u32, base);
    let _ = size;
    base as i64
}

fn sys_net_info(pml4: usize, addr: u64) -> i64 {
    let cfg = net::config();
    let bytes = unsafe {
        core::slice::from_raw_parts(&cfg as *const NetConfig as *const u8, core::mem::size_of::<NetConfig>())
    };
    match copy_to_user(pml4, addr, bytes) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

pub fn _unused() {
    let _ = serial::putc;
    let _ = sched_mod::idle_halt_forever;
}
