//! Syro OS Notification SDK
//!
//! This crate provides notification functionality for Syro OS applications including:
//! - Sending system notifications
//! - Notification actions
//! - Notification priorities
//! - Notification persistence
//! - Notification history

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

// Re-export SDK types
pub use syro_sdk::{SdkResult, SdkError};

/// Notification version
pub const NOTIFY_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Notification initialization state
static NOTIFY_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the notification SDK
pub fn init() -> Result<(), NotifyError> {
    if NOTIFY_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize notification system
    // TODO: Initialize notification service

    NOTIFY_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Notification SDK initialized");
    Ok(())
}

/// Shutdown the notification SDK
pub fn shutdown() {
    if !NOTIFY_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    NOTIFY_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Notification SDK shutdown");
}

/// Check if the notification SDK is initialized
pub fn is_initialized() -> bool {
    NOTIFY_INITIALIZED.load(Ordering::Acquire)
}

/// Notification error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Invalid notification
    InvalidNotification,
    /// Notification not found
    NotFound,
    /// Permission denied
    PermissionDenied,
    /// Out of memory
    OutOfMemory,
    /// Invalid argument
    InvalidArgument,
    /// Not implemented
    NotImplemented,
    /// Service error
    ServiceError,
}

impl core::fmt::Display for NotifyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Notification SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "Notification SDK already initialized"),
            Self::InvalidNotification => write!(f, "Invalid notification"),
            Self::NotFound => write!(f, "Notification not found"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::ServiceError => write!(f, "Notification service error"),
        }
    }
}

/// Notification result type
pub type NotifyResult<T> = core::result::Result<T, NotifyError>;

/// Convert NotifyError to SdkError
impl From<NotifyError> for syro_sdk::SdkError {
    fn from(err: NotifyError) -> Self {
        match err {
            NotifyError::NotInitialized => syro_sdk::SdkError::NotInitialized,
            NotifyError::AlreadyInitialized => syro_sdk::SdkError::AlreadyInitialized,
            NotifyError::InvalidNotification => syro_sdk::SdkError::InvalidArgument,
            NotifyError::NotFound => syro_sdk::SdkError::ServiceNotFound,
            NotifyError::PermissionDenied => syro_sdk::SdkError::PermissionDenied,
            NotifyError::OutOfMemory => syro_sdk::SdkError::OutOfMemory,
            NotifyError::InvalidArgument => syro_sdk::SdkError::InvalidArgument,
            NotifyError::NotImplemented => syro_sdk::SdkError::NotImplemented,
            NotifyError::ServiceError => syro_sdk::SdkError::InvalidState,
        }
    }
}

/// Notification priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotificationPriority {
    /// Low priority
    Low = 0,
    /// Normal priority
    Normal = 1,
    /// High priority
    High = 2,
    /// Critical priority
    Critical = 3,
}

impl NotificationPriority {
    /// Get the priority name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }

    /// Get the priority value
    pub fn value(&self) -> u8 {
        *self as u8
    }
}

impl Default for NotificationPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// Notification action
#[derive(Debug, Clone)]
pub struct NotificationAction {
    /// Action ID
    pub id: String,
    /// Action label
    pub label: String,
    /// Action type
    pub action_type: ActionType,
    /// Action payload
    pub payload: Vec<u8>,
}

/// Action type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionType {
    /// Default action (click)
    Default,
    /// Open URL
    OpenUrl,
    /// Open app
    OpenApp,
    /// Execute command
    Execute,
    /// Dismiss
    Dismiss,
    /// Custom
    Custom,
}

/// Notification
#[derive(Debug, Clone)]
pub struct Notification {
    /// Notification ID
    pub id: u64,
    /// Application ID
    pub app_id: String,
    /// Title
    pub title: String,
    /// Message
    pub message: String,
    /// Icon name
    pub icon: String,
    /// Priority
    pub priority: NotificationPriority,
    /// Timestamp
    pub timestamp: u64,
    /// Persistent flag
    pub persistent: bool,
    /// Actions
    pub actions: Vec<NotificationAction>,
    /// Data
    pub data: Vec<u8>,
}

impl Notification {
    /// Create a new notification
    pub fn new(app_id: &str, title: &str, message: &str) -> Self {
        Self {
            id: 0,
            app_id: app_id.to_string(),
            title: title.to_string(),
            message: message.to_string(),
            icon: String::new(),
            priority: NotificationPriority::Normal,
            timestamp: 0,
            persistent: false,
            actions: Vec::new(),
            data: Vec::new(),
        }
    }

