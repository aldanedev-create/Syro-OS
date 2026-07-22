//! System call interface for the Syro OS kernel
//!
//! This module provides the system call interface for user-space
//! applications to request kernel services including:
//! - Process management (spawn, exit, wait, kill)
//! - Memory management (map, unmap, protect)
//! - File operations (open, read, write, close)
//! - IPC operations (send, receive, channel_create)
//! - Networking (socket, connect, send, receive)
//! - Time operations (sleep, clock_get)
//! - Security operations (capability_query, audit_emit)

pub mod dispatch;
pub mod handlers;

use crate::process::Pid;
use crate::ipc::IpcResult;
use crate::fs::FsResult;
use crate::net::NetResult;
use crate::security::SecurityResult;
use alloc::vec::Vec;
use alloc::string::String;

/// System call number
#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyscallNumber {
    /// Process management syscalls (0-9)
    ProcessSpawn = 0,
    ProcessExit = 1,
    ProcessWait = 2,
    ProcessKill = 3,
    ProcessInfo = 4,
    ProcessYield = 5,
    ProcessSleep = 6,
    ProcessGetPid = 7,
    ProcessGetTid = 8,
    ProcessSetPriority = 9,

    /// Thread management syscalls (10-19)
    ThreadCreate = 10,
    ThreadExit = 11,
    ThreadJoin = 12,
    ThreadYield = 13,
    ThreadSleep = 14,

    /// Memory management syscalls (20-29)
    MemoryMap = 20,
    MemoryUnmap = 21,
    MemoryProtect = 22,
    MemoryAlloc = 23,
    MemoryFree = 24,
    MemorySharedCreate = 25,
    MemorySharedMap = 26,
    MemorySharedUnmap = 27,

    /// File system syscalls (30-49)
    FileOpen = 30,
    FileClose = 31,
    FileRead = 32,
    FileWrite = 33,
    FileSeek = 34,
    FileStat = 35,
    FileTruncate = 36,
    FileSync = 37,
    FileMkdir = 38,
    FileRmdir = 39,
    FileUnlink = 40,
    FileRename = 41,
    FileReadDir = 42,
    FileChmod = 43,
    FileChown = 44,
    FileMount = 45,
    FileUnmount = 46,

    /// IPC syscalls (50-59)
    IpcChannelCreate = 50,
    IpcChannelDestroy = 51,
    IpcChannelSend = 52,
    IpcChannelReceive = 53,
    IpcPortCreate = 54,
    IpcPortDestroy = 55,
    IpcPortSend = 56,
    IpcPortReceive = 57,
    IpcPortProcess = 58,

    /// Networking syscalls (60-69)
    NetSocket = 60,
    NetBind = 61,
    NetConnect = 62,
    NetListen = 63,
    NetAccept = 64,
    NetSend = 65,
    NetReceive = 66,
    NetSendTo = 67,
    NetReceiveFrom = 68,
    NetClose = 69,

    /// Security syscalls (70-79)
    SecurityCapabilityQuery = 70,
    SecurityCapabilityRequest = 71,
    SecurityAuditEmit = 72,
    SecurityGetContext = 73,
    SecuritySetContext = 74,

    /// Time syscalls (80-89)
    TimeClockGet = 80,
    TimeTimerCreate = 81,
    TimeTimerSet = 82,
    TimeTimerDelete = 83,
    TimeSleep = 84,

    /// Process control syscalls (90-99)
    Exec = 90,
    Fork = 91,
    Clone = 92,
    WaitPid = 93,
    GetPpid = 94,
    GetUid = 95,
    GetGid = 96,
    SetUid = 97,
    SetGid = 98,

    /// Device syscalls (100-109)
    DeviceOpen = 100,
    DeviceClose = 101,
    DeviceRead = 102,
    DeviceWrite = 103,
    DeviceIoctl = 104,

    /// System syscalls (110-119)
    SystemInfo = 110,
    SystemReboot = 111,
    SystemShutdown = 112,
    SystemUptime = 113,

    /// Debug syscalls (120-129)
    DebugTrace = 120,
    DebugBreak = 121,
    DebugPrint = 122,

    /// Unknown syscall
    Unknown = 999,
}

