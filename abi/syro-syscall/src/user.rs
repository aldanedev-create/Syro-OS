//! User-space system call bindings
//!
//! This module provides safe, high-level bindings for all system calls
//! that user-space applications can use.

use crate::{
    numbers::SyscallNumber,
    syscall::{self, syscall0, syscall1, syscall2, syscall3, syscall4, syscall5, syscall6},
    to_result, to_result_with, to_result_i32, to_result_pid, to_result_tid, to_result_u64, to_result_uid, to_result_gid, to_result_unit, to_result_usize,
    Pid, Tid, Uid, Gid, ProcessPriority, ProcessState,
    OpenFlags, FileStat, ProcessInfo, SystemInfo,
    SocketAddress, AddressFamily, SocketType,
    SecurityContext,
};

use alloc::string::String;
use alloc::vec::Vec;

// ============================================================================
// Process Management
// ============================================================================

/// Get the current process ID
pub fn getpid() -> crate::Result<Pid> {
    let ret = syscall0(SyscallNumber::ProcessGetPid);
    to_result_pid(ret)
}

/// Get the current thread ID
pub fn gettid() -> crate::Result<Tid> {
    let ret = syscall0(SyscallNumber::ProcessGetTid);
    to_result_tid(ret)
}

/// Get the parent process ID
pub fn getppid() -> crate::Result<Pid> {
    let ret = syscall0(SyscallNumber::GetPpid);
    to_result_pid(ret)
}

/// Exit the current process
pub fn exit(code: i32) -> ! {
    syscall1(SyscallNumber::ProcessExit, code as usize);
    loop {}
}

/// Yield the CPU
pub fn yield_now() -> crate::Result<()> {
    let ret = syscall0(SyscallNumber::ProcessYield);
    to_result_unit(ret)
}

/// Sleep for a number of milliseconds
pub fn sleep(ms: u64) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::ProcessSleep, ms as usize);
    to_result_unit(ret)
}

/// Set the process priority
pub fn set_priority(pid: Pid, priority: ProcessPriority) -> crate::Result<()> {
    let ret = syscall2(
        SyscallNumber::ProcessSetPriority,
        pid as usize,
        priority as usize,
    );
    to_result(ret).map(|_| ())
}

/// Get process information
pub fn get_info(pid: Pid) -> crate::Result<ProcessInfo> {
    let ret = syscall1(SyscallNumber::ProcessInfo, pid as usize);
    // TODO: Parse process info from return value
    to_result_with(ret, |_| ProcessInfo::default())
}

// ============================================================================
// Thread Management
// ============================================================================

/// Create a new thread
pub fn thread_create(entry: usize, arg: usize) -> crate::Result<Tid> {
    let ret = syscall2(SyscallNumber::ThreadCreate, entry, arg);
    to_result_tid(ret)
}

/// Exit the current thread
pub fn thread_exit(code: i32) -> ! {
    syscall1(SyscallNumber::ThreadExit, code as usize);
    loop {}
}

/// Join a thread
pub fn thread_join(tid: Tid) -> crate::Result<i32> {
    let ret = syscall1(SyscallNumber::ThreadJoin, tid as usize);
    to_result_i32(ret)
}

/// Yield the current thread
pub fn thread_yield() -> crate::Result<()> {
    let ret = syscall0(SyscallNumber::ThreadYield);
    to_result_unit(ret)
}

/// Sleep the current thread
pub fn thread_sleep(ms: u64) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::ThreadSleep, ms as usize);
    to_result_unit(ret)
}

// ============================================================================
// Memory Management
// ============================================================================

/// Map memory
pub fn mmap(addr: u64, len: usize, prot: u32, flags: u32, fd: i32, offset: u64) -> crate::Result<u64> {
    let ret = syscall6(
        SyscallNumber::MemoryMap,
        addr as usize,
        len,
        prot as usize,
        flags as usize,
        fd as usize,
        offset as usize,
    );
    to_result_u64(ret)
}

/// Unmap memory
pub fn munmap(addr: u64, len: usize) -> crate::Result<()> {
    let ret = syscall2(SyscallNumber::MemoryUnmap, addr as usize, len);
    to_result(ret).map(|_| ())
}

