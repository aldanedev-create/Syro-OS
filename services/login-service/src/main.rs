//! Syro OS Login Service
//!
//! This service manages user authentication and sessions including:
//! - User authentication (password, biometric, etc.)
//! - Session creation and management
//! - User account management
//! - Permission and capability management
//! - Audit logging for security events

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

use syro_abi::{Pid, Uid, Gid};
use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

/// User account
#[derive(Debug, Clone)]
pub struct UserAccount {
    /// User ID
    pub uid: Uid,
    /// Group ID
    pub gid: Gid,
    /// Username
    pub username: String,
    /// Full name
    pub full_name: String,
    /// Home directory
    pub home_dir: String,
    /// Shell
    pub shell: String,
    /// Password hash (argon2)
    pub password_hash: String,
    /// Salt
    pub salt: String,
    /// Account enabled
    pub enabled: bool,
    /// Locked flag
    pub locked: bool,
    /// Failed login attempts
    pub failed_attempts: u32,
    /// Last login time
    pub last_login: u64,
    /// Created time
    pub created_at: u64,
    /// Modified time
    pub modified_at: u64,
}

impl UserAccount {
    /// Create a new user account
    pub fn new(username: &str, uid: Uid, gid: Gid) -> Self {
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        Self {
            uid,
            gid,
            username: username.to_string(),
            full_name: username.to_string(),
            home_dir: format!("/home/{}", username),
            shell: "/bin/syro-sh".to_string(),
            password_hash: String::new(),
            salt: String::new(),
            enabled: true,
            locked: false,
            failed_attempts: 0,
            last_login: 0,
            created_at: now,
            modified_at: now,
        }
    }

    /// Set the password
    pub fn set_password(&mut self, password: &str) -> ServiceResult<()> {
        // Generate salt
        let salt = self.generate_salt();
        // Hash password with argon2
        let hash = self.hash_password(password, &salt)?;
        self.password_hash = hash;
        self.salt = salt;
        self.modified_at = syro_syscall::user::clock_get(0).unwrap_or(0);
        Ok(())
    }

    /// Verify password
    pub fn verify_password(&self, password: &str) -> ServiceResult<bool> {
        if self.password_hash.is_empty() {
            return Ok(false);
        }
        let hash = self.hash_password(password, &self.salt)?;
        Ok(hash == self.password_hash)
    }

    /// Generate salt
    fn generate_salt(&self) -> String {
        // Simple salt generation for now
        // In production, use proper random salt
        use core::fmt::Write;
        let mut salt = String::with_capacity(32);
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        let pid = syro_std::sys::getpid();
        write!(&mut salt, "{:016x}{:08x}", now, pid).unwrap();
        salt
    }

    /// Hash password with argon2
    fn hash_password(&self, password: &str, salt: &str) -> ServiceResult<String> {
        // This is a simplified version - in production use proper argon2
        // For now, we use a simple hash for demonstration
        use core::fmt::Write;
        let mut hash = String::with_capacity(64);
        let combined = format!("{}{}{}", password, salt, self.username);
        let bytes = combined.as_bytes();
        let mut h = 0u64;
        for b in bytes {
            h = h.rotate_left(7) ^ (*b as u64);
        }
        write!(&mut hash, "{:016x}", h).unwrap();
        Ok(hash)
    }

    /// Check if the account is active
    pub fn is_active(&self) -> bool {
        self.enabled && !self.locked
    }

    /// Record a failed login attempt
    pub fn record_failed_attempt(&mut self) {
        self.failed_attempts += 1;
        if self.failed_attempts >= 5 {
            self.locked = true;
        }
        self.modified_at = syro_syscall::user::clock_get(0).unwrap_or(0);
    }

    /// Record a successful login
    pub fn record_successful_login(&mut self) {
        self.failed_attempts = 0;
        self.last_login = syro_syscall::user::clock_get(0).unwrap_or(0);
        self.modified_at = self.last_login;
    }
}

/// Session information
#[derive(Debug, Clone)]
pub struct Session {
    /// Session ID
    pub id: u64,
    /// User ID
    pub uid: Uid,
    /// Username
    pub username: String,
    /// Display (for GUI sessions)
    pub display: String,
    /// Session type
    pub session_type: SessionType,
    /// Start time
    pub start_time: u64,
    /// Last activity time
    pub last_activity: u64,
    /// Active flag
    pub active: bool,
    /// Locked flag
    pub locked: bool,
    /// Session data
    pub data: Vec<u8>,
}

