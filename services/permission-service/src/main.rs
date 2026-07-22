//! Syro OS Permission Service
//!
//! This service manages permissions and capabilities including:
//! - Permission checking
//! - Capability management
//! - Permission requests and approvals
//! - Policy enforcement
//! - Audit logging

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use syro_abi::Pid;
use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

/// Permission entry
#[derive(Debug, Clone)]
pub struct Permission {
    /// Permission name
    pub name: String,
    /// Description
    pub description: String,
    /// Category
    pub category: PermissionCategory,
    /// Level
    pub level: PermissionLevel,
    /// Default allowed
    pub default_allowed: bool,
}

/// Permission category
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionCategory {
    /// Filesystem permissions
    Filesystem,
    /// Network permissions
    Network,
    /// Device permissions
    Device,
    /// System permissions
    System,
    /// User permissions
    User,
    /// Application permissions
    Application,
}

impl PermissionCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Filesystem => "filesystem",
            Self::Network => "network",
            Self::Device => "device",
            Self::System => "system",
            Self::User => "user",
            Self::Application => "application",
        }
    }
}

/// Permission level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PermissionLevel {
    /// Low risk
    Low = 0,
    /// Medium risk
    Medium = 1,
    /// High risk
    High = 2,
    /// Critical risk
    Critical = 3,
}

impl PermissionLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

/// Permission request
#[derive(Debug, Clone)]
pub struct PermissionRequest {
    /// Request ID
    pub id: u64,
    /// Process ID
    pub pid: Pid,
    /// Permission name
    pub permission: String,
    /// Reason for request
    pub reason: String,
    /// Timestamp
    pub timestamp: u64,
    /// Status
    pub status: RequestStatus,
    /// Responder (if approved/denied)
    pub responder: Option<Pid>,
    /// Response time
    pub response_time: Option<u64>,
}

/// Request status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestStatus {
    /// Pending approval
    Pending,
    /// Approved
    Approved,
    /// Denied
    Denied,
    /// Expired
    Expired,
}

impl RequestStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Expired => "expired",
        }
    }
}

/// Permission service configuration
#[derive(Debug, Clone)]
pub struct PermissionConfig {
    /// Request timeout in seconds
    pub request_timeout: u64,
    /// Max pending requests per process
    pub max_pending_requests: usize,
    /// Auto-approve low risk permissions
    pub auto_approve_low: bool,
    /// Audit all permission checks
    pub audit_all: bool,
}

impl Default for PermissionConfig {
    fn default() -> Self {
        Self {
            request_timeout: 300,
            max_pending_requests: 10,
            auto_approve_low: true,
            audit_all: false,
        }
    }
}