impl SyscallNumber {
    /// Get the syscall number as a usize
    pub const fn as_usize(&self) -> usize {
        *self as usize
    }

    /// Get the syscall name
    pub fn name(&self) -> &'static str {
        match self {
            Self::ProcessSpawn => "process_spawn",
            Self::ProcessExit => "process_exit",
            Self::ProcessWait => "process_wait",
            Self::ProcessKill => "process_kill",
            Self::ProcessInfo => "process_info",
            Self::ProcessYield => "process_yield",
            Self::ProcessSleep => "process_sleep",
            Self::ProcessGetPid => "process_get_pid",
            Self::ProcessGetTid => "process_get_tid",
            Self::ProcessSetPriority => "process_set_priority",
            Self::ThreadCreate => "thread_create",
            Self::ThreadExit => "thread_exit",
            Self::ThreadJoin => "thread_join",
            Self::ThreadYield => "thread_yield",
            Self::ThreadSleep => "thread_sleep",
            Self::MemoryMap => "memory_map",
            Self::MemoryUnmap => "memory_unmap",
            Self::MemoryProtect => "memory_protect",
            Self::MemoryAlloc => "memory_alloc",
            Self::MemoryFree => "memory_free",
            Self::MemorySharedCreate => "memory_shared_create",
            Self::MemorySharedMap => "memory_shared_map",
            Self::MemorySharedUnmap => "memory_shared_unmap",
            Self::FileOpen => "file_open",
            Self::FileClose => "file_close",
            Self::FileRead => "file_read",
            Self::FileWrite => "file_write",
            Self::FileSeek => "file_seek",
            Self::FileStat => "file_stat",
            Self::FileTruncate => "file_truncate",
            Self::FileSync => "file_sync",
            Self::FileMkdir => "file_mkdir",
            Self::FileRmdir => "file_rmdir",
            Self::FileUnlink => "file_unlink",
            Self::FileRename => "file_rename",
            Self::FileReadDir => "file_read_dir",
            Self::FileChmod => "file_chmod",
            Self::FileChown => "file_chown",
            Self::FileMount => "file_mount",
            Self::FileUnmount => "file_unmount",
            Self::IpcChannelCreate => "ipc_channel_create",
            Self::IpcChannelDestroy => "ipc_channel_destroy",
            Self::IpcChannelSend => "ipc_channel_send",
            Self::IpcChannelReceive => "ipc_channel_receive",
            Self::IpcPortCreate => "ipc_port_create",
            Self::IpcPortDestroy => "ipc_port_destroy",
            Self::IpcPortSend => "ipc_port_send",
            Self::IpcPortReceive => "ipc_port_receive",
            Self::IpcPortProcess => "ipc_port_process",
            Self::NetSocket => "net_socket",
            Self::NetBind => "net_bind",
            Self::NetConnect => "net_connect",
            Self::NetListen => "net_listen",
            Self::NetAccept => "net_accept",
            Self::NetSend => "net_send",
            Self::NetReceive => "net_receive",
            Self::NetSendTo => "net_send_to",
            Self::NetReceiveFrom => "net_receive_from",
            Self::NetClose => "net_close",
            Self::SecurityCapabilityQuery => "security_capability_query",
            Self::SecurityCapabilityRequest => "security_capability_request",
            Self::SecurityAuditEmit => "security_audit_emit",
            Self::SecurityGetContext => "security_get_context",
            Self::SecuritySetContext => "security_set_context",
            Self::TimeClockGet => "time_clock_get",
            Self::TimeTimerCreate => "time_timer_create",
            Self::TimeTimerSet => "time_timer_set",
            Self::TimeTimerDelete => "time_timer_delete",
            Self::TimeSleep => "time_sleep",
            Self::Exec => "exec",
            Self::Fork => "fork",
            Self::Clone => "clone",
            Self::WaitPid => "wait_pid",
            Self::GetPpid => "get_ppid",
            Self::GetUid => "get_uid",
            Self::GetGid => "get_gid",
            Self::SetUid => "set_uid",
            Self::SetGid => "set_gid",
            Self::DeviceOpen => "device_open",
            Self::DeviceClose => "device_close",
            Self::DeviceRead => "device_read",
            Self::DeviceWrite => "device_write",
            Self::DeviceIoctl => "device_ioctl",
            Self::SystemInfo => "system_info",
            Self::SystemReboot => "system_reboot",
            Self::SystemShutdown => "system_shutdown",
            Self::SystemUptime => "system_uptime",
            Self::DebugTrace => "debug_trace",
            Self::DebugBreak => "debug_break",
            Self::DebugPrint => "debug_print",
            Self::Unknown => "unknown",
        }
    }

    /// Get the syscall from a number
    pub fn from_usize(n: usize) -> Self {
        match n {
            0 => Self::ProcessSpawn,
            1 => Self::ProcessExit,
            2 => Self::ProcessWait,
            3 => Self::ProcessKill,
            4 => Self::ProcessInfo,
            5 => Self::ProcessYield,
            6 => Self::ProcessSleep,
            7 => Self::ProcessGetPid,
            8 => Self::ProcessGetTid,
            9 => Self::ProcessSetPriority,
            10 => Self::ThreadCreate,
            11 => Self::ThreadExit,
            12 => Self::ThreadJoin,
            13 => Self::ThreadYield,
            14 => Self::ThreadSleep,
            20 => Self::MemoryMap,
            21 => Self::MemoryUnmap,
            22 => Self::MemoryProtect,
            23 => Self::MemoryAlloc,
            24 => Self::MemoryFree,
            25 => Self::MemorySharedCreate,
            26 => Self::MemorySharedMap,
            27 => Self::MemorySharedUnmap,
            30 => Self::FileOpen,
            31 => Self::FileClose,
            32 => Self::FileRead,
            33 => Self::FileWrite,
            34 => Self::FileSeek,
            35 => Self::FileStat,
            36 => Self::FileTruncate,
            37 => Self::FileSync,
            38 => Self::FileMkdir,
            39 => Self::FileRmdir,
            40 => Self::FileUnlink,
            41 => Self::FileRename,
            42 => Self::FileReadDir,
            43 => Self::FileChmod,
            44 => Self::FileChown,
            45 => Self::FileMount,
            46 => Self::FileUnmount,
            50 => Self::IpcChannelCreate,
            51 => Self::IpcChannelDestroy,
            52 => Self::IpcChannelSend,
            53 => Self::IpcChannelReceive,
            54 => Self::IpcPortCreate,
            55 => Self::IpcPortDestroy,
            56 => Self::IpcPortSend,
            57 => Self::IpcPortReceive,
            58 => Self::IpcPortProcess,
            60 => Self::NetSocket,
            61 => Self::NetBind,
            62 => Self::NetConnect,
            63 => Self::NetListen,
            64 => Self::NetAccept,
            65 => Self::NetSend,
            66 => Self::NetReceive,
            67 => Self::NetSendTo,
            68 => Self::NetReceiveFrom,
            69 => Self::NetClose,
            70 => Self::SecurityCapabilityQuery,
            71 => Self::SecurityCapabilityRequest,
            72 => Self::SecurityAuditEmit,
            73 => Self::SecurityGetContext,
            74 => Self::SecuritySetContext,
            80 => Self::TimeClockGet,
            81 => Self::TimeTimerCreate,
            82 => Self::TimeTimerSet,
            83 => Self::TimeTimerDelete,
            84 => Self::TimeSleep,
            90 => Self::Exec,
            91 => Self::Fork,
            92 => Self::Clone,
            93 => Self::WaitPid,
            94 => Self::GetPpid,
            95 => Self::GetUid,
            96 => Self::GetGid,
            97 => Self::SetUid,
            98 => Self::SetGid,
            100 => Self::DeviceOpen,
            101 => Self::DeviceClose,
            102 => Self::DeviceRead,
            103 => Self::DeviceWrite,
            104 => Self::DeviceIoctl,
            110 => Self::SystemInfo,
            111 => Self::SystemReboot,
            112 => Self::SystemShutdown,
            113 => Self::SystemUptime,
            120 => Self::DebugTrace,
            121 => Self::DebugBreak,
            122 => Self::DebugPrint,
            _ => Self::Unknown,
        }
    }
}

