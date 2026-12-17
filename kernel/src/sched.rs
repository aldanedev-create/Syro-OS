//! Process table, scheduler, ELF spawning, blocking and wakeups.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use syro_abi::{errno, ProcInfo, SysInfo, proc_state};

use crate::cpu::{self, TICKS, TrapFrame};
use crate::elf;
use crate::fs;
use crate::ipc;
use crate::mem;
use crate::net;
use crate::sync::Global;
use crate::virtio;

pub const KSTACK_PAGES: usize = 4;
pub const KSTACK_SIZE: usize = KSTACK_PAGES * mem::PAGE_SIZE;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    None,
    Tty,
    Sleep(u64),
    WaitPid(i32),
    Port(u32),
    Net(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Runnable,
    Running,
    Blocked(BlockReason),
    Zombie,
}

#[derive(Clone)]
pub enum Fd {
    ConsoleIn,
    ConsoleOut,
    File(usize),
    Socket(u32),
}

pub struct Process {
    pub pid: i32,
    pub ppid: i32,
    pub state: State,
    pub name: [u8; 24],
    pub pml4: usize,
    pub brk_start: usize,
    pub brk_cur: usize,
    pub kstack_base: usize,
    pub kstack_top: usize,
    pub ksp: u64,
    pub cwd: String,
    pub fds: Vec<Option<Fd>>,
    pub exit_code: i32,
    pub ports: Vec<u32>,
    pub shm: Vec<(u32, usize)>,
    pub mem_pages: u32,
    pub next_fd: usize,
}

struct ProcTable {
    procs: Vec<Option<Process>>,
    current: i32,
    idle_ksp: u64,
    idle_stack: usize,
}

static PROCS: Global<ProcTable> = Global::new(ProcTable {
    procs: Vec::new(),
    current: 0,
    idle_ksp: 0,
    idle_stack: 0,
});

static mut IDLE_STACK: [u8; 16384] = [0; 16384];

unsafe extern "C" {
    fn trap_return();
    fn switch_context(prev: *mut u64, next: u64);
}

extern "C" fn idle_entry() -> ! {
    loop {
        cpu::idle_halt();
        schedule();
    }
}

pub fn current_pid() -> i32 {
    unsafe { PROCS.r().current }
}

pub fn current_pml4() -> usize {
    unsafe {
        let t = PROCS.r();
        if t.current <= 0 {
            return mem::kernel_pml4();
        }
        match t.procs.get(t.current as usize).and_then(|p| p.as_ref()) {
            Some(p) => p.pml4,
            None => mem::kernel_pml4(),
        }
    }
}

pub fn current_mut() -> Option<*mut Process> {
    unsafe {
        let t = PROCS.m();
        let cur = t.current;
        if cur <= 0 {
            return None;
        }
        t.procs
            .get_mut(cur as usize)
            .and_then(|p| p.as_mut())
            .map(|p| p as *mut Process)
    }
}

fn make_name(path: &str) -> [u8; 24] {
    let base = path.rsplit('/').next().unwrap_or(path);
    let mut name = [0u8; 24];
    let bytes = base.as_bytes();
    let n = bytes.len().min(23);
    name[..n].copy_from_slice(&bytes[..n]);
    name
}

pub fn init() {
    unsafe {
        let t = PROCS.m();
        t.procs.clear();
        t.procs.push(None); // pid 0 = idle
        t.current = 0;
        let stack_base = core::ptr::addr_of_mut!(IDLE_STACK) as *mut u8 as usize;
        let stack_top = (stack_base + 16384) & !15;
        t.idle_stack = stack_top;
        // Prepare initial switch frame returning to idle_entry
        let ksp = stack_top - 72;
        let p = ksp as *mut u64;
        for i in 0..8 {
            *p.add(i) = 0;
        }
        *p.add(8) = idle_entry as usize as u64;
        t.idle_ksp = ksp as u64;
    }
}

