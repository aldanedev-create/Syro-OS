//! Application lifecycle management for Syro OS SDK
//!
//! This module provides lifecycle management for applications including:
//! - Lifecycle states
//! - State transitions
//! - Event handling
//! - State management

use crate::{SdkResult, SdkError};
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Lifecycle state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    /// Application is not created
    None,
    /// Application is being initialized
    Initializing,
    /// Application is ready to run
    Ready,
    /// Application is running
    Running,
    /// Application is paused (background)
    Paused,
    /// Application is shutting down
    ShuttingDown,
    /// Application is terminated
    Terminated,
}

impl LifecycleState {
    /// Get the state as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Initializing => "initializing",
            Self::Ready => "ready",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::ShuttingDown => "shutting_down",
            Self::Terminated => "terminated",
        }
    }

    /// Check if the application is active
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Ready | Self::Running)
    }

    /// Check if the application is alive
    pub fn is_alive(&self) -> bool {
        !matches!(self, Self::None | Self::Terminated)
    }

    /// Check if the state transition is valid
    pub fn can_transition(&self, next: &Self) -> bool {
        matches!((self, next),
            (Self::None, Self::Initializing) |
            (Self::Initializing, Self::Ready) |
            (Self::Ready, Self::Running) |
            (Self::Running, Self::Paused) |
            (Self::Paused, Self::Running) |
            (Self::Running, Self::ShuttingDown) |
            (Self::Paused, Self::ShuttingDown) |
            (Self::ShuttingDown, Self::Terminated)
        )
    }
}

/// Lifecycle event
#[derive(Debug, Clone)]
pub enum LifecycleEvent {
    /// Application is about to start
    WillStart,
    /// Application started
    DidStart,
    /// Application is about to run
    WillRun,
    /// Application is running
    DidRun,
    /// Application is about to pause
    WillPause,
    /// Application is paused
    DidPause,
    /// Application is about to resume
    WillResume,
    /// Application is resumed
    DidResume,
    /// Application is about to shutdown
    WillShutdown,
    /// Application is shutdown
    DidShutdown,
    /// Application is about to terminate
    WillTerminate,
    /// Application is terminated
    DidTerminate,
    /// State changed
    StateChanged {
        from: LifecycleState,
        to: LifecycleState,
    },
}

/// Lifecycle listener trait
pub trait LifecycleListener: Send + Sync {
    /// Handle a lifecycle event
    fn on_lifecycle_event(&self, event: &LifecycleEvent);
}

/// Lifecycle manager
pub struct Lifecycle {
    /// Current state
    state: core::sync::atomic::AtomicU8,
    /// Listeners
    listeners: spin::Mutex<Vec<Box<dyn LifecycleListener>>>,
    /// Start time
    start_time: AtomicU64,
    /// Running flag
    running: AtomicBool,
}

impl Lifecycle {
    /// Create a new lifecycle manager
    pub const fn new() -> Self {
        Self {
            state: core::sync::atomic::AtomicU8::new(LifecycleState::None as u8),
            listeners: spin::Mutex::new(Vec::new()),
            start_time: AtomicU64::new(0),
            running: AtomicBool::new(false),
        }
    }

    /// Get the current state
    pub fn state(&self) -> LifecycleState {
        let val = self.state.load(Ordering::Acquire);
        match val {
            0 => LifecycleState::None,
            1 => LifecycleState::Initializing,
            2 => LifecycleState::Ready,
            3 => LifecycleState::Running,
            4 => LifecycleState::Paused,
            5 => LifecycleState::ShuttingDown,
            6 => LifecycleState::Terminated,
            _ => LifecycleState::None,
        }
    }

    /// Set the current state
    fn set_state(&self, state: LifecycleState) {
        let old = self.state();
        self.state.store(state as u8, Ordering::Release);
        self.emit_event(LifecycleEvent::StateChanged {
            from: old,
            to: state,
        });
    }

    /// Transition to a new state
    pub fn transition(&self, next: LifecycleState) -> SdkResult<()> {
        let current = self.state();
        
        if !current.can_transition(&next) {
            return Err(SdkError::InvalidState);
        }

        // Emit appropriate events
        match (current, &next) {
            (LifecycleState::None, LifecycleState::Initializing) => {
                self.emit_event(LifecycleEvent::WillStart);
                self.set_state(next);
                self.emit_event(LifecycleEvent::DidStart);
                self.start_time.store(
                    crate::syscall::user::clock_get(0).unwrap_or(0),
                    Ordering::Release,
                );
            }
            (LifecycleState::Initializing, LifecycleState::Ready) => {
                self.set_state(next);
            }
            (LifecycleState::Ready, LifecycleState::Running) => {
                self.emit_event(LifecycleEvent::WillRun);
                self.set_state(next);
                self.emit_event(LifecycleEvent::DidRun);
                self.running.store(true, Ordering::Release);
            }
            (LifecycleState::Running, LifecycleState::Paused) => {
                self.emit_event(LifecycleEvent::WillPause);
                self.set_state(next);
                self.emit_event(LifecycleEvent::DidPause);
                self.running.store(false, Ordering::Release);
            }
            (LifecycleState::Paused, LifecycleState::Running) => {
                self.emit_event(LifecycleEvent::WillResume);
                self.set_state(next);
                self.emit_event(LifecycleEvent::DidResume);
                self.running.store(true, Ordering::Release);
            }
            (LifecycleState::Running | LifecycleState::Paused, LifecycleState::ShuttingDown) => {
                self.emit_event(LifecycleEvent::WillShutdown);
                self.set_state(next);
                self.running.store(false, Ordering::Release);
            }
            (LifecycleState::ShuttingDown, LifecycleState::Terminated) => {
                self.emit_event(LifecycleEvent::WillTerminate);
                self.set_state(next);
                self.emit_event(LifecycleEvent::DidTerminate);
                self.running.store(false, Ordering::Release);
            }
            _ => {
                self.set_state(next);
            }
        }

        Ok(())
    }