/// System call context
pub struct SyscallContext {
    /// Process ID making the syscall
    pub pid: Pid,
    /// Thread ID making the syscall
    pub tid: usize,
    /// User-space stack pointer
    pub user_sp: usize,
    /// User-space instruction pointer
    pub user_ip: usize,
    /// Syscall arguments
    pub args: [usize; 6],
}

impl SyscallContext {
    /// Create a new syscall context
    pub fn new(pid: Pid, tid: usize, user_sp: usize, user_ip: usize, args: [usize; 6]) -> Self {
        Self {
            pid,
            tid,
            user_sp,
            user_ip,
            args,
        }
    }

    /// Get argument by index
    pub fn arg(&self, index: usize) -> Option<usize> {
        if index < 6 {
            Some(self.args[index])
        } else {
            None
        }
    }

    /// Get argument as u64
    pub fn arg_u64(&self, index: usize) -> Option<u64> {
        self.arg(index).map(|a| a as u64)
    }

    /// Get argument as i64
    pub fn arg_i64(&self, index: usize) -> Option<i64> {
        self.arg(index).map(|a| a as i64)
    }

    /// Get argument as pointer
    pub fn arg_ptr<T>(&self, index: usize) -> Option<*mut T> {
        self.arg(index).map(|a| a as *mut T)
    }

