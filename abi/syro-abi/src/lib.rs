//! Syro OS syscall ABI: shared by the kernel and the userland runtime.
#![no_std]

/// Syscall numbers (passed in RAX).
pub mod sys {
    pub const EXIT: u64 = 0;
    pub const READ: u64 = 1;
    pub const WRITE: u64 = 2;
    pub const OPEN: u64 = 3;
    pub const CLOSE: u64 = 4;
    pub const READDIR: u64 = 5;
    pub const MKDIR: u64 = 6;
    pub const UNLINK: u64 = 7;
    pub const RENAME: u64 = 8;
    pub const CHDIR: u64 = 9;
    pub const GETCWD: u64 = 10;
    pub const STAT: u64 = 11;
    pub const GETPID: u64 = 12;
    pub const SPAWN: u64 = 13;
    pub const WAIT: u64 = 14;
    pub const YIELD: u64 = 15;
    pub const SLEEP: u64 = 16;
    pub const UPTIME: u64 = 17;
    pub const BRK: u64 = 18;
    pub const FB_INFO: u64 = 19;
    pub const FB_MAP: u64 = 20;
    pub const INPUT_POLL: u64 = 21;
    pub const PORT_CREATE: u64 = 22;
    pub const PORT_LOOKUP: u64 = 23;
    pub const MSG_SEND: u64 = 24;
    pub const MSG_RECV: u64 = 25;
    pub const SOCKET: u64 = 26;
    pub const BIND: u64 = 27;
    pub const SENDTO: u64 = 28;
    pub const RECVFROM: u64 = 29;
    pub const CONNECT: u64 = 30;
    pub const SEND: u64 = 31;
    pub const RECV: u64 = 32;
    pub const SHUTDOWN: u64 = 33;
    pub const REBOOT: u64 = 34;
    pub const RTC: u64 = 35;
    pub const SYSINFO: u64 = 36;
    pub const SHM_CREATE: u64 = 37;
    pub const SHM_MAP: u64 = 38;
    pub const NET_CONFIG: u64 = 39;
    pub const KILL: u64 = 40;
    pub const LOG: u64 = 41;
    pub const NET_INFO: u64 = 42;
}

/// Error numbers (syscalls return -errno on failure).
pub mod errno {
    pub const PERM: i64 = 1;
    pub const NOENT: i64 = 2;
    pub const IO: i64 = 5;
    pub const BADF: i64 = 9;
    pub const AGAIN: i64 = 11;
    pub const NOMEM: i64 = 12;
    pub const FAULT: i64 = 14;
    pub const EXIST: i64 = 17;
    pub const NOTDIR: i64 = 20;
    pub const ISDIR: i64 = 21;
    pub const INVAL: i64 = 22;
    pub const NOSPC: i64 = 28;
    pub const NOSYS: i64 = 38;
    pub const NOTEMPTY: i64 = 39;
    pub const TIMEDOUT: i64 = 110;
    pub const REFUSED: i64 = 111;
    pub const NOTCONN: i64 = 107;
    pub const ADDRINUSE: i64 = 98;
}

/// Open flags.
pub const O_RDONLY: u64 = 0;
pub const O_WRONLY: u64 = 1;
pub const O_RDWR: u64 = 2;
pub const O_CREAT: u64 = 0x40;
pub const O_TRUNC: u64 = 0x200;
pub const O_APPEND: u64 = 0x400;
pub const O_DIRECTORY: u64 = 0x10000;

/// File types reported by stat/readdir.
pub const FT_FILE: u32 = 1;
pub const FT_DIR: u32 = 2;

/// Special file descriptors.
pub const STDIN: i32 = 0;
pub const STDOUT: i32 = 1;
pub const STDERR: i32 = 2;

/// Input event kinds.
pub const EV_KEY: u32 = 0;
pub const EV_MOUSE: u32 = 1;

/// Key codes (for EV_KEY events; printable characters also carry `ch`).
pub mod key {
    pub const ENTER: u32 = 1;
    pub const BACKSPACE: u32 = 2;
    pub const TAB: u32 = 3;
    pub const ESC: u32 = 4;
    pub const UP: u32 = 5;
    pub const DOWN: u32 = 6;
    pub const LEFT: u32 = 7;
    pub const RIGHT: u32 = 8;
    pub const DELETE: u32 = 9;
    pub const HOME: u32 = 10;
    pub const END: u32 = 11;
    pub const PAGEUP: u32 = 12;
    pub const PAGEDOWN: u32 = 13;
    pub const F1: u32 = 20;
    pub const F2: u32 = 21;
    pub const F3: u32 = 22;
    pub const F4: u32 = 23;
    pub const F5: u32 = 24;
    pub const F10: u32 = 29;
    pub const F11: u32 = 30;
    pub const F12: u32 = 31;
    pub const LCTRL: u32 = 40;
    pub const RSHIFT: u32 = 41;
    pub const LSHIFT: u32 = 42;
    pub const LALT: u32 = 43;
}

/// IPC message maximum payload size.
pub const MSG_MAX: usize = 512;

/// Socket constants.
pub const AF_INET: u64 = 2;
pub const SOCK_STREAM: u64 = 1;
pub const SOCK_DGRAM: u64 = 2;
pub const SOCK_RAW: u64 = 3;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Stat {
    pub mode: u32,
    pub size: u64,
    pub ino: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Dirent {
    pub ino: u64,
    pub mode: u32,
    pub name: [u8; 64],
}

impl Default for Dirent {
    fn default() -> Self {
        Self { ino: 0, mode: 0, name: [0; 64] }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Time {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub min: u8,
    pub sec: u8,
    pub wday: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct FbInfo {
    pub addr: u64,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub bpp: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct InputEvent {
    pub kind: u32,
    pub code: u32,
    pub ch: u32,
    pub value: i32,
    pub dx: i32,
    pub dy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ProcInfo {
    pub pid: i32,
    pub ppid: i32,
    pub state: u32,
    pub mem_pages: u32,
    pub name: [u8; 24],
}

impl Default for ProcInfo {
    fn default() -> Self {
        Self { pid: 0, ppid: 0, state: 0, mem_pages: 0, name: [0; 24] }
    }
}

pub const MAX_PROCS_INFO: usize = 32;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SysInfo {
    pub total_pages: u64,
    pub free_pages: u64,
    pub uptime_ms: u64,
    pub nproc: u32,
    pub procs: [ProcInfo; MAX_PROCS_INFO],
}

impl Default for SysInfo {
    fn default() -> Self {
        Self {
            total_pages: 0,
            free_pages: 0,
            uptime_ms: 0,
            nproc: 0,
            procs: [ProcInfo::default(); MAX_PROCS_INFO],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct NetConfig {
    pub ip: [u8; 4],
    pub mask: [u8; 4],
    pub gw: [u8; 4],
    pub dns: [u8; 4],
    pub mac: [u8; 6],
    pub up: u32,
    pub link: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct SockAddrIn {
    pub family: u16,
    pub port: u16, // network byte order
    pub addr: [u8; 4],
    pub zero: [u8; 8],
}

/// Process states reported in ProcInfo.
pub mod proc_state {
    pub const RUNNABLE: u32 = 0;
    pub const RUNNING: u32 = 1;
    pub const BLOCKED: u32 = 2;
    pub const ZOMBIE: u32 = 3;
}

/// Syscall return helper: turn a kernel result into a negative errno value.
pub fn err(e: i64) -> i64 {
    -e
}
