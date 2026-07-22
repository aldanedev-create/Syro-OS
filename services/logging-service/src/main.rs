//! Syro OS Logging Service
//!
//! This service provides system logging functionality including:
//! - Centralized log collection
//! - Log rotation
//! - Log filtering and searching
//! - Log forwarding
//! - Log storage management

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

/// Log level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Critical errors
    Critical = 0,
    /// Errors
    Error = 1,
    /// Warnings
    Warning = 2,
    /// Informational
    Info = 3,
    /// Debug
    Debug = 4,
    /// Trace
    Trace = 5,
}

impl LogLevel {
    /// Get the level name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Critical => "CRITICAL",
            Self::Error => "ERROR",
            Self::Warning => "WARNING",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }

    /// Get the level from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "CRITICAL" => Some(Self::Critical),
            "ERROR" => Some(Self::Error),
            "WARNING" => Some(Self::Warning),
            "INFO" => Some(Self::Info),
            "DEBUG" => Some(Self::Debug),
            "TRACE" => Some(Self::Trace),
            _ => None,
        }
    }
}

impl Default for LogLevel {
    fn default() -> Self {
        Self::Info
    }
}

/// Log entry
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// Log level
    pub level: LogLevel,
    /// Timestamp (nanoseconds since epoch)
    pub timestamp: u64,
    /// Source (service or application name)
    pub source: String,
    /// Message
    pub message: String,
    /// Additional data
    pub data: Vec<u8>,
}

impl LogEntry {
    /// Create a new log entry
    pub fn new(level: LogLevel, source: &str, message: &str) -> Self {
        Self {
            level,
            timestamp: syro_syscall::user::clock_get(0).unwrap_or(0),
            source: source.to_string(),
            message: message.to_string(),
            data: Vec::new(),
        }
    }

    /// Add data to the log entry
    pub fn with_data(mut self, data: Vec<u8>) -> Self {
        self.data = data;
        self
    }

    /// Format the log entry as a string
    pub fn format(&self) -> String {
        let time = chrono::NaiveDateTime::from_timestamp_opt(
            (self.timestamp / 1_000_000_000) as i64,
            (self.timestamp % 1_000_000_000) as u32,
        ).unwrap_or_default();

        format!(
            "[{}] [{:5}] [{}] {}",
            time.format("%Y-%m-%d %H:%M:%S%.3f"),
            self.level.name(),
            self.source,
            self.message
        )
    }
}

/// Log configuration
#[derive(Debug, Clone)]
pub struct LogConfig {
    /// Minimum log level to store
    pub min_level: LogLevel,
    /// Maximum log entries in memory
    pub max_memory_entries: usize,
    /// Maximum log file size in bytes
    pub max_file_size: u64,
    /// Maximum number of log files to keep
    pub max_files: u32,
    /// Log file path
    pub log_file_path: String,
    /// Whether to log to console
    pub log_to_console: bool,
    /// Whether to log to file
    pub log_to_file: bool,
    /// Whether to forward logs
    pub forward_logs: bool,
    /// Forward destination
    pub forward_destination: Option<String>,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            min_level: LogLevel::Info,
            max_memory_entries: 10000,
            max_file_size: 10 * 1024 * 1024, // 10 MB
            max_files: 10,
            log_file_path: "/var/log/syro.log".to_string(),
            log_to_console: true,
            log_to_file: true,
            forward_logs: false,
            forward_destination: None,
        }
    }
}

