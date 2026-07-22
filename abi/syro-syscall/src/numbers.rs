//! System call number definitions
//!
//! This module defines all system call numbers used by the Syro OS kernel.
//! These numbers are stable and must not change between ABI versions.

/// System call numbers
#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyscallNumber {
    // ============================================================================
    // Process Management (0-9)
    // ============================================================================

    /// Spawn a new process
    ProcessSpawn = 0,
    /// Exit the current process
    ProcessExit = 1,
    /// Wait for a process to exit
    ProcessWait = 2,
    /// Kill a process
    ProcessKill = 3,
    /// Get process information
    ProcessInfo = 4,
    /// Yield the CPU
    ProcessYield = 5,
    /// Sleep for a duration
    ProcessSleep = 6,
    /// Get the current process ID
    ProcessGetPid = 7,
    /// Get the current thread ID
    ProcessGetTid = 8,
    /// Set process priority
    ProcessSetPriority = 9,

    // ============================================================================
    // Thread Management (10-19)
    // ============================================================================

    /// Create a new thread
    ThreadCreate = 10,
    /// Exit the current thread
    ThreadExit = 11,
    /// Join a thread
    ThreadJoin = 12,
    /// Yield the current thread
    ThreadYield = 13,
    /// Sleep the current thread
    ThreadSleep = 14,

    // ============================================================================
    // Memory Management (20-29)
    // ============================================================================

    /// Map memory
    MemoryMap = 20,
    /// Unmap memory
    MemoryUnmap = 21,
    /// Change memory protection
    MemoryProtect = 22,
    /// Allocate memory
    MemoryAlloc = 23,
    /// Free memory
    MemoryFree = 24,
    /// Create shared memory
    MemorySharedCreate = 25,
    /// Map shared memory
    MemorySharedMap = 26,
    /// Unmap shared memory
    MemorySharedUnmap = 27,

    // ============================================================================
    // Filesystem (30-49)
    // ============================================================================

    /// Open a file
    FileOpen = 30,
    /// Close a file
    FileClose = 31,
    /// Read from a file
    FileRead = 32,
    /// Write to a file
    FileWrite = 33,
    /// Seek in a file
    FileSeek = 34,
    /// Get file statistics
    FileStat = 35,
    /// Truncate a file
    FileTruncate = 36,
    /// Sync a file
    FileSync = 37,
    /// Create a directory
    FileMkdir = 38,
    /// Remove a directory
    FileRmdir = 39,
    /// Unlink a file
    FileUnlink = 40,
    /// Rename a file
    FileRename = 41,
    /// Read directory
    FileReadDir = 42,
    /// Change file permissions
    FileChmod = 43,
    /// Change file ownership
    FileChown = 44,
    /// Mount a filesystem
    FileMount = 45,
    /// Unmount a filesystem
    FileUnmount = 46,

    // ============================================================================
    // IPC (50-59)
    // ============================================================================

    /// Create a channel
    IpcChannelCreate = 50,
    /// Destroy a channel
    IpcChannelDestroy = 51,
    /// Send a message through a channel
    IpcChannelSend = 52,
    /// Receive a message from a channel
    IpcChannelReceive = 53,
    /// Create a port
    IpcPortCreate = 54,
    /// Destroy a port
    IpcPortDestroy = 55,
    /// Send a message to a port
    IpcPortSend = 56,
    /// Receive a message from a port
    IpcPortReceive = 57,
    /// Process a message on a port
    IpcPortProcess = 58,

    // ============================================================================
    // Networking (60-69)
    // ============================================================================

    /// Create a socket
    NetSocket = 60,
    /// Bind a socket
    NetBind = 61,
    /// Connect a socket
    NetConnect = 62,
    /// Listen on a socket
    NetListen = 63,
    /// Accept a connection
    NetAccept = 64,
    /// Send data on a socket
    NetSend = 65,
    /// Receive data from a socket
    NetReceive = 66,
    /// Send data to an address
    NetSendTo = 67,
    /// Receive data from an address
    NetReceiveFrom = 68,
    /// Close a socket
    NetClose = 69,

    // ============================================================================
    // Security (70-79)
    // ============================================================================

    /// Query a capability
    SecurityCapabilityQuery = 70,
    /// Request a capability
    SecurityCapabilityRequest = 71,
    /// Emit an audit event
    SecurityAuditEmit = 72,
    /// Get security context
    SecurityGetContext = 73,
    /// Set security context
    SecuritySetContext = 74,

    // ============================================================================
    // Time (80-89)
    // ============================================================================

    /// Get clock time
    TimeClockGet = 80,
    /// Create a timer
    TimeTimerCreate = 81,
    /// Set a timer
    TimeTimerSet = 82,
    /// Delete a timer
    TimeTimerDelete = 83,
    /// Sleep for a duration
    TimeSleep = 84,

    // ============================================================================
    // Process Control (90-99)
    // ============================================================================

    /// Execute a program
    Exec = 90,
    /// Fork a process
    Fork = 91,
    /// Clone a process
    Clone = 92,
    /// Wait for a process
    WaitPid = 93,
    /// Get parent process ID
    GetPpid = 94,
    /// Get user ID
    GetUid = 95,
    /// Get group ID
    GetGid = 96,
    /// Set user ID
    SetUid = 97,
    /// Set group ID
    SetGid = 98,

    // ============================================================================
    // Device (100-109)
    // ============================================================================

    /// Open a device
    DeviceOpen = 100,
    /// Close a device
    DeviceClose = 101,
    /// Read from a device
    DeviceRead = 102,
    /// Write to a device
    DeviceWrite = 103,
    /// Device I/O control
    DeviceIoctl = 104,

    // ============================================================================
    // System (110-119)
    // ============================================================================

    /// Get system information
    SystemInfo = 110,
    /// Reboot the system
    SystemReboot = 111,
    /// Shutdown the system
    SystemShutdown = 112,
    /// Get system uptime
    SystemUptime = 113,

    // ============================================================================
    // Debug (120-129)
    // ============================================================================

    /// Trace a process
    DebugTrace = 120,
    /// Debug breakpoint
    DebugBreak = 121,
    /// Print debug message
    DebugPrint = 122,

    // ============================================================================
    // Unknown
    // ============================================================================

    /// Unknown system call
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

    /// Check if the syscall is valid
    pub fn is_valid(&self) -> bool {
        !matches!(self, Self::Unknown)
    }

    /// Get the category of the syscall
    pub fn category(&self) -> &'static str {
        match self {
            Self::ProcessSpawn | Self::ProcessExit | Self::ProcessWait | Self::ProcessKill
            | Self::ProcessInfo | Self::ProcessYield | Self::ProcessSleep
            | Self::ProcessGetPid | Self::ProcessGetTid | Self::ProcessSetPriority => "process",

            Self::ThreadCreate | Self::ThreadExit | Self::ThreadJoin
            | Self::ThreadYield | Self::ThreadSleep => "thread",

            Self::MemoryMap | Self::MemoryUnmap | Self::MemoryProtect
            | Self::MemoryAlloc | Self::MemoryFree
            | Self::MemorySharedCreate | Self::MemorySharedMap | Self::MemorySharedUnmap => "memory",

            Self::FileOpen | Self::FileClose | Self::FileRead | Self::FileWrite
            | Self::FileSeek | Self::FileStat | Self::FileTruncate | Self::FileSync
            | Self::FileMkdir | Self::FileRmdir | Self::FileUnlink | Self::FileRename
            | Self::FileReadDir | Self::FileChmod | Self::FileChown
            | Self::FileMount | Self::FileUnmount => "filesystem",

            Self::IpcChannelCreate | Self::IpcChannelDestroy | Self::IpcChannelSend
            | Self::IpcChannelReceive | Self::IpcPortCreate | Self::IpcPortDestroy
            | Self::IpcPortSend | Self::IpcPortReceive | Self::IpcPortProcess => "ipc",

            Self::NetSocket | Self::NetBind | Self::NetConnect | Self::NetListen
            | Self::NetAccept | Self::NetSend | Self::NetReceive
            | Self::NetSendTo | Self::NetReceiveFrom | Self::NetClose => "networking",

            Self::SecurityCapabilityQuery | Self::SecurityCapabilityRequest
            | Self::SecurityAuditEmit | Self::SecurityGetContext | Self::SecuritySetContext => "security",

            Self::TimeClockGet | Self::TimeTimerCreate | Self::TimeTimerSet
            | Self::TimeTimerDelete | Self::TimeSleep => "time",

            Self::Exec | Self::Fork | Self::Clone | Self::WaitPid
            | Self::GetPpid | Self::GetUid | Self::GetGid
            | Self::SetUid | Self::SetGid => "process_control",

            Self::DeviceOpen | Self::DeviceClose | Self::DeviceRead
            | Self::DeviceWrite | Self::DeviceIoctl => "device",

            Self::SystemInfo | Self::SystemReboot | Self::SystemShutdown
            | Self::SystemUptime => "system",

            Self::DebugTrace | Self::DebugBreak | Self::DebugPrint => "debug",

            Self::Unknown => "unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syscall_number_as_usize() {
        assert_eq!(SyscallNumber::ProcessGetPid.as_usize(), 7);
        assert_eq!(SyscallNumber::FileOpen.as_usize(), 30);
        assert_eq!(SyscallNumber::NetSocket.as_usize(), 60);
    }

    #[test]
    fn test_syscall_number_name() {
        assert_eq!(SyscallNumber::ProcessGetPid.name(), "process_get_pid");
        assert_eq!(SyscallNumber::FileOpen.name(), "file_open");
        assert_eq!(SyscallNumber::Unknown.name(), "unknown");
    }

    #[test]
    fn test_syscall_number_from_usize() {
        assert_eq!(SyscallNumber::from_usize(7), SyscallNumber::ProcessGetPid);
        assert_eq!(SyscallNumber::from_usize(30), SyscallNumber::FileOpen);
        assert_eq!(SyscallNumber::from_usize(999), SyscallNumber::Unknown);
    }

    #[test]
    fn test_syscall_number_category() {
        assert_eq!(SyscallNumber::ProcessGetPid.category(), "process");
        assert_eq!(SyscallNumber::FileOpen.category(), "filesystem");
        assert_eq!(SyscallNumber::NetSocket.category(), "networking");
        assert_eq!(SyscallNumber::Unknown.category(), "unknown");
    }

    #[test]
    fn test_syscall_number_is_valid() {
        assert!(SyscallNumber::ProcessGetPid.is_valid());
        assert!(SyscallNumber::FileOpen.is_valid());
        assert!(!SyscallNumber::Unknown.is_valid());
    }
}