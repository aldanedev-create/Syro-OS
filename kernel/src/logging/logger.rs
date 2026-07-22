//! Kernel logger implementation
//!
//! This module provides the core logging implementation that integrates
//! with the Rust `log` crate and provides additional kernel-specific
//! logging functionality.

use crate::logging::LogLevel;

/// Kernel logger structure
pub struct KernelLogger;

impl KernelLogger {
    /// Create a new kernel logger
    pub const fn new() -> Self {
        Self
    }

    /// Initialize the kernel logger
    pub fn init(&self) {
        // Set as global logger
        unsafe {
            log::set_logger_racy(&self)
                .expect("Failed to set kernel logger");
            log::set_max_level(log::LevelFilter::Debug);
        }
    }
}

impl log::Log for KernelLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        // Convert log level
        let level = match metadata.level() {
            log::Level::Error => LogLevel::Error,
            log::Level::Warn => LogLevel::Warning,
            log::Level::Info => LogLevel::Info,
            log::Level::Debug => LogLevel::Debug,
            log::Level::Trace => LogLevel::Trace,
        };

        // Check against minimum level
        let config = crate::logging::get_config();
        level >= config.min_level
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        // Convert log level
        let level = match record.level() {
            log::Level::Error => LogLevel::Error,
            log::Level::Warn => LogLevel::Warning,
            log::Level::Info => LogLevel::Info,
            log::Level::Debug => LogLevel::Debug,
            log::Level::Trace => LogLevel::Trace,
        };

        // Create kernel log entry
        let entry = crate::logging::LogEntry::new(
            level,
            record.args().as_str().unwrap_or(""),
            record.target(),
            record.file().unwrap_or(""),
            record.line().unwrap_or(0),
        );

        // Add to buffer
        crate::logging::LOG_BUFFER.lock().push(entry.clone());

        // Write to all writers
        let writers = crate::logging::LOG_WRITERS.lock();
        for writer in writers.iter() {
            writer.write(&entry);
        }
    }

    fn flush(&self) {
        // Flush all writers
        let writers = crate::logging::LOG_WRITERS.lock();
        for writer in writers.iter() {
            writer.flush();
        }
    }
}

/// Global logger instance
static LOGGER: KernelLogger = KernelLogger::new();

/// Initialize the logger
pub fn init() {
    LOGGER.init();
    log::debug!("Kernel logger initialized");
}

/// Get the logger instance
pub fn logger() -> &'static KernelLogger {
    &LOGGER
}

/// Logger with formatted output
pub struct FormattedLogger {
    /// Whether to use colors
    colors: bool,
    /// Whether to include timestamps
    timestamps: bool,
}

impl FormattedLogger {
    /// Create a new formatted logger
    pub const fn new() -> Self {
        Self {
            colors: true,
            timestamps: true,
        }
    }

    /// Set color output
    pub fn with_colors(mut self, colors: bool) -> Self {
        self.colors = colors;
        self
    }

    /// Set timestamp output
    pub fn with_timestamps(mut self, timestamps: bool) -> Self {
        self.timestamps = timestamps;
        self
    }

    /// Format a log entry
    pub fn format(&self, entry: &crate::logging::LogEntry) -> alloc::string::String {
        let mut s = alloc::string::String::new();

        if self.timestamps {
            s.push_str(&format!("[{}] ", entry.timestamp));
        }

        if self.colors {
            s.push_str(entry.level.color());
        }
        s.push_str(entry.level.name());
        if self.colors {
            s.push_str(crate::logging::LogLevel::reset_color());
        }

        s.push_str(&format!(" [{}] ", entry.module));

        s.push_str(&entry.message);

        if !entry.file.is_empty() {
            s.push_str(&format!(" ({}:{})", entry.file, entry.line));
        }

        s
    }
}

impl Default for FormattedLogger {
    fn default() -> Self {
        Self::new()
    }
}

/// File logger for writing logs to a file
pub struct FileLogger {
    /// File path
    path: alloc::string::String,
    /// Whether the logger is initialized
    initialized: bool,
}

impl FileLogger {
    /// Create a new file logger
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
            initialized: false,
        }
    }

    /// Initialize the file logger
    pub fn init(&mut self) {
        // TODO: Implement file logging
        self.initialized = true;
    }
}

impl crate::logging::LogWriter for FileLogger {
    fn write(&self, entry: &crate::logging::LogEntry) {
        if !self.initialized {
            return;
        }

        // TODO: Write to file
        // Use VFS to open file and write
    }

    fn flush(&self) {
        // TODO: Flush file buffer
    }
}

/// Ring buffer logger for in-memory log storage
pub struct RingBufferLogger {
    /// Buffer capacity
    capacity: usize,
    /// Log entries
    entries: spin::Mutex<alloc::collections::VecDeque<crate::logging::LogEntry>>,
}

impl RingBufferLogger {
    /// Create a new ring buffer logger
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: spin::Mutex::new(alloc::collections::VecDeque::new()),
        }
    }

    /// Get all entries
    pub fn entries(&self) -> alloc::vec::Vec<crate::logging::LogEntry> {
        self.entries.lock().iter().cloned().collect()
    }

    /// Clear the ring buffer
    pub fn clear(&self) {
        self.entries.lock().clear();
    }

    /// Get the number of entries
    pub fn len(&self) -> usize {
        self.entries.lock().len()
    }

    /// Check if the buffer is empty
    pub fn is_empty(&self) -> bool {
        self.entries.lock().is_empty()
    }
}

impl crate::logging::LogWriter for RingBufferLogger {
    fn write(&self, entry: &crate::logging::LogEntry) {
        let mut entries = self.entries.lock();
        if entries.len() >= self.capacity {
            entries.pop_front();
        }
        entries.push_back(entry.clone());
    }

    fn flush(&self) {
        // No flushing needed for in-memory buffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatted_logger() {
        let logger = FormattedLogger::new().with_colors(false).with_timestamps(false);

        let entry = crate::logging::LogEntry::new(
            crate::logging::LogLevel::Info,
            "Test message",
            "test",
            "test.rs",
            42,
        );

        let formatted = logger.format(&entry);
        assert!(formatted.contains("INFO"));
        assert!(formatted.contains("test"));
        assert!(formatted.contains("Test message"));
    }

    #[test]
    fn test_ring_buffer_logger() {
        let logger = RingBufferLogger::new(3);

        let entry1 = crate::logging::LogEntry::new(
            crate::logging::LogLevel::Info,
            "Entry 1",
            "test",
            "test.rs",
            1,
        );
        let entry2 = crate::logging::LogEntry::new(
            crate::logging::LogLevel::Info,
            "Entry 2",
            "test",
            "test.rs",
            2,
        );
        let entry3 = crate::logging::LogEntry::new(
            crate::logging::LogLevel::Info,
            "Entry 3",
            "test",
            "test.rs",
            3,
        );
        let entry4 = crate::logging::LogEntry::new(
            crate::logging::LogLevel::Info,
            "Entry 4",
            "test",
            "test.rs",
            4,
        );

        logger.write(&entry1);
        logger.write(&entry2);
        logger.write(&entry3);
        assert_eq!(logger.len(), 3);

        logger.write(&entry4);
        assert_eq!(logger.len(), 3);

        let entries = logger.entries();
        assert_eq!(entries[0].message, "Entry 2");
        assert_eq!(entries[1].message, "Entry 3");
        assert_eq!(entries[2].message, "Entry 4");
    }
}