    /// Set the icon
    pub fn icon(mut self, icon: &str) -> Self {
        self.icon = icon.to_string();
        self
    }

    /// Set the priority
    pub fn priority(mut self, priority: NotificationPriority) -> Self {
        self.priority = priority;
        self
    }

    /// Set persistent flag
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    /// Add an action
    pub fn action(mut self, id: &str, label: &str, action_type: ActionType) -> Self {
        self.actions.push(NotificationAction {
            id: id.to_string(),
            label: label.to_string(),
            action_type,
            payload: Vec::new(),
        });
        self
    }

    /// Add an action with payload
    pub fn action_with_payload(mut self, id: &str, label: &str, action_type: ActionType, payload: Vec<u8>) -> Self {
        self.actions.push(NotificationAction {
            id: id.to_string(),
            label: label.to_string(),
            action_type,
            payload,
        });
        self
    }

    /// Set data
    pub fn data(mut self, data: Vec<u8>) -> Self {
        self.data = data;
        self
    }
}

/// Notification handler trait
pub trait NotificationHandler: Send + Sync {
    /// Handle a notification
    fn on_notification(&self, notification: &Notification);

    /// Handle notification dismissal
    fn on_dismissed(&self, id: u64);

    /// Handle notification action
    fn on_action(&self, id: u64, action_id: &str);

    /// Handle notification error
    fn on_error(&self, error: &NotifyError);
}

/// Notification service
pub struct NotificationService {
    /// Handlers
    handlers: spin::Mutex<Vec<Box<dyn NotificationHandler>>>,
    /// Next notification ID
    next_id: AtomicU64,
    /// Initialized flag
    initialized: AtomicBool,
}

impl NotificationService {
    /// Create a new notification service
    pub const fn new() -> Self {
        Self {
            handlers: spin::Mutex::new(Vec::new()),
            next_id: AtomicU64::new(1),
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the service
    pub fn init(&self) {
        if self.initialized.load(Ordering::Acquire) {
            return;
        }

        self.initialized.store(true, Ordering::Release);
        log::debug!("Notification service initialized");
    }

    /// Shutdown the service
    pub fn shutdown(&self) {
        if !self.initialized.load(Ordering::Acquire) {
            return;
        }

        self.handlers.lock().clear();
        self.initialized.store(false, Ordering::Release);
        log::debug!("Notification service shutdown");
    }

    /// Send a notification
    pub fn send(&self, mut notification: Notification) -> NotifyResult<u64> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(NotifyError::NotInitialized);
        }

        // Set notification ID and timestamp
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        notification.id = id;
        notification.timestamp = crate::syscall::user::clock_get(0).unwrap_or(0);

        // TODO: Send to system notification service
        log::debug!("Sending notification: {} - {}", notification.title, notification.message);

        // Notify handlers
        let handlers = self.handlers.lock();
        for handler in handlers.iter() {
            handler.on_notification(&notification);
        }

        Ok(id)
    }

    /// Dismiss a notification
    pub fn dismiss(&self, id: u64) -> NotifyResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(NotifyError::NotInitialized);
        }

        // TODO: Dismiss notification
        log::debug!("Dismissing notification: {}", id);

        // Notify handlers
        let handlers = self.handlers.lock();
        for handler in handlers.iter() {
            handler.on_dismissed(id);
        }

        Ok(())
    }

    /// Dismiss all notifications
    pub fn dismiss_all(&self) -> NotifyResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(NotifyError::NotInitialized);
        }

        // TODO: Dismiss all notifications
        log::debug!("Dismissing all notifications");
        Ok(())
    }

    /// Register a notification handler
    pub fn register_handler(&self, handler: Box<dyn NotificationHandler>) {
        self.handlers.lock().push(handler);
        log::debug!("Notification handler registered");
    }

    /// Unregister a notification handler
    pub fn unregister_handler(&self, handler_id: usize) {
        let mut handlers = self.handlers.lock();
        if handler_id < handlers.len() {
            handlers.remove(handler_id);
            log::debug!("Notification handler unregistered");
        }
    }

    /// Get all handlers
    pub fn handlers(&self) -> Vec<&dyn NotificationHandler> {
        let handlers = self.handlers.lock();
        handlers.iter().map(|h| h.as_ref()).collect()
    }

    /// Check if initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }
}