    /// Get argument as string (user-space)
    pub fn arg_str(&self, index: usize) -> Option<alloc::string::String> {
        let ptr = self.arg_ptr::<u8>(index)?;
        if ptr.is_null() {
            return None;
        }

        // Read string from user-space
        // This is unsafe - we need to verify the pointer is valid
        // In a real implementation, we'd use safe user-space access
        unsafe {
            let mut bytes = Vec::new();
            let mut offset = 0;
            loop {
                let byte = *ptr.add(offset);
                if byte == 0 {
                    break;
                }
                bytes.push(byte);
                offset += 1;
                if offset > 4096 {
                    return None; // Prevent infinite loop
                }
            }
            Some(alloc::string::String::from_utf8_lossy(&bytes).to_string())
        }
    }
}

/// System call result
#[derive(Debug, Clone, Copy)]
pub struct SyscallResult {
    /// Return value
    pub ret: usize,
    /// Error code (0 = success)
    pub errno: i32,
}

impl SyscallResult {
    /// Create a successful result
    pub const fn success(ret: usize) -> Self {
        Self { ret, errno: 0 }
    }

    /// Create an error result
    pub const fn error(errno: i32) -> Self {
        Self { ret: 0, errno }
    }

    /// Check if the result is successful
    pub fn is_success(&self) -> bool {
        self.errno == 0
    }

    /// Get the error code
    pub fn errno(&self) -> i32 {
        self.errno
    }

    /// Get the return value
    pub fn ret(&self) -> usize {
        self.ret
    }
}

