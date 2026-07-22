//! Syro OS User Manager
//!
//! This service manages users and groups including:
//! - User account creation and deletion
//! - Group management
//! - Password management
//! - User permissions and capabilities
//! - User session tracking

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

use syro_abi::{Uid, Gid};
use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

/// User information
#[derive(Debug, Clone)]
pub struct UserInfo {
    /// User ID
    pub uid: Uid,
    /// Username
    pub username: String,
    /// Full name
    pub full_name: String,
    /// Home directory
    pub home_dir: String,
    /// Shell
    pub shell: String,
    /// Primary group ID
    pub gid: Gid,
    /// Supplementary groups
    pub groups: Vec<Gid>,
    /// User enabled
    pub enabled: bool,
    /// Account locked
    pub locked: bool,
    /// Last login time
    pub last_login: u64,
    /// Created time
    pub created_at: u64,
    /// Modified time
    pub modified_at: u64,
}

impl UserInfo {
    /// Create a new user
    pub fn new(username: &str, uid: Uid, gid: Gid) -> Self {
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        Self {
            uid,
            username: username.to_string(),
            full_name: username.to_string(),
            home_dir: format!("/home/{}", username),
            shell: "/bin/syro-sh".to_string(),
            gid,
            groups: Vec::new(),
            enabled: true,
            locked: false,
            last_login: 0,
            created_at: now,
            modified_at: now,
        }
    }

    /// Check if the user is active
    pub fn is_active(&self) -> bool {
        self.enabled && !self.locked
    }
}

/// Group information
#[derive(Debug, Clone)]
pub struct GroupInfo {
    /// Group ID
    pub gid: Gid,
    /// Group name
    pub name: String,
    /// Members (usernames)
    pub members: Vec<String>,
    /// Created time
    pub created_at: u64,
    /// Modified time
    pub modified_at: u64,
}

impl GroupInfo {
    /// Create a new group
    pub fn new(name: &str, gid: Gid) -> Self {
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        Self {
            gid,
            name: name.to_string(),
            members: Vec::new(),
            created_at: now,
            modified_at: now,
        }
    }

    /// Add a member
    pub fn add_member(&mut self, username: &str) {
        if !self.members.contains(&username.to_string()) {
            self.members.push(username.to_string());
            self.modified_at = syro_syscall::user::clock_get(0).unwrap_or(0);
        }
    }

    /// Remove a member
    pub fn remove_member(&mut self, username: &str) {
        self.members.retain(|m| m != username);
        self.modified_at = syro_syscall::user::clock_get(0).unwrap_or(0);
    }

    /// Check if a user is a member
    pub fn has_member(&self, username: &str) -> bool {
        self.members.contains(&username.to_string())
    }
}