/// Change memory protection
pub fn mprotect(addr: u64, len: usize, prot: u32) -> crate::Result<()> {
    let ret = syscall3(SyscallNumber::MemoryProtect, addr as usize, len, prot as usize);
    to_result(ret).map(|_| ())
}

/// Allocate memory
pub fn malloc(size: usize) -> crate::Result<u64> {
    let ret = syscall1(SyscallNumber::MemoryAlloc, size);
    to_result_u64(ret)
}

/// Free memory
pub fn free(addr: u64, size: usize) -> crate::Result<()> {
    let ret = syscall2(SyscallNumber::MemoryFree, addr as usize, size);
    to_result(ret).map(|_| ())
}

/// Create shared memory
pub fn shm_create(size: usize) -> crate::Result<u64> {
    let ret = syscall1(SyscallNumber::MemorySharedCreate, size);
    to_result_u64(ret)
}

/// Map shared memory
pub fn shm_map(id: u64, addr: u64) -> crate::Result<()> {
    let ret = syscall2(SyscallNumber::MemorySharedMap, id as usize, addr as usize);
    to_result(ret).map(|_| ())
}

/// Unmap shared memory
pub fn shm_unmap(addr: u64) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::MemorySharedUnmap, addr as usize);
    to_result(ret).map(|_| ())
}

// ============================================================================
// Filesystem
// ============================================================================

/// Open a file
pub fn open(path: &str, flags: OpenFlags) -> crate::Result<i32> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall2(SyscallNumber::FileOpen, path_ptr, flags.bits() as usize);
    to_result_i32(ret)
}

/// Close a file descriptor
pub fn close(fd: i32) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::FileClose, fd as usize);
    to_result(ret).map(|_| ())
}

/// Read from a file
pub fn read(fd: i32, buffer: &mut [u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::FileRead,
        fd as usize,
        buffer.as_mut_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Write to a file
pub fn write(fd: i32, buffer: &[u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::FileWrite,
        fd as usize,
        buffer.as_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Seek in a file
pub fn seek(fd: i32, offset: i64, whence: u32) -> crate::Result<u64> {
    let ret = syscall3(
        SyscallNumber::FileSeek,
        fd as usize,
        offset as usize,
        whence as usize,
    );
    to_result_u64(ret)
}

/// Get file statistics
pub fn stat(fd: i32) -> crate::Result<FileStat> {
    let ret = syscall1(SyscallNumber::FileStat, fd as usize);
    // TODO: Parse file stat from return value
    to_result_with(ret, |_| FileStat::default())
}

/// Truncate a file
pub fn truncate(fd: i32, size: u64) -> crate::Result<()> {
    let ret = syscall2(SyscallNumber::FileTruncate, fd as usize, size as usize);
    to_result(ret).map(|_| ())
}

/// Sync a file
pub fn sync(fd: i32) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::FileSync, fd as usize);
    to_result(ret).map(|_| ())
}

/// Create a directory
pub fn mkdir(path: &str, mode: u32) -> crate::Result<()> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall2(SyscallNumber::FileMkdir, path_ptr, mode as usize);
    to_result(ret).map(|_| ())
}

/// Remove a directory
pub fn rmdir(path: &str) -> crate::Result<()> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::FileRmdir, path_ptr);
    to_result(ret).map(|_| ())
}

/// Unlink a file
pub fn unlink(path: &str) -> crate::Result<()> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::FileUnlink, path_ptr);
    to_result(ret).map(|_| ())
}

/// Rename a file
pub fn rename(old_path: &str, new_path: &str) -> crate::Result<()> {
    let old_ptr = old_path.as_ptr() as usize;
    let new_ptr = new_path.as_ptr() as usize;
    let ret = syscall2(SyscallNumber::FileRename, old_ptr, new_ptr);
    to_result(ret).map(|_| ())
}

/// Read a directory
pub fn read_dir(path: &str) -> crate::Result<Vec<String>> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::FileReadDir, path_ptr);
    // TODO: Parse directory entries from return value
    to_result_with(ret, |_| Vec::new())
}

/// Change file permissions
pub fn chmod(path: &str, mode: u32) -> crate::Result<()> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall2(SyscallNumber::FileChmod, path_ptr, mode as usize);
    to_result(ret).map(|_| ())
}

