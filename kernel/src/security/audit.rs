//! Audit logging subsystem
//!
//! This module provides audit logging for security events,
//! including event recording, log rotation, and audit trails.

use crate::security::{SecurityEvent, SecurityEventType, SecurityResult, SecurityError};
use crate::process::Pid;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

/// Audit log entry
#[derive(Debug, Clone)]
pub struct AuditEntry {
    /// Event ID
    pub id: u64,
    /// Security event
    pub event: SecurityEvent,
    /// Sequence number
    pub sequence: u64,
    /// Hash of the entry (for integrity)
    pub hash: u64,
    /// Previous entry hash (for chain)
    pub previous_hash: u64,
}

impl AuditEntry {
    /// Create a new audit entry
    pub fn new(event: SecurityEvent, sequence: u64, previous_hash: u64) -> Self {
        let id = crate::arch::rdtsc();
        let hash = Self::calculate_hash(&event, sequence, previous_hash);

        Self {
            id,
            event,
            sequence,
            hash,
            previous_hash,
        }
    }

    /// Calculate hash for an audit entry
    fn calculate_hash(event: &SecurityEvent, sequence: u64, previous_hash: u64) -> u64 {
        // Simple hash for demonstration
        let mut hash = previous_hash;
        hash ^= sequence;
        hash ^= event.pid as u64;
        hash ^= event.uid as u64;
        hash ^= event.timestamp;
        hash ^= event.event_type as u64;
        hash ^= if event.success { 0xAAAA } else { 0x5555 };

        for byte in event.description.as_bytes() {
            hash = hash.rotate_left(7) ^ (*byte as u64);
        }

        hash
    }
}

/// Audit configuration
#[derive(Debug, Clone)]
pub struct AuditConfig {
    /// Maximum log size
    pub max_size: usize,
    /// Whether to enable audit logging
    pub enabled: bool,
    /// Events to log (bitmask)
    pub event_mask: u64,
    /// Whether to log successful events
    pub log_success: bool,
    /// Whether to log failed events
    pub log_failure: bool,
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            max_size: 10000,
            enabled: true,
            event_mask: 0xFFFFFFFFFFFFFFFF,
            log_success: true,
            log_failure: true,
        }
    }
}

/// Audit manager
pub struct AuditManager {
    /// Audit log
    log: VecDeque<AuditEntry>,
    /// Audit configuration
    config: AuditConfig,
    /// Next sequence number
    sequence: u64,
    /// Last hash
    last_hash: u64,
    /// Whether the log is full
    full: bool,
}

impl AuditManager {
    /// Create a new audit manager
    pub const fn new() -> Self {
        Self {
            log: VecDeque::new(),
            config: AuditConfig::default(),
            sequence: 0,
            last_hash: 0,
            full: false,
        }
    }

    /// Log a security event
    pub fn log_event(&mut self, event: SecurityEvent) -> SecurityResult<()> {
        if !self.config.enabled {
            return Ok(());
        }

        // Check if we should log this event
        if !self.should_log(&event) {
            return Ok(());
        }

        // Check log size
        if self.log.len() >= self.config.max_size {
            self.full = true;
            return Err(SecurityError::AuditLogFull);
        }

        // Create audit entry
        let sequence = self.sequence;
        self.sequence += 1;

        let entry = AuditEntry::new(event, sequence, self.last_hash);
        self.last_hash = entry.hash;

        self.log.push_back(entry);

        // Update statistics
        crate::security::update_stats(|stats| {
            stats.events += 1;
            stats.events_logged += 1;
        });

        Ok(())
    }

    /// Check if an event should be logged
    fn should_log(&self, event: &SecurityEvent) -> bool {
        // Check if event type is in mask
        let event_bit = 1 << (event.event_type as u64);
        if (self.config.event_mask & event_bit) == 0 {
            return false;
        }

        // Check success/failure filtering
        if event.success && !self.config.log_success {
            return false;
        }
        if !event.success && !self.config.log_failure {
            return false;
        }

        true
    }

    /// Get the latest audit entries
    pub fn get_logs(&self, count: usize) -> Vec<AuditEntry> {
        let start = self.log.len().saturating_sub(count);
        self.log.iter().skip(start).cloned().collect()
    }

    /// Get all audit logs
    pub fn get_all_logs(&self) -> Vec<AuditEntry> {
        self.log.iter().cloned().collect()
    }

    /// Clear the audit log
    pub fn clear_log(&mut self) {
        self.log.clear();
        self.full = false;
        self.sequence = 0;
        self.last_hash = 0;
    }

    /// Get audit configuration
    pub fn config(&self) -> &AuditConfig {
        &self.config
    }

    /// Update audit configuration
    pub fn set_config(&mut self, config: AuditConfig) {
        self.config = config;
    }

    /// Get the number of log entries
    pub fn log_count(&self) -> usize {
        self.log.len()
    }