pub fn spawn(path: &str, args: &[String], ppid: i32) -> Result<i32, i64> {
    let pml4 = mem::new_user_pml4();
    let mut argv: Vec<String> = Vec::new();
    argv.push(String::from(path));
    for a in args {
        argv.push(a.clone());
    }
    let (entry, rsp, argc, argv_ptr) = match elf::load_file(pml4, path, &argv) {
        Ok(v) => v,
        Err(e) => {
            mem::free_user_space(pml4);
            return Err(e);
        }
    };
    let kstack_base = mem::alloc_frames(KSTACK_PAGES);
    let kstack_top = kstack_base + KSTACK_SIZE;
    let frame_addr = (kstack_top - core::mem::size_of::<TrapFrame>()) & !0xF;
    unsafe {
        let frame = &mut *(frame_addr as *mut TrapFrame);
        *frame = TrapFrame::default();
        frame.rip = entry as u64;
        frame.cs = 0x1B;
        frame.rflags = 0x202;
        frame.rsp = rsp as u64;
        frame.ss = 0x23;
        frame.rdi = argc as u64;
        frame.rsi = argv_ptr as u64;
        // switch frame: 8 callee-saved regs (win64 ABI) + return address -> trap_return
        let ksp = frame_addr - 72;
        let p = ksp as *mut u64;
        for i in 0..8 {
            *p.add(i) = 0;
        }
        *p.add(8) = trap_return as usize as u64;

        let mut fds: Vec<Option<Fd>> = Vec::new();
        fds.push(Some(Fd::ConsoleIn));
        fds.push(Some(Fd::ConsoleOut));
        fds.push(Some(Fd::ConsoleOut));

        let t = PROCS.m();
        let mut pid = 1i32;
        while (pid as usize) < t.procs.len() && t.procs[pid as usize].is_some() {
            pid += 1;
        }
        let proc = Process {
            pid,
            ppid,
            state: State::Runnable,
            name: make_name(path),
            pml4,
            brk_start: 0,
            brk_cur: 0,
            kstack_base,
            kstack_top,
            ksp: ksp as u64,
            cwd: String::from("/"),
            fds,
            exit_code: 0,
            ports: Vec::new(),
            shm: Vec::new(),
            mem_pages: 0,
            next_fd: 3,
        };
        // Fix brk from ELF end: computed from user image; use stack bottom as limit
        // (brk_start stored by load: recompute simply as first page after binary)
        if (pid as usize) == t.procs.len() {
            t.procs.push(Some(proc));
        } else {
            t.procs[pid as usize] = Some(proc);
        }
        Ok(pid)
    }
}

pub fn brk_set_start(pid: i32, brk: usize) {
    unsafe {
        let t = PROCS.m();
        if let Some(Some(p)) = t.procs.get_mut(pid as usize) {
            p.brk_start = brk;
            p.brk_cur = brk;
        }
    }
}

pub fn schedule() {
    unsafe {
        let t = PROCS.m();
        let prev = t.current;
        let n = t.procs.len();
        let mut next: i32 = 0;
        if n > 1 {
            for k in 1..=n {
                let cand = ((prev as usize + k) % n) as i32;
                if cand == 0 {
                    continue;
                }
                if let Some(Some(p)) = t.procs.get(cand as usize) {
                    if p.state == State::Runnable {
                        next = cand;
                        break;
                    }
                }
            }
        }
        if next == 0 && prev != 0 {
            if let Some(Some(p)) = t.procs.get(prev as usize) {
                if p.state == State::Runnable || p.state == State::Running {
                    t.procs[prev as usize].as_mut().unwrap().state = State::Running;
                    return;
                }
            }
        }
        if next == 0 && prev == 0 {
            return;
        }
        let (next_ksp, next_pml4, next_stack_top) = if next == 0 {
            (t.idle_ksp, mem::kernel_pml4(), t.idle_stack)
        } else {
            let p = t.procs[next as usize].as_ref().unwrap();
            (p.ksp, p.pml4, p.kstack_top)
        };
        if prev != 0 {
            if let Some(Some(p)) = t.procs.get_mut(prev as usize) {
                if p.state == State::Running {
                    p.state = State::Runnable;
                }
            }
        }
        if next != 0 {
            t.procs[next as usize].as_mut().unwrap().state = State::Running;
        }
        t.current = next;
        cpu::set_kernel_stack(next_stack_top as u64);
        let prev_ksp_ptr: *mut u64 = if prev == 0 {
            &mut t.idle_ksp as *mut u64
        } else {
            &mut t.procs[prev as usize].as_mut().unwrap().ksp as *mut u64
        };
            let cur_cr3 = cpu::read_cr3() as usize;
        if cur_cr3 != next_pml4 {
            cpu::write_cr3(next_pml4 as u64);
        }
        switch_context(prev_ksp_ptr, next_ksp);
    }
}

