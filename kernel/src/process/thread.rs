//! Thread management for the Syro OS kernel
//!
//! This module provides thread structures and management including:
//! - Thread creation and termination
//! - Thread state management
//! - Context switching
//! - Thread-local storage

use crate::process::{Tid, ProcessState, ProcessPriority};
use crate::process::context::Context;
use alloc::string::String;

/// Thread structure
#[derive(Debug, Clone)]
pub struct Thread {
    /// Thread ID
    pub tid: Tid,
    /// Process ID
    pub pid: Tid,
    /// Thread name
    pub name: String,
    /// Thread state
    pub state: ProcessState,
    /// Thread priority
    pub priority: ProcessPriority,
    /// CPU context
    pub context: Context,
    /// Stack pointer
    pub stack: usize,
    /// Stack size
    pub stack_size: usize,
    /// CPU time used (in ticks)
    pub cpu_time: u64,
    /// Start time (in ticks)
    pub start_time: u64,
    /// Exit code (if terminated)
    pub exit_code: i32,
}

impl Thread {
    /// Create a new thread
    pub fn new(tid: Tid, pid: Tid, name: &str) -> Self {
        Self {
            tid,
            pid,
            name: name.into(),
            state: ProcessState::Created,
            priority: ProcessPriority::Normal,
            context: Context::new(),
            stack: 0,
            stack_size: 0,
            cpu_time: 0,
            start_time: crate::arch::rdtsc(),
            exit_code: 0,
        }
    }

    /// Create a new kernel thread
    pub fn new_kernel(tid: Tid, pid: Tid, name: &str) -> Self {
        Self {
            tid,
            pid,
            name: name.into(),
            state: ProcessState::Created,
            priority: ProcessPriority::High,
            context: Context::new(),
            stack: 0,
            stack_size: 0,
            cpu_time: 0,
            start_time: crate::arch::rdtsc(),
            exit_code: 0,
        }
    }

    /// Create a new user thread with entry point
    pub fn new_user(tid: Tid, pid: Tid, name: &str, entry: usize, stack: usize) -> Self {
        let mut thread = Self::new(tid, pid, name);
        thread.context = Context::new_user_thread(entry, stack, 0);
        thread.stack = stack;
        thread.stack_size = 4096; // Default stack size
        thread
    }

    /// Initialize the thread context
    pub fn init_context(&mut self, entry: usize, stack: usize, arg: usize) {
        self.context = Context::new_thread(entry, stack, arg);
        self.stack = stack;
    }

    /// Initialize the thread as a user thread
    pub fn init_user_context(&mut self, entry: usize, stack: usize, arg: usize) {
        self.context = Context::new_user_thread(entry, stack, arg);
        self.stack = stack;
    }

    /// Set the thread state
    pub fn set_state(&mut self, state: ProcessState) {
        self.state = state;
    }

    /// Set the thread priority
    pub fn set_priority(&mut self, priority: ProcessPriority) {
        self.priority = priority;
    }

    /// Check if the thread is alive
    pub fn is_alive(&self) -> bool {
        self.state.is_alive()
    }

    /// Check if the thread is schedulable
    pub fn is_schedulable(&self) -> bool {
        self.state.is_schedulable()
    }

    /// Check if the thread is the main thread
    pub fn is_main(&self) -> bool {
        self.tid == 1
    }

    /// Terminate the thread
    pub fn terminate(&mut self, exit_code: i32) {
        self.state = ProcessState::Terminated;
        self.exit_code = exit_code;
    }

    /// Get the thread's stack pointer
    pub fn stack_pointer(&self) -> usize {
        self.context.stack_pointer()
    }

    /// Get the thread's instruction pointer
    pub fn instruction_pointer(&self) -> usize {
        self.context.instruction_pointer()
    }

    /// Get the thread's frame pointer
    pub fn frame_pointer(&self) -> usize {
        self.context.frame_pointer()
    }

    /// Set the thread's stack pointer
    pub fn set_stack_pointer(&mut self, sp: usize) {
        self.context.set_stack_pointer(sp);
    }

    /// Set the thread's instruction pointer
    pub fn set_instruction_pointer(&mut self, ip: usize) {
        self.context.set_instruction_pointer(ip);
    }
}

impl Default for Thread {
    fn default() -> Self {
        Self::new(0, 0, "default")
    }
}