/// System call error codes (errno)
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyscallError {
    /// Success
    Success = 0,
    /// Operation not permitted
    EPERM = 1,
    /// No such file or directory
    ENOENT = 2,
    /// No such process
    ESRCH = 3,
    /// Interrupted system call
    EINTR = 4,
    /// I/O error
    EIO = 5,
    /// No such device or address
    ENXIO = 6,
    /// Argument list too long
    E2BIG = 7,
    /// Exec format error
    ENOEXEC = 8,
    /// Bad file number
    EBADF = 9,
    /// No child processes
    ECHILD = 10,
    /// Try again
    EAGAIN = 11,
    /// Out of memory
    ENOMEM = 12,
    /// Permission denied
    EACCES = 13,
    /// Bad address
    EFAULT = 14,
    /// Block device required
    ENOTBLK = 15,
    /// Device or resource busy
    EBUSY = 16,
    /// File exists
    EEXIST = 17,
    /// Cross-device link
    EXDEV = 18,
    /// No such device
    ENODEV = 19,
    /// Not a directory
    ENOTDIR = 20,
    /// Is a directory
    EISDIR = 21,
    /// Invalid argument
    EINVAL = 22,
    /// File table overflow
    ENFILE = 23,
    /// Too many open files
    EMFILE = 24,
    /// Not a typewriter
    ENOTTY = 25,
    /// Text file busy
    ETXTBSY = 26,
    /// File too large
    EFBIG = 27,
    /// No space left on device
    ENOSPC = 28,
    /// Illegal seek
    ESPIPE = 29,
    /// Read-only file system
    EROFS = 30,
    /// Too many links
    EMLINK = 31,
    /// Broken pipe
    EPIPE = 32,
    /// Math argument out of domain of func
    EDOM = 33,
    /// Math result not representable
    ERANGE = 34,
    /// Resource deadlock would occur
    EDEADLK = 35,
    /// File name too long
    ENAMETOOLONG = 36,
    /// No record locks available
    ENOLCK = 37,
    /// Function not implemented
    ENOSYS = 38,
    /// Directory not empty
    ENOTEMPTY = 39,
    /// Too many symbolic links encountered
    ELOOP = 40,
    /// Operation would block
    EWOULDBLOCK = 41,
    /// No message of desired type
    ENOMSG = 42,
    /// Identifier removed
    EIDRM = 43,
    /// Channel number out of range
    ECHRNG = 44,
    /// Level 2 not synchronized
    EL2NSYNC = 45,
    /// Level 3 halted
    EL3HLT = 46,
    /// Level 3 reset
    EL3RST = 47,
    /// Link number out of range
    ELNRNG = 48,
    /// Protocol driver not attached
    EUNATCH = 49,
    /// No CSI structure available
    ENOCSI = 50,
    /// Level 2 halted
    EL2HLT = 51,
    /// Invalid exchange
    EBADE = 52,
    /// Invalid request descriptor
    EBADR = 53,
    /// Exchange full
    EXFULL = 54,
    /// No anode
    ENOANO = 55,
    /// Invalid request code
    EBADRQC = 56,
    /// Invalid slot
    EBADSLT = 57,
    /// Bad font file format
    EBFONT = 59,
    /// Device not a stream
    ENOSTR = 60,
    /// No data available
    ENODATA = 61,
    /// Timer expired
    ETIME = 62,
    /// Out of streams resources
    ENOSR = 63,
    /// Machine is not on the network
    ENONET = 64,
    /// Package not installed
    ENOPKG = 65,
    /// Object is remote
    EREMOTE = 66,
    /// Link has been severed
    ENOLINK = 67,
    /// Advertise error
    EADV = 68,
    /// Srmount error
    ESRMNT = 69,
    /// Communication error on send
    ECOMM = 70,
    /// Protocol error
    EPROTO = 71,
    /// Multihop attempted
    EMULTIHOP = 72,
    /// RFS specific error
    EDOTDOT = 73,
    /// Not a data message
    EBADMSG = 74,
    /// Value too large for defined data type
    EOVERFLOW = 75,
    /// Name not unique on network
    ENOTUNIQ = 76,
    /// File descriptor in bad state
    EBADFD = 77,
    /// Remote address changed
    EREMCHG = 78,
    /// Can not access a needed shared library
    ELIBACC = 79,
    /// Accessing a corrupted shared library
    ELIBBAD = 80,
    /// .lib section in a.out corrupted
    ELIBSCN = 81,
    /// Attempting to link in too many shared libraries
    ELIBMAX = 82,
    /// Cannot exec a shared library directly
    ELIBEXEC = 83,
    /// Illegal byte sequence
    EILSEQ = 84,
    /// Interrupted system call should be restarted
    ERESTART = 85,
    /// Streams pipe error
    ESTRPIPE = 86,
    /// Too many users
    EUSERS = 87,
    /// Socket operation on non-socket
    ENOTSOCK = 88,
    /// Destination address required
    EDESTADDRREQ = 89,
    /// Message too long
    EMSGSIZE = 90,
    /// Protocol wrong type for socket
    EPROTOTYPE = 91,
    /// Protocol not available
    ENOPROTOOPT = 92,
    /// Protocol not supported
    EPROTONOSUPPORT = 93,
    /// Socket type not supported
    ESOCKTNOSUPPORT = 94,
    /// Operation not supported on transport endpoint
    ENOTSUP = 95,
    /// Protocol family not supported
    EPFNOSUPPORT = 96,
    /// Address family not supported by protocol
    EAFNOSUPPORT = 97,
    /// Address already in use
    EADDRINUSE = 98,
    /// Cannot assign requested address
    EADDRNOTAVAIL = 99,
    /// Network is down
    ENETDOWN = 100,
    /// Network is unreachable
    ENETUNREACH = 101,
    /// Network dropped connection because of reset
    ENETRESET = 102,
    /// Software caused connection abort
    ECONNABORTED = 103,
    /// Connection reset by peer
    ECONNRESET = 104,
    /// No buffer space available
    ENOBUFS = 105,
    /// Transport endpoint is already connected
    EISCONN = 106,
    /// Transport endpoint is not connected
    ENOTCONN = 107,
    /// Cannot send after transport endpoint shutdown
    ESHUTDOWN = 108,
    /// Too many references: cannot splice
    ETOOMANYREFS = 109,
    /// Connection timed out
    ETIMEDOUT = 110,
    /// Connection refused
    ECONNREFUSED = 111,
    /// Host is down
    EHOSTDOWN = 112,
    /// No route to host
    EHOSTUNREACH = 113,
    /// Operation already in progress
    EALREADY = 114,
    /// Operation now in progress
    EINPROGRESS = 115,
    /// Stale file handle
    ESTALE = 116,
    /// Structure needs cleaning
    EUCLEAN = 117,
    /// Not a XENIX named type file
    ENOTNAM = 118,
    /// No XENIX semaphores available
    ENAVAIL = 119,
    /// Is a named type file
    EISNAM = 120,
    /// Remote I/O error
    EREMOTEIO = 121,
    /// Quota exceeded
    EDQUOT = 122,
    /// No medium found
    ENOMEDIUM = 123,
    /// Wrong medium type
    EMEDIUMTYPE = 124,
    /// Operation canceled
    ECANCELED = 125,
    /// Required key not available
    ENOKEY = 126,
    /// Key has expired
    EKEYEXPIRED = 127,
    /// Key has been revoked
    EKEYREVOKED = 128,
    /// Key was rejected by service
    EKEYREJECTED = 129,
    /// Owner died
    EOWNERDEAD = 130,
    /// State not recoverable
    ENOTRECOVERABLE = 131,
}

