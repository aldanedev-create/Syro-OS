//! Logging subsystem for the Syro OS kernel
//!
//! This module provides comprehensive logging functionality including:
//! - Kernel logging with different log levels
//! - Serial output
//! - Console output
//! - Log filtering and formatting
//! - Circular buffer for kernel logs

pub mod logger;
pub mod serial;

use core::fmt::Write;
use spin::Mutex;
use lazy_static::lazy_static;
use alloc::string::String;
use alloc::vec::Vec;

/// Log level definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Critical errors that cause system instability
    Critical = 0,
    /// Errors that need attention
    Error = 1,
    /// Warnings that may indicate issues
    Warning = 2,
    /// Informational messages
    Info = 3,
    /// Debug messages (development)
    Debug = 4,
    /// Trace messages (very verbose)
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

    /// Get the level color (ANSI)
    pub fn color(&self) -> &'static str {
        match self {
            Self::Critical => "\x1b[31;1m", // Red bold
            Self::Error => "\x1b[31m",      // Red
            Self::Warning => "\x1b[33m",    // Yellow
            Self::Info => "\x1b[32m",       // Green
            Self::Debug => "\x1b[34m",      // Blue
            Self::Trace => "\x1b[37m",      // White
        }
    }

    /// Get the level reset color
    pub fn reset_color() -> &'static str {
        "\x1b[0m"
    }

    /// Parse a log level from a string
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

/// Log entry structure
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// Log level
    pub level: LogLevel,
    /// Message
    pub message: String,
    /// Module name
    pub module: String,
    /// File name
    pub file: String,
    /// Line number
    pub line: u32,
    /// Timestamp (CPU ticks)
    pub timestamp: u64,
    /// Thread ID (if available)
    pub thread_id: Option<usize>,
    /// Process ID (if available)
    pub process_id: Option<usize>,
}

impl LogEntry {
    /// Create a new log entry
    pub fn new(level: LogLevel, message: &str, module: &str, file: &str, line: u32) -> Self {
        Self {
            level,
            message: message.to_string(),
            module: module.to_string(),
            file: file.to_string(),
            line,
            timestamp: crate::arch::rdtsc(),
            thread_id: None,
            process_id: None,
        }
    }

    /// Format the log entry as a string
    pub fn format(&self, with_colors: bool) -> String {
        let mut s = String::new();

        // Timestamp
        s.push_str(&format!("[{}] ", self.timestamp));

        // Level with color
        if with_colors {
            s.push_str(self.level.color());
        }
        s.push_str(self.level.name());
        if with_colors {
            s.push_str(LogLevel::reset_color());
        }

        // Module
        s.push_str(&format!(" [{}] ", self.module));

        // Message
        s.push_str(&self.message);

        // Location (optional)
        if !self.file.is_empty() {
            s.push_str(&format!(" ({}:{})", self.file, self.line));
        }

        s
    }
}

/// Log configuration
#[derive(Debug, Clone)]
pub struct LogConfig {
    /// Minimum log level to display
    pub min_level: LogLevel,
    /// Enable colors in output
    pub colors: bool,
    /// Enable timestamps
    pub timestamps: bool,
    /// Enable module names
    pub module_names: bool,
    /// Enable file/line info
    pub location_info: bool,
    /// Enable thread IDs
    pub thread_ids: bool,
    /// Enable process IDs
    pub process_ids: bool,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            min_level: LogLevel::Info,
            colors: true,
            timestamps: true,
            module_names: true,
            location_info: false,
            thread_ids: false,
            process_ids: false,
        }
    }
}

/// Log buffer (circular buffer for kernel logs)
pub struct LogBuffer {
    /// Buffer entries
    entries: Vec<LogEntry>,
    /// Maximum number of entries
    max_entries: usize,
    /// Current write position
    write_pos: usize,
}

impl LogBuffer {
    /// Create a new log buffer
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            max_entries: 4096,
            write_pos: 0,
        }
    }

    /// Create a new log buffer with custom size
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: Vec::with_capacity(capacity),
            max_entries: capacity,
            write_pos: 0,
        }
    }

    /// Add an entry to the buffer
    pub fn push(&mut self, entry: LogEntry) {
        if self.entries.len() < self.max_entries {
            self.entries.push(entry);
        } else {
            self.entries[self.write_pos] = entry;
            self.write_pos = (self.write_pos + 1) % self.max_entries;
        }
    }

    /// Get all entries in order
    pub fn entries(&self) -> &[LogEntry] {
        &self.entries
    }

    /// Get entries as a vector
    pub fn get_entries(&self) -> Vec<LogEntry> {
        if self.entries.len() < self.max_entries {
            self.entries.clone()
        } else {
            let mut entries = Vec::with_capacity(self.max_entries);
            entries.extend_from_slice(&self.entries[self.write_pos..]);
            entries.extend_from_slice(&self.entries[..self.write_pos]);
            entries
        }
    }

    /// Clear the buffer
    pub fn clear(&mut self) {
        self.entries.clear();
        self.write_pos = 0;
    }

    /// Get the number of entries
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if the buffer is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Check if the buffer is full
    pub fn is_full(&self) -> bool {
        self.entries.len() == self.max_entries
    }
}

/// Global log buffer
lazy_static! {
    static ref LOG_BUFFER: Mutex<LogBuffer> = Mutex::new(LogBuffer::new());
}

/// Log writer trait
pub trait LogWriter: Send + Sync {
    /// Write a log entry
    fn write(&self, entry: &LogEntry);

    /// Flush any buffered data
    fn flush(&self);
}

/// Console log writer
pub struct ConsoleWriter;