/// Thread-local storage for a thread
#[derive(Debug, Clone)]
pub struct ThreadLocalStorage {
    /// Thread ID
    pub tid: Tid,
    /// Process ID
    pub pid: Tid,
    /// Storage data
    pub data: [u64; 64],
}

impl ThreadLocalStorage {
    /// Create a new thread-local storage
    pub const fn new(tid: Tid, pid: Tid) -> Self {
        Self {
            tid,
            pid,
            data: [0; 64],
        }
    }

    /// Get a value from storage
    pub fn get(&self, index: usize) -> Option<u64> {
        if index < self.data.len() {
            Some(self.data[index])
        } else {
            None
        }
    }

    /// Set a value in storage
    pub fn set(&mut self, index: usize, value: u64) -> bool {
        if index < self.data.len() {
            self.data[index] = value;
            true
        } else {
            false
        }
    }

    /// Get a pointer to the storage
    pub fn as_ptr(&self) -> *const u64 {
        self.data.as_ptr()
    }

    /// Get a mutable pointer to the storage
    pub fn as_mut_ptr(&mut self) -> *mut u64 {
        self.data.as_mut_ptr()
    }
}

/// Thread pool for managing worker threads
#[derive(Debug, Clone)]
pub struct ThreadPool {
    /// Threads in the pool
    pub threads: Vec<Thread>,
    /// Maximum number of threads
    pub max_threads: usize,
    /// Current number of threads
    pub current_threads: usize,
}

impl ThreadPool {
    /// Create a new thread pool
    pub const fn new(max_threads: usize) -> Self {
        Self {
            threads: Vec::new(),
            max_threads,
            current_threads: 0,
        }
    }

    /// Add a thread to the pool
    pub fn add_thread(&mut self, thread: Thread) -> bool {
        if self.current_threads >= self.max_threads {
            return false;
        }

        self.threads.push(thread);
        self.current_threads += 1;
        true
    }

    /// Remove a thread from the pool
    pub fn remove_thread(&mut self, tid: Tid) -> Option<Thread> {
        let index = self.threads.iter().position(|t| t.tid == tid)?;
        self.current_threads -= 1;
        Some(self.threads.remove(index))
    }

    /// Get a thread by TID
    pub fn get_thread(&self, tid: Tid) -> Option<&Thread> {
        self.threads.iter().find(|t| t.tid == tid)
    }

    /// Get a mutable thread by TID
    pub fn get_thread_mut(&mut self, tid: Tid) -> Option<&mut Thread> {
        self.threads.iter_mut().find(|t| t.tid == tid)
    }

    /// Get the number of threads
    pub fn len(&self) -> usize {
        self.threads.len()
    }

    /// Check if the pool is empty
    pub fn is_empty(&self) -> bool {
        self.threads.is_empty()
    }

    /// Check if the pool is full
    pub fn is_full(&self) -> bool {
        self.current_threads >= self.max_threads
    }

    /// Get the maximum number of threads
    pub fn max_threads(&self) -> usize {
        self.max_threads
    }

    /// Set the maximum number of threads
    pub fn set_max_threads(&mut self, max: usize) {
        self.max_threads = max;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thread_new() {
        let thread = Thread::new(1, 0, "test");
        assert_eq!(thread.tid, 1);
        assert_eq!(thread.pid, 0);
        assert_eq!(thread.name, "test");
        assert_eq!(thread.state, ProcessState::Created);
    }

    #[test]
    fn test_thread_terminate() {
        let mut thread = Thread::new(1, 0, "test");
        thread.terminate(0);
        assert_eq!(thread.state, ProcessState::Terminated);
        assert_eq!(thread.exit_code, 0);
    }

    #[test]
    fn test_thread_pool() {
        let mut pool = ThreadPool::new(3);
        assert_eq!(pool.max_threads, 3);
        assert_eq!(pool.current_threads, 0);

        let thread1 = Thread::new(1, 0, "thread1");
        let thread2 = Thread::new(2, 0, "thread2");

        assert!(pool.add_thread(thread1));
        assert!(pool.add_thread(thread2));
        assert!(!pool.is_full());

        assert_eq!(pool.len(), 2);
        assert!(pool.get_thread(1).is_some());
        assert!(pool.get_thread(2).is_some());

        pool.remove_thread(1);
        assert_eq!(pool.len(), 1);
        assert!(pool.get_thread(1).is_none());
    }
}