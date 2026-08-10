//! Threading implementation for the Syro OS standard library

use crate::{StdResult, StdError};
use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};

use syro_syscall::user;

/// Thread ID type
pub type ThreadId = u32;

/// Thread priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThreadPriority {
    /// Idle priority
    Idle,
    /// Low priority
    Low,
    /// Normal priority
    Normal,
    /// High priority
    High,
    /// Realtime priority
    Realtime,
}

impl ThreadPriority {
    /// Convert to system priority value
    pub fn to_sys(&self) -> u32 {
        match self {
            Self::Idle => 0,
            Self::Low => 1,
            Self::Normal => 2,
            Self::High => 3,
            Self::Realtime => 4,
        }
    }
}

impl Default for ThreadPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// Thread state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadState {
    /// Thread is running
    Running,
    /// Thread is ready to run
    Ready,
    /// Thread is blocked
    Blocked,
    /// Thread is sleeping
    Sleeping,
    /// Thread has exited
    Exited,
}

/// Thread handle
#[derive(Debug, Clone)]
pub struct ThreadHandle {
    /// Thread ID
    pub id: ThreadId,
    /// Thread name
    pub name: String,
    /// Thread state
    pub state: ThreadState,
}

impl ThreadHandle {
    /// Get the thread ID
    pub fn id(&self) -> ThreadId {
        self.id
    }

    /// Get the thread name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the thread state
    pub fn state(&self) -> ThreadState {
        self.state
    }

    /// Check if the thread is alive
    pub fn is_alive(&self) -> bool {
        !matches!(self.state, ThreadState::Exited)
    }

    /// Join the thread
    pub fn join(self) -> StdResult<()> {
        // Wait for the thread to exit
        while self.is_alive() {
            user::thread_yield()
                .map_err(|e| StdError::from(e.as_i32()))?;
        }
        Ok(())
    }

    /// Yield the current thread
    pub fn yield_now() {
        let _ = user::thread_yield();
    }

    /// Sleep the current thread
    pub fn sleep(ms: u64) {
        let _ = user::thread_sleep(ms);
    }
}

/// Thread function type
pub type ThreadFn = Box<dyn FnOnce() + Send>;

/// Thread builder
#[derive(Debug)]
pub struct ThreadBuilder {
    /// Thread name
    name: String,
    /// Thread priority
    priority: ThreadPriority,
    /// Stack size
    stack_size: usize,
}

impl ThreadBuilder {
    /// Create a new thread builder
    pub fn new() -> Self {
        Self {
            name: String::from("thread"),
            priority: ThreadPriority::Normal,
            stack_size: 1024 * 1024, // 1 MB
        }
    }

    /// Set the thread name
    pub fn name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }

    /// Set the thread priority
    pub fn priority(mut self, priority: ThreadPriority) -> Self {
        self.priority = priority;
        self
    }

    /// Set the stack size
    pub fn stack_size(mut self, size: usize) -> Self {
        self.stack_size = size;
        self
    }

    /// Spawn a new thread
    pub fn spawn<F>(self, f: F) -> StdResult<ThreadHandle>
    where
        F: FnOnce() + Send + 'static,
    {
        let arg = Box::new(f) as ThreadFn;
        let arg_ptr = Box::into_raw(arg) as *mut usize as usize;

        // Spawn the thread using system call
        let entry = thread_entry as usize;
        let tid = user::thread_create(entry, arg_ptr)
            .map_err(|e| StdError::from(e.as_i32()))?;

        Ok(ThreadHandle {
            id: tid,
            name: self.name,
            state: ThreadState::Ready,
        })
    }
}

impl Default for ThreadBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread entry point
extern "C" fn thread_entry(arg: usize) {
    // Reconstruct the thread function
    let f = unsafe {
        Box::from_raw(arg as *mut ThreadFn)
    };

    // Call the thread function
    f();

    // Exit the thread
    user::thread_exit(0);
}

/// Global thread counter
static THREAD_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Current thread ID
pub fn current_thread_id() -> ThreadId {
    user::gettid().unwrap_or(0)
}

/// Get the current thread
pub fn current_thread() -> ThreadHandle {
    ThreadHandle {
        id: current_thread_id(),
        name: format!("thread-{}", current_thread_id()),
        state: ThreadState::Running,
    }
}

/// Spawn a new thread with default settings
pub fn spawn<F>(f: F) -> StdResult<ThreadHandle>
where
    F: FnOnce() + Send + 'static,
{
    ThreadBuilder::new().spawn(f)
}

/// Sleep the current thread
pub fn sleep(ms: u64) {
    ThreadHandle::sleep(ms);
}

/// Yield the current thread
pub fn yield_now() {
    ThreadHandle::yield_now();
}

/// Thread initialization
pub fn init() {
    log::debug!("Threading initialized");
}

/// Thread finalization
pub fn fini() {
    log::debug!("Threading finalized");
}

/// Thread local storage helper
pub struct ThreadLocal<T> {
    value: Option<T>,
}

impl<T> ThreadLocal<T> {
    /// Create a new thread-local storage
    pub const fn new() -> Self {
        Self { value: None }
    }

    /// Set the value
    pub fn set(&mut self, value: T) {
        self.value = Some(value);
    }

    /// Get the value
    pub fn get(&self) -> Option<&T> {
        self.value.as_ref()
    }

    /// Get the value mutably
    pub fn get_mut(&mut self) -> Option<&mut T> {
        self.value.as_mut()
    }

    /// Take the value
    pub fn take(&mut self) -> Option<T> {
        self.value.take()
    }
}

impl<T> Default for ThreadLocal<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread pool
pub struct ThreadPool {
    /// Threads in the pool
    threads: Vec<ThreadHandle>,
    /// Maximum number of threads
    max_threads: usize,
}

impl ThreadPool {
    /// Create a new thread pool
    pub fn new(max_threads: usize) -> Self {
        Self {
            threads: Vec::new(),
            max_threads,
        }
    }

    /// Execute a function in the thread pool
    pub fn execute<F>(&mut self, f: F) -> StdResult<()>
    where
        F: FnOnce() + Send + 'static,
    {
        if self.threads.len() >= self.max_threads {
            return Err(StdError::WouldBlock);
        }

        let handle = ThreadBuilder::new()
            .name(&format!("pool-{}", self.threads.len()))
            .spawn(f)?;

        self.threads.push(handle);
        Ok(())
    }

    /// Wait for all threads to complete
    pub fn join_all(self) {
        for handle in self.threads {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thread_builder() {
        let builder = ThreadBuilder::new()
            .name("test-thread")
            .priority(ThreadPriority::High)
            .stack_size(2 * 1024 * 1024);

        assert_eq!(builder.name, "test-thread");
        assert_eq!(builder.priority, ThreadPriority::High);
        assert_eq!(builder.stack_size, 2 * 1024 * 1024);
    }

    #[test]
    fn test_thread_local() {
        let mut local = ThreadLocal::<i32>::new();
        assert!(local.get().is_none());

        local.set(42);
        assert_eq!(local.get(), Some(&42));

        let value = local.take();
        assert_eq!(value, Some(42));
        assert!(local.get().is_none());
    }

    #[test]
    fn test_thread_pool() {
        let mut pool = ThreadPool::new(2);
        assert_eq!(pool.threads.len(), 0);

        let result = pool.execute(|| {
            // Do nothing
        });
        assert!(result.is_ok());
    }
}