pub fn block(reason: BlockReason) {
    unsafe {
        if let Some(p) = current_mut() {
            (*p).state = State::Blocked(reason);
        }
    }
    schedule();
}

pub fn wake_reason(reason: BlockReason) {
    unsafe {
        let t = PROCS.m();
        for slot in t.procs.iter_mut() {
            if let Some(p) = slot {
                if p.state == State::Blocked(reason) {
                    p.state = State::Runnable;
                }
            }
        }
    }
}

fn wake_waiters(pid: i32) {
    unsafe {
        let t = PROCS.m();
        for slot in t.procs.iter_mut() {
            if let Some(p) = slot {
                if let State::Blocked(BlockReason::WaitPid(w)) = p.state {
                    if w == pid || w == -1 {
                        p.state = State::Runnable;
                    }
                }
            }
        }
    }
}

pub fn on_tick(ticks: u64, from_user: bool) {
    unsafe {
        let t = PROCS.m();
        for slot in t.procs.iter_mut() {
            if let Some(p) = slot {
                if let State::Blocked(BlockReason::Sleep(until)) = p.state {
                    if ticks >= until {
                        p.state = State::Runnable;
                    }
                }
            }
        }
    }
    let cur = current_pid();
    if from_user || cur == 0 {
        schedule();
    }
}

pub fn exit_current(code: i32) -> ! {
    let pid = current_pid();
    unsafe {
        let p = match current_mut() {
            Some(p) => p,
            None => loop {
                cpu::idle_halt();
            },
        };
        let ppid = (*p).ppid;
        (*p).exit_code = code;
        // Close open files and sockets
        let fds = (*p).fds.clone();
        for fd in fds.into_iter().flatten() {
            match fd {
                Fd::File(fid) => {
                    let _ = fs::close(fid);
                }
                Fd::Socket(sid) => net::socket_close(sid),
                _ => {}
            }
        }
        ipc::close_owned(pid);
        (*p).state = State::Zombie;
        wake_waiters(pid);
        let _ = ppid;
    }
    loop {
        schedule();
        cpu::idle_halt();
    }
}

pub fn kill_current(code: i32) -> ! {
    exit_current(code)
}

pub fn kill(pid: i32, code: i32) -> Result<(), i64> {
    if pid == current_pid() {
        exit_current(code);
    }
    unsafe {
        let t = PROCS.m();
        if let Some(Some(p)) = t.procs.get_mut(pid as usize) {
            if p.state == State::Zombie {
                return Err(-errno::NOENT);
            }
            p.exit_code = code;
            p.state = State::Zombie;
            wake_waiters(pid);
            Ok(())
        } else {
            Err(-errno::NOENT)
        }
    }
}

fn reap(pid: i32) {
    unsafe {
        let t = PROCS.m();
        if let Some(slot) = t.procs.get_mut(pid as usize) {
            if let Some(p) = slot.take() {
                mem::free_user_space(p.pml4);
                mem::free_frames(p.kstack_base, KSTACK_PAGES);
            }
        }
    }
}

pub fn wait(pid: i32) -> Result<(i32, i32), i64> {
    let me = current_pid();
    loop {
        unsafe {
            let t = PROCS.m();
            let mut found_child = false;
            for i in 1..t.procs.len() {
                if let Some(Some(p)) = t.procs.get(i) {
                    if p.ppid == me && (pid == -1 || pid == i as i32) {
                        found_child = true;
                        if p.state == State::Zombie {
                            let code = p.exit_code;
                            let child = i as i32;
                            reap(child);
                            return Ok((child, code));
                        }
                    }
                }
            }
            if !found_child {
                return Err(-errno::NOENT);
            }
        }
        block(BlockReason::WaitPid(pid));
    }
}

