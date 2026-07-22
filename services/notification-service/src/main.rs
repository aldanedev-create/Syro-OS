//! Syro OS Notification Service
//!
//! This service manages system notifications including:
//! - Sending and receiving notifications
//! - Notification history
//! - Notification priorities
//! - Notification actions
//! - Notification persistence

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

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
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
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
    /// Read flag
    pub read: bool,
    /// Dismissed flag
    pub dismissed: bool,
}

/// Notification action
#[derive(Debug, Clone)]
pub struct NotificationAction {
    /// Action ID
    pub id: String,
    /// Label
    pub label: String,
    /// Action type
    pub action_type: ActionType,
    /// Payload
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

/// Notification handler trait
pub trait NotificationHandler: Send + Sync {
    /// Handle a notification
    fn on_notification(&self, notification: &Notification);

    /// Handle notification dismissal
    fn on_notification_dismissed(&self, id: u64);

    /// Handle notification action
    fn on_notification_action(&self, id: u64, action_id: &str);
}

/// Notification service configuration
#[derive(Debug, Clone)]
pub struct NotificationConfig {
    /// Max history size
    pub max_history: usize,
    /// Max pending size
    pub max_pending: usize,
    /// Notification timeout in seconds (0 = never)
    pub timeout: u64,
    /// Popup duration in milliseconds
    pub popup_duration: u64,
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            max_history: 1000,
            max_pending: 50,
            timeout: 60,
            popup_duration: 5000,
        }
    }
}