/// Permission service implementation
pub struct PermissionService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Permission configuration
    perm_config: PermissionConfig,
    /// Known permissions
    permissions: syro_service_common::service::Mutex<BTreeMap<String, Permission>>,
    /// Granted permissions (pid -> permission names)
    granted: syro_service_common::service::Mutex<BTreeMap<Pid, Vec<String>>>,
    /// Pending requests
    requests: syro_service_common::service::Mutex<Vec<PermissionRequest>>,
    /// Request counter
    req_counter: AtomicU64,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl PermissionService {
    /// Create a new permission service
    pub fn new() -> Self {
        let config = ServiceConfig::new("permission")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Permission Service")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(5000)
            .shutdown_timeout(3000);

        Self {
            id: "permission".to_string(),
            name: "Permission Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            perm_config: PermissionConfig::default(),
            permissions: syro_service_common::service::Mutex::new(BTreeMap::new()),
            granted: syro_service_common::service::Mutex::new(BTreeMap::new()),
            requests: syro_service_common::service::Mutex::new(Vec::new()),
            req_counter: AtomicU64::new(1),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/permission.toml
        self.perm_config = PermissionConfig::default();
        Ok(())
    }

    /// Register a permission
    pub fn register_permission(&self, perm: Permission) -> ServiceResult<()> {
        let mut permissions = self.permissions.lock();
        if permissions.contains_key(&perm.name) {
            return Err(ServiceError::AlreadyExists);
        }
        permissions.insert(perm.name.clone(), perm);
        log::debug!("Registered permission: {}", perm.name);
        Ok(())
    }

    /// Initialize default permissions
    pub fn init_defaults(&self) -> ServiceResult<()> {
        let perms = vec![
            Permission {
                name: "filesystem.read".to_string(),
                description: "Read files".to_string(),
                category: PermissionCategory::Filesystem,
                level: PermissionLevel::Low,
                default_allowed: true,
            },
            Permission {
                name: "filesystem.write".to_string(),
                description: "Write files".to_string(),
                category: PermissionCategory::Filesystem,
                level: PermissionLevel::Medium,
                default_allowed: false,
            },
            Permission {
                name: "network.connect".to_string(),
                description: "Connect to network".to_string(),
                category: PermissionCategory::Network,
                level: PermissionLevel::Medium,
                default_allowed: false,
            },
            Permission {
                name: "network.listen".to_string(),
                description: "Listen on network port".to_string(),
                category: PermissionCategory::Network,
                level: PermissionLevel::High,
                default_allowed: false,
            },
            Permission {
                name: "device.camera".to_string(),
                description: "Access camera".to_string(),
                category: PermissionCategory::Device,
                level: PermissionLevel::High,
                default_allowed: false,
            },
            Permission {
                name: "device.microphone".to_string(),
                description: "Access microphone".to_string(),
                category: PermissionCategory::Device,
                level: PermissionLevel::High,
                default_allowed: false,
            },
            Permission {
                name: "system.settings".to_string(),
                description: "Modify system settings".to_string(),
                category: PermissionCategory::System,
                level: PermissionLevel::High,
                default_allowed: false,
            },
            Permission {
                name: "system.process".to_string(),
                description: "Manage processes".to_string(),
                category: PermissionCategory::System,
                level: PermissionLevel::Critical,
                default_allowed: false,
            },
        ];

        let mut permissions = self.permissions.lock();
        for perm in perms {
            permissions.insert(perm.name.clone(), perm);
        }

        log::info!("Initialized {} default permissions", permissions.len());
        Ok(())
    }

    /// Check if a process has a permission
    pub fn check_permission(&self, pid: Pid, permission: &str) -> ServiceResult<bool> {
        // Check if permission exists
        let permissions = self.permissions.lock();
        let perm = permissions.get(permission)
            .ok_or(ServiceError::NotFound)?;

        // Check if granted
        let granted = self.granted.lock();
        if let Some(g) = granted.get(&pid) {
            if g.contains(&permission.to_string()) {
                // Audit if enabled
                if self.perm_config.audit_all {
                    log::info!("PERM: {} granted permission {} (granted)", pid, permission);
                }
                return Ok(true);
            }
        }

        // Check default
        if perm.default_allowed {
            // Audit if enabled
            if self.perm_config.audit_all {
                log::info!("PERM: {} granted permission {} (default)", pid, permission);
            }
            return Ok(true);
        }

        // Check auto-approve for low risk
        if self.perm_config.auto_approve_low && perm.level == PermissionLevel::Low {
            // Auto-grant
            self.grant_permission(pid, permission)?;
            log::info!("PERM: {} auto-granted permission {}", pid, permission);
            return Ok(true);
        }

        // Audit if enabled
        if self.perm_config.audit_all {
            log::warn!("PERM: {} denied permission {}", pid, permission);
        }

        Ok(false)
    }

    /// Grant a permission to a process
    pub fn grant_permission(&self, pid: Pid, permission: &str) -> ServiceResult<()> {
        // Check if permission exists
        let permissions = self.permissions.lock();
        if !permissions.contains_key(permission) {
            return Err(ServiceError::NotFound);
        }

        let mut granted = self.granted.lock();
        let entry = granted.entry(pid).or_insert_with(Vec::new);
        if !entry.contains(&permission.to_string()) {
            entry.push(permission.to_string());
        }

        log::debug!("Granted permission {} to process {}", permission, pid);
        Ok(())
    }

    /// Revoke a permission from a process
    pub fn revoke_permission(&self, pid: Pid, permission: &str) -> ServiceResult<()> {
        let mut granted = self.granted.lock();
        if let Some(g) = granted.get_mut(&pid) {
            g.retain(|p| p != permission);
            if g.is_empty() {
                granted.remove(&pid);
            }
            log::debug!("Revoked permission {} from process {}", permission, pid);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// List permissions for a process
    pub fn list_permissions(&self, pid: Pid) -> Vec<String> {
        self.granted.lock()
            .get(&pid)
            .cloned()
            .unwrap_or_default()
    }

    /// Request a permission
    pub fn request_permission(&self, pid: Pid, permission: &str, reason: &str) -> ServiceResult<u64> {
        // Check if permission exists
        let permissions = self.permissions.lock();
        let perm = permissions.get(permission)
            .ok_or(ServiceError::NotFound)?;

        // Check if already granted
        let granted = self.granted.lock();
        if let Some(g) = granted.get(&pid) {
            if g.contains(&permission.to_string()) {
                return Err(ServiceError::AlreadyExists);
            }
        }
        drop(granted);

        // Check pending requests
        let requests = self.requests.lock();
        let pending_count = requests.iter()
            .filter(|r| r.pid == pid && r.status == RequestStatus::Pending)
            .count();

        if pending_count >= self.perm_config.max_pending_requests {
            return Err(ServiceError::PermissionDenied);
        }

        // Create request
        let id = self.req_counter.fetch_add(1, Ordering::SeqCst);
        let request = PermissionRequest {
            id,
            pid,
            permission: permission.to_string(),
            reason: reason.to_string(),
            timestamp: syro_syscall::user::clock_get(0).unwrap_or(0),
            status: RequestStatus::Pending,
            responder: None,
            response_time: None,
        };

        drop(requests);
        let mut requests = self.requests.lock();
        requests.push(request);

        log::info!("Permission request {}: {} requested {} ({})", id, pid, permission, reason);
        Ok(id)
    }

    /// List pending requests
    pub fn list_pending_requests(&self) -> Vec<PermissionRequest> {
        self.requests.lock()
            .iter()
            .filter(|r| r.status == RequestStatus::Pending)
            .cloned()
            .collect()
    }

    /// Approve a request
    pub fn approve_request(&self, request_id: u64, responder: Pid) -> ServiceResult<()> {
        let mut requests = self.requests.lock();
        let request = requests.iter_mut()
            .find(|r| r.id == request_id)
            .ok_or(ServiceError::NotFound)?;

        if request.status != RequestStatus::Pending {
            return Err(ServiceError::InvalidArgument);
        }

        // Grant permission
        self.grant_permission(request.pid, &request.permission)?;

        request.status = RequestStatus::Approved;
        request.responder = Some(responder);
        request.response_time = Some(syro_syscall::user::clock_get(0).unwrap_or(0));

        log::info!("Permission request {} approved by {}", request_id, responder);
        Ok(())
    }

    /// Deny a request
    pub fn deny_request(&self, request_id: u64, responder: Pid) -> ServiceResult<()> {
        let mut requests = self.requests.lock();
        let request = requests.iter_mut()
            .find(|r| r.id == request_id)
            .ok_or(ServiceError::NotFound)?;

        if request.status != RequestStatus::Pending {
            return Err(ServiceError::InvalidArgument);
        }

        request.status = RequestStatus::Denied;
        request.responder = Some(responder);
        request.response_time = Some(syro_syscall::user::clock_get(0).unwrap_or(0));

        log::info!("Permission request {} denied by {}", request_id, responder);
        Ok(())
    }

    /// Cleanup expired requests
    pub fn cleanup_requests(&self) {
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        let timeout = self.perm_config.request_timeout * 1_000_000_000;

        let mut requests = self.requests.lock();
        let expired: Vec<usize> = requests.iter()
            .enumerate()
            .filter(|(_, r)| {
                r.status == RequestStatus::Pending
                    && now.saturating_sub(r.timestamp) > timeout
            })
            .map(|(i, _)| i)
            .collect();

        for i in expired.iter().rev() {
            if let Some(r) = requests.get_mut(*i) {
                r.status = RequestStatus::Expired;
            }
        }
    }

    /// Run the permission service main loop
    pub fn run(&self) {
        log::info!("Permission service running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Cleanup expired requests
            self.cleanup_requests();

            syro_std::thread::sleep(10000);
        }

        log::info!("Permission service stopping");
    }
}

impl Service for PermissionService {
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

        log::info!("Starting permission service...");

        *self.status.lock() = ServiceStatus::Starting;

        // Initialize default permissions
        if let Err(e) = self.init_defaults() {
            log::error!("Failed to initialize defaults: {:?}", e);
        }

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping permission service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: PermissionHealthCheck = PermissionHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Permission health check
struct PermissionHealthCheck;

impl HealthCheck for PermissionHealthCheck {
    fn name(&self) -> &str {
        "permission_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("permission") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Permission service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Permission service is not running")
    }
}

/// Global permission service instance
static PERMISSION_SERVICE: PermissionService = PermissionService::new();

/// Initialize the permission service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(PERMISSION_SERVICE))
}

/// Register a permission
pub fn register_permission(perm: Permission) -> ServiceResult<()> {
    PERMISSION_SERVICE.register_permission(perm)
}

/// Check permission
pub fn check_permission(pid: Pid, permission: &str) -> ServiceResult<bool> {
    PERMISSION_SERVICE.check_permission(pid, permission)
}

/// Grant permission
pub fn grant_permission(pid: Pid, permission: &str) -> ServiceResult<()> {
    PERMISSION_SERVICE.grant_permission(pid, permission)
}

/// Revoke permission
pub fn revoke_permission(pid: Pid, permission: &str) -> ServiceResult<()> {
    PERMISSION_SERVICE.revoke_permission(pid, permission)
}

/// List permissions
pub fn list_permissions(pid: Pid) -> Vec<String> {
    PERMISSION_SERVICE.list_permissions(pid)
}

/// Request permission
pub fn request_permission(pid: Pid, permission: &str, reason: &str) -> ServiceResult<u64> {
    PERMISSION_SERVICE.request_permission(pid, permission, reason)
}

/// List pending requests
pub fn list_pending_requests() -> Vec<PermissionRequest> {
    PERMISSION_SERVICE.list_pending_requests()
}

/// Approve request
pub fn approve_request(request_id: u64, responder: Pid) -> ServiceResult<()> {
    PERMISSION_SERVICE.approve_request(request_id, responder)
}

/// Deny request
pub fn deny_request(request_id: u64, responder: Pid) -> ServiceResult<()> {
    PERMISSION_SERVICE.deny_request(request_id, responder)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Permission Service v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize permission service: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("permission") {
        log::error!("Failed to start permission service: {:?}", e);
        return 1;
    }

    log::info!("Permission service started successfully");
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