impl LogWriter for ConsoleWriter {
    fn write(&self, entry: &LogEntry) {
        let config = LOG_CONFIG.lock();
        let formatted = entry.format(config.colors);
        // Write to console (using serial for now)
        serial::write(&formatted);
        serial::write("\n");
    }

    fn flush(&self) {
        // No buffering
    }
}

/// Global log configuration
static LOG_CONFIG: Mutex<LogConfig> = Mutex::new(LogConfig::default());

/// Global log writers
static LOG_WRITERS: Mutex<Vec<Box<dyn LogWriter>>> = Mutex::new(Vec::new());

/// Initialize logging subsystem
pub fn init() {
    // Set up default configuration
    let mut config = LOG_CONFIG.lock();
    config.min_level = LogLevel::Info;
    config.colors = true;
    config.timestamps = true;
    config.module_names = true;

    // Add default writers
    let mut writers = LOG_WRITERS.lock();
    writers.push(Box::new(ConsoleWriter));

    // Initialize serial output
    serial::init();

    log::debug!("Logging subsystem initialized");
}

/// Set the minimum log level
pub fn set_min_level(level: LogLevel) {
    LOG_CONFIG.lock().min_level = level;
}

/// Get the current log configuration
pub fn get_config() -> LogConfig {
    LOG_CONFIG.lock().clone()
}

/// Add a log writer
pub fn add_writer(writer: Box<dyn LogWriter>) {
    LOG_WRITERS.lock().push(writer);
}

/// Internal log function
pub fn log(level: LogLevel, module: &str, message: &str, file: &str, line: u32) {
    // Check if this level should be logged
    let config = LOG_CONFIG.lock();
    if level < config.min_level {
        return;
    }

    // Create log entry
    let entry = LogEntry::new(level, message, module, file, line);

    // Add to buffer
    LOG_BUFFER.lock().push(entry.clone());

    // Write to all writers
    let writers = LOG_WRITERS.lock();
    for writer in writers.iter() {
        writer.write(&entry);
    }
}

/// Log a message at CRITICAL level
#[macro_export]
macro_rules! critical {
    ($($arg:tt)*) => {
        $crate::logging::log(
            $crate::logging::LogLevel::Critical,
            module_path!(),
            &format!($($arg)*),
            file!(),
            line!(),
        )
    };
}

/// Log a message at ERROR level
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::logging::log(
            $crate::logging::LogLevel::Error,
            module_path!(),
            &format!($($arg)*),
            file!(),
            line!(),
        )
    };
}

/// Log a message at WARNING level
#[macro_export]
macro_rules! warning {
    ($($arg:tt)*) => {
        $crate::logging::log(
            $crate::logging::LogLevel::Warning,
            module_path!(),
            &format!($($arg)*),
            file!(),
            line!(),
        )
    };
}

/// Log a message at INFO level
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::logging::log(
            $crate::logging::LogLevel::Info,
            module_path!(),
            &format!($($arg)*),
            file!(),
            line!(),
        )
    };
}

/// Log a message at DEBUG level
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        $crate::logging::log(
            $crate::logging::LogLevel::Debug,
            module_path!(),
            &format!($($arg)*),
            file!(),
            line!(),
        )
    };
}

/// Log a message at TRACE level
#[macro_export]
macro_rules! trace {
    ($($arg:tt)*) => {
        $crate::logging::log(
            $crate::logging::LogLevel::Trace,
            module_path!(),
            &format!($($arg)*),
            file!(),
            line!(),
        )
    };
}

/// Get all log entries
pub fn get_logs() -> Vec<LogEntry> {
    LOG_BUFFER.lock().get_entries()
}

/// Clear the log buffer
pub fn clear_logs() {
    LOG_BUFFER.lock().clear();
}

/// Get the number of log entries
pub fn log_count() -> usize {
    LOG_BUFFER.lock().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_level() {
        assert_eq!(LogLevel::Info.name(), "INFO");
        assert!(LogLevel::Error < LogLevel::Info);
        assert!(LogLevel::Debug > LogLevel::Info);

        assert_eq!(LogLevel::from_str("INFO"), Some(LogLevel::Info));
        assert_eq!(LogLevel::from_str("DEBUG"), Some(LogLevel::Debug));
        assert_eq!(LogLevel::from_str("INVALID"), None);
    }

    #[test]
    fn test_log_entry() {
        let entry = LogEntry::new(
            LogLevel::Info,
            "Test message",
            "test_module",
            "test.rs",
            42,
        );

        assert_eq!(entry.level, LogLevel::Info);
        assert_eq!(entry.message, "Test message");
        assert_eq!(entry.module, "test_module");
        assert_eq!(entry.file, "test.rs");
        assert_eq!(entry.line, 42);
    }

    #[test]
    fn test_log_buffer() {
        let mut buffer = LogBuffer::with_capacity(3);

        let entry1 = LogEntry::new(LogLevel::Info, "Entry 1", "test", "test.rs", 1);
        let entry2 = LogEntry::new(LogLevel::Info, "Entry 2", "test", "test.rs", 2);
        let entry3 = LogEntry::new(LogLevel::Info, "Entry 3", "test", "test.rs", 3);

        buffer.push(entry1);
        buffer.push(entry2);
        buffer.push(entry3);

        assert_eq!(buffer.len(), 3);
        assert!(buffer.is_full());

        let entry4 = LogEntry::new(LogLevel::Info, "Entry 4", "test", "test.rs", 4);
        buffer.push(entry4);

        assert_eq!(buffer.len(), 3);
        let entries = buffer.get_entries();
        assert_eq!(entries.len(), 3);
    }
}