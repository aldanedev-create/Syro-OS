//! Health checking for Syro OS services
//!
//! This module provides health check functionality for system services
//! including health status, health checks, and health monitoring.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use core::time::Duration;
use syro_syscall::user;

use crate::{ServiceError, ServiceResult};

/// Health status of a service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    /// Service is healthy and operational
    Healthy,
    /// Service is degraded but still functional
    Degraded,
    /// Service is unhealthy and not functional
    Unhealthy,
    /// Service health is unknown
    Unknown,
}

impl HealthStatus {
    /// Check if the service is healthy
    pub fn is_healthy(&self) -> bool {
        matches!(self, Self::Healthy)
    }

    /// Check if the service is degraded
    pub fn is_degraded(&self) -> bool {
        matches!(self, Self::Degraded)
    }

    /// Check if the service is unhealthy
    pub fn is_unhealthy(&self) -> bool {
        matches!(self, Self::Unhealthy)
    }

    /// Get the status as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Unhealthy => "unhealthy",
            Self::Unknown => "unknown",
        }
    }
}

/// Health error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthError {
    /// Health check failed
    CheckFailed,
    /// Service not found
    ServiceNotFound,
    /// Service not responding
    ServiceNotResponding,
    /// Service timeout
    Timeout,
    /// Service dependency unhealthy
    DependencyUnhealthy,
    /// Internal error
    InternalError,
}

impl core::fmt::Display for HealthError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CheckFailed => write!(f, "Health check failed"),
            Self::ServiceNotFound => write!(f, "Service not found"),
            Self::ServiceNotResponding => write!(f, "Service not responding"),
            Self::Timeout => write!(f, "Health check timeout"),
            Self::DependencyUnhealthy => write!(f, "Service dependency unhealthy"),
            Self::InternalError => write!(f, "Internal error"),
        }
    }
}

/// Health check result
#[derive(Debug, Clone)]
pub struct HealthCheckResult {
    /// Health status
    pub status: HealthStatus,
    /// Check message
    pub message: String,
    /// Check duration in milliseconds
    pub duration_ms: u64,
    /// Additional data
    pub data: Vec<u8>,
}

impl HealthCheckResult {
    /// Create a healthy result
    pub fn healthy(message: &str) -> Self {
        Self {
            status: HealthStatus::Healthy,
            message: message.to_string(),
            duration_ms: 0,
            data: Vec::new(),
        }
    }

    /// Create a degraded result
    pub fn degraded(message: &str) -> Self {
        Self {
            status: HealthStatus::Degraded,
            message: message.to_string(),
            duration_ms: 0,
            data: Vec::new(),
        }
    }

    /// Create an unhealthy result
    pub fn unhealthy(message: &str) -> Self {
        Self {
            status: HealthStatus::Unhealthy,
            message: message.to_string(),
            duration_ms: 0,
            data: Vec::new(),
        }
    }

    /// Create an unknown result
    pub fn unknown(message: &str) -> Self {
        Self {
            status: HealthStatus::Unknown,
            message: message.to_string(),
            duration_ms: 0,
            data: Vec::new(),
        }
    }

    /// Set the duration
    pub fn with_duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Set the data
    pub fn with_data(mut self, data: Vec<u8>) -> Self {
        self.data = data;
        self
    }
}

/// Health check trait
pub trait HealthCheck: Send + Sync {
    /// Get the health check name
    fn name(&self) -> &str;

    /// Perform the health check
    fn check(&self) -> HealthCheckResult;
}

/// Simple health check implementation
pub struct SimpleHealthCheck {
    /// Health check name
    name: String,
    /// Check function
    check_fn: Box<dyn Fn() -> HealthCheckResult + Send + Sync>,
}

impl SimpleHealthCheck {
    /// Create a new simple health check
    pub fn new<F>(name: &str, check_fn: F) -> Self
    where
        F: Fn() -> HealthCheckResult + Send + Sync + 'static,
    {
        Self {
            name: name.to_string(),
            check_fn: Box::new(check_fn),
        }
    }
}

impl HealthCheck for SimpleHealthCheck {
    fn name(&self) -> &str {
        &self.name
    }

    fn check(&self) -> HealthCheckResult {
        (self.check_fn)()
    }
}

/// Health monitor for a service
pub struct HealthMonitor {
    /// Health check instance
    check: Option<Box<dyn HealthCheck>>,
    /// Last check result
    last_result: Option<HealthCheckResult>,
    /// Last check time
    last_check_time: AtomicU64,
    /// Check interval in milliseconds
    interval_ms: u64,
    /// Whether the monitor is running
    running: AtomicBool,
}

impl HealthMonitor {
    /// Create a new health monitor
    pub fn new(interval_ms: u64) -> Self {
        Self {
            check: None,
            last_result: None,
            last_check_time: AtomicU64::new(0),
            interval_ms,
            running: AtomicBool::new(false),
        }
    }

