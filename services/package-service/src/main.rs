//! Syro OS Package Service
//!
//! This service manages application packages including:
//! - Package installation, update, and removal
//! - Package verification (signatures and hashes)
//! - Package repository management
//! - Dependency resolution
//! - Transaction management
//! - Rollback support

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

use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

/// Package information
#[derive(Debug, Clone)]
pub struct Package {
    /// Package ID (unique)
    pub id: String,
    /// Package name
    pub name: String,
    /// Version
    pub version: String,
    /// Description
    pub description: String,
    /// Author
    pub author: String,
    /// License
    pub license: String,
    /// Dependencies (package IDs)
    pub dependencies: Vec<String>,
    /// Required permissions
    pub permissions: Vec<String>,
    /// File hash (SHA256)
    pub file_hash: String,
    /// Signature (Ed25519)
    pub signature: String,
    /// Package size in bytes
    pub size: u64,
    /// Install path
    pub install_path: String,
    /// Installed flag
    pub installed: bool,
    /// Install time
    pub install_time: u64,
}

impl Package {
    /// Create a new package
    pub fn new(id: &str, name: &str, version: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            version: version.to_string(),
            description: String::new(),
            author: String::new(),
            license: "MIT".to_string(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
            file_hash: String::new(),
            signature: String::new(),
            size: 0,
            install_path: format!("/apps/{}", id),
            installed: false,
            install_time: 0,
        }
    }

    /// Check if the package is valid
    pub fn is_valid(&self) -> bool {
        !self.id.is_empty()
            && !self.name.is_empty()
            && !self.version.is_empty()
    }

    /// Check if the package is installed
    pub fn is_installed(&self) -> bool {
        self.installed
    }
}

/// Package repository
#[derive(Debug, Clone)]
pub struct Repository {
    /// Repository name
    pub name: String,
    /// Repository URL
    pub url: String,
    /// Repository key (public)
    pub public_key: String,
    /// Enabled flag
    pub enabled: bool,
    /// Package list
    pub packages: Vec<Package>,
    /// Last update time
    pub last_update: u64,
}

impl Repository {
    /// Create a new repository
    pub fn new(name: &str, url: &str) -> Self {
        Self {
            name: name.to_string(),
            url: url.to_string(),
            public_key: String::new(),
            enabled: true,
            packages: Vec::new(),
            last_update: 0,
        }
    }
}

/// Package transaction
#[derive(Debug, Clone)]
pub struct Transaction {
    /// Transaction ID
    pub id: u64,
    /// Transaction type
    pub trans_type: TransactionType,
    /// Package IDs
    pub package_ids: Vec<String>,
    /// Status
    pub status: TransactionStatus,
    /// Start time
    pub start_time: u64,
    /// End time
    pub end_time: u64,
    /// Error message (if failed)
    pub error: Option<String>,
}

/// Transaction type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionType {
    /// Install packages
    Install,
    /// Remove packages
    Remove,
    /// Update packages
    Update,
    /// Rollback
    Rollback,
}

impl TransactionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Remove => "remove",
            Self::Update => "update",
            Self::Rollback => "rollback",
        }
    }
}

/// Transaction status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionStatus {
    /// Pending
    Pending,
    /// In progress
    InProgress,
    /// Completed
    Completed,
    /// Failed
    Failed,
    /// Rolled back
    RolledBack,
}

impl TransactionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::RolledBack => "rolled_back",
        }
    }
}

/// Package service configuration
#[derive(Debug, Clone)]
pub struct PackageConfig {
    /// Install directory
    pub install_dir: String,
    /// Repository directory
    pub repo_dir: String,
    /// Max transactions
    pub max_transactions: usize,
    /// Enable signature verification
    pub verify_signatures: bool,
    /// Auto-update interval in seconds (0 = disabled)
    pub auto_update_interval: u64,
}

impl Default for PackageConfig {
    fn default() -> Self {
        Self {
            install_dir: "/apps".to_string(),
            repo_dir: "/etc/syro/repos".to_string(),
            max_transactions: 50,
            verify_signatures: true,
            auto_update_interval: 86400, // 24 hours
        }
    }
}