impl SyscallError {
    /// Get the error code as i32
    pub const fn as_i32(&self) -> i32 {
        *self as i32
    }

    /// Get the error name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Success => "Success",
            Self::EPERM => "EPERM",
            Self::ENOENT => "ENOENT",
            Self::ESRCH => "ESRCH",
            Self::EINTR => "EINTR",
            Self::EIO => "EIO",
            Self::ENXIO => "ENXIO",
            Self::E2BIG => "E2BIG",
            Self::ENOEXEC => "ENOEXEC",
            Self::EBADF => "EBADF",
            Self::ECHILD => "ECHILD",
            Self::EAGAIN => "EAGAIN",
            Self::ENOMEM => "ENOMEM",
            Self::EACCES => "EACCES",
            Self::EFAULT => "EFAULT",
            Self::ENOTBLK => "ENOTBLK",
            Self::EBUSY => "EBUSY",
            Self::EEXIST => "EEXIST",
            Self::EXDEV => "EXDEV",
            Self::ENODEV => "ENODEV",
            Self::ENOTDIR => "ENOTDIR",
            Self::EISDIR => "EISDIR",
            Self::EINVAL => "EINVAL",
            Self::ENFILE => "ENFILE",
            Self::EMFILE => "EMFILE",
            Self::ENOTTY => "ENOTTY",
            Self::ETXTBSY => "ETXTBSY",
            Self::EFBIG => "EFBIG",
            Self::ENOSPC => "ENOSPC",
            Self::ESPIPE => "ESPIPE",
            Self::EROFS => "EROFS",
            Self::EMLINK => "EMLINK",
            Self::EPIPE => "EPIPE",
            Self::EDOM => "EDOM",
            Self::ERANGE => "ERANGE",
            Self::EDEADLK => "EDEADLK",
            Self::ENAMETOOLONG => "ENAMETOOLONG",
            Self::ENOLCK => "ENOLCK",
            Self::ENOSYS => "ENOSYS",
            Self::ENOTEMPTY => "ENOTEMPTY",
            Self::ELOOP => "ELOOP",
            Self::EWOULDBLOCK => "EWOULDBLOCK",
            Self::ENOMSG => "ENOMSG",
            Self::EIDRM => "EIDRM",
            Self::ECHRNG => "ECHRNG",
            Self::EL2NSYNC => "EL2NSYNC",
            Self::EL3HLT => "EL3HLT",
            Self::EL3RST => "EL3RST",
            Self::ELNRNG => "ELNRNG",
            Self::EUNATCH => "EUNATCH",
            Self::ENOCSI => "ENOCSI",
            Self::EL2HLT => "EL2HLT",
            Self::EBADE => "EBADE",
            Self::EBADR => "EBADR",
            Self::EXFULL => "EXFULL",
            Self::ENOANO => "ENOANO",
            Self::EBADRQC => "EBADRQC",
            Self::EBADSLT => "EBADSLT",
            Self::EBFONT => "EBFONT",
            Self::ENOSTR => "ENOSTR",
            Self::ENODATA => "ENODATA",
            Self::ETIME => "ETIME",
            Self::ENOSR => "ENOSR",
            Self::ENONET => "ENONET",
            Self::ENOPKG => "ENOPKG",
            Self::EREMOTE => "EREMOTE",
            Self::ENOLINK => "ENOLINK",
            Self::EADV => "EADV",
            Self::ESRMNT => "ESRMNT",
            Self::ECOMM => "ECOMM",
            Self::EPROTO => "EPROTO",
            Self::EMULTIHOP => "EMULTIHOP",
            Self::EDOTDOT => "EDOTDOT",
            Self::EBADMSG => "EBADMSG",
            Self::EOVERFLOW => "EOVERFLOW",
            Self::ENOTUNIQ => "ENOTUNIQ",
            Self::EBADFD => "EBADFD",
            Self::EREMCHG => "EREMCHG",
            Self::ELIBACC => "ELIBACC",
            Self::ELIBBAD => "ELIBBAD",
            Self::ELIBSCN => "ELIBSCN",
            Self::ELIBMAX => "ELIBMAX",
            Self::ELIBEXEC => "ELIBEXEC",
            Self::EILSEQ => "EILSEQ",
            Self::ERESTART => "ERESTART",
            Self::ESTRPIPE => "ESTRPIPE",
            Self::EUSERS => "EUSERS",
            Self::ENOTSOCK => "ENOTSOCK",
            Self::EDESTADDRREQ => "EDESTADDRREQ",
            Self::EMSGSIZE => "EMSGSIZE",
            Self::EPROTOTYPE => "EPROTOTYPE",
            Self::ENOPROTOOPT => "ENOPROTOOPT",
            Self::EPROTONOSUPPORT => "EPROTONOSUPPORT",
            Self::ESOCKTNOSUPPORT => "ESOCKTNOSUPPORT",
            Self::ENOTSUP => "ENOTSUP",
            Self::EPFNOSUPPORT => "EPFNOSUPPORT",
            Self::EAFNOSUPPORT => "EAFNOSUPPORT",
            Self::EADDRINUSE => "EADDRINUSE",
            Self::EADDRNOTAVAIL => "EADDRNOTAVAIL",
            Self::ENETDOWN => "ENETDOWN",
            Self::ENETUNREACH => "ENETUNREACH",
            Self::ENETRESET => "ENETRESET",
            Self::ECONNABORTED => "ECONNABORTED",
            Self::ECONNRESET => "ECONNRESET",
            Self::ENOBUFS => "ENOBUFS",
            Self::EISCONN => "EISCONN",
            Self::ENOTCONN => "ENOTCONN",
            Self::ESHUTDOWN => "ESHUTDOWN",
            Self::ETOOMANYREFS => "ETOOMANYREFS",
            Self::ETIMEDOUT => "ETIMEDOUT",
            Self::ECONNREFUSED => "ECONNREFUSED",
            Self::EHOSTDOWN => "EHOSTDOWN",
            Self::EHOSTUNREACH => "EHOSTUNREACH",
            Self::EALREADY => "EALREADY",
            Self::EINPROGRESS => "EINPROGRESS",
            Self::ESTALE => "ESTALE",
            Self::EUCLEAN => "EUCLEAN",
            Self::ENOTNAM => "ENOTNAM",
            Self::ENAVAIL => "ENAVAIL",
            Self::EISNAM => "EISNAM",
            Self::EREMOTEIO => "EREMOTEIO",
            Self::EDQUOT => "EDQUOT",
            Self::ENOMEDIUM => "ENOMEDIUM",
            Self::EMEDIUMTYPE => "EMEDIUMTYPE",
            Self::ECANCELED => "ECANCELED",
            Self::ENOKEY => "ENOKEY",
            Self::EKEYEXPIRED => "EKEYEXPIRED",
            Self::EKEYREVOKED => "EKEYREVOKED",
            Self::EKEYREJECTED => "EKEYREJECTED",
            Self::EOWNERDEAD => "EOWNERDEAD",
            Self::ENOTRECOVERABLE => "ENOTRECOVERABLE",
        }
    }
}