    /// Set the health check
    pub fn set_check(&mut self, check: Box<dyn HealthCheck>) {
        self.check = Some(check);
    }

    /// Start the health monitor
    pub fn start(&self) {
        self.running.store(true, Ordering::Release);
    }

    /// Stop the health monitor
    pub fn stop(&self) {
        self.running.store(false, Ordering::Release);
    }

    /// Check if the monitor is running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    /// Perform a health check
    pub fn check(&mut self) -> Option<HealthCheckResult> {
        if let Some(check) = &self.check {
            let result = check.check();
            self.last_result = Some(result.clone());
            self.last_check_time.store(user::clock_get(0).unwrap_or(0), Ordering::Release);
            Some(result)
        } else {
            None
        }
    }

    /// Get the last check result
    pub fn last_result(&self) -> Option<&HealthCheckResult> {
        self.last_result.as_ref()
    }

    /// Get the current health status
    pub fn status(&self) -> HealthStatus {
        self.last_result
            .as_ref()
            .map(|r| r.status)
            .unwrap_or(HealthStatus::Unknown)
    }

    /// Check if the service is healthy
    pub fn is_healthy(&self) -> bool {
        self.status().is_healthy()
    }

    /// Get the time since the last check
    pub fn time_since_last_check(&self) -> u64 {
        let last = self.last_check_time.load(Ordering::Acquire);
        let now = user::clock_get(0).unwrap_or(0);
        now.saturating_sub(last)
    }

    /// Check if a check is needed (based on interval)
    pub fn needs_check(&self) -> bool {
        self.time_since_last_check() >= self.interval_ms
    }

    /// Reset the monitor
    pub fn reset(&mut self) {
        self.last_result = None;
        self.last_check_time.store(0, Ordering::Release);
    }
}

/// Health check registry
pub struct HealthRegistry {
    /// Registered health checks
    checks: Vec<Box<dyn HealthCheck>>,
}

impl HealthRegistry {
    /// Create a new health registry
    pub const fn new() -> Self {
        Self {
            checks: Vec::new(),
        }
    }

    /// Register a health check
    pub fn register(&mut self, check: Box<dyn HealthCheck>) {
        self.checks.push(check);
    }

    /// Register a simple health check
    pub fn register_simple<F>(&mut self, name: &str, check_fn: F)
    where
        F: Fn() -> HealthCheckResult + Send + Sync + 'static,
    {
        self.register(Box::new(SimpleHealthCheck::new(name, check_fn)));
    }

    /// Run all health checks
    pub fn check_all(&self) -> Vec<HealthCheckResult> {
        let mut results = Vec::with_capacity(self.checks.len());
        for check in &self.checks {
            results.push(check.check());
        }
        results
    }

    /// Check if all services are healthy
    pub fn all_healthy(&self) -> bool {
        self.checks.iter().all(|check| {
            let result = check.check();
            result.status.is_healthy()
        })
    }

    /// Get the number of registered checks
    pub fn len(&self) -> usize {
        self.checks.len()
    }

    /// Check if there are no registered checks
    pub fn is_empty(&self) -> bool {
        self.checks.is_empty()
    }
}

/// Initialize health module
pub fn init() {
    log::debug!("Health module initialized");
}

/// Finalize health module
pub fn fini() {
    log::debug!("Health module finalized");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status() {
        assert!(HealthStatus::Healthy.is_healthy());
        assert!(!HealthStatus::Unhealthy.is_healthy());
        assert_eq!(HealthStatus::Healthy.as_str(), "healthy");
        assert_eq!(HealthStatus::Unhealthy.as_str(), "unhealthy");
    }

    #[test]
    fn test_health_check_result() {
        let result = HealthCheckResult::healthy("OK")
            .with_duration(100)
            .with_data(vec![1, 2, 3]);

        assert_eq!(result.status, HealthStatus::Healthy);
        assert_eq!(result.message, "OK");
        assert_eq!(result.duration_ms, 100);
        assert_eq!(result.data, vec![1, 2, 3]);
    }

    #[test]
    fn test_health_monitor() {
        let mut monitor = HealthMonitor::new(1000);

        // Test without check
        assert_eq!(monitor.status(), HealthStatus::Unknown);
        assert!(!monitor.is_healthy());

        // Set a check
        monitor.set_check(Box::new(SimpleHealthCheck::new("test", || {
            HealthCheckResult::healthy("OK")
        })));

        // Perform check
        let result = monitor.check();
        assert!(result.is_some());
        assert_eq!(monitor.status(), HealthStatus::Healthy);
        assert!(monitor.is_healthy());
    }

    #[test]
    fn test_health_registry() {
        let mut registry = HealthRegistry::new();

        registry.register_simple("check1", || {
            HealthCheckResult::healthy("OK")
        });

        registry.register_simple("check2", || {
            HealthCheckResult::degraded("Degraded")
        });

        let results = registry.check_all();
        assert_eq!(results.len(), 2);
        assert!(!registry.all_healthy());
    }
}