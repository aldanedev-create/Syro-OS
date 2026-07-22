//! Input handling for Syro Helix

use crate::KeyEvent;
use alloc::vec::Vec;
use alloc::collections::VecDeque;
use core::sync::atomic::{AtomicBool, Ordering};

/// Input handler for Helix
pub struct HelixInput {
    /// Key queue
    key_queue: VecDeque<KeyEvent>,
    /// Initialized flag
    initialized: AtomicBool,
}

impl HelixInput {
    /// Create a new input handler
    pub fn new() -> Self {
        Self {
            key_queue: VecDeque::new(),
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the input handler
    pub fn init(&mut self) -> syro_sdk::SdkResult<()> {
        if self.initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        log::debug!("Initializing Helix input handler");
        self.initialized.store(true, Ordering::Release);

        Ok(())
    }

    /// Process input events
    pub fn process_events(&mut self) {
        // TODO: Read from keyboard driver
        // For now, simulate some input
        // In a real implementation, this would read from the kernel's input system
    }

    /// Get the next key event
    pub fn next_key(&mut self) -> Option<KeyEvent> {
        self.key_queue.pop_front()
    }

    /// Queue a key event (for testing)
    pub fn queue_key(&mut self, event: KeyEvent) {
        self.key_queue.push_back(event);
    }

    /// Check if there are pending keys
    pub fn has_pending(&self) -> bool {
        !self.key_queue.is_empty()
    }

    /// Get the number of pending keys
    pub fn pending_count(&self) -> usize {
        self.key_queue.len()
    }

    /// Clear all pending keys
    pub fn clear(&mut self) {
        self.key_queue.clear();
    }

    /// Check if initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }
}

impl Default for HelixInput {
    fn default() -> Self {
        Self::new()
    }
}