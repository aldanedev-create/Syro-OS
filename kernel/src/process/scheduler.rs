//! Process scheduler for the Syro OS kernel
//!
//! This module provides the scheduler implementation including:
//! - Round-robin scheduling
//! - Priority-based scheduling
//! - Process state management
//! - Context switching

use crate::process::{Pid, Tid, ProcessInfo, ProcessState, ProcessPriority};
use crate::process::task::Process;
use crate::process::thread::Thread;
use crate::process::context::Context;
use crate::arch;
use spin::Mutex;
use lazy_static::lazy_static;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// Scheduler implementation
pub struct Scheduler {
    /// All processes
    processes: Vec<Option<Process>>,
    /// Ready queue (round-robin)
    ready_queue: VecDeque<Pid>,
    /// Current process PID
    current_pid: Pid,
    /// Current thread TID
    current_tid: Tid,
    /// Scheduler tick counter
    ticks: u64,
    /// Number of context switches
    context_switches: u64,
}

impl Scheduler {
    /// Create a new scheduler
    pub const fn new() -> Self {
        Self {
            processes: Vec::new(),
            ready_queue: VecDeque::new(),
            current_pid: 0,
            current_tid: 0,
            ticks: 0,
            context_switches: 0,
        }
    }

    /// Initialize the scheduler
    pub fn init(&mut self) {
        // Create the idle process (PID 0)
        let idle_process = Process::new_idle(0);
        self.processes.push(Some(idle_process));

        // Create the init process (PID 1)
        let init_process = Process::new_user(1, "init");
        self.processes.push(Some(init_process));
        self.ready_queue.push_back(1);

        // Set current process to idle
        self.current_pid = 0;
        self.current_tid = 0;

        log::debug!("Scheduler initialized");
    }

    /// Add a process to the scheduler
    pub fn add_process(&mut self, process: Process) -> Pid {
        let pid = process.pid;

        // Ensure we have space
        if pid >= self.processes.len() {
            self.processes.resize(pid + 1, None);
        }

        self.processes[pid] = Some(process);
        self.ready_queue.push_back(pid);

        pid
    }

    /// Remove a process from the scheduler
    pub fn remove_process(&mut self, pid: Pid) -> Option<Process> {
        if pid >= self.processes.len() {
            return None;
        }

        // Remove from ready queue
        self.ready_queue.retain(|&p| p != pid);

        // Remove the process
        self.processes[pid].take()
    }

    /// Get a process by PID
    pub fn get_process(&self, pid: Pid) -> Option<&Process> {
        if pid < self.processes.len() {
            self.processes[pid].as_ref()
        } else {
            None
        }
    }

    /// Get a mutable process by PID
    pub fn get_process_mut(&mut self, pid: Pid) -> Option<&mut Process> {
        if pid < self.processes.len() {
            self.processes[pid].as_mut()
        } else {
            None
        }
    }

    /// Get the current process
    pub fn current_process(&self) -> Option<&Process> {
        self.get_process(self.current_pid)
    }

    /// Get the current thread
    pub fn current_thread(&self) -> Option<&Thread> {
        if let Some(process) = self.current_process() {
            process.get_thread(self.current_tid)
        } else {
            None
        }
    }

    /// Get the current PID
    pub fn current_pid(&self) -> Pid {
        self.current_pid
    }

    /// Get the current TID
    pub fn current_tid(&self) -> Tid {
        self.current_tid
    }

    /// Block the current process
    pub fn block_current(&mut self) {
        if let Some(process) = self.get_process_mut(self.current_pid) {
            process.state = ProcessState::Blocked;
        }
    }

    /// Unblock a process
    pub fn unblock_process(&mut self, pid: Pid) -> bool {
        if let Some(process) = self.get_process_mut(pid) {
            if process.state == ProcessState::Blocked {
                process.state = ProcessState::Ready;
                self.ready_queue.push_back(pid);
                return true;
            }
        }
        false
    }

    /// Sleep the current process for a duration
    pub fn sleep(&mut self, ticks: u64) {
        // TODO: Implement sleep with timer
        if let Some(process) = self.get_process_mut(self.current_pid) {
            process.state = ProcessState::Sleeping;
            // The process will be woken up by the timer interrupt
        }
    }

    /// Yield the current process
    pub fn yield_now(&mut self) {
        // Re-add the current process to the ready queue
        if self.current_pid != 0 {
            self.ready_queue.push_back(self.current_pid);
        }

        // Switch to the next process
        self.switch_next();
    }

    /// Tick the scheduler (called by timer interrupt)
    pub fn tick(&mut self) {
        self.ticks += 1;

        // Check for sleeping processes
        // TODO: Wake up sleeping processes

        // Switch to the next process
        self.switch_next();
    }