/// Change file ownership
pub fn chown(path: &str, owner: Uid, group: Gid) -> crate::Result<()> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall3(SyscallNumber::FileChown, path_ptr, owner as usize, group as usize);
    to_result(ret).map(|_| ())
}

/// Mount a filesystem
pub fn mount(source: &str, target: &str, fs_type: &str, flags: u32) -> crate::Result<()> {
    let source_ptr = source.as_ptr() as usize;
    let target_ptr = target.as_ptr() as usize;
    let fs_type_ptr = fs_type.as_ptr() as usize;
    let ret = syscall4(
        SyscallNumber::FileMount,
        source_ptr,
        target_ptr,
        fs_type_ptr,
        flags as usize,
    );
    to_result(ret).map(|_| ())
}

/// Unmount a filesystem
pub fn unmount(target: &str) -> crate::Result<()> {
    let target_ptr = target.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::FileUnmount, target_ptr);
    to_result(ret).map(|_| ())
}

// ============================================================================
// IPC
// ============================================================================

/// Create a channel
pub fn channel_create(name: &str) -> crate::Result<u64> {
    let name_ptr = name.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::IpcChannelCreate, name_ptr);
    to_result_u64(ret)
}

/// Destroy a channel
pub fn channel_destroy(id: u64) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::IpcChannelDestroy, id as usize);
    to_result(ret).map(|_| ())
}

/// Send a message through a channel
pub fn channel_send(id: u64, data: &[u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::IpcChannelSend,
        id as usize,
        data.as_ptr() as usize,
        data.len(),
    );
    to_result(ret)
}

/// Receive a message from a channel
pub fn channel_receive(id: u64, buffer: &mut [u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::IpcChannelReceive,
        id as usize,
        buffer.as_mut_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Create a port
pub fn port_create(name: &str) -> crate::Result<u64> {
    let name_ptr = name.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::IpcPortCreate, name_ptr);
    to_result_u64(ret)
}

/// Destroy a port
pub fn port_destroy(id: u64) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::IpcPortDestroy, id as usize);
    to_result(ret).map(|_| ())
}

/// Send a message to a port
pub fn port_send(id: u64, data: &[u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::IpcPortSend,
        id as usize,
        data.as_ptr() as usize,
        data.len(),
    );
    to_result(ret)
}