/// Logging service implementation
pub struct LoggingService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Log configuration
    log_config: LogConfig,
    /// Log buffer (in-memory)
    buffer: syro_service_common::service::Mutex<VecDeque<LogEntry>>,
    /// Number of log entries
    entry_count: AtomicU64,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl LoggingService {
    /// Create a new logging service
    pub fn new() -> Self {
        let config = ServiceConfig::new("logging")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Logging Service")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(5000)
            .shutdown_timeout(3000);

        Self {
            id: "logging".to_string(),
            name: "Logging Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            log_config: LogConfig::default(),
            buffer: syro_service_common::service::Mutex::new(VecDeque::with_capacity(1000)),
            entry_count: AtomicU64::new(0),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/logging.toml
        // For now, use default configuration
        self.log_config = LogConfig::default();
        Ok(())
    }

    /// Log a message
    pub fn log(&self, level: LogLevel, source: &str, message: &str) -> ServiceResult<()> {
        // Check if this level should be logged
        if level < self.log_config.min_level {
            return Ok(());
        }

        // Create log entry
        let entry = LogEntry::new(level, source, message);

        // Add to buffer
        let mut buffer = self.buffer.lock();
        if buffer.len() >= self.log_config.max_memory_entries {
            buffer.pop_front();
        }
        buffer.push_back(entry.clone());

        // Update counter
        self.entry_count.fetch_add(1, Ordering::SeqCst);

        // Log to console if enabled
        if self.log_config.log_to_console {
            let formatted = entry.format();
            syro_std::fs::write(1, formatted.as_bytes()).ok();
        }

        // Log to file if enabled
        if self.log_config.log_to_file {
            // TODO: Write to log file
            // This would use the filesystem to append to the log file
        }

        // Forward logs if enabled
        if self.log_config.forward_logs {
            // TODO: Forward logs to remote destination
        }

        Ok(())
    }

    /// Get recent log entries
    pub fn get_recent_logs(&self, count: usize) -> Vec<LogEntry> {
        let buffer = self.buffer.lock();
        let start = buffer.len().saturating_sub(count);
        buffer.iter().skip(start).cloned().collect()
    }

    /// Get logs by level
    pub fn get_logs_by_level(&self, level: LogLevel, count: usize) -> Vec<LogEntry> {
        let buffer = self.buffer.lock();
        buffer
            .iter()
            .filter(|e| e.level == level)
            .rev()
            .take(count)
            .cloned()
            .collect()
    }

    /// Get logs by source
    pub fn get_logs_by_source(&self, source: &str, count: usize) -> Vec<LogEntry> {
        let buffer = self.buffer.lock();
        buffer
            .iter()
            .filter(|e| e.source == source)
            .rev()
            .take(count)
            .cloned()
            .collect()
    }

    /// Search logs by keyword
    pub fn search_logs(&self, keyword: &str, count: usize) -> Vec<LogEntry> {
        let buffer = self.buffer.lock();
        let keyword_lower = keyword.to_lowercase();
        buffer
            .iter()
            .filter(|e| e.message.to_lowercase().contains(&keyword_lower))
            .rev()
            .take(count)
            .cloned()
            .collect()
    }

    /// Clear the log buffer
    pub fn clear_buffer(&self) {
        self.buffer.lock().clear();
        self.entry_count.store(0, Ordering::SeqCst);
    }

    /// Get log statistics
    pub fn stats(&self) -> LogStats {
        let buffer = self.buffer.lock();
        let mut counts = [0usize; 6];
        for entry in buffer.iter() {
            counts[entry.level as usize] += 1;
        }

        LogStats {
            total_entries: buffer.len(),
            critical_count: counts[0],
            error_count: counts[1],
            warning_count: counts[2],
            info_count: counts[3],
            debug_count: counts[4],
            trace_count: counts[5],
            total_logged: self.entry_count.load(Ordering::Acquire),
        }
    }

    /// Run the logging service main loop
    pub fn run(&self) {
        log::info!("Logging service running");

        // Mark as started
        self.started.store(true, Ordering::Release);

        // Main loop
        while self.running.load(Ordering::Acquire) {
            // Process any pending log entries
            // The main processing is done via the log() method

            // Check if we need to rotate logs
            self.rotate_logs_if_needed();

            // Sleep for a short time
            syro_std::thread::sleep(1000);
        }

        log::info!("Logging service stopping");
    }

    /// Rotate logs if needed
    fn rotate_logs_if_needed(&self) {
        // TODO: Implement log rotation
        // Check file size and rotate if needed
    }
}

impl Service for LoggingService {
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

        log::info!("Starting logging service...");

        *self.status.lock() = ServiceStatus::Starting;

        // Load configuration
        // In a real implementation, we'd load from file

        // Start the service
        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        // Start the main loop in a separate thread
        // For now, we run it synchronously
        // In a real implementation, this should be spawned
        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping logging service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        // Flush any pending logs
        self.flush();
        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: LoggingHealthCheck = LoggingHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        // Return the current process ID
        Some(syro_std::sys::getpid())
    }

    fn uptime(&self) -> u64 {
        // TODO: Track uptime
        0
    }

    fn memory_usage(&self) -> u64 {
        // TODO: Track memory usage
        0
    }
}

/// Logging health check
struct LoggingHealthCheck;

impl HealthCheck for LoggingHealthCheck {
    fn name(&self) -> &str {
        "logging_health"
    }

    fn check(&self) -> HealthCheckResult {
        // Check if the service is running
        if let Some(service) = syro_service_common::service::get_service("logging") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Logging service is healthy");
            } else {
                return HealthCheckResult::unhealthy("Logging service is not running");
            }
        }

        HealthCheckResult::unhealthy("Logging service not registered")
    }
}

/// Flush log entries to disk
impl LoggingService {
    fn flush(&self) {
        // TODO: Flush all log entries to disk
        // This would write all buffered entries to the log file
    }
}

/// Log statistics
#[derive(Debug, Clone, Copy)]
pub struct LogStats {
    /// Total entries in buffer
    pub total_entries: usize,
    /// Critical count
    pub critical_count: usize,
    /// Error count
    pub error_count: usize,
    /// Warning count
    pub warning_count: usize,
    /// Info count
    pub info_count: usize,
    /// Debug count
    pub debug_count: usize,
    /// Trace count
    pub trace_count: usize,
    /// Total logs ever logged
    pub total_logged: u64,
}

/// Global logging service instance
static LOGGING_SERVICE: LoggingService = LoggingService::new();

/// Initialize the logging service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(LOGGING_SERVICE))
}

/// Log a message through the logging service
pub fn log(level: LogLevel, source: &str, message: &str) -> ServiceResult<()> {
    LOGGING_SERVICE.log(level, source, message)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    // Initialize the service
    if let Err(e) = init() {
        log::error!("Failed to initialize logging service: {:?}", e);
        return 1;
    }

    // Start the service
    if let Err(e) = syro_service_common::service::start_service("logging") {
        log::error!("Failed to start logging service: {:?}", e);
        return 1;
    }

    log::info!("Logging service started successfully");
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

/// Entry point for the logging service
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}