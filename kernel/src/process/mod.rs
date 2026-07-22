//! Process and thread management for the Syro OS kernel
//!
//! This module provides comprehensive process management including:
//! - Process creation and termination
//! - Thread management
//! - Scheduling
//! - Context switching
//! - Process isolation and IPC

pub mod context;
pub mod handle;
pub mod scheduler;
pub mod task;
pub mod thread;

use crate::memory::address_space::AddressSpaceId;
use core::sync::atomic::{AtomicUsize, Ordering};
use spin::Mutex;
use lazy_static::lazy_static;

/// Process ID type
pub type Pid = usize;

/// Thread ID type
pub type Tid = usize;

/// Process state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    /// Process is being created
    Created,
    /// Process is ready to run
    Ready,
    /// Process is currently running
    Running,
    /// Process is blocked (waiting for I/O, etc.)
    Blocked,
    /// Process is sleeping
    Sleeping,
    /// Process has been terminated
    Terminated,
    /// Process is a zombie (waiting for parent to reap)
    Zombie,
}

impl ProcessState {
    /// Check if the process is alive
    pub fn is_alive(&self) -> bool {
        !matches!(self, Self::Terminated | Self::Zombie)
    }

    /// Check if the process is schedulable
    pub fn is_schedulable(&self) -> bool {
        matches!(self, Self::Ready | Self::Running)
    }
}

/// Process priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProcessPriority {
    /// Idle priority (background tasks)
    Idle = 0,
    /// Low priority
    Low = 1,
    /// Normal priority (default)
    Normal = 2,
    /// High priority
    High = 3,
    /// Real-time priority
    Realtime = 4,
}

impl Default for ProcessPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// Process information
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    /// Process ID
    pub pid: Pid,
    /// Parent process ID
    pub parent_pid: Option<Pid>,
    /// Process name
    pub name: alloc::string::String,
    /// Process state
    pub state: ProcessState,
    /// Process priority
    pub priority: ProcessPriority,
    /// Address space ID
    pub address_space: AddressSpaceId,
    /// Number of threads
    pub thread_count: usize,
    /// CPU time used (in ticks)
    pub cpu_time: u64,
    /// Memory usage (in bytes)
    pub memory_used: usize,
    /// Process start time (in ticks)
    pub start_time: u64,
}

impl ProcessInfo {
    /// Create a new process info
    pub fn new(pid: Pid, name: &str, address_space: AddressSpaceId) -> Self {
        Self {
            pid,
            parent_pid: None,
            name: name.into(),
            state: ProcessState::Created,
            priority: ProcessPriority::Normal,
            address_space,
            thread_count: 0,
            cpu_time: 0,
            memory_used: 0,
            start_time: crate::arch::rdtsc(),
        }
    }

    /// Check if the process is the init process
    pub fn is_init(&self) -> bool {
        self.pid == 1
    }

    /// Check if the process is a kernel process
    pub fn is_kernel(&self) -> bool {
        self.pid == 0
    }
}

/// Process creation flags
#[derive(Debug, Clone, Copy)]
pub struct ProcessFlags {
    /// Whether the process should be a kernel process
    pub kernel: bool,
    /// Whether the process should be isolated
    pub isolated: bool,
    /// Whether the process should be a daemon
    pub daemon: bool,
    /// Whether the process should be a system process
    pub system: bool,
}

impl Default for ProcessFlags {
    fn default() -> Self {
        Self {
            kernel: false,
            isolated: true,
            daemon: false,
            system: false,
        }
    }
}

/// Process error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessError {
    /// Invalid process ID
    InvalidPid,
    /// Invalid thread ID
    InvalidTid,
    /// Out of memory
    OutOfMemory,
    /// Process limit reached
    ProcessLimitReached,
    /// Thread limit reached
    ThreadLimitReached,
    /// Permission denied
    PermissionDenied,
    /// Invalid operation
    InvalidOperation,
    /// Process not found
    ProcessNotFound,
    /// Process already exists
    ProcessAlreadyExists,
    /// Invalid address space
    InvalidAddressSpace,
    /// Invalid priority
    InvalidPriority,
}

impl core::fmt::Display for ProcessError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidPid => write!(f, "Invalid process ID"),
            Self::InvalidTid => write!(f, "Invalid thread ID"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::ProcessLimitReached => write!(f, "Process limit reached"),
            Self::ThreadLimitReached => write!(f, "Thread limit reached"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::InvalidOperation => write!(f, "Invalid operation"),
            Self::ProcessNotFound => write!(f, "Process not found"),
            Self::ProcessAlreadyExists => write!(f, "Process already exists"),
            Self::InvalidAddressSpace => write!(f, "Invalid address space"),
            Self::InvalidPriority => write!(f, "Invalid priority"),
        }
    }
}

/// Process result type
pub type ProcessResult<T> = core::result::Result<T, ProcessError>;

/// Global process manager
pub struct ProcessManager {
    /// Next process ID
    next_pid: AtomicUsize,
    /// Next thread ID
    next_tid: AtomicUsize,
    /// Maximum number of processes
    max_processes: usize,
    /// Number of active processes
    active_processes: AtomicUsize,
}

