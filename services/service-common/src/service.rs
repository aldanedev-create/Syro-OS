//! Service management for Syro OS
//!
//! This module provides service management functionality including
//! service registration, lifecycle management, and IPC.

use syro_syscall::user;
use crate::{ServiceResult, ServiceError, ServiceConfig, ServiceInfo, ServiceEvent};
use crate::health::{HealthMonitor, HealthCheck};
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, AtomicBool, Ordering};
use spin::Mutex;
use syro_abi::Pid;

/// Service ID type
pub type ServiceId = String;

/// Service type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    /// Kernel service
    Kernel,
    /// System service
    System,
    /// User service
    User,
    /// Application service
    Application,
}

impl ServiceType {
    /// Get the service type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Kernel => "kernel",
            Self::System => "system",
            Self::User => "user",
            Self::Application => "application",
        }
    }

    /// Get the service type from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "kernel" => Some(Self::Kernel),
            "system" => Some(Self::System),
            "user" => Some(Self::User),
            "application" => Some(Self::Application),
            _ => None,
        }
    }
}

/// Service status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceStatus {
    /// Service is stopped
    Stopped,
    /// Service is starting
    Starting,
    /// Service is running
    Running,
    /// Service is stopping
    Stopping,
    /// Service has failed
    Failed,
    /// Service is in an unknown state
    Unknown,
}

impl ServiceStatus {
    /// Check if the service is running
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running)
    }

    /// Check if the service is stopped
    pub fn is_stopped(&self) -> bool {
        matches!(self, Self::Stopped | Self::Failed)
    }

    /// Check if the service is starting
    pub fn is_starting(&self) -> bool {
        matches!(self, Self::Starting)
    }

    /// Check if the service is stopping
    pub fn is_stopping(&self) -> bool {
        matches!(self, Self::Stopping)
    }

    /// Check if the service is active (running or starting)
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Running | Self::Starting)
    }

    /// Get the status as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Stopping => "stopping",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }
}

/// Service trait
pub trait Service: Send + Sync {
    /// Get the service ID
    fn id(&self) -> &str;

    /// Get the service name
    fn name(&self) -> &str;

    /// Get the service type
    fn service_type(&self) -> ServiceType;

    /// Get the service status
    fn status(&self) -> ServiceStatus;

    /// Start the service
    fn start(&self) -> ServiceResult<()>;

    /// Stop the service
    fn stop(&self) -> ServiceResult<()>;

    /// Restart the service
    fn restart(&self) -> ServiceResult<()> {
        self.stop()?;
        self.start()
    }

    /// Check the health of the service
    fn health_check(&self) -> Option<&dyn HealthCheck>;

    /// Get the service configuration
    fn config(&self) -> &ServiceConfig;

    /// Get service information
    fn info(&self) -> ServiceInfo {
        ServiceInfo {
            id: self.id().to_string(),
            name: self.name().to_string(),
            version: self.config().version.clone(),
            description: self.config().description.clone(),
            service_type: self.service_type(),
            status: self.status(),
            pid: None,
            start_time: None,
            uptime: 0,
            memory_usage: 0,
            cpu_usage: 0.0,
        }
    }

    /// Get the service PID (if running)
    fn pid(&self) -> Option<Pid> {
        None
    }

    /// Get the service uptime in milliseconds
    fn uptime(&self) -> u64 {
        0
    }

    /// Get memory usage in bytes
    fn memory_usage(&self) -> u64 {
        0
    }

    /// Get CPU usage percentage
    fn cpu_usage(&self) -> f32 {
        0.0
    }
}

/// Service manager
pub struct ServiceManager {
    /// Registered services
    services: Mutex<BTreeMap<ServiceId, Arc<dyn Service>>>,
    /// Service event handlers
    event_handlers: Mutex<Vec<Box<dyn crate::ServiceEventHandler>>>,
    /// Service start counter
    start_count: AtomicU64,
    /// Service stop counter
    stop_count: AtomicU64,
}

impl ServiceManager {
    /// Create a new service manager
    pub const fn new() -> Self {
        Self {
            services: Mutex::new(BTreeMap::new()),
            event_handlers: Mutex::new(Vec::new()),
            start_count: AtomicU64::new(0),
            stop_count: AtomicU64::new(0),
        }
    }

    /// Register a service
    pub fn register_service(&self, service: Arc<dyn Service>) -> ServiceResult<()> {
        let id = service.id().to_string();
        let mut services = self.services.lock();

        if services.contains_key(&id) {
            return Err(ServiceError::AlreadyExists);
        }

        services.insert(id, service);
        Ok(())
    }

    /// Unregister a service
    pub fn unregister_service(&self, id: &str) -> ServiceResult<Arc<dyn Service>> {
        let mut services = self.services.lock();

        // First, ensure the service is stopped
        if let Some(service) = services.get(id) {
            if service.status().is_active() {
                return Err(ServiceError::AlreadyRunning);
            }
        }

        services.remove(id)
            .ok_or(ServiceError::NotFound)
    }