/// Receive a message from a port
pub fn port_receive(id: u64, buffer: &mut [u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::IpcPortReceive,
        id as usize,
        buffer.as_mut_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Process a message on a port
pub fn port_process(id: u64) -> crate::Result<bool> {
    let ret = syscall1(SyscallNumber::IpcPortProcess, id as usize);
    to_result(ret).map(|v| v != 0)
}

// ============================================================================
// Networking
// ============================================================================

/// Create a socket
pub fn socket(family: AddressFamily, sock_type: SocketType) -> crate::Result<i32> {
    let ret = syscall3(
        SyscallNumber::NetSocket,
        family as usize,
        sock_type as usize,
        0,
    );
    to_result_i32(ret)
}

/// Bind a socket to an address
pub fn bind(fd: i32, address: &SocketAddress) -> crate::Result<()> {
    let addr_ptr = address as *const SocketAddress as usize;
    let ret = syscall2(SyscallNumber::NetBind, fd as usize, addr_ptr);
    to_result(ret).map(|_| ())
}

/// Connect a socket to an address
pub fn connect(fd: i32, address: &SocketAddress) -> crate::Result<()> {
    let addr_ptr = address as *const SocketAddress as usize;
    let ret = syscall2(SyscallNumber::NetConnect, fd as usize, addr_ptr);
    to_result(ret).map(|_| ())
}

/// Listen on a socket
pub fn listen(fd: i32, backlog: u32) -> crate::Result<()> {
    let ret = syscall2(SyscallNumber::NetListen, fd as usize, backlog as usize);
    to_result(ret).map(|_| ())
}

/// Accept a connection
pub fn accept(fd: i32) -> crate::Result<i32> {
    let ret = syscall1(SyscallNumber::NetAccept, fd as usize);
    to_result_i32(ret)
}

/// Send data on a socket
pub fn send(fd: i32, buffer: &[u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::NetSend,
        fd as usize,
        buffer.as_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Receive data from a socket
pub fn receive(fd: i32, buffer: &mut [u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::NetReceive,
        fd as usize,
        buffer.as_mut_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Send data to a specific address
pub fn send_to(fd: i32, address: &SocketAddress, buffer: &[u8]) -> crate::Result<usize> {
    let addr_ptr = address as *const SocketAddress as usize;
    let ret = syscall4(
        SyscallNumber::NetSendTo,
        fd as usize,
        buffer.as_ptr() as usize,
        buffer.len(),
        addr_ptr,
    );
    to_result(ret)
}

/// Receive data from a specific address
pub fn receive_from(fd: i32, buffer: &mut [u8]) -> crate::Result<(usize, SocketAddress)> {
    let ret = syscall2(
        SyscallNumber::NetReceiveFrom,
        fd as usize,
        buffer.as_mut_ptr() as usize,
    );
    // TODO: Parse address from return value
    to_result_with(ret, |v| (v, SocketAddress::any(0)))
}

/// Close a socket
pub fn socket_close(fd: i32) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::NetClose, fd as usize);
    to_result(ret).map(|_| ())
}

// ============================================================================
// Security
// ============================================================================

/// Query a capability
pub fn capability_query(cap: u32) -> crate::Result<bool> {
    let ret = syscall1(SyscallNumber::SecurityCapabilityQuery, cap as usize);
    to_result(ret).map(|v| v != 0)
}

/// Request a capability
pub fn capability_request(cap: u32) -> crate::Result<bool> {
    let ret = syscall1(SyscallNumber::SecurityCapabilityRequest, cap as usize);
    to_result(ret).map(|v| v != 0)
}

/// Emit an audit event
pub fn audit_emit(message: &str) -> crate::Result<()> {
    let msg_ptr = message.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::SecurityAuditEmit, msg_ptr);
    to_result(ret).map(|_| ())
}

/// Get the security context
pub fn get_security_context() -> crate::Result<SecurityContext> {
    let ret = syscall0(SyscallNumber::SecurityGetContext);
    // TODO: Parse context from return value
    to_result_with(ret, |_| SecurityContext::new(0, 0, 0))
}

/// Set the security context
pub fn set_security_context(context: &SecurityContext) -> crate::Result<()> {
    let ctx_ptr = context as *const SecurityContext as usize;
    let ret = syscall1(SyscallNumber::SecuritySetContext, ctx_ptr);
    to_result(ret).map(|_| ())
}

// ============================================================================
// Time
// ============================================================================

/// Get the current time (in nanoseconds)
pub fn clock_get(clock_id: u32) -> crate::Result<u64> {
    let ret = syscall1(SyscallNumber::TimeClockGet, clock_id as usize);
    to_result_u64(ret)
}

/// Sleep for a number of seconds and nanoseconds
pub fn time_sleep(sec: u64, nsec: u64) -> crate::Result<()> {
    let ret = syscall2(SyscallNumber::TimeSleep, sec as usize, nsec as usize);
    to_result(ret).map(|_| ())
}

/// Create a timer
pub fn timer_create(clock_id: u32) -> crate::Result<u64> {
    let ret = syscall1(SyscallNumber::TimeTimerCreate, clock_id as usize);
    to_result_u64(ret)
}

/// Set a timer
pub fn timer_set(id: u64, flags: u32, interval: u64, value: u64) -> crate::Result<()> {
    let ret = syscall4(
        SyscallNumber::TimeTimerSet,
        id as usize,
        flags as usize,
        interval as usize,
        value as usize,
    );
    to_result(ret).map(|_| ())
}

/// Delete a timer
pub fn timer_delete(id: u64) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::TimeTimerDelete, id as usize);
    to_result(ret).map(|_| ())
}

// ============================================================================
// System
// ============================================================================

/// Get system information
pub fn sysinfo() -> crate::Result<SystemInfo> {
    let ret = syscall0(SyscallNumber::SystemInfo);
    // TODO: Parse system info from return value
    to_result_with(ret, |_| SystemInfo::default())
}

/// Get system uptime (in seconds)
pub fn uptime() -> crate::Result<u64> {
    let ret = syscall0(SyscallNumber::SystemUptime);
    to_result_u64(ret)
}

/// Reboot the system
pub fn reboot() -> crate::Result<!> {
    let ret = syscall0(SyscallNumber::SystemReboot);
    to_result(ret)?;
    loop {}
}

/// Shutdown the system
pub fn shutdown() -> crate::Result<!> {
    let ret = syscall0(SyscallNumber::SystemShutdown);
    to_result(ret)?;
    loop {}
}

// ============================================================================
// Device
// ============================================================================

/// Open a device
pub fn device_open(path: &str, flags: u32) -> crate::Result<i32> {
    let path_ptr = path.as_ptr() as usize;
    let ret = syscall2(SyscallNumber::DeviceOpen, path_ptr, flags as usize);
    to_result_i32(ret)
}

/// Close a device
pub fn device_close(fd: i32) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::DeviceClose, fd as usize);
    to_result(ret).map(|_| ())
}