impl From<SyscallError> for i32 {
    fn from(err: SyscallError) -> Self {
        err.as_i32()
    }
}

/// Initialize the system call subsystem
pub fn init() {
    // Initialize dispatch table
    dispatch::init();

    log::debug!("System call subsystem initialized");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syscall_number() {
        assert_eq!(SyscallNumber::ProcessSpawn.as_usize(), 0);
        assert_eq!(SyscallNumber::ProcessExit.as_usize(), 1);
        assert_eq!(SyscallNumber::MemoryMap.as_usize(), 20);
        assert_eq!(SyscallNumber::FileOpen.as_usize(), 30);

        assert_eq!(SyscallNumber::from_usize(0), SyscallNumber::ProcessSpawn);
        assert_eq!(SyscallNumber::from_usize(30), SyscallNumber::FileOpen);
        assert_eq!(SyscallNumber::from_usize(999), SyscallNumber::Unknown);

        assert_eq!(SyscallNumber::ProcessSpawn.name(), "process_spawn");
        assert_eq!(SyscallNumber::FileOpen.name(), "file_open");
    }

    #[test]
    fn test_syscall_context() {
        let ctx = SyscallContext::new(1, 2, 0x1000, 0x2000, [10, 20, 30, 40, 50, 60]);

        assert_eq!(ctx.pid, 1);
        assert_eq!(ctx.tid, 2);
        assert_eq!(ctx.user_sp, 0x1000);
        assert_eq!(ctx.user_ip, 0x2000);
        assert_eq!(ctx.arg(0), Some(10));
        assert_eq!(ctx.arg(5), Some(60));
        assert_eq!(ctx.arg(6), None);
        assert_eq!(ctx.arg_u64(0), Some(10));
        assert_eq!(ctx.arg_i64(0), Some(10));
    }

    #[test]
    fn test_syscall_result() {
        let result = SyscallResult::success(42);
        assert!(result.is_success());
        assert_eq!(result.ret(), 42);
        assert_eq!(result.errno(), 0);

        let error = SyscallResult::error(SyscallError::ENOMEM.as_i32());
        assert!(!error.is_success());
        assert_eq!(error.errno(), SyscallError::ENOMEM.as_i32());
    }

    #[test]
    fn test_syscall_error() {
        assert_eq!(SyscallError::ENOMEM.as_i32(), 12);
        assert_eq!(SyscallError::EACCES.as_i32(), 13);
        assert_eq!(SyscallError::ENOSYS.as_i32(), 38);

        assert_eq!(SyscallError::ENOMEM.name(), "ENOMEM");
        assert_eq!(SyscallError::EACCES.name(), "EACCES");
    }
}