    /// Check if the log is full
    pub fn is_full(&self) -> bool {
        self.full
    }

    /// Get the last hash (for integrity verification)
    pub fn last_hash(&self) -> u64 {
        self.last_hash
    }

    /// Verify the audit log integrity
    pub fn verify_integrity(&self) -> bool {
        if self.log.is_empty() {
            return true;
        }

        let mut prev_hash = 0;
        for entry in &self.log {
            let expected_hash = AuditEntry::calculate_hash(
                &entry.event,
                entry.sequence,
                prev_hash,
            );
            if expected_hash != entry.hash {
                return false;
            }
            prev_hash = entry.hash;
        }

        // Check last hash matches
        self.last_hash == prev_hash
    }
}

/// Global audit manager
lazy_static! {
    static ref AUDIT_MANAGER: Mutex<AuditManager> =
        Mutex::new(AuditManager::new());
}

/// Initialize audit system
pub fn init() {
    let mut manager = AUDIT_MANAGER.lock();

    // Set default configuration
    let config = AuditConfig {
        max_size: 10000,
        enabled: true,
        event_mask: 0xFFFFFFFFFFFFFFFF,
        log_success: true,
        log_failure: true,
    };
    manager.set_config(config);

    log::debug!("Audit system initialized");
}

/// Log a security event
pub fn log_event(event: SecurityEvent) -> SecurityResult<()> {
    AUDIT_MANAGER.lock().log_event(event)
}

/// Log an authentication event
pub fn log_auth(pid: Pid, uid: u32, description: &str, success: bool) -> SecurityResult<()> {
    let event = SecurityEvent::new(
        SecurityEventType::Authentication,
        pid,
        uid,
        description,
        success,
    );
    log_event(event)
}

/// Log an authorization event
pub fn log_authz(pid: Pid, uid: u32, description: &str, success: bool) -> SecurityResult<()> {
    let event = SecurityEvent::new(
        SecurityEventType::Authorization,
        pid,
        uid,
        description,
        success,
    );
    log_event(event)
}

/// Log a capability event
pub fn log_capability(pid: Pid, uid: u32, description: &str, success: bool) -> SecurityResult<()> {
    let event = SecurityEvent::new(
        SecurityEventType::Capability,
        pid,
        uid,
        description,
        success,
    );
    log_event(event)
}

/// Log a policy event
pub fn log_policy(pid: Pid, uid: u32, description: &str, success: bool) -> SecurityResult<()> {
    let event = SecurityEvent::new(
        SecurityEventType::Policy,
        pid,
        uid,
        description,
        success,
    );
    log_event(event)
}

/// Get the latest audit logs
pub fn get_logs(count: usize) -> Vec<AuditEntry> {
    AUDIT_MANAGER.lock().get_logs(count)
}

/// Get all audit logs
pub fn get_all_logs() -> Vec<AuditEntry> {
    AUDIT_MANAGER.lock().get_all_logs()
}

/// Clear the audit log
pub fn clear_log() {
    AUDIT_MANAGER.lock().clear_log();
}

/// Get audit configuration
pub fn get_config() -> AuditConfig {
    AUDIT_MANAGER.lock().config().clone()
}

/// Set audit configuration
pub fn set_config(config: AuditConfig) {
    AUDIT_MANAGER.lock().set_config(config);
}

/// Get the number of log entries
pub fn log_count() -> usize {
    AUDIT_MANAGER.lock().log_count()
}

/// Check if the log is full
pub fn is_full() -> bool {
    AUDIT_MANAGER.lock().is_full()
}

/// Verify audit log integrity
pub fn verify_integrity() -> bool {
    AUDIT_MANAGER.lock().verify_integrity()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_entry() {
        let event = SecurityEvent::new(
            SecurityEventType::Authentication,
            1,
            100,
            "Test event",
            true,
        );

        let entry = AuditEntry::new(event, 1, 0);
        assert_eq!(entry.sequence, 1);
        assert_eq!(entry.previous_hash, 0);
        assert!(entry.hash != 0);
    }

    #[test]
    fn test_audit_manager() {
        let mut manager = AuditManager::new();

        let event = SecurityEvent::new(
            SecurityEventType::Authentication,
            1,
            100,
            "Test event",
            true,
        );

        assert!(manager.log_event(event).is_ok());
        assert_eq!(manager.log_count(), 1);

        let logs = manager.get_logs(10);
        assert_eq!(logs.len(), 1);
    }

    #[test]
    fn test_audit_integrity() {
        let mut manager = AuditManager::new();

        let event1 = SecurityEvent::new(
            SecurityEventType::Authentication,
            1,
            100,
            "Event 1",
            true,
        );
        let event2 = SecurityEvent::new(
            SecurityEventType::Authorization,
            1,
            100,
            "Event 2",
            true,
        );

        manager.log_event(event1).unwrap();
        manager.log_event(event2).unwrap();

        assert!(manager.verify_integrity());
    }
}