/// Read from a device
pub fn device_read(fd: i32, buffer: &mut [u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::DeviceRead,
        fd as usize,
        buffer.as_mut_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Write to a device
pub fn device_write(fd: i32, buffer: &[u8]) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::DeviceWrite,
        fd as usize,
        buffer.as_ptr() as usize,
        buffer.len(),
    );
    to_result(ret)
}

/// Device I/O control
pub fn ioctl(fd: i32, request: u32, arg: usize) -> crate::Result<usize> {
    let ret = syscall3(
        SyscallNumber::DeviceIoctl,
        fd as usize,
        request as usize,
        arg,
    );
    to_result(ret)
}

// ============================================================================
// Debug
// ============================================================================

/// Trace a process
pub fn trace(pid: Pid) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::DebugTrace, pid as usize);
    to_result(ret).map(|_| ())
}

/// Break into the debugger
pub fn breakpoint() {
    syscall0(SyscallNumber::DebugBreak);
}

/// Print a debug message
pub fn debug_print(message: &str) -> crate::Result<()> {
    let msg_ptr = message.as_ptr() as usize;
    let ret = syscall1(SyscallNumber::DebugPrint, msg_ptr);
    to_result(ret).map(|_| ())
}

// ============================================================================
// Process Control
// ============================================================================

/// Execute a program
pub fn exec(path: &str, argv: &[*mut u8], envp: &[*mut u8]) -> crate::Result<!> {
    let path_ptr = path.as_ptr() as usize;
    let argv_ptr = argv.as_ptr() as usize;
    let envp_ptr = envp.as_ptr() as usize;
    let ret = syscall3(SyscallNumber::Exec, path_ptr, argv_ptr, envp_ptr);
    to_result(ret)?;
    loop {}
}

/// Fork a process
pub fn fork() -> crate::Result<Pid> {
    let ret = syscall0(SyscallNumber::Fork);
    to_result_pid(ret)
}

/// Clone a process
pub fn clone(flags: u32, stack: usize, ptid: usize, tls: usize, ctid: usize) -> crate::Result<Pid> {
    let ret = syscall5(
        SyscallNumber::Clone,
        flags as usize,
        stack,
        ptid,
        tls,
        ctid,
    );
    to_result_pid(ret)
}

/// Wait for a process
pub fn wait_pid(pid: Pid, status: &mut i32, options: u32) -> crate::Result<Pid> {
    let ret = syscall3(
        SyscallNumber::WaitPid,
        pid as usize,
        status as *mut i32 as usize,
        options as usize,
    );
    to_result_pid(ret)
}

/// Get user ID
pub fn getuid() -> crate::Result<Uid> {
    let ret = syscall0(SyscallNumber::GetUid);
    to_result_uid(ret)
}

/// Get group ID
pub fn getgid() -> crate::Result<Gid> {
    let ret = syscall0(SyscallNumber::GetGid);
    to_result_gid(ret)
}

/// Set user ID
pub fn setuid(uid: Uid) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::SetUid, uid as usize);
    to_result(ret).map(|_| ())
}

/// Set group ID
pub fn setgid(gid: Gid) -> crate::Result<()> {
    let ret = syscall1(SyscallNumber::SetGid, gid as usize);
    to_result(ret).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_getpid() {
        // This would only work on Syro OS
        // For testing, we just check that the function exists
        let _ = getpid();
    }

    #[test]
    fn test_open_flags() {
        let flags = OpenFlags::READ | OpenFlags::WRITE;
        assert!(flags.can_read());
        assert!(flags.can_write());
    }
}