//! System call dispatch table
//!
//! This module provides the syscall dispatch mechanism that routes
//! system calls to their appropriate handlers.

use crate::syscall::{SyscallNumber, SyscallContext, SyscallResult, SyscallError};
use crate::syscall::handlers;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Syscall handler type
pub type SyscallHandler = fn(&SyscallContext) -> SyscallResult;

/// Syscall dispatch table
pub struct SyscallTable {
    /// Map of syscall number to handler
    handlers: BTreeMap<usize, SyscallHandler>,
}

impl SyscallTable {
    /// Create a new syscall table
    pub const fn new() -> Self {
        Self {
            handlers: BTreeMap::new(),
        }
    }

    /// Register a syscall handler
    pub fn register(&mut self, num: SyscallNumber, handler: SyscallHandler) {
        self.handlers.insert(num.as_usize(), handler);
    }

    /// Dispatch a syscall
    pub fn dispatch(&self, ctx: &SyscallContext) -> SyscallResult {
        let num = ctx.arg(0).unwrap_or(0);

        // Get the syscall number
        let syscall_num = SyscallNumber::from_usize(num);

        // Check if the syscall is valid
        if syscall_num == SyscallNumber::Unknown {
            return SyscallResult::error(SyscallError::ENOSYS.as_i32());
        }

        // Find and execute the handler
        if let Some(handler) = self.handlers.get(&num) {
            handler(ctx)
        } else {
            // Try with the enum value
            if let Some(handler) = self.handlers.get(&syscall_num.as_usize()) {
                handler(ctx)
            } else {
                log::debug!("Unknown syscall: {}", syscall_num.name());
                SyscallResult::error(SyscallError::ENOSYS.as_i32())
            }
        }
    }

    /// Get all registered syscalls
    pub fn registered(&self) -> Vec<&'static str> {
        self.handlers
            .keys()
            .filter_map(|&num| {
                let syscall = SyscallNumber::from_usize(num);
                if syscall != SyscallNumber::Unknown {
                    Some(syscall.name())
                } else {
                    None
                }
            })
            .collect()
    }
}

/// Global syscall table
lazy_static! {
    static ref SYSCALL_TABLE: Mutex<SyscallTable> = Mutex::new(SyscallTable::new());
}