    /// Switch to the next process
    fn switch_next(&mut self) {
        // Get the next process from the ready queue
        let next_pid = loop {
            if let Some(pid) = self.ready_queue.pop_front() {
                // Check if the process is still valid and ready
                if pid < self.processes.len() {
                    if let Some(process) = &self.processes[pid] {
                        if process.state == ProcessState::Ready {
                            break pid;
                        }
                    }
                }
            } else {
                // No processes ready, use idle process (PID 0)
                break 0;
            }
        };

        // Don't switch to the same process
        if next_pid == self.current_pid {
            return;
        }

        // Perform context switch
        self.context_switches += 1;

        // Save the current context and restore the next
        let prev_pid = self.current_pid;

        // Switch the current process
        self.current_pid = next_pid;

        // TODO: Perform actual context switch
        // This will be implemented when context switching is integrated with threads
    }

    /// Get process information
    pub fn get_process_info(&self, pid: Pid) -> Option<ProcessInfo> {
        let process = self.get_process(pid)?;

        Some(ProcessInfo {
            pid: process.pid,
            parent_pid: process.parent_pid,
            name: process.name.clone(),
            state: process.state,
            priority: process.priority,
            address_space: process.address_space,
            thread_count: process.thread_count(),
            cpu_time: process.cpu_time,
            memory_used: process.memory_used,
            start_time: process.start_time,
        })
    }

    /// Get the process list
    pub fn process_list(&self) -> Vec<ProcessInfo> {
        let mut list = Vec::new();

        for process in self.processes.iter() {
            if let Some(p) = process {
                list.push(ProcessInfo {
                    pid: p.pid,
                    parent_pid: p.parent_pid,
                    name: p.name.clone(),
                    state: p.state,
                    priority: p.priority,
                    address_space: p.address_space,
                    thread_count: p.thread_count(),
                    cpu_time: p.cpu_time,
                    memory_used: p.memory_used,
                    start_time: p.start_time,
                });
            }
        }

        list
    }

    /// Get scheduler statistics
    pub fn stats(&self) -> SchedulerStats {
        SchedulerStats {
            total_processes: self.processes.iter().filter(|p| p.is_some()).count(),
            ready_processes: self.ready_queue.len(),
            current_pid: self.current_pid,
            current_tid: self.current_tid,
            ticks: self.ticks,
            context_switches: self.context_switches,
        }
    }
}

/// Scheduler statistics
#[derive(Debug, Clone, Copy)]
pub struct SchedulerStats {
    /// Total number of processes
    pub total_processes: usize,
    /// Number of ready processes
    pub ready_processes: usize,
    /// Current process PID
    pub current_pid: Pid,
    /// Current thread TID
    pub current_tid: Tid,
    /// Scheduler tick count
    pub ticks: u64,
    /// Number of context switches
    pub context_switches: u64,
}

/// Global scheduler instance
lazy_static! {
    static ref SCHEDULER: Mutex<Scheduler> = Mutex::new(Scheduler::new());
}

/// Initialize the scheduler
pub fn init() {
    SCHEDULER.lock().init();
}

/// Add a process to the scheduler
pub fn add_process(process: Process) -> Pid {
    SCHEDULER.lock().add_process(process)
}

/// Remove a process from the scheduler
pub fn remove_process(pid: Pid) -> Option<Process> {
    SCHEDULER.lock().remove_process(pid)
}

/// Get a process by PID
pub fn get_process(pid: Pid) -> Option<Process> {
    SCHEDULER
        .lock()
        .get_process(pid)
        .map(|p| p.clone())
}

/// Get the current process
pub fn current_process() -> Option<Process> {
    SCHEDULER
        .lock()
        .current_process()
        .map(|p| p.clone())
}

/// Get the current PID
pub fn current_pid() -> Pid {
    SCHEDULER.lock().current_pid()
}

/// Get the current TID
pub fn current_tid() -> Tid {
    SCHEDULER.lock().current_tid()
}

/// Block the current process
pub fn block_current_process() {
    SCHEDULER.lock().block_current();
}

/// Unblock a process
pub fn unblock_process(pid: Pid) -> bool {
    SCHEDULER.lock().unblock_process(pid)
}

/// Sleep the current process for a duration
pub fn sleep(ticks: u64) {
    SCHEDULER.lock().sleep(ticks);
}

/// Yield the current process
pub fn yield_now() {
    SCHEDULER.lock().yield_now();
}

/// Tick the scheduler (called by timer interrupt)
pub fn tick() {
    SCHEDULER.lock().tick();
}

/// Get process information
pub fn get_process_info(pid: Pid) -> Option<ProcessInfo> {
    SCHEDULER.lock().get_process_info(pid)
}

/// Get the process list
pub fn process_list() -> Vec<ProcessInfo> {
    SCHEDULER.lock().process_list()
}

/// Get scheduler statistics
pub fn scheduler_stats() -> SchedulerStats {
    SCHEDULER.lock().stats()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scheduler_new() {
        let scheduler = Scheduler::new();
        assert_eq!(scheduler.current_pid, 0);
        assert_eq!(scheduler.ticks, 0);
        assert_eq!(scheduler.context_switches, 0);
    }
}