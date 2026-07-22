//! Process and thread task management
//!
//! This module provides the core process and thread structures
//! for the Syro OS kernel.

use crate::process::{Pid, Tid, ProcessState, ProcessPriority, ProcessInfo};
use crate::process::thread::Thread;
use crate::memory::address_space::AddressSpaceId;
use crate::process::handle::HandleTable;
use alloc::collections::BTreeMap;
use alloc::string::String;

/// Process structure
#[derive(Debug, Clone)]
pub struct Process {
    /// Process ID
    pub pid: Pid,
    /// Parent process ID
    pub parent_pid: Option<Pid>,
    /// Process name
    pub name: String,
    /// Process state
    pub state: ProcessState,
    /// Process priority
    pub priority: ProcessPriority,
    /// Address space ID
    pub address_space: AddressSpaceId,
    /// Threads in this process
    pub threads: BTreeMap<Tid, Thread>,
    /// Handle table
    pub handles: HandleTable,
    /// CPU time used (in ticks)
    pub cpu_time: u64,
    /// Memory used (in bytes)
    pub memory_used: usize,
    /// Start time (in ticks)
    pub start_time: u64,
}

impl Process {
    /// Create a new kernel process
    pub fn new_kernel(pid: Pid) -> Self {
        Self {
            pid,
            parent_pid: None,
            name: format!("kernel_{}", pid),
            state: ProcessState::Created,
            priority: ProcessPriority::High,
            address_space: 0, // Kernel address space
            threads: BTreeMap::new(),
            handles: HandleTable::new(),
            cpu_time: 0,
            memory_used: 0,
            start_time: crate::arch::rdtsc(),
        }
    }

    /// Create a new user process
    pub fn new_user(pid: Pid, name: &str) -> Self {
        Self {
            pid,
            parent_pid: None,
            name: name.into(),
            state: ProcessState::Created,
            priority: ProcessPriority::Normal,
            address_space: 1, // User address space
            threads: BTreeMap::new(),
            handles: HandleTable::new(),
            cpu_time: 0,
            memory_used: 0,
            start_time: crate::arch::rdtsc(),
        }
    }

    /// Create a new idle process
    pub fn new_idle(pid: Pid) -> Self {
        Self {
            pid,
            parent_pid: None,
            name: "idle".into(),
            state: ProcessState::Ready,
            priority: ProcessPriority::Idle,
            address_space: 0, // Kernel address space
            threads: BTreeMap::new(),
            handles: HandleTable::new(),
            cpu_time: 0,
            memory_used: 0,
            start_time: crate::arch::rdtsc(),
        }
    }

    /// Add a thread to the process
    pub fn add_thread(&mut self, thread: Thread) -> Tid {
        let tid = thread.tid;
        self.threads.insert(tid, thread);
        tid
    }

    /// Remove a thread from the process
    pub fn remove_thread(&mut self, tid: Tid) -> Option<Thread> {
        self.threads.remove(&tid)
    }

    /// Get a thread by TID
    pub fn get_thread(&self, tid: Tid) -> Option<&Thread> {
        self.threads.get(&tid)
    }

    /// Get a mutable thread by TID
    pub fn get_thread_mut(&mut self, tid: Tid) -> Option<&mut Thread> {
        self.threads.get_mut(&tid)
    }

    /// Get the number of threads
    pub fn thread_count(&self) -> usize {
        self.threads.len()
    }

    /// Get the main thread
    pub fn main_thread(&self) -> Option<&Thread> {
        self.threads.values().next()
    }

    /// Get process information
    pub fn info(&self) -> ProcessInfo {
        ProcessInfo {
            pid: self.pid,
            parent_pid: self.parent_pid,
            name: self.name.clone(),
            state: self.state,
            priority: self.priority,
            address_space: self.address_space,
            thread_count: self.thread_count(),
            cpu_time: self.cpu_time,
            memory_used: self.memory_used,
            start_time: self.start_time,
        }
    }