/// Initialize the syscall dispatch
pub fn init() {
    let mut table = SYSCALL_TABLE.lock();

    // Register process syscalls
    table.register(SyscallNumber::ProcessSpawn, handlers::process_spawn);
    table.register(SyscallNumber::ProcessExit, handlers::process_exit);
    table.register(SyscallNumber::ProcessWait, handlers::process_wait);
    table.register(SyscallNumber::ProcessKill, handlers::process_kill);
    table.register(SyscallNumber::ProcessInfo, handlers::process_info);
    table.register(SyscallNumber::ProcessYield, handlers::process_yield);
    table.register(SyscallNumber::ProcessSleep, handlers::process_sleep);
    table.register(SyscallNumber::ProcessGetPid, handlers::process_get_pid);
    table.register(SyscallNumber::ProcessGetTid, handlers::process_get_tid);
    table.register(SyscallNumber::ProcessSetPriority, handlers::process_set_priority);

    // Register thread syscalls
    table.register(SyscallNumber::ThreadCreate, handlers::thread_create);
    table.register(SyscallNumber::ThreadExit, handlers::thread_exit);
    table.register(SyscallNumber::ThreadJoin, handlers::thread_join);
    table.register(SyscallNumber::ThreadYield, handlers::thread_yield);
    table.register(SyscallNumber::ThreadSleep, handlers::thread_sleep);

    // Register memory syscalls
    table.register(SyscallNumber::MemoryMap, handlers::memory_map);
    table.register(SyscallNumber::MemoryUnmap, handlers::memory_unmap);
    table.register(SyscallNumber::MemoryProtect, handlers::memory_protect);
    table.register(SyscallNumber::MemoryAlloc, handlers::memory_alloc);
    table.register(SyscallNumber::MemoryFree, handlers::memory_free);
    table.register(SyscallNumber::MemorySharedCreate, handlers::memory_shared_create);
    table.register(SyscallNumber::MemorySharedMap, handlers::memory_shared_map);
    table.register(SyscallNumber::MemorySharedUnmap, handlers::memory_shared_unmap);

    // Register filesystem syscalls
    table.register(SyscallNumber::FileOpen, handlers::file_open);
    table.register(SyscallNumber::FileClose, handlers::file_close);
    table.register(SyscallNumber::FileRead, handlers::file_read);
    table.register(SyscallNumber::FileWrite, handlers::file_write);
    table.register(SyscallNumber::FileSeek, handlers::file_seek);
    table.register(SyscallNumber::FileStat, handlers::file_stat);
    table.register(SyscallNumber::FileTruncate, handlers::file_truncate);
    table.register(SyscallNumber::FileSync, handlers::file_sync);
    table.register(SyscallNumber::FileMkdir, handlers::file_mkdir);
    table.register(SyscallNumber::FileRmdir, handlers::file_rmdir);
    table.register(SyscallNumber::FileUnlink, handlers::file_unlink);
    table.register(SyscallNumber::FileRename, handlers::file_rename);
    table.register(SyscallNumber::FileReadDir, handlers::file_read_dir);
    table.register(SyscallNumber::FileChmod, handlers::file_chmod);
    table.register(SyscallNumber::FileChown, handlers::file_chown);
    table.register(SyscallNumber::FileMount, handlers::file_mount);
    table.register(SyscallNumber::FileUnmount, handlers::file_unmount);

    // Register IPC syscalls
    table.register(SyscallNumber::IpcChannelCreate, handlers::ipc_channel_create);
    table.register(SyscallNumber::IpcChannelDestroy, handlers::ipc_channel_destroy);
    table.register(SyscallNumber::IpcChannelSend, handlers::ipc_channel_send);
    table.register(SyscallNumber::IpcChannelReceive, handlers::ipc_channel_receive);
    table.register(SyscallNumber::IpcPortCreate, handlers::ipc_port_create);
    table.register(SyscallNumber::IpcPortDestroy, handlers::ipc_port_destroy);
    table.register(SyscallNumber::IpcPortSend, handlers::ipc_port_send);
    table.register(SyscallNumber::IpcPortReceive, handlers::ipc_port_receive);
    table.register(SyscallNumber::IpcPortProcess, handlers::ipc_port_process);

    // Register networking syscalls
    table.register(SyscallNumber::NetSocket, handlers::net_socket);
    table.register(SyscallNumber::NetBind, handlers::net_bind);
    table.register(SyscallNumber::NetConnect, handlers::net_connect);
    table.register(SyscallNumber::NetListen, handlers::net_listen);
    table.register(SyscallNumber::NetAccept, handlers::net_accept);
    table.register(SyscallNumber::NetSend, handlers::net_send);
    table.register(SyscallNumber::NetReceive, handlers::net_receive);
    table.register(SyscallNumber::NetSendTo, handlers::net_send_to);
    table.register(SyscallNumber::NetReceiveFrom, handlers::net_receive_from);
    table.register(SyscallNumber::NetClose, handlers::net_close);

    // Register security syscalls
    table.register(SyscallNumber::SecurityCapabilityQuery, handlers::security_capability_query);
    table.register(SyscallNumber::SecurityCapabilityRequest, handlers::security_capability_request);
    table.register(SyscallNumber::SecurityAuditEmit, handlers::security_audit_emit);
    table.register(SyscallNumber::SecurityGetContext, handlers::security_get_context);
    table.register(SyscallNumber::SecuritySetContext, handlers::security_set_context);

    // Register time syscalls
    table.register(SyscallNumber::TimeClockGet, handlers::time_clock_get);
    table.register(SyscallNumber::TimeTimerCreate, handlers::time_timer_create);
    table.register(SyscallNumber::TimeTimerSet, handlers::time_timer_set);
    table.register(SyscallNumber::TimeTimerDelete, handlers::time_timer_delete);
    table.register(SyscallNumber::TimeSleep, handlers::time_sleep);

    // Register process control syscalls
    table.register(SyscallNumber::Exec, handlers::exec);
    table.register(SyscallNumber::Fork, handlers::fork);
    table.register(SyscallNumber::Clone, handlers::clone);
    table.register(SyscallNumber::WaitPid, handlers::wait_pid);
    table.register(SyscallNumber::GetPpid, handlers::get_ppid);
    table.register(SyscallNumber::GetUid, handlers::get_uid);
    table.register(SyscallNumber::GetGid, handlers::get_gid);
    table.register(SyscallNumber::SetUid, handlers::set_uid);
    table.register(SyscallNumber::SetGid, handlers::set_gid);

    // Register device syscalls
    table.register(SyscallNumber::DeviceOpen, handlers::device_open);
    table.register(SyscallNumber::DeviceClose, handlers::device_close);
    table.register(SyscallNumber::DeviceRead, handlers::device_read);
    table.register(SyscallNumber::DeviceWrite, handlers::device_write);
    table.register(SyscallNumber::DeviceIoctl, handlers::device_ioctl);

    // Register system syscalls
    table.register(SyscallNumber::SystemInfo, handlers::system_info);
    table.register(SyscallNumber::SystemReboot, handlers::system_reboot);
    table.register(SyscallNumber::SystemShutdown, handlers::system_shutdown);
    table.register(SyscallNumber::SystemUptime, handlers::system_uptime);

    // Register debug syscalls
    table.register(SyscallNumber::DebugTrace, handlers::debug_trace);
    table.register(SyscallNumber::DebugBreak, handlers::debug_break);
    table.register(SyscallNumber::DebugPrint, handlers::debug_print);

    log::debug!("Syscall dispatch initialized with {} handlers", table.handlers.len());
}