impl ProcessManager {
    /// Create a new process manager
    pub const fn new() -> Self {
        Self {
            next_pid: AtomicUsize::new(1), // 0 is reserved for kernel
            next_tid: AtomicUsize::new(1),
            max_processes: 1024,
            active_processes: AtomicUsize::new(0),
        }
    }

    /// Allocate a new process ID
    pub fn allocate_pid(&self) -> Pid {
        self.next_pid.fetch_add(1, Ordering::SeqCst)
    }

    /// Allocate a new thread ID
    pub fn allocate_tid(&self) -> Tid {
        self.next_tid.fetch_add(1, Ordering::SeqCst)
    }

    /// Check if process limit is reached
    pub fn is_process_limit_reached(&self) -> bool {
        self.active_processes.load(Ordering::Acquire) >= self.max_processes
    }

    /// Increment active process count
    pub fn increment_process_count(&self) {
        self.active_processes.fetch_add(1, Ordering::SeqCst);
    }

    /// Decrement active process count
    pub fn decrement_process_count(&self) {
        self.active_processes.fetch_sub(1, Ordering::SeqCst);
    }

    /// Get the number of active processes
    pub fn active_processes(&self) -> usize {
        self.active_processes.load(Ordering::Acquire)
    }

    /// Get the maximum number of processes
    pub fn max_processes(&self) -> usize {
        self.max_processes
    }

    /// Set the maximum number of processes
    pub fn set_max_processes(&mut self, max: usize) {
        self.max_processes = max;
    }
}

/// Global process manager instance
lazy_static! {
    static ref PROCESS_MANAGER: ProcessManager = ProcessManager::new();
}

/// Initialize process management
pub fn init() {
    // Create the kernel process
    let kernel_pid = 0;
    let kernel_process = task::Process::new_kernel(kernel_pid);
    let pid = scheduler::add_process(kernel_process);

    // Create the init process (PID 1)
    let init_pid = PROCESS_MANAGER.allocate_pid();
    let init_process = task::Process::new_user(init_pid, "init");
    let init_pid = scheduler::add_process(init_process);

    // Set up the init process as the first user process
    // The init process will start user-space services

    log::debug!("Process management initialized: init PID = {}", init_pid);
}

/// Create a new process
pub fn create_process(name: &str, flags: ProcessFlags) -> ProcessResult<Pid> {
    // Check process limit
    if PROCESS_MANAGER.is_process_limit_reached() {
        return Err(ProcessError::ProcessLimitReached);
    }

    // Allocate PID
    let pid = PROCESS_MANAGER.allocate_pid();

    // Create address space for the process
    let address_space = crate::memory::address_space::create_address_space()
        .map_err(|_| ProcessError::OutOfMemory)?;

    // Create the process
    let process = if flags.kernel {
        task::Process::new_kernel(pid)
    } else {
        let mut p = task::Process::new_user(pid, name);
        p.address_space = address_space;
        p
    };

    // Add the process to the scheduler
    let added_pid = scheduler::add_process(process);

    // Increment process count
    PROCESS_MANAGER.increment_process_count();

    Ok(added_pid)
}

/// Terminate a process
pub fn terminate_process(pid: Pid) -> ProcessResult<()> {
    scheduler::remove_process(pid)
        .map_err(|_| ProcessError::ProcessNotFound)?;

    PROCESS_MANAGER.decrement_process_count();

    // Free the process's address space
    // TODO: Clean up address space

    Ok(())
}

/// Get process information
pub fn get_process_info(pid: Pid) -> Option<ProcessInfo> {
    scheduler::get_process_info(pid)
}

/// Get the current process ID
pub fn current_pid() -> Pid {
    scheduler::current_pid()
}

/// Get the current thread ID
pub fn current_tid() -> Tid {
    scheduler::current_tid()
}

/// Get the process list
pub fn process_list() -> Vec<ProcessInfo> {
    scheduler::process_list()
}

/// Block the current process
pub fn block_current_process() {
    scheduler::block_current_process();
}

/// Unblock a process
pub fn unblock_process(pid: Pid) -> ProcessResult<()> {
    scheduler::unblock_process(pid)
}

/// Sleep the current process for a duration
pub fn sleep(ticks: u64) {
    scheduler::sleep(ticks);
}

/// Yield the current process
pub fn yield_now() {
    scheduler::yield_now();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_state() {
        let state = ProcessState::Ready;
        assert!(state.is_alive());
        assert!(state.is_schedulable());

        let state = ProcessState::Terminated;
        assert!(!state.is_alive());
        assert!(!state.is_schedulable());
    }

    #[test]
    fn test_process_info() {
        let info = ProcessInfo::new(1, "test", 0);
        assert_eq!(info.pid, 1);
        assert_eq!(info.name, "test");
        assert_eq!(info.state, ProcessState::Created);
    }

    #[test]
    fn test_process_priority_ordering() {
        assert!(ProcessPriority::Idle < ProcessPriority::Normal);
        assert!(ProcessPriority::Normal < ProcessPriority::High);
        assert!(ProcessPriority::High < ProcessPriority::Realtime);
    }
}