    /// Add a lifecycle listener
    pub fn add_listener(&self, listener: Box<dyn LifecycleListener>) {
        let mut listeners = self.listeners.lock();
        listeners.push(listener);
    }

    /// Emit a lifecycle event
    fn emit_event(&self, event: LifecycleEvent) {
        let listeners = self.listeners.lock();
        for listener in listeners.iter() {
            listener.on_lifecycle_event(&event);
        }
    }

    /// Get the start time (in nanoseconds)
    pub fn start_time(&self) -> u64 {
        self.start_time.load(Ordering::Acquire)
    }

    /// Get the uptime (in nanoseconds)
    pub fn uptime(&self) -> u64 {
        let now = crate::syscall::user::clock_get(0).unwrap_or(0);
        let start = self.start_time();
        if start == 0 {
            0
        } else {
            now.saturating_sub(start)
        }
    }

    /// Check if the application is running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    /// Check if the application is alive
    pub fn is_alive(&self) -> bool {
        self.state().is_alive()
    }

    /// Check if the application is active
    pub fn is_active(&self) -> bool {
        self.state().is_active()
    }

    /// Initialize the lifecycle
    pub fn init(&self) -> SdkResult<()> {
        self.transition(LifecycleState::Initializing)?;
        self.transition(LifecycleState::Ready)
    }

    /// Start the application
    pub fn start(&self) -> SdkResult<()> {
        self.transition(LifecycleState::Running)
    }

    /// Pause the application
    pub fn pause(&self) -> SdkResult<()> {
        self.transition(LifecycleState::Paused)
    }

    /// Resume the application
    pub fn resume(&self) -> SdkResult<()> {
        self.transition(LifecycleState::Running)
    }

    /// Shutdown the application
    pub fn shutdown(&self) -> SdkResult<()> {
        self.transition(LifecycleState::ShuttingDown)?;
        self.transition(LifecycleState::Terminated)
    }

    /// Reset the lifecycle
    pub fn reset(&self) {
        self.state.store(LifecycleState::None as u8, Ordering::Release);
        self.start_time.store(0, Ordering::Release);
        self.running.store(false, Ordering::Release);
    }
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self::new()
    }
}

/// Lifecycle guard for automatic state management
pub struct LifecycleGuard<'a> {
    /// Lifecycle manager
    lifecycle: &'a Lifecycle,
    /// Target state on drop
    target: LifecycleState,
}

impl<'a> LifecycleGuard<'a> {
    /// Create a new lifecycle guard
    pub fn new(lifecycle: &'a Lifecycle, target: LifecycleState) -> Self {
        Self {
            lifecycle,
            target,
        }
    }
}

impl<'a> Drop for LifecycleGuard<'a> {
    fn drop(&mut self) {
        let _ = self.lifecycle.transition(self.target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestListener {
        events: spin::Mutex<Vec<LifecycleEvent>>,
    }

    impl TestListener {
        fn new() -> Self {
            Self {
                events: spin::Mutex::new(Vec::new()),
            }
        }

        fn events(&self) -> Vec<LifecycleEvent> {
            self.events.lock().clone()
        }
    }

    impl LifecycleListener for TestListener {
        fn on_lifecycle_event(&self, event: &LifecycleEvent) {
            self.events.lock().push(event.clone());
        }
    }

    #[test]
    fn test_lifecycle() {
        let lifecycle = Lifecycle::new();
        let listener = Box::new(TestListener::new());
        lifecycle.add_listener(listener);

        assert_eq!(lifecycle.state(), LifecycleState::None);

        // Initialize
        let result = lifecycle.init();
        assert!(result.is_ok());
        assert_eq!(lifecycle.state(), LifecycleState::Ready);

        // Start
        let result = lifecycle.start();
        assert!(result.is_ok());
        assert_eq!(lifecycle.state(), LifecycleState::Running);
        assert!(lifecycle.is_running());

        // Pause
        let result = lifecycle.pause();
        assert!(result.is_ok());
        assert_eq!(lifecycle.state(), LifecycleState::Paused);
        assert!(!lifecycle.is_running());

        // Resume
        let result = lifecycle.resume();
        assert!(result.is_ok());
        assert_eq!(lifecycle.state(), LifecycleState::Running);
        assert!(lifecycle.is_running());

        // Shutdown
        let result = lifecycle.shutdown();
        assert!(result.is_ok());
        assert_eq!(lifecycle.state(), LifecycleState::Terminated);
        assert!(!lifecycle.is_running());
    }

    #[test]
    fn test_lifecycle_guard() {
        let lifecycle = Lifecycle::new();
        lifecycle.init().unwrap();

        {
            let _guard = LifecycleGuard::new(&lifecycle, LifecycleState::Paused);
            lifecycle.start().unwrap();
            assert_eq!(lifecycle.state(), LifecycleState::Running);
        }

        // Guard should have paused the lifecycle
        assert_eq!(lifecycle.state(), LifecycleState::Paused);
    }

    #[test]
    fn test_invalid_transition() {
        let lifecycle = Lifecycle::new();

        // Cannot transition from None to Running
        let result = lifecycle.transition(LifecycleState::Running);
        assert!(result.is_err());

        // Must go through proper states
        lifecycle.init().unwrap();
        assert_eq!(lifecycle.state(), LifecycleState::Ready);

        lifecycle.start().unwrap();
        assert_eq!(lifecycle.state(), LifecycleState::Running);
    }
}