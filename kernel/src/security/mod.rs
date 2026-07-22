//! Security subsystem for the Syro OS kernel
//!
//! This module provides comprehensive security features including:
//! - Capability-based security
//! - Security policies
//! - Audit logging
//! - Access control
//! - Authentication

pub mod audit;
pub mod capability;
pub mod policy;

use crate::process::Pid;
use alloc::string::String;
use alloc::vec::Vec;

/// Security error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityError {
    /// Permission denied
    PermissionDenied,
    /// Invalid capability
    InvalidCapability,
    /// Invalid policy
    InvalidPolicy,
    /// Invalid credential
    InvalidCredential,
    /// Authentication failed
    AuthenticationFailed,
    /// Authorization failed
    AuthorizationFailed,
    /// Audit log full
    AuditLogFull,
    /// Security policy violation
    PolicyViolation,
    /// Resource exhausted
    ResourceExhausted,
    /// Invalid operation
    InvalidOperation,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::InvalidCapability => write!(f, "Invalid capability"),
            Self::InvalidPolicy => write!(f, "Invalid security policy"),
            Self::InvalidCredential => write!(f, "Invalid credential"),
            Self::AuthenticationFailed => write!(f, "Authentication failed"),
            Self::AuthorizationFailed => write!(f, "Authorization failed"),
            Self::AuditLogFull => write!(f, "Audit log is full"),
            Self::PolicyViolation => write!(f, "Security policy violation"),
            Self::ResourceExhausted => write!(f, "Security resource exhausted"),
            Self::InvalidOperation => write!(f, "Invalid security operation"),
            Self::NotImplemented => write!(f, "Security feature not implemented"),
        }
    }
}

/// Security result type
pub type SecurityResult<T> = core::result::Result<T, SecurityError>;

/// Security context for a process
#[derive(Debug, Clone)]
pub struct SecurityContext {
    /// Process ID
    pub pid: Pid,
    /// User ID
    pub uid: u32,
    /// Group ID
    pub gid: u32,
    /// Supplementary groups
    pub groups: Vec<u32>,
    /// Security labels
    pub labels: Vec<String>,
    /// Capability set
    pub capabilities: u64,
    /// Security level
    pub level: SecurityLevel,
    /// Trusted flag
    pub trusted: bool,
}

impl SecurityContext {
    /// Create a new security context
    pub fn new(pid: Pid) -> Self {
        Self {
            pid,
            uid: 0,
            gid: 0,
            groups: Vec::new(),
            labels: Vec::new(),
            capabilities: 0,
            level: SecurityLevel::Normal,
            trusted: false,
        }
    }

    /// Set the user ID
    pub fn set_uid(&mut self, uid: u32) {
        self.uid = uid;
    }

    /// Set the group ID
    pub fn set_gid(&mut self, gid: u32) {
        self.gid = gid;
    }

    /// Add a group
    pub fn add_group(&mut self, gid: u32) {
        if !self.groups.contains(&gid) {
            self.groups.push(gid);
        }
    }

    /// Add a label
    pub fn add_label(&mut self, label: &str) {
        if !self.labels.contains(&label.to_string()) {
            self.labels.push(label.to_string());
        }
    }

    /// Check if the context has a label
    pub fn has_label(&self, label: &str) -> bool {
        self.labels.contains(&label.to_string())
    }

    /// Check if the context has a capability
    pub fn has_capability(&self, cap: capability::Capability) -> bool {
        (self.capabilities & cap.mask()) != 0
    }

    /// Add a capability
    pub fn add_capability(&mut self, cap: capability::Capability) {
        self.capabilities |= cap.mask();
    }

    /// Remove a capability
    pub fn remove_capability(&mut self, cap: capability::Capability) {
        self.capabilities &= !cap.mask();
    }
}

/// Security level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecurityLevel {
    /// Unrestricted (kernel only)
    Unrestricted = 0,
    /// System level
    System = 1,
    /// High security level
    High = 2,
    /// Normal security level
    Normal = 3,
    /// Low security level
    Low = 4,
    /// Untrusted level
    Untrusted = 5,
}