/// Notification service implementation
pub struct NotificationService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Notification configuration
    notif_config: NotificationConfig,
    /// Pending notifications
    pending: syro_service_common::service::Mutex<VecDeque<Notification>>,
    /// Notification history
    history: syro_service_common::service::Mutex<VecDeque<Notification>>,
    /// Handlers
    handlers: syro_service_common::service::Mutex<Vec<Box<dyn NotificationHandler>>>,
    /// Notification counter
    notif_counter: AtomicU64,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl NotificationService {
    /// Create a new notification service
    pub fn new() -> Self {
        let config = ServiceConfig::new("notification")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Notification Service")
            .service_type(ServiceType::System)
            .required(false)
            .startup_timeout(5000)
            .shutdown_timeout(3000);

        Self {
            id: "notification".to_string(),
            name: "Notification Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            notif_config: NotificationConfig::default(),
            pending: syro_service_common::service::Mutex::new(VecDeque::new()),
            history: syro_service_common::service::Mutex::new(VecDeque::new()),
            handlers: syro_service_common::service::Mutex::new(Vec::new()),
            notif_counter: AtomicU64::new(1),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/notification.toml
        self.notif_config = NotificationConfig::default();
        Ok(())
    }

    /// Send a notification
    pub fn send_notification(&self, mut notification: Notification) -> ServiceResult<u64> {
        // Set ID and timestamp
        let id = self.notif_counter.fetch_add(1, Ordering::SeqCst);
        notification.id = id;
        notification.timestamp = syro_syscall::user::clock_get(0).unwrap_or(0);

        // Add to pending
        let mut pending = self.pending.lock();
        if pending.len() >= self.notif_config.max_pending {
            // Remove oldest non-persistent notification
            if let Some(pos) = pending.iter().position(|n| !n.persistent) {
                pending.remove(pos);
            } else {
                return Err(ServiceError::OutOfMemory);
            }
        }
        pending.push_back(notification.clone());

        // Notify handlers
        let handlers = self.handlers.lock();
        for handler in handlers.iter() {
            handler.on_notification(&notification);
        }

        log::debug!("Notification {} sent: {}", id, notification.title);
        Ok(id)
    }

    /// Dismiss a notification
    pub fn dismiss_notification(&self, id: u64) -> ServiceResult<()> {
        let mut pending = self.pending.lock();
        if let Some(pos) = pending.iter().position(|n| n.id == id) {
            let notif = pending.remove(pos);
            // Add to history
            let mut history = self.history.lock();
            if history.len() >= self.notif_config.max_history {
                history.pop_front();
            }
            history.push_back(notif);

            // Notify handlers
            let handlers = self.handlers.lock();
            for handler in handlers.iter() {
                handler.on_notification_dismissed(id);
            }

            log::debug!("Notification {} dismissed", id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Dismiss all notifications
    pub fn dismiss_all(&self) -> ServiceResult<()> {
        let mut pending = self.pending.lock();
        let notifications: Vec<Notification> = pending.drain().collect();

        // Move all to history
        let mut history = self.history.lock();
        for notif in notifications {
            if history.len() >= self.notif_config.max_history {
                history.pop_front();
            }
            history.push_back(notif);
        }

        log::debug!("All notifications dismissed");
        Ok(())
    }

    /// Get pending notifications
    pub fn get_pending(&self) -> Vec<Notification> {
        self.pending.lock().iter().cloned().collect()
    }

    /// Get notification history
    pub fn get_history(&self, count: usize) -> Vec<Notification> {
        let history = self.history.lock();
        let start = history.len().saturating_sub(count);
        history.iter().skip(start).cloned().collect()
    }

    /// Mark notification as read
    pub fn mark_read(&self, id: u64) -> ServiceResult<()> {
        // Check pending
        let mut pending = self.pending.lock();
        if let Some(notif) = pending.iter_mut().find(|n| n.id == id) {
            notif.read = true;
            return Ok(());
        }

        // Check history
        let mut history = self.history.lock();
        if let Some(notif) = history.iter_mut().find(|n| n.id == id) {
            notif.read = true;
            return Ok(());
        }

        Err(ServiceError::NotFound)
    }

    /// Trigger a notification action
    pub fn trigger_action(&self, id: u64, action_id: &str) -> ServiceResult<()> {
        // Find the notification
        let mut pending = self.pending.lock();
        let notif = pending.iter_mut().find(|n| n.id == id);

        let notif = if let Some(n) = notif {
            n
        } else {
            let mut history = self.history.lock();
            history.iter_mut().find(|n| n.id == id)
                .ok_or(ServiceError::NotFound)?
        };

        // Find the action
        let action = notif.actions.iter().find(|a| a.id == action_id)
            .ok_or(ServiceError::NotFound)?;

        // Execute action
        match action.action_type {
            ActionType::Default => {
                // Default action - usually open the app
                log::debug!("Default action triggered for notification {}", id);
            }
            ActionType::OpenUrl => {
                // TODO: Open URL
                log::debug!("Open URL: {}", String::from_utf8_lossy(&action.payload));
            }
            ActionType::OpenApp => {
                // TODO: Open app
                log::debug!("Open app: {}", String::from_utf8_lossy(&action.payload));
            }
            ActionType::Execute => {
                // TODO: Execute command
                log::debug!("Execute: {}", String::from_utf8_lossy(&action.payload));
            }
            ActionType::Dismiss => {
                // Dismiss the notification
                drop(pending);
                let _ = self.dismiss_notification(id);
            }
            ActionType::Custom => {
                // Custom action - handled by app
                log::debug!("Custom action: {}", action_id);
            }
        }

        // Notify handlers
        let handlers = self.handlers.lock();
        for handler in handlers.iter() {
            handler.on_notification_action(id, action_id);
        }

        Ok(())
    }

    /// Register a notification handler
    pub fn register_handler(&self, handler: Box<dyn NotificationHandler>) -> ServiceResult<()> {
        let mut handlers = self.handlers.lock();
        handlers.push(handler);
        log::debug!("Notification handler registered");
        Ok(())
    }

    /// Cleanup expired notifications
    pub fn cleanup_expired(&self) {
        if self.notif_config.timeout == 0 {
            return;
        }

        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        let timeout = self.notif_config.timeout * 1_000_000_000;

        let mut pending = self.pending.lock();
        let expired: Vec<usize> = pending.iter()
            .enumerate()
            .filter(|(_, n)| {
                !n.persistent
                    && now.saturating_sub(n.timestamp) > timeout
            })
            .map(|(i, _)| i)
            .collect();

        for i in expired.iter().rev() {
            let notif = pending.remove(*i);
            let mut history = self.history.lock();
            if history.len() >= self.notif_config.max_history {
                history.pop_front();
            }
            history.push_back(notif);
        }
    }

    /// Run the notification service main loop
    pub fn run(&self) {
        log::info!("Notification service running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Cleanup expired notifications
            self.cleanup_expired();

            syro_std::thread::sleep(5000);
        }

        log::info!("Notification service stopping");
    }
}

impl Service for NotificationService {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn service_type(&self) -> ServiceType {
        ServiceType::System
    }

    fn status(&self) -> ServiceStatus {
        *self.status.lock()
    }

    fn start(&self) -> ServiceResult<()> {
        if self.status().is_running() {
            return Err(ServiceError::AlreadyRunning);
        }

        log::info!("Starting notification service...");

        *self.status.lock() = ServiceStatus::Starting;

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping notification service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: NotificationHealthCheck = NotificationHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Notification health check
struct NotificationHealthCheck;

impl HealthCheck for NotificationHealthCheck {
    fn name(&self) -> &str {
        "notification_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("notification") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Notification service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Notification service is not running")
    }
}

/// Global notification service instance
static NOTIFICATION_SERVICE: NotificationService = NotificationService::new();

/// Initialize the notification service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(NOTIFICATION_SERVICE))
}

/// Send a notification
pub fn send_notification(notification: Notification) -> ServiceResult<u64> {
    NOTIFICATION_SERVICE.send_notification(notification)
}

/// Dismiss a notification
pub fn dismiss_notification(id: u64) -> ServiceResult<()> {
    NOTIFICATION_SERVICE.dismiss_notification(id)
}

/// Dismiss all notifications
pub fn dismiss_all() -> ServiceResult<()> {
    NOTIFICATION_SERVICE.dismiss_all()
}

/// Get pending notifications
pub fn get_pending() -> Vec<Notification> {
    NOTIFICATION_SERVICE.get_pending()
}

/// Get notification history
pub fn get_history(count: usize) -> Vec<Notification> {
    NOTIFICATION_SERVICE.get_history(count)
}

/// Mark notification as read
pub fn mark_read(id: u64) -> ServiceResult<()> {
    NOTIFICATION_SERVICE.mark_read(id)
}

/// Trigger a notification action
pub fn trigger_action(id: u64, action_id: &str) -> ServiceResult<()> {
    NOTIFICATION_SERVICE.trigger_action(id, action_id)
}

/// Register a notification handler
pub fn register_handler(handler: Box<dyn NotificationHandler>) -> ServiceResult<()> {
    NOTIFICATION_SERVICE.register_handler(handler)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Notification Service v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize notification service: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("notification") {
        log::error!("Failed to start notification service: {:?}", e);
        return 1;
    }

    log::info!("Notification service started successfully");
    0
}

/// Panic handler
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Panic at {}:{}:{}", 
            location.file(), 
            location.line(), 
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}

/// Entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}