impl Session {
    /// Create a new session
    pub fn new(uid: Uid, username: &str, session_type: SessionType) -> Self {
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        let id = now ^ ((uid as u64) << 32);
        Self {
            id,
            uid,
            username: username.to_string(),
            display: String::new(),
            session_type,
            start_time: now,
            last_activity: now,
            active: true,
            locked: false,
            data: Vec::new(),
        }
    }

    /// Set the display
    pub fn with_display(mut self, display: &str) -> Self {
        self.display = display.to_string();
        self
    }

    /// Update activity time
    pub fn update_activity(&mut self) {
        self.last_activity = syro_syscall::user::clock_get(0).unwrap_or(0);
    }

    /// Lock the session
    pub fn lock(&mut self) {
        self.locked = true;
    }

    /// Unlock the session
    pub fn unlock(&mut self) {
        self.locked = false;
        self.update_activity();
    }

    /// Check if the session is active
    pub fn is_active(&self) -> bool {
        self.active && !self.locked
    }
}

/// Session type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionType {
    /// Console session (TTY)
    Console,
    /// Graphical session (GUI)
    Graphical,
    /// Remote session (SSH, etc.)
    Remote,
    /// System session (background)
    System,
}

impl SessionType {
    /// Get the session type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Console => "console",
            Self::Graphical => "graphical",
            Self::Remote => "remote",
            Self::System => "system",
        }
    }

    /// Get the session type from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "console" => Some(Self::Console),
            "graphical" => Some(Self::Graphical),
            "remote" => Some(Self::Remote),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

/// Authentication result
#[derive(Debug, Clone)]
pub struct AuthResult {
    /// Authentication success
    pub success: bool,
    /// User ID (if success)
    pub uid: Option<Uid>,
    /// Username
    pub username: String,
    /// Session ID (if success)
    pub session_id: Option<u64>,
    /// Error message (if failure)
    pub error_message: Option<String>,
}

/// Login service configuration
#[derive(Debug, Clone)]
pub struct LoginConfig {
    /// Maximum failed attempts before lockout
    pub max_failed_attempts: u32,
    /// Lockout duration in seconds
    pub lockout_duration: u64,
    /// Session timeout in seconds (0 = no timeout)
    pub session_timeout: u64,
    /// Allow root login
    pub allow_root_login: bool,
    /// Require password for root
    pub require_root_password: bool,
}

impl Default for LoginConfig {
    fn default() -> Self {
        Self {
            max_failed_attempts: 5,
            lockout_duration: 300,
            session_timeout: 0,
            allow_root_login: true,
            require_root_password: true,
        }
    }
}

/// Login service implementation
pub struct LoginService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Login configuration
    login_config: LoginConfig,
    /// User accounts
    users: syro_service_common::service::Mutex<BTreeMap<String, UserAccount>>,
    /// Active sessions
    sessions: syro_service_common::service::Mutex<BTreeMap<u64, Session>>,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
    /// Session ID counter
    session_counter: AtomicU64,
}