    /// Get a service by ID
    pub fn get_service(&self, id: &str) -> Option<Arc<dyn Service>> {
        self.services.lock().get(id).cloned()
    }

    /// Get all services
    pub fn get_services(&self) -> Vec<Arc<dyn Service>> {
        self.services.lock().values().cloned().collect()
    }

    /// Get services by type
    pub fn get_services_by_type(&self, service_type: ServiceType) -> Vec<Arc<dyn Service>> {
        self.services.lock()
            .values()
            .filter(|s| s.service_type() == service_type)
            .cloned()
            .collect()
    }

    /// Get services by status
    pub fn get_services_by_status(&self, status: ServiceStatus) -> Vec<Arc<dyn Service>> {
        self.services.lock()
            .values()
            .filter(|s| s.status() == status)
            .cloned()
            .collect()
    }

    /// Get running services
    pub fn get_running_services(&self) -> Vec<Arc<dyn Service>> {
        self.services.lock()
            .values()
            .filter(|s| s.status().is_running())
            .cloned()
            .collect()
    }

    /// Start a service
    pub fn start_service(&self, id: &str) -> ServiceResult<()> {
        let service = self.get_service(id)
            .ok_or(ServiceError::NotFound)?;

        // Check dependencies
        let config = service.config();
        for dep_id in &config.dependencies {
            let dep = self.get_service(dep_id)
                .ok_or(ServiceError::NotFound)?;
            if !dep.status().is_running() {
                return Err(ServiceError::DependencyUnhealthy);
            }
        }

        // Start the service
        service.start()?;

        // Update counters
        self.start_count.fetch_add(1, Ordering::SeqCst);

        // Emit event
        self.emit_event(ServiceEvent::Started {
            id: id.to_string(),
        });

        Ok(())
    }

    /// Stop a service
    pub fn stop_service(&self, id: &str) -> ServiceResult<()> {
        let service = self.get_service(id)
            .ok_or(ServiceError::NotFound)?;

        // Check if other services depend on this one
        let services = self.services.lock();
        for (dep_id, dep) in services.iter() {
            if dep_id == id {
                continue;
            }
            if dep.status().is_running() && dep.config().dependencies.contains(&id.to_string()) {
                return Err(ServiceError::InternalError);
            }
        }

        // Stop the service
        service.stop()?;

        // Update counters
        self.stop_count.fetch_add(1, Ordering::SeqCst);

        // Emit event
        self.emit_event(ServiceEvent::Stopped {
            id: id.to_string(),
        });

        Ok(())
    }

    /// Restart a service
    pub fn restart_service(&self, id: &str) -> ServiceResult<()> {
        let service = self.get_service(id)
            .ok_or(ServiceError::NotFound)?;

        // Restart the service
        service.restart()?;

        // Emit event
        self.emit_event(ServiceEvent::Restarted {
            id: id.to_string(),
        });

        Ok(())
    }

    /// Register an event handler
    pub fn register_event_handler(&self, handler: Box<dyn crate::ServiceEventHandler>) {
        self.event_handlers.lock().push(handler);
    }

    /// Emit a service event
    fn emit_event(&self, event: ServiceEvent) {
        let handlers = self.event_handlers.lock();
        for handler in handlers.iter() {
            handler.on_event(&event);
        }
    }

    /// Get service statistics
    pub fn stats(&self) -> ServiceStats {
        let services = self.services.lock();
        let total = services.len();
        let running = services.values().filter(|s| s.status().is_running()).count();
        let stopped = services.values().filter(|s| s.status().is_stopped()).count();
        let starting = services.values().filter(|s| s.status().is_starting()).count();
        let stopping = services.values().filter(|s| s.status().is_stopping()).count();
        let failed = services.values().filter(|s| s.status() == ServiceStatus::Failed).count();

        ServiceStats {
            total,
            running,
            stopped,
            starting,
            stopping,
            failed,
            starts: self.start_count.load(Ordering::Acquire),
            stops: self.stop_count.load(Ordering::Acquire),
        }
    }

    /// Get all service information
    pub fn get_service_infos(&self) -> Vec<ServiceInfo> {
        self.services.lock()
            .values()
            .map(|s| s.info())
            .collect()
    }

    /// Check if all required services are running
    pub fn check_required_services(&self) -> bool {
        self.services.lock()
            .values()
            .all(|s| {
                if s.config().required {
                    s.status().is_running()
                } else {
                    true
                }
            })
    }

    /// Wait for a service to reach a status
    pub fn wait_for_status(&self, id: &str, target: ServiceStatus, timeout_ms: u64) -> ServiceResult<()> {
        let start = user::clock_get(0).unwrap_or(0);
        let mut elapsed = 0;

        while elapsed < timeout_ms {
            if let Some(service) = self.get_service(id) {
                if service.status() == target {
                    return Ok(());
                }
            }
            // Sleep for a short time
            syro_std::thread::sleep(10);
            elapsed = user::clock_get(0).unwrap_or(0).saturating_sub(start);
        }

        Err(ServiceError::Timeout)
    }
}