pub fn sysinfo(out: &mut SysInfo) {
    let (total, free) = mem::stats();
    out.total_pages = total;
    out.free_pages = free;
    out.uptime_ms = TICKS.load(core::sync::atomic::Ordering::Relaxed) * 10;
    let mut n = 0usize;
    unsafe {
        let t = PROCS.r();
        for i in 1..t.procs.len() {
            if let Some(Some(p)) = t.procs.get(i) {
                if n >= syro_abi::MAX_PROCS_INFO {
                    break;
                }
                let mut pi = ProcInfo::default();
                pi.pid = p.pid;
                pi.ppid = p.ppid;
                pi.state = match p.state {
                    State::Runnable => proc_state::RUNNABLE,
                    State::Running => proc_state::RUNNING,
                    State::Blocked(_) => proc_state::BLOCKED,
                    State::Zombie => proc_state::ZOMBIE,
                };
                pi.mem_pages = p.mem_pages;
                pi.name = p.name;
                out.procs[n] = pi;
                n += 1;
            }
        }
    }
    out.nproc = n as u32;
}

pub fn count_user_pages(pml4: usize) -> u32 {
    let mut count = 0u32;
    for va in (mem::USER_BASE..mem::USER_STACK_TOP + 0x1000).step_by(mem::PAGE_SIZE) {
        if mem::get_pte(pml4, va).is_some() {
            count += 1;
        }
    }
    count
}

pub fn process_info_by_pid(pid: i32) -> Option<(String, usize, usize)> {
    unsafe {
        let t = PROCS.r();
        t.procs
            .get(pid as usize)
            .and_then(|p| p.as_ref())
            .map(|p| (p.cwd.clone(), p.brk_start, p.brk_cur))
    }
}

pub fn set_brk(pid: i32, addr: usize) {
    unsafe {
        let t = PROCS.m();
        if let Some(Some(p)) = t.procs.get_mut(pid as usize) {
            p.brk_cur = addr;
        }
    }
}

pub fn process_cwd() -> String {
    unsafe {
        match current_mut() {
            Some(p) => (*p).cwd.clone(),
            None => String::from("/"),
        }
    }
}

pub fn set_cwd(cwd: String) {
    unsafe {
        if let Some(p) = current_mut() {
            (*p).cwd = cwd;
        }
    }
}

pub fn alloc_fd(fd: Fd) -> Option<usize> {
    unsafe {
        let p = current_mut()?;
        let proc = &mut *p;
        // Find free slot >= 3
        for i in 3..proc.fds.len() {
            if proc.fds[i].is_none() {
                proc.fds[i] = Some(fd);
                return Some(i);
            }
        }
        let idx = proc.fds.len();
        proc.fds.push(Some(fd));
        Some(idx)
    }
}

pub fn get_fd(fd: usize) -> Option<Fd> {
    unsafe {
        let p = current_mut()?;
        let proc = &*p;
        proc.fds.get(fd).and_then(|x| x.clone())
    }
}

pub fn close_fd(fd: usize) -> Option<Fd> {
    unsafe {
        let p = current_mut()?;
        let proc = &mut *p;
        if fd < 3 || fd >= proc.fds.len() {
            return None;
        }
        proc.fds[fd].take()
    }
}

pub fn add_port(port: u32) {
    unsafe {
        if let Some(p) = current_mut() {
            (*p).ports.push(port);
        }
    }
}

pub fn add_shm(id: u32, vaddr: usize) {
    unsafe {
        if let Some(p) = current_mut() {
            (*p).shm.push((id, vaddr));
        }
    }
}

pub fn idle_halt_forever() -> ! {
    loop {
        cpu::idle_halt();
    }
}

pub fn ensure_virtio_poll() {
    let _ = virtio::blk_ready();
}