/// Package service implementation
pub struct PackageService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Package configuration
    package_config: PackageConfig,
    /// Installed packages
    packages: syro_service_common::service::Mutex<BTreeMap<String, Package>>,
    /// Repositories
    repositories: syro_service_common::service::Mutex<BTreeMap<String, Repository>>,
    /// Transactions
    transactions: syro_service_common::service::Mutex<Vec<Transaction>>,
    /// Transaction counter
    trans_counter: AtomicU64,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl PackageService {
    /// Create a new package service
    pub fn new() -> Self {
        let config = ServiceConfig::new("package")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Package Service")
            .service_type(ServiceType::System)
            .required(false)
            .startup_timeout(10000)
            .shutdown_timeout(5000);

        Self {
            id: "package".to_string(),
            name: "Package Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            package_config: PackageConfig::default(),
            packages: syro_service_common::service::Mutex::new(BTreeMap::new()),
            repositories: syro_service_common::service::Mutex::new(BTreeMap::new()),
            transactions: syro_service_common::service::Mutex::new(Vec::new()),
            trans_counter: AtomicU64::new(1),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/package.toml
        self.package_config = PackageConfig::default();
        Ok(())
    }

    /// Add a repository
    pub fn add_repository(&self, repo: Repository) -> ServiceResult<()> {
        let mut repos = self.repositories.lock();
        if repos.contains_key(&repo.name) {
            return Err(ServiceError::AlreadyExists);
        }
        repos.insert(repo.name.clone(), repo);
        log::info!("Added repository: {}", repo.name);
        Ok(())
    }

    /// Remove a repository
    pub fn remove_repository(&self, name: &str) -> ServiceResult<()> {
        let mut repos = self.repositories.lock();
        if repos.remove(name).is_some() {
            log::info!("Removed repository: {}", name);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Update repository package lists
    pub fn update_repositories(&self) -> ServiceResult<()> {
        let mut repos = self.repositories.lock();
        for repo in repos.values_mut() {
            // TODO: Actually fetch packages from repository URL
            // For now, simulate with sample packages

            // Sample packages for demonstration
            let mut packages = Vec::new();

            // Editor package
            let mut editor = Package::new("dev.syro.editor", "Syro Editor", "1.0.0");
            editor.description = "A lightweight text editor".to_string();
            editor.author = "Syro OS Team".to_string();
            editor.permissions = vec!["Documents".to_string(), "Clipboard".to_string()];
            editor.size = 1024 * 1024 * 2;
            editor.file_hash = "abc123def456".to_string();
            packages.push(editor);

            // Terminal package
            let mut terminal = Package::new("dev.syro.terminal", "Syro Terminal", "0.5.0");
            terminal.description = "A terminal emulator".to_string();
            terminal.author = "Syro OS Team".to_string();
            terminal.permissions = vec!["Process".to_string()];
            terminal.size = 1024 * 1024 * 1;
            terminal.file_hash = "def456ghi789".to_string();
            packages.push(terminal);

            // Browser package
            let mut browser = Package::new("dev.syro.browser", "Syro Browser", "2.0.0");
            browser.description = "A web browser".to_string();
            browser.author = "Syro OS Team".to_string();
            browser.permissions = vec!["Network".to_string(), "Storage".to_string()];
            browser.size = 1024 * 1024 * 20;
            browser.file_hash = "ghi789jkl012".to_string();
            browser.dependencies = vec!["dev.syro.networking".to_string()];
            packages.push(browser);

            // Networking library
            let mut net = Package::new("dev.syro.networking", "Syro Networking", "1.0.0");
            net.description = "Networking library".to_string();
            net.author = "Syro OS Team".to_string();
            net.permissions = vec!["Network".to_string()];
            net.size = 1024 * 512;
            net.file_hash = "jkl012mno345".to_string();
            packages.push(net);

            repo.packages = packages;
            repo.last_update = syro_syscall::user::clock_get(0).unwrap_or(0);
        }

        log::info!("Updated repositories");
        Ok(())
    }

    /// Search packages
    pub fn search_packages(&self, query: &str) -> Vec<Package> {
        let mut results = Vec::new();
        let packages = self.packages.lock();

        for pkg in packages.values() {
            if pkg.name.to_lowercase().contains(&query.to_lowercase())
                || pkg.id.to_lowercase().contains(&query.to_lowercase())
                || pkg.description.to_lowercase().contains(&query.to_lowercase())
            {
                results.push(pkg.clone());
            }
        }

        // Also search repositories
        let repos = self.repositories.lock();
        for repo in repos.values() {
            for pkg in &repo.packages {
                if !results.iter().any(|p| p.id == pkg.id) {
                    if pkg.name.to_lowercase().contains(&query.to_lowercase())
                        || pkg.id.to_lowercase().contains(&query.to_lowercase())
                    {
                        results.push(pkg.clone());
                    }
                }
            }
        }

        results
    }

    /// Get package info
    pub fn get_package_info(&self, package_id: &str) -> Option<Package> {
        // Check installed packages
        if let Some(pkg) = self.packages.lock().get(package_id) {
            return Some(pkg.clone());
        }

        // Check repositories
        let repos = self.repositories.lock();
        for repo in repos.values() {
            for pkg in &repo.packages {
                if pkg.id == package_id {
                    return Some(pkg.clone());
                }
            }
        }

        None
    }

    /// List installed packages
    pub fn list_packages(&self) -> Vec<Package> {
        self.packages.lock().values().cloned().collect()
    }

    /// Install a package
    pub fn install_package(&self, package_id: &str) -> ServiceResult<()> {
        // Get package info
        let pkg = self.get_package_info(package_id)
            .ok_or(ServiceError::NotFound)?;

        // Check if already installed
        if pkg.installed {
            return Err(ServiceError::AlreadyExists);
        }

        // Start transaction
        let trans_id = self.start_transaction(TransactionType::Install, &[package_id.to_string()])?;

        // Check dependencies
        for dep_id in &pkg.dependencies {
            if !self.packages.lock().contains_key(dep_id) {
                // Try to install dependency
                if let Err(e) = self.install_package(dep_id) {
                    self.fail_transaction(trans_id, &format!("Dependency {} not available: {:?}", dep_id, e));
                    return Err(e);
                }
            }
        }

        // TODO: Actually download and install the package
        // For now, simulate installation

        // Create installed package
        let mut installed = pkg.clone();
        installed.installed = true;
        installed.install_time = syro_syscall::user::clock_get(0).unwrap_or(0);

        // Store installed package
        let mut packages = self.packages.lock();
        packages.insert(installed.id.clone(), installed);

        // Complete transaction
        self.complete_transaction(trans_id);

        log::info!("Installed package: {}", pkg.name);
        Ok(())
    }

    /// Remove a package
    pub fn remove_package(&self, package_id: &str) -> ServiceResult<()> {
        let mut packages = self.packages.lock();
        let pkg = packages.get(package_id)
            .ok_or(ServiceError::NotFound)?;

        if !pkg.installed {
            return Err(ServiceError::NotRunning);
        }

        // Start transaction
        let trans_id = self.start_transaction(TransactionType::Remove, &[package_id.to_string()])?;

        // Check if any installed packages depend on this one
        for (_, installed) in packages.iter() {
            if installed.dependencies.contains(&package_id.to_string()) {
                return Err(ServiceError::InternalError);
            }
        }

        // Remove package
        packages.remove(package_id);

        // Complete transaction
        self.complete_transaction(trans_id);

        log::info!("Removed package: {}", pkg.name);
        Ok(())
    }

    /// Update a package
    pub fn update_package(&self, package_id: &str) -> ServiceResult<()> {
        // Check if installed
        let packages = self.packages.lock();
        if !packages.contains_key(package_id) {
            return Err(ServiceError::NotFound);
        }

        // Start transaction
        let trans_id = self.start_transaction(TransactionType::Update, &[package_id.to_string()])?;

        // Remove old version
        drop(packages);
        self.remove_package(package_id)?;

        // Install new version
        self.install_package(package_id)?;

        // Complete transaction
        self.complete_transaction(trans_id);

        log::info!("Updated package: {}", package_id);
        Ok(())
    }

    /// Update all packages
    pub fn update_all(&self) -> ServiceResult<()> {
        let packages = self.packages.lock();
        let ids: Vec<String> = packages.keys().cloned().collect();
        drop(packages);

        let mut updated = Vec::new();
        for id in ids {
            if let Ok(()) = self.update_package(&id) {
                updated.push(id);
            }
        }

        log::info!("Updated {} packages", updated.len());
        Ok(())
    }

    /// Verify package integrity
    pub fn verify_package(&self, package_id: &str) -> ServiceResult<bool> {
        let packages = self.packages.lock();
        let pkg = packages.get(package_id)
            .ok_or(ServiceError::NotFound)?;

        if !pkg.installed {
            return Ok(false);
        }

        // TODO: Actually verify file hashes
        // For now, always return true if package exists
        Ok(true)
    }

    /// Start a transaction
    fn start_transaction(&self, trans_type: TransactionType, package_ids: &[String]) -> ServiceResult<u64> {
        let id = self.trans_counter.fetch_add(1, Ordering::SeqCst);
        let mut trans = self.transactions.lock();

        if trans.len() >= self.package_config.max_transactions {
            return Err(ServiceError::OutOfMemory);
        }

        let transaction = Transaction {
            id,
            trans_type,
            package_ids: package_ids.to_vec(),
            status: TransactionStatus::Pending,
            start_time: syro_syscall::user::clock_get(0).unwrap_or(0),
            end_time: 0,
            error: None,
        };

        trans.push(transaction);
        log::debug!("Started transaction {}", id);
        Ok(id)
    }

    /// Complete a transaction
    fn complete_transaction(&self, trans_id: u64) {
        let mut trans = self.transactions.lock();
        if let Some(t) = trans.iter_mut().find(|t| t.id == trans_id) {
            t.status = TransactionStatus::Completed;
            t.end_time = syro_syscall::user::clock_get(0).unwrap_or(0);
        }
    }

    /// Fail a transaction
    fn fail_transaction(&self, trans_id: u64, error: &str) {
        let mut trans = self.transactions.lock();
        if let Some(t) = trans.iter_mut().find(|t| t.id == trans_id) {
            t.status = TransactionStatus::Failed;
            t.end_time = syro_syscall::user::clock_get(0).unwrap_or(0);
            t.error = Some(error.to_string());
        }
    }

    /// Get transaction history
    pub fn get_transactions(&self) -> Vec<Transaction> {
        self.transactions.lock().clone()
    }

    /// Run the package service main loop
    pub fn run(&self) {
        log::info!("Package service running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Auto-update if enabled
            if self.package_config.auto_update_interval > 0 {
                // Check if update needed
                // TODO: Implement auto-update
            }

            syro_std::thread::sleep(10000);
        }

        log::info!("Package service stopping");
    }
}

impl Service for PackageService {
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

        log::info!("Starting package service...");

        *self.status.lock() = ServiceStatus::Starting;

        // Initialize repositories
        let mut repos = self.repositories.lock();

        // Add default repository
        let default_repo = Repository::new("syro-main", "https://repo.syro-os.org/main");
        repos.insert("syro-main".to_string(), default_repo);

        // Update repositories
        drop(repos);
        let _ = self.update_repositories();

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping package service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: PackageHealthCheck = PackageHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Package health check
struct PackageHealthCheck;

impl HealthCheck for PackageHealthCheck {
    fn name(&self) -> &str {
        "package_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("package") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Package service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Package service is not running")
    }
}

/// Global package service instance
static PACKAGE_SERVICE: PackageService = PackageService::new();

/// Initialize the package service
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(PACKAGE_SERVICE))
}

/// Add a repository
pub fn add_repository(repo: Repository) -> ServiceResult<()> {
    PACKAGE_SERVICE.add_repository(repo)
}

/// Remove a repository
pub fn remove_repository(name: &str) -> ServiceResult<()> {
    PACKAGE_SERVICE.remove_repository(name)
}

/// Update repositories
pub fn update_repositories() -> ServiceResult<()> {
    PACKAGE_SERVICE.update_repositories()
}

/// Search packages
pub fn search_packages(query: &str) -> Vec<Package> {
    PACKAGE_SERVICE.search_packages(query)
}

/// Get package info
pub fn get_package_info(package_id: &str) -> Option<Package> {
    PACKAGE_SERVICE.get_package_info(package_id)
}

/// List installed packages
pub fn list_packages() -> Vec<Package> {
    PACKAGE_SERVICE.list_packages()
}

/// Install a package
pub fn install_package(package_id: &str) -> ServiceResult<()> {
    PACKAGE_SERVICE.install_package(package_id)
}

/// Remove a package
pub fn remove_package(package_id: &str) -> ServiceResult<()> {
    PACKAGE_SERVICE.remove_package(package_id)
}

/// Update a package
pub fn update_package(package_id: &str) -> ServiceResult<()> {
    PACKAGE_SERVICE.update_package(package_id)
}

/// Update all packages
pub fn update_all() -> ServiceResult<()> {
    PACKAGE_SERVICE.update_all()
}

/// Verify a package
pub fn verify_package(package_id: &str) -> ServiceResult<bool> {
    PACKAGE_SERVICE.verify_package(package_id)
}

/// Get transactions
pub fn get_transactions() -> Vec<Transaction> {
    PACKAGE_SERVICE.get_transactions()
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Package Service v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize package service: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("package") {
        log::error!("Failed to start package service: {:?}", e);
        return 1;
    }

    log::info!("Package service started successfully");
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