impl Default for SecurityLevel {
    fn default() -> Self {
        Self::Normal
    }
}

/// Security event types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityEventType {
    /// Authentication event
    Authentication,
    /// Authorization event
    Authorization,
    /// Capability event
    Capability,
    /// Policy event
    Policy,
    /// Audit event
    Audit,
    /// Permission event
    Permission,
    /// System event
    System,
}

/// Security event
#[derive(Debug, Clone)]
pub struct SecurityEvent {
    /// Event type
    pub event_type: SecurityEventType,
    /// Process ID
    pub pid: Pid,
    /// User ID
    pub uid: u32,
    /// Event description
    pub description: String,
    /// Event data
    pub data: Vec<u8>,
    /// Timestamp
    pub timestamp: u64,
    /// Success flag
    pub success: bool,
}

impl SecurityEvent {
    /// Create a new security event
    pub fn new(
        event_type: SecurityEventType,
        pid: Pid,
        uid: u32,
        description: &str,
        success: bool,
    ) -> Self {
        Self {
            event_type,
            pid,
            uid,
            description: description.to_string(),
            data: Vec::new(),
            timestamp: crate::arch::rdtsc(),
            success,
        }
    }

    /// Add data to the event
    pub fn with_data(mut self, data: Vec<u8>) -> Self {
        self.data = data;
        self
    }
}

/// Initialize the security subsystem
pub fn init() {
    // Initialize audit system
    audit::init();

    // Initialize capability system
    capability::init();

    // Initialize policy system
    policy::init();

    log::debug!("Security subsystem initialized");
}

/// Security statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct SecurityStats {
    /// Total authentication attempts
    pub auth_attempts: u64,
    /// Successful authentications
    pub auth_success: u64,
    /// Failed authentications
    pub auth_failures: u64,
    /// Total authorization checks
    pub authz_checks: u64,
    /// Successful authorizations
    pub authz_success: u64,
    /// Failed authorizations
    pub authz_failures: u64,
    /// Total capability checks
    pub cap_checks: u64,
    /// Successful capability checks
    pub cap_success: u64,
    /// Failed capability checks
    pub cap_failures: u64,
    /// Total security events
    pub events: u64,
    /// Security events logged
    pub events_logged: u64,
}

/// Global security statistics
static mut SECURITY_STATS: SecurityStats = SecurityStats {
    auth_attempts: 0,
    auth_success: 0,
    auth_failures: 0,
    authz_checks: 0,
    authz_success: 0,
    authz_failures: 0,
    cap_checks: 0,
    cap_success: 0,
    cap_failures: 0,
    events: 0,
    events_logged: 0,
};

/// Get security statistics
pub fn stats() -> SecurityStats {
    unsafe { SECURITY_STATS }
}

/// Update security statistics
pub fn update_stats<F>(f: F)
where
    F: FnOnce(&mut SecurityStats),
{
    unsafe {
        f(&mut SECURITY_STATS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_context() {
        let mut ctx = SecurityContext::new(1);
        ctx.set_uid(100);
        ctx.set_gid(100);

        assert_eq!(ctx.pid, 1);
        assert_eq!(ctx.uid, 100);
        assert_eq!(ctx.gid, 100);

        ctx.add_group(200);
        assert!(ctx.groups.contains(&200));

        ctx.add_label("admin");
        assert!(ctx.has_label("admin"));
    }

    #[test]
    fn test_security_event() {
        let event = SecurityEvent::new(
            SecurityEventType::Authentication,
            1,
            100,
            "User logged in",
            true,
        );

        assert_eq!(event.event_type, SecurityEventType::Authentication);
        assert_eq!(event.pid, 1);
        assert_eq!(event.uid, 100);
        assert_eq!(event.description, "User logged in");
        assert!(event.success);
    }
}