impl Default for ServiceManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Service statistics
#[derive(Debug, Clone, Copy)]
pub struct ServiceStats {
    /// Total services
    pub total: usize,
    /// Running services
    pub running: usize,
    /// Stopped services
    pub stopped: usize,
    /// Starting services
    pub starting: usize,
    /// Stopping services
    pub stopping: usize,
    /// Failed services
    pub failed: usize,
    /// Number of starts
    pub starts: u64,
    /// Number of stops
    pub stops: u64,
}

/// Global service manager
static SERVICE_MANAGER: ServiceManager = ServiceManager::new();

/// Initialize service module
pub fn init() {
    log::debug!("Service module initialized");
}

/// Finalize service module
pub fn fini() {
    log::debug!("Service module finalized");
}

/// Get the global service manager
pub fn manager() -> &'static ServiceManager {
    &SERVICE_MANAGER
}

/// Register a service
pub fn register_service(service: Arc<dyn Service>) -> ServiceResult<()> {
    SERVICE_MANAGER.register_service(service)
}

/// Unregister a service
pub fn unregister_service(id: &str) -> ServiceResult<Arc<dyn Service>> {
    SERVICE_MANAGER.unregister_service(id)
}

/// Get a service by ID
pub fn get_service(id: &str) -> Option<Arc<dyn Service>> {
    SERVICE_MANAGER.get_service(id)
}

/// Get all services
pub fn get_services() -> Vec<Arc<dyn Service>> {
    SERVICE_MANAGER.get_services()
}

/// Start a service
pub fn start_service(id: &str) -> ServiceResult<()> {
    SERVICE_MANAGER.start_service(id)
}

/// Stop a service
pub fn stop_service(id: &str) -> ServiceResult<()> {
    SERVICE_MANAGER.stop_service(id)
}

/// Restart a service
pub fn restart_service(id: &str) -> ServiceResult<()> {
    SERVICE_MANAGER.restart_service(id)
}

/// Register an event handler
pub fn register_event_handler(handler: Box<dyn crate::ServiceEventHandler>) {
    SERVICE_MANAGER.register_event_handler(handler);
}

/// Get service statistics
pub fn stats() -> ServiceStats {
    SERVICE_MANAGER.stats()
}

/// Get all service information
pub fn get_service_infos() -> Vec<ServiceInfo> {
    SERVICE_MANAGER.get_service_infos()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestService {
        id: String,
        name: String,
        status: Mutex<ServiceStatus>,
        config: ServiceConfig,
    }

    impl TestService {
        fn new(id: &str, name: &str) -> Self {
            Self {
                id: id.to_string(),
                name: name.to_string(),
                status: Mutex::new(ServiceStatus::Stopped),
                config: ServiceConfig::new(name),
            }
        }
    }

    impl Service for TestService {
        fn id(&self) -> &str {
            &self.id
        }

        fn name(&self) -> &str {
            &self.name
        }

        fn service_type(&self) -> ServiceType {
            ServiceType::User
        }

        fn status(&self) -> ServiceStatus {
            *self.status.lock()
        }

        fn start(&self) -> ServiceResult<()> {
            *self.status.lock() = ServiceStatus::Running;
            Ok(())
        }

        fn stop(&self) -> ServiceResult<()> {
            *self.status.lock() = ServiceStatus::Stopped;
            Ok(())
        }

        fn health_check(&self) -> Option<&dyn HealthCheck> {
            None
        }

        fn config(&self) -> &ServiceConfig {
            &self.config
        }
    }

    #[test]
    fn test_service_manager() {
        let manager = ServiceManager::new();

        let service = Arc::new(TestService::new("test", "Test Service"));
        assert!(manager.register_service(service).is_ok());

        assert!(manager.get_service("test").is_some());
        assert!(manager.get_service("nonexistent").is_none());

        let services = manager.get_services();
        assert_eq!(services.len(), 1);
        assert_eq!(services[0].id(), "test");
    }

    #[test]
    fn test_service_lifecycle() {
        let manager = ServiceManager::new();

        let service = Arc::new(TestService::new("test", "Test Service"));
        manager.register_service(service).unwrap();

        assert!(manager.start_service("test").is_ok());
        assert!(manager.get_service("test").unwrap().status().is_running());

        assert!(manager.stop_service("test").is_ok());
        assert!(manager.get_service("test").unwrap().status().is_stopped());
    }

    #[test]
    fn test_service_stats() {
        let manager = ServiceManager::new();

        let s1 = Arc::new(TestService::new("test1", "Test 1"));
        let s2 = Arc::new(TestService::new("test2", "Test 2"));
        let s3 = Arc::new(TestService::new("test3", "Test 3"));

        manager.register_service(s1).unwrap();
        manager.register_service(s2).unwrap();
        manager.register_service(s3).unwrap();

        manager.start_service("test1").unwrap();
        manager.start_service("test2").unwrap();

        let stats = manager.stats();
        assert_eq!(stats.total, 3);
        assert_eq!(stats.running, 2);
        assert_eq!(stats.stopped, 1);
        assert_eq!(stats.starts, 2);
    }
}