/// User manager service implementation
pub struct UserManagerService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Users map (username -> UserInfo)
    users: syro_service_common::service::Mutex<BTreeMap<String, UserInfo>>,
    /// Users by UID
    users_by_uid: syro_service_common::service::Mutex<BTreeMap<Uid, String>>,
    /// Groups map (groupname -> GroupInfo)
    groups: syro_service_common::service::Mutex<BTreeMap<String, GroupInfo>>,
    /// Groups by GID
    groups_by_gid: syro_service_common::service::Mutex<BTreeMap<Gid, String>>,
    /// Next UID
    next_uid: AtomicU64,
    /// Next GID
    next_gid: AtomicU64,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl UserManagerService {
    /// Create a new user manager service
    pub fn new() -> Self {
        let config = ServiceConfig::new("user-manager")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS User Manager")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(5000)
            .shutdown_timeout(3000);

        Self {
            id: "user-manager".to_string(),
            name: "User Manager".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            users: syro_service_common::service::Mutex::new(BTreeMap::new()),
            users_by_uid: syro_service_common::service::Mutex::new(BTreeMap::new()),
            groups: syro_service_common::service::Mutex::new(BTreeMap::new()),
            groups_by_gid: syro_service_common::service::Mutex::new(BTreeMap::new()),
            next_uid: AtomicU64::new(1000),
            next_gid: AtomicU64::new(1000),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/user-manager.toml
        Ok(())
    }

    /// Initialize default users and groups
    pub fn init_defaults(&self) -> ServiceResult<()> {
        let mut users = self.users.lock();
        let mut users_by_uid = self.users_by_uid.lock();
        let mut groups = self.groups.lock();
        let mut groups_by_gid = self.groups_by_gid.lock();

        // Create root user
        let root = UserInfo::new("root", 0, 0);
        users.insert("root".to_string(), root.clone());
        users_by_uid.insert(0, "root".to_string());

        // Create root group
        let root_group = GroupInfo::new("root", 0);
        groups.insert("root".to_string(), root_group);
        groups_by_gid.insert(0, "root".to_string());

        log::info!("Initialized default user: root");
        Ok(())
    }

    /// Create a user
    pub fn create_user(&self, username: &str, password: &str, uid: Option<Uid>) -> ServiceResult<UserInfo> {
        let mut users = self.users.lock();
        let mut users_by_uid = self.users_by_uid.lock();

        // Check if user exists
        if users.contains_key(username) {
            return Err(ServiceError::AlreadyExists);
        }

        // Get UID
        let uid = uid.unwrap_or_else(|| {
            self.next_uid.fetch_add(1, Ordering::SeqCst) as Uid
        });

        // Check if UID is in use
        if users_by_uid.contains_key(&uid) {
            return Err(ServiceError::AlreadyExists);
        }

        // Create user
        let gid = uid; // Default: same as UID
        let mut user = UserInfo::new(username, uid, gid);

        // Set password (simplified)
        if !password.is_empty() {
            // In real implementation, hash the password
            user.modified_at = syro_syscall::user::clock_get(0).unwrap_or(0);
        }

        // Create user's group
        let mut groups = self.groups.lock();
        let mut groups_by_gid = self.groups_by_gid.lock();

        let group = GroupInfo::new(username, gid);
        groups.insert(username.to_string(), group);
        groups_by_gid.insert(gid, username.to_string());

        // Add user to group
        if let Some(group) = groups.get_mut(username) {
            group.add_member(username);
        }

        // Store user
        users.insert(username.to_string(), user.clone());
        users_by_uid.insert(uid, username.to_string());

        log::info!("Created user {} (UID: {})", username, uid);
        Ok(user)
    }

    /// Delete a user
    pub fn delete_user(&self, username: &str) -> ServiceResult<()> {
        let mut users = self.users.lock();
        let mut users_by_uid = self.users_by_uid.lock();

        // Check if user exists
        let user = users.remove(username).ok_or(ServiceError::NotFound)?;

        // Remove from UID map
        users_by_uid.remove(&user.uid);

        // Remove user from groups
        let mut groups = self.groups.lock();
        for group in groups.values_mut() {
            group.remove_member(username);
        }

        // Delete user's group
        groups.remove(username);

        log::info!("Deleted user {}", username);
        Ok(())
    }

    /// Get a user by username
    pub fn get_user(&self, username: &str) -> Option<UserInfo> {
        self.users.lock().get(username).cloned()
    }

    /// Get a user by UID
    pub fn get_user_by_uid(&self, uid: Uid) -> Option<UserInfo> {
        let users_by_uid = self.users_by_uid.lock();
        let username = users_by_uid.get(&uid)?;
        self.users.lock().get(username).cloned()
    }

    /// Get all users
    pub fn get_all_users(&self) -> Vec<UserInfo> {
        self.users.lock().values().cloned().collect()
    }

    /// Update user
    pub fn update_user(&self, username: &str, user: UserInfo) -> ServiceResult<()> {
        let mut users = self.users.lock();
        let mut users_by_uid = self.users_by_uid.lock();

        if !users.contains_key(username) {
            return Err(ServiceError::NotFound);
        }

        // Remove old UID mapping if changed
        let old_uid = users.get(username).unwrap().uid;
        if old_uid != user.uid {
            users_by_uid.remove(&old_uid);
            users_by_uid.insert(user.uid, username.to_string());
        }

        users.insert(username.to_string(), user);
        Ok(())
    }

    /// Create a group
    pub fn create_group(&self, name: &str, gid: Option<Gid>) -> ServiceResult<GroupInfo> {
        let mut groups = self.groups.lock();
        let mut groups_by_gid = self.groups_by_gid.lock();

        // Check if group exists
        if groups.contains_key(name) {
            return Err(ServiceError::AlreadyExists);
        }

        // Get GID
        let gid = gid.unwrap_or_else(|| {
            self.next_gid.fetch_add(1, Ordering::SeqCst) as Gid
        });

        // Check if GID is in use
        if groups_by_gid.contains_key(&gid) {
            return Err(ServiceError::AlreadyExists);
        }

        // Create group
        let group = GroupInfo::new(name, gid);
        groups.insert(name.to_string(), group.clone());
        groups_by_gid.insert(gid, name.to_string());

        log::info!("Created group {} (GID: {})", name, gid);
        Ok(group)
    }

    /// Delete a group
    pub fn delete_group(&self, name: &str) -> ServiceResult<()> {
        let mut groups = self.groups.lock();
        let mut groups_by_gid = self.groups_by_gid.lock();

        let group = groups.remove(name).ok_or(ServiceError::NotFound)?;
        groups_by_gid.remove(&group.gid);

        log::info!("Deleted group {}", name);
        Ok(())
    }

    /// Get a group by name
    pub fn get_group(&self, name: &str) -> Option<GroupInfo> {
        self.groups.lock().get(name).cloned()
    }

    /// Get a group by GID
    pub fn get_group_by_gid(&self, gid: Gid) -> Option<GroupInfo> {
        let groups_by_gid = self.groups_by_gid.lock();
        let name = groups_by_gid.get(&gid)?;
        self.groups.lock().get(name).cloned()
    }

    /// Get all groups
    pub fn get_all_groups(&self) -> Vec<GroupInfo> {
        self.groups.lock().values().cloned().collect()
    }

    /// Add user to group
    pub fn add_user_to_group(&self, username: &str, groupname: &str) -> ServiceResult<()> {
        // Check if user exists
        if !self.users.lock().contains_key(username) {
            return Err(ServiceError::NotFound);
        }

        let mut groups = self.groups.lock();
        if let Some(group) = groups.get_mut(groupname) {
            group.add_member(username);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Remove user from group
    pub fn remove_user_from_group(&self, username: &str, groupname: &str) -> ServiceResult<()> {
        let mut groups = self.groups.lock();
        if let Some(group) = groups.get_mut(groupname) {
            group.remove_member(username);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Get user's groups
    pub fn get_user_groups(&self, username: &str) -> ServiceResult<Vec<GroupInfo>> {
        if !self.users.lock().contains_key(username) {
            return Err(ServiceError::NotFound);
        }

        let groups = self.groups.lock();
        let user_groups: Vec<GroupInfo> = groups
            .values()
            .filter(|g| g.has_member(username))
            .cloned()
            .collect();

        Ok(user_groups)
    }

    /// Run the user manager main loop
    pub fn run(&self) {
        log::info!("User manager running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Check for expired sessions
            // TODO: Implement session cleanup

            syro_std::thread::sleep(10000);
        }

        log::info!("User manager stopping");
    }
}

impl Service for UserManagerService {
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

        log::info!("Starting user manager...");

        *self.status.lock() = ServiceStatus::Starting;

        // Initialize defaults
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

        log::info!("Stopping user manager...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: UserManagerHealthCheck = UserManagerHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// User manager health check
struct UserManagerHealthCheck;

impl HealthCheck for UserManagerHealthCheck {
    fn name(&self) -> &str {
        "user_manager_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("user-manager") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("User manager is healthy");
            }
        }
        HealthCheckResult::unhealthy("User manager is not running")
    }
}

/// Global user manager instance
static USER_MANAGER_SERVICE: UserManagerService = UserManagerService::new();

/// Initialize the user manager
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(USER_MANAGER_SERVICE))
}

/// Create a user
pub fn create_user(username: &str, password: &str, uid: Option<Uid>) -> ServiceResult<UserInfo> {
    USER_MANAGER_SERVICE.create_user(username, password, uid)
}

/// Delete a user
pub fn delete_user(username: &str) -> ServiceResult<()> {
    USER_MANAGER_SERVICE.delete_user(username)
}

/// Get a user
pub fn get_user(username: &str) -> Option<UserInfo> {
    USER_MANAGER_SERVICE.get_user(username)
}

/// Get user by UID
pub fn get_user_by_uid(uid: Uid) -> Option<UserInfo> {
    USER_MANAGER_SERVICE.get_user_by_uid(uid)
}

/// Get all users
pub fn get_all_users() -> Vec<UserInfo> {
    USER_MANAGER_SERVICE.get_all_users()
}

/// Create a group
pub fn create_group(name: &str, gid: Option<Gid>) -> ServiceResult<GroupInfo> {
    USER_MANAGER_SERVICE.create_group(name, gid)
}

/// Delete a group
pub fn delete_group(name: &str) -> ServiceResult<()> {
    USER_MANAGER_SERVICE.delete_group(name)
}

/// Get a group
pub fn get_group(name: &str) -> Option<GroupInfo> {
    USER_MANAGER_SERVICE.get_group(name)
}

/// Get all groups
pub fn get_all_groups() -> Vec<GroupInfo> {
    USER_MANAGER_SERVICE.get_all_groups()
}

/// Add user to group
pub fn add_user_to_group(username: &str, groupname: &str) -> ServiceResult<()> {
    USER_MANAGER_SERVICE.add_user_to_group(username, groupname)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS User Manager v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize user manager: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("user-manager") {
        log::error!("Failed to start user manager: {:?}", e);
        return 1;
    }

    log::info!("User manager started successfully");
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