impl LoginService {
    /// Create a new login service
    pub fn new() -> Self {
        let config = ServiceConfig::new("login")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Login Service")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(5000)
            .shutdown_timeout(3000);

        Self {
            id: "login".to_string(),
            name: "Login Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            login_config: LoginConfig::default(),
            users: syro_service_common::service::Mutex::new(BTreeMap::new()),
            sessions: syro_service_common::service::Mutex::new(BTreeMap::new()),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
            session_counter: AtomicU64::new(1000),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/login.toml
        // For now, use default configuration
        self.login_config = LoginConfig::default();
        Ok(())
    }

    /// Initialize default users
    pub fn init_default_users(&self) -> ServiceResult<()> {
        let mut users = self.users.lock();

        // Create root user
        let mut root = UserAccount::new("root", 0, 0);
        root.full_name = "Root User".to_string();
        root.home_dir = "/root".to_string();
        root.set_password("root")?;
        users.insert("root".to_string(), root);

        // Create guest user
        let mut guest = UserAccount::new("guest", 1000, 1000);
        guest.full_name = "Guest User".to_string();
        guest.set_password("guest")?;
        users.insert("guest".to_string(), guest);

        log::info!("Initialized default users: root, guest");
        Ok(())
    }

    /// Authenticate a user
    pub fn authenticate(&self, username: &str, password: &str) -> AuthResult {
        let mut users = self.users.lock();

        // Check if user exists
        let user = match users.get_mut(username) {
            Some(u) => u,
            None => {
                return AuthResult {
                    success: false,
                    uid: None,
                    username: username.to_string(),
                    session_id: None,
                    error_message: Some("User not found".to_string()),
                };
            }
        };

        // Check if account is active
        if !user.is_active() {
            return AuthResult {
                success: false,
                uid: None,
                username: username.to_string(),
                session_id: None,
                error_message: Some("Account locked or disabled".to_string()),
            };
        }

        // Verify password
        match user.verify_password(password) {
            Ok(true) => {
                user.record_successful_login();
                log::info!("User {} authenticated successfully", username);
                AuthResult {
                    success: true,
                    uid: Some(user.uid),
                    username: username.to_string(),
                    session_id: None,
                    error_message: None,
                }
            }
            Ok(false) => {
                user.record_failed_attempt();
                log::warn!("User {} failed authentication", username);
                AuthResult {
                    success: false,
                    uid: None,
                    username: username.to_string(),
                    session_id: None,
                    error_message: Some("Invalid password".to_string()),
                }
            }
            Err(e) => {
                log::error!("Authentication error for {}: {:?}", username, e);
                AuthResult {
                    success: false,
                    uid: None,
                    username: username.to_string(),
                    session_id: None,
                    error_message: Some("Authentication error".to_string()),
                }
            }
        }
    }

    /// Create a session
    pub fn create_session(&self, uid: Uid, username: &str, session_type: SessionType) -> ServiceResult<Session> {
        // Create session
        let session_id = self.session_counter.fetch_add(1, Ordering::SeqCst);
        let mut session = Session::new(uid, username, session_type);
        session.id = session_id;

        // Store session
        let mut sessions = self.sessions.lock();
        sessions.insert(session_id, session.clone());

        log::info!("Created session {} for user {}", session_id, username);
        Ok(session)
    }

    /// Destroy a session
    pub fn destroy_session(&self, session_id: u64) -> ServiceResult<()> {
        let mut sessions = self.sessions.lock();
        if sessions.remove(&session_id).is_some() {
            log::info!("Destroyed session {}", session_id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Get a session by ID
    pub fn get_session(&self, session_id: u64) -> Option<Session> {
        self.sessions.lock().get(&session_id).cloned()
    }

    /// Get all sessions for a user
    pub fn get_user_sessions(&self, username: &str) -> Vec<Session> {
        self.sessions.lock()
            .values()
            .filter(|s| s.username == username)
            .cloned()
            .collect()
    }

    /// Get all active sessions
    pub fn get_active_sessions(&self) -> Vec<Session> {
        self.sessions.lock()
            .values()
            .filter(|s| s.is_active())
            .cloned()
            .collect()
    }

    /// Lock a session
    pub fn lock_session(&self, session_id: u64) -> ServiceResult<()> {
        let mut sessions = self.sessions.lock();
        if let Some(session) = sessions.get_mut(&session_id) {
            session.lock();
            log::debug!("Locked session {}", session_id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Unlock a session
    pub fn unlock_session(&self, session_id: u64, password: &str) -> ServiceResult<()> {
        let sessions = self.sessions.lock();
        let session = sessions.get(&session_id).ok_or(ServiceError::NotFound)?;

        // Verify the user's password
        let users = self.users.lock();
        let user = users.get(&session.username).ok_or(ServiceError::NotFound)?;

        if !user.verify_password(password).unwrap_or(false) {
            return Err(ServiceError::PermissionDenied);
        }

        drop(users);
        let mut sessions = self.sessions.lock();
        if let Some(session) = sessions.get_mut(&session_id) {
            session.unlock();
            log::debug!("Unlocked session {}", session_id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Get user account
    pub fn get_user(&self, username: &str) -> Option<UserAccount> {
        self.users.lock().get(username).cloned()
    }

    /// Get user by UID
    pub fn get_user_by_uid(&self, uid: Uid) -> Option<UserAccount> {
        self.users.lock()
            .values()
            .find(|u| u.uid == uid)
            .cloned()
    }

    /// List all users
    pub fn list_users(&self) -> Vec<UserAccount> {
        self.users.lock().values().cloned().collect()
    }

    /// Create a new user
    pub fn create_user(&self, username: &str, password: &str, uid: Option<Uid>) -> ServiceResult<UserAccount> {
        let mut users = self.users.lock();

        // Check if user already exists
        if users.contains_key(username) {
            return Err(ServiceError::AlreadyExists);
        }

        // Find next available UID if not specified
        let uid = uid.unwrap_or_else(|| {
            let max_uid = users.values().map(|u| u.uid).max().unwrap_or(1000);
            max_uid + 1
        });

        // Create user account
        let mut user = UserAccount::new(username, uid, uid);
        user.set_password(password)?;

        users.insert(username.to_string(), user.clone());
        log::info!("Created user {}", username);
        Ok(user)
    }

    /// Delete a user
    pub fn delete_user(&self, username: &str) -> ServiceResult<()> {
        let mut users = self.users.lock();
        if users.remove(username).is_some() {
            log::info!("Deleted user {}", username);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Update user password
    pub fn update_password(&self, username: &str, new_password: &str) -> ServiceResult<()> {
        let mut users = self.users.lock();
        if let Some(user) = users.get_mut(username) {
            user.set_password(new_password)?;
            log::info!("Updated password for user {}", username);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Run the login service main loop
    pub fn run(&self) {
        log::info!("Login service running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Check for expired sessions
            self.cleanup_expired_sessions();

            // Check for idle sessions
            self.check_idle_sessions();

            syro_std::thread::sleep(1000);
        }

        log::info!("Login service stopping");
    }

    /// Clean up expired sessions
    fn cleanup_expired_sessions(&self) {
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        let timeout = self.login_config.session_timeout;

        if timeout == 0 {
            return;
        }

        let mut sessions = self.sessions.lock();
        let expired: Vec<u64> = sessions
            .iter()
            .filter(|(_, s)| {
                let idle_time = now.saturating_sub(s.last_activity) / 1_000_000_000;
                idle_time > timeout && s.is_active()
            })
            .map(|(id, _)| *id)
            .collect();

        for id in expired {
            if let Some(session) = sessions.remove(&id) {
                log::info!("Session {} expired for user {}", id, session.username);
            }
        }
    }

    /// Check idle sessions and lock them if needed
    fn check_idle_sessions(&self) {
        // TODO: Implement idle session locking
    }

    /// Log authentication event to audit
    fn audit_auth_event(&self, username: &str, success: bool) {
        if success {
            log::info!("AUTH: User {} logged in", username);
        } else {
            log::warn!("AUTH: Failed login attempt for user {}", username);
        }
    }
}

impl Service for LoginService {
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

        log::info!("Starting login service...");

        *self.status.lock() = ServiceStatus::Starting;

        // Load configuration
        // In a real implementation, we'd load from file

        // Initialize default users
        if let Err(e) = self.init_default_users() {
            log::error!("Failed to initialize default users: {:?}", e);
        }

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        // Start the main loop
        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping login service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        // Destroy all sessions
        let sessions = self.sessions.lock();
        let ids: Vec<u64> = sessions.keys().copied().collect();
        drop(sessions);
        for id in ids {
            let _ = self.destroy_session(id);
        }

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: LoginHealthCheck = LoginHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Login health check
struct LoginHealthCheck;

impl HealthCheck for LoginHealthCheck {
    fn name(&self) -> &str {
        "login_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("login") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Login service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Login service is not running")
    }
}

/// Global login service instance
static LOGIN_SERVICE: LoginService = LoginService::new();

/// Initialize the login service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(LOGIN_SERVICE))
}

/// Authenticate a user
pub fn authenticate(username: &str, password: &str) -> AuthResult {
    LOGIN_SERVICE.authenticate(username, password)
}

/// Create a session
pub fn create_session(uid: Uid, username: &str, session_type: SessionType) -> ServiceResult<Session> {
    LOGIN_SERVICE.create_session(uid, username, session_type)
}

/// Destroy a session
pub fn destroy_session(session_id: u64) -> ServiceResult<()> {
    LOGIN_SERVICE.destroy_session(session_id)
}

/// Get a session
pub fn get_session(session_id: u64) -> Option<Session> {
    LOGIN_SERVICE.get_session(session_id)
}

/// Lock a session
pub fn lock_session(session_id: u64) -> ServiceResult<()> {
    LOGIN_SERVICE.lock_session(session_id)
}

/// Unlock a session
pub fn unlock_session(session_id: u64, password: &str) -> ServiceResult<()> {
    LOGIN_SERVICE.unlock_session(session_id, password)
}

/// Get user account
pub fn get_user(username: &str) -> Option<UserAccount> {
    LOGIN_SERVICE.get_user(username)
}

/// Create a new user
pub fn create_user(username: &str, password: &str, uid: Option<Uid>) -> ServiceResult<UserAccount> {
    LOGIN_SERVICE.create_user(username, password, uid)
}

/// Delete a user
pub fn delete_user(username: &str) -> ServiceResult<()> {
    LOGIN_SERVICE.delete_user(username)
}

/// Update user password
pub fn update_password(username: &str, new_password: &str) -> ServiceResult<()> {
    LOGIN_SERVICE.update_password(username, new_password)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    // Initialize logging
    log::info!("Syro OS Login Service v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize login service: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("login") {
        log::error!("Failed to start login service: {:?}", e);
        return 1;
    }

    log::info!("Login service started successfully");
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