    /// Check if the process is alive
    pub fn is_alive(&self) -> bool {
        self.state.is_alive()
    }

    /// Check if the process is schedulable
    pub fn is_schedulable(&self) -> bool {
        self.state.is_schedulable()
    }

    /// Check if the process is the kernel process
    pub fn is_kernel(&self) -> bool {
        self.pid == 0
    }

    /// Check if the process is the init process
    pub fn is_init(&self) -> bool {
        self.pid == 1
    }

    /// Check if the process is idle
    pub fn is_idle(&self) -> bool {
        self.pid == 0 && self.name == "idle"
    }
}

impl Default for Process {
    fn default() -> Self {
        Self::new_user(0, "default")
    }
}

/// Task context for process execution
#[derive(Debug, Clone, Copy)]
pub struct TaskContext {
    /// Process ID
    pub pid: Pid,
    /// Thread ID
    pub tid: Tid,
    /// CPU state
    pub cpu_state: u64,
    /// Memory state
    pub memory_state: usize,
}

impl TaskContext {
    /// Create a new task context
    pub const fn new(pid: Pid, tid: Tid) -> Self {
        Self {
            pid,
            tid,
            cpu_state: 0,
            memory_state: 0,
        }
    }

    /// Get the CPU state
    pub fn cpu_state(&self) -> u64 {
        self.cpu_state
    }

    /// Set the CPU state
    pub fn set_cpu_state(&mut self, state: u64) {
        self.cpu_state = state;
    }

    /// Get the memory state
    pub fn memory_state(&self) -> usize {
        self.memory_state
    }

    /// Set the memory state
    pub fn set_memory_state(&mut self, state: usize) {
        self.memory_state = state;
    }
}

/// Task queue for scheduling
#[derive(Debug, Clone)]
pub struct TaskQueue {
    /// Tasks in the queue
    pub tasks: Vec<TaskContext>,
    /// Current position
    pub position: usize,
}

impl TaskQueue {
    /// Create a new task queue
    pub const fn new() -> Self {
        Self {
            tasks: Vec::new(),
            position: 0,
        }
    }

    /// Add a task to the queue
    pub fn add_task(&mut self, task: TaskContext) {
        self.tasks.push(task);
    }

    /// Remove a task from the queue
    pub fn remove_task(&mut self, pid: Pid, tid: Tid) -> Option<TaskContext> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.pid == pid && t.tid == tid)?;
        Some(self.tasks.remove(index))
    }

    /// Get the next task
    pub fn next_task(&mut self) -> Option<&TaskContext> {
        if self.tasks.is_empty() {
            return None;
        }

        let task = &self.tasks[self.position];
        self.position = (self.position + 1) % self.tasks.len();
        Some(task)
    }

    /// Get the current task
    pub fn current_task(&self) -> Option<&TaskContext> {
        if self.tasks.is_empty() {
            None
        } else {
            Some(&self.tasks[self.position])
        }
    }

    /// Get the number of tasks
    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    /// Check if the queue is empty
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    /// Clear the queue
    pub fn clear(&mut self) {
        self.tasks.clear();
        self.position = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_new() {
        let process = Process::new_user(1, "test");
        assert_eq!(process.pid, 1);
        assert_eq!(process.name, "test");
        assert_eq!(process.state, ProcessState::Created);
        assert_eq!(process.thread_count(), 0);
    }

    #[test]
    fn test_process_add_thread() {
        let mut process = Process::new_user(1, "test");
        // Thread creation will be tested in the thread module
        // This is just a placeholder
        assert_eq!(process.thread_count(), 0);
    }

    #[test]
    fn test_process_info() {
        let process = Process::new_user(1, "test");
        let info = process.info();
        assert_eq!(info.pid, 1);
        assert_eq!(info.name, "test");
        assert_eq!(info.state, ProcessState::Created);
    }
}