impl Default for NotificationService {
    fn default() -> Self {
        Self::new()
    }
}

/// Global notification service
static NOTIFICATION_SERVICE: NotificationService = NotificationService::new();

/// Initialize the notification system
pub fn init() -> NotifyResult<()> {
    NOTIFICATION_SERVICE.init();
    Ok(())
}

/// Shutdown the notification system
pub fn shutdown() {
    NOTIFICATION_SERVICE.shutdown();
}

/// Send a notification
pub fn send(notification: Notification) -> NotifyResult<u64> {
    NOTIFICATION_SERVICE.send(notification)
}

/// Dismiss a notification
pub fn dismiss(id: u64) -> NotifyResult<()> {
    NOTIFICATION_SERVICE.dismiss(id)
}

/// Dismiss all notifications
pub fn dismiss_all() -> NotifyResult<()> {
    NOTIFICATION_SERVICE.dismiss_all()
}

/// Register a notification handler
pub fn register_handler(handler: Box<dyn NotificationHandler>) {
    NOTIFICATION_SERVICE.register_handler(handler);
}

/// Send a simple notification
pub fn notify(app_id: &str, title: &str, message: &str) -> NotifyResult<u64> {
    let notification = Notification::new(app_id, title, message);
    send(notification)
}

/// Send an info notification
pub fn info(app_id: &str, title: &str, message: &str) -> NotifyResult<u64> {
    let notification = Notification::new(app_id, title, message)
        .priority(NotificationPriority::Normal)
        .icon("info");
    send(notification)
}

/// Send a warning notification
pub fn warning(app_id: &str, title: &str, message: &str) -> NotifyResult<u64> {
    let notification = Notification::new(app_id, title, message)
        .priority(NotificationPriority::High)
        .icon("warning");
    send(notification)
}

/// Send an error notification
pub fn error(app_id: &str, title: &str, message: &str) -> NotifyResult<u64> {
    let notification = Notification::new(app_id, title, message)
        .priority(NotificationPriority::Critical)
        .icon("error");
    send(notification)
}

/// Send a success notification
pub fn success(app_id: &str, title: &str, message: &str) -> NotifyResult<u64> {
    let notification = Notification::new(app_id, title, message)
        .priority(NotificationPriority::Normal)
        .icon("success");
    send(notification)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestHandler {
        received: AtomicBool,
    }

    impl TestHandler {
        fn new() -> Self {
            Self {
                received: AtomicBool::new(false),
            }
        }

        fn received(&self) -> bool {
            self.received.load(Ordering::Acquire)
        }
    }

    impl NotificationHandler for TestHandler {
        fn on_notification(&self, _notification: &Notification) {
            self.received.store(true, Ordering::Release);
        }

        fn on_dismissed(&self, _id: u64) {}
        fn on_action(&self, _id: u64, _action_id: &str) {}
        fn on_error(&self, _error: &NotifyError) {}
    }

    #[test]
    fn test_notification_init() {
        assert!(!NOTIFICATION_SERVICE.is_initialized());

        init().unwrap();
        assert!(NOTIFICATION_SERVICE.is_initialized());

        shutdown();
        assert!(!NOTIFICATION_SERVICE.is_initialized());
    }

    #[test]
    fn test_notification() {
        init().unwrap();

        let notification = Notification::new("test.app", "Test Title", "Test Message")
            .priority(NotificationPriority::High)
            .persistent(true)
            .icon("test")
            .action("open", "Open", ActionType::OpenApp);

        let id = send(notification).unwrap();
        assert!(id > 0);

        dismiss(id).unwrap();
        dismiss_all().unwrap();

        shutdown();
    }

    #[test]
    fn test_simple_notifications() {
        init().unwrap();

        let id = notify("test.app", "Info", "Simple notification").unwrap();
        assert!(id > 0);

        let id = info("test.app", "Info", "Info notification").unwrap();
        assert!(id > 0);

        let id = warning("test.app", "Warning", "Warning notification").unwrap();
        assert!(id > 0);

        let id = error("test.app", "Error", "Error notification").unwrap();
        assert!(id > 0);

        shutdown();
    }

    #[test]
    fn test_notification_handler() {
        init().unwrap();

        let handler = Box::new(TestHandler::new());
        register_handler(handler);

        let notification = Notification::new("test.app", "Test", "Handler test");
        let id = send(notification).unwrap();
        assert!(id > 0);

        // Wait for handler to process
        // TODO: Proper synchronization

        shutdown();
    }
}