/// Dispatch a system call
pub fn dispatch_syscall(ctx: &SyscallContext) -> SyscallResult {
    SYSCALL_TABLE.lock().dispatch(ctx)
}

/// Register a syscall handler
pub fn register_syscall(num: SyscallNumber, handler: SyscallHandler) {
    SYSCALL_TABLE.lock().register(num, handler);
}

/// Get the list of registered syscalls
pub fn registered_syscalls() -> Vec<&'static str> {
    SYSCALL_TABLE.lock().registered()
}

/// System call entry point (called from assembly interrupt handler)
#[no_mangle]
pub extern "C" fn syscall_entry(pid: usize, tid: usize, user_sp: usize, user_ip: usize) -> usize {
    // Get syscall arguments from registers
    // This is called from the interrupt handler
    // The arguments are passed in the appropriate registers

    // Create syscall context
    let args = [0, 0, 0, 0, 0, 0];
    let ctx = SyscallContext::new(pid, tid, user_sp, user_ip, args);

    // Dispatch the syscall
    let result = dispatch_syscall(&ctx);

    // Return the result
    result.ret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syscall_table() {
        let mut table = SyscallTable::new();

        // Register a test handler
        table.register(SyscallNumber::ProcessGetPid, handlers::process_get_pid);

        // Check that it was registered
        let ctx = SyscallContext::new(1, 2, 0, 0, [7, 0, 0, 0, 0, 0]);
        let result = table.dispatch(&ctx);
        assert!(result.is_success());
        assert_eq!(result.ret(), 1);
    }

    #[test]
    fn test_unknown_syscall() {
        let table = SyscallTable::new();
        let ctx = SyscallContext::new(1, 2, 0, 0, [999, 0, 0, 0, 0, 0]);

        let result = table.dispatch(&ctx);
        assert!(!result.is_success());
        assert_eq!(result.errno(), SyscallError::ENOSYS.as_i32());
    }
}