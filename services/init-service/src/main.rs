//! Syro OS Init Service
//!
//! This service is the first user-space process (PID 1) and is responsible for:
//! - System initialization
//! - Starting other system services
//! - Process management
//! - System shutdown and reboot
//! - Handling orphaned processes

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering};

use syro_abi::Pid;
use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceManager, ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

/// Init service configuration
#[derive(Debug, Clone)]
pub struct InitConfig {
    /// Services to start at boot
    pub services: Vec<ServiceEntry>,
    /// Default runlevel
    pub default_runlevel: String,
    /// Console device
    pub console: String,
    /// Hostname
    pub hostname: String,
}

impl Default for InitConfig {
    fn default() -> Self {
        Self {
            services: Vec::new(),
            default_runlevel: "default".to_string(),
            console: "/dev/console".to_string(),
            hostname: "syro".to_string(),
        }
    }
}

/// Service entry in init configuration
#[derive(Debug, Clone)]
pub struct ServiceEntry {
    /// Service name
    pub name: String,
    /// Service path (executable)
    pub path: String,
    /// Service arguments
    pub args: Vec<String>,
    /// Service type
    pub service_type: ServiceType,
    /// Whether the service is required
    pub required: bool,
    /// Dependencies
    pub dependencies: Vec<String>,
    /// Startup timeout in milliseconds
    pub startup_timeout: u64,
    /// Health check interval in milliseconds
    pub health_interval: u64,
    /// Max retries
    pub max_retries: u32,
    /// Retry delay in milliseconds
    pub retry_delay: u64,
}

impl ServiceEntry {
    /// Create a new service entry
    pub fn new(name: &str, path: &str) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_string(),
            args: Vec::new(),
            service_type: ServiceType::System,
            required: false,
            dependencies: Vec::new(),
            startup_timeout: 10000,
            health_interval: 30000,
            max_retries: 3,
            retry_delay: 1000,
        }
    }

    /// Add an argument
    pub fn arg(mut self, arg: &str) -> Self {
        self.args.push(arg.to_string());
        self
    }

    /// Set service type
    pub fn service_type(mut self, service_type: ServiceType) -> Self {
        self.service_type = service_type;
        self
    }

    /// Set required flag
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Add a dependency
    pub fn dependency(mut self, dep: &str) -> Self {
        self.dependencies.push(dep.to_string());
        self
    }
}

/// Init service implementation
pub struct InitService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Init configuration
    init_config: InitConfig,
    /// Service manager reference
    service_manager: &'static ServiceManager,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl InitService {
    /// Create a new init service
    pub fn new() -> Self {
        let config = ServiceConfig::new("init")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Init Service")
            .service_type(ServiceType::Kernel)
            .required(true)
            .startup_timeout(30000)
            .shutdown_timeout(10000);

        Self {
            id: "init".to_string(),
            name: "Init Service".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            init_config: InitConfig::default(),
            service_manager: syro_service_common::service::manager(),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration from file
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/init.toml
        // For now, use default configuration
        self.init_config = InitConfig::default();
        
        // Add default services
        self.init_config.services.push(
            ServiceEntry::new("logging", "/usr/bin/syro-logging")
                .service_type(ServiceType::System)
                .required(true)
        );
        
        self.init_config.services.push(
            ServiceEntry::new("login", "/usr/bin/syro-login")
                .service_type(ServiceType::System)
                .required(true)
                .dependency("logging")
        );
        
        self.init_config.services.push(
            ServiceEntry::new("network", "/usr/bin/syro-network")
                .service_type(ServiceType::System)
                .required(true)
                .dependency("logging")
        );
        
        self.init_config.services.push(
            ServiceEntry::new("package", "/usr/bin/syro-package")
                .service_type(ServiceType::System)
                .required(false)
                .dependency("logging")
        );
        
        self.init_config.services.push(
            ServiceEntry::new("session", "/usr/bin/syro-session")
                .service_type(ServiceType::System)
                .required(true)
                .dependencies(&["logging", "login"])
        );

        Ok(())
    }

    /// Start all configured services
    fn start_services(&self) -> ServiceResult<()> {
        log::info!("Starting system services...");

        // Register services with the service manager
        for entry in &self.init_config.services {
            log::debug!("Registering service: {}", entry.name);
            
            // Create a service entry from the configuration
            let service = Box::new(ServiceEntryWrapper {
                entry: entry.clone(),
                status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
                config: ServiceConfig::new(&entry.name)
                    .service_type(entry.service_type)
                    .required(entry.required)
                    .dependencies(&entry.dependencies.iter().map(|s| s.as_str()).collect::<Vec<_>>())
                    .startup_timeout(entry.startup_timeout)
                    .health_interval(entry.health_interval)
                    .max_retries(entry.max_retries)
                    .retry_delay(entry.retry_delay),
            });
            
            if let Err(e) = syro_service_common::service::register_service(service) {
                log::error!("Failed to register service {}: {:?}", entry.name, e);
                if entry.required {
                    return Err(e);
                }
            }
        }

        // Start services in order (with dependencies)
        let mut started = Vec::new();
        let mut retries = 0;
        let max_retries = 5;

        while started.len() < self.init_config.services.len() && retries < max_retries {
            let remaining: Vec<_> = self.init_config.services
                .iter()
                .filter(|e| !started.contains(&e.name))
                .collect();

            let mut progress = false;

            for entry in &remaining {
                // Check if all dependencies are satisfied
                let deps_satisfied = entry.dependencies.iter().all(|dep| {
                    started.contains(dep)
                });

                if deps_satisfied {
                    log::info!("Starting service: {}", entry.name);
                    match syro_service_common::service::start_service(&entry.name) {
                        Ok(()) => {
                            started.push(entry.name.clone());
                            progress = true;
                        }
                        Err(e) => {
                            log::error!("Failed to start service {}: {:?}", entry.name, e);
                            if entry.required {
                                return Err(e);
                            }
                            // Mark as started so we don't retry
                            started.push(entry.name.clone());
                            progress = true;
                        }
                    }
                }
            }

            if !progress {
                retries += 1;
                log::warn!("Retry {}: No services started, retrying...", retries);
                syro_std::thread::sleep(1000);
            }
        }

        log::info!("All services started ({} services)", started.len());
        Ok(())
    }

    /// Check if all required services are running
    fn check_required_services(&self) -> bool {
        let all_started = self.init_config.services.iter().all(|entry| {
            if !entry.required {
                return true;
            }
            if let Some(service) = syro_service_common::service::get_service(&entry.name) {
                service.status().is_running()
            } else {
                false
            }
        });

        if !all_started {
            log::warn!("Not all required services are running");
        }

        all_started
    }

    /// Run the init service main loop
    pub fn run(&self) -> ! {
        log::info!("Init service running");

        // Mark as started
        self.started.store(true, Ordering::Release);

        // Main loop
        while self.running.load(Ordering::Acquire) {
            // Check service health
            let all_healthy = self.check_required_services();

            if !all_healthy {
                log::error!("System health check failed!");
                // Attempt to restart failed services
                for entry in &self.init_config.services {
                    if entry.required {
                        if let Some(service) = syro_service_common::service::get_service(&entry.name) {
                            if !service.status().is_running() {
                                log::warn!("Attempting to restart failed service: {}", entry.name);
                                let _ = syro_service_common::service::restart_service(&entry.name);
                            }
                        }
                    }
                }
            }

            // Handle signals
            self.handle_signals();

            // Sleep for a short time
            syro_std::thread::sleep(1000);
        }

        log::info!("Init service shutting down...");
        self.shutdown();
        syro_std::sys::exit(0);
    }

    /// Handle signals
    fn handle_signals(&self) {
        // TODO: Implement signal handling
        // For now, check if we should shutdown
        // In a real implementation, we'd catch SIGTERM, SIGINT, etc.
    }

    /// Shutdown the system
    pub fn shutdown(&self) {
        log::info!("Shutting down services...");

        // Stop services in reverse order
        let services = syro_service_common::service::get_services();
        for service in services.iter().rev() {
            if service.status().is_running() {
                log::debug!("Stopping service: {}", service.name());
                let _ = syro_service_common::service::stop_service(service.id());
            }
        }

        log::info!("Shutdown complete");
    }

    /// Reboot the system
    pub fn reboot(&self) -> ! {
        log::info!("Rebooting system...");
        self.shutdown();
        // TODO: Call system reboot syscall
        loop {}
    }

    /// Power off the system
    pub fn power_off(&self) -> ! {
        log::info!("Powering off system...");
        self.shutdown();
        // TODO: Call system shutdown syscall
        loop {}
    }
}

impl Service for InitService {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn service_type(&self) -> ServiceType {
        ServiceType::Kernel
    }

    fn status(&self) -> ServiceStatus {
        *self.status.lock()
    }

    fn start(&self) -> ServiceResult<()> {
        if self.status().is_running() {
            return Err(ServiceError::AlreadyRunning);
        }

        log::info!("Starting init service...");

        // Load configuration
        // TODO: Implement config loading
        // This is a placeholder - we'll use default config

        // Start the main loop in a new thread
        self.running.store(true, Ordering::Release);

        // Update status
        *self.status.lock() = ServiceStatus::Running;

        // Start child services
        // TODO: Spawn a thread to run the main loop
        // For now, we run it synchronously (this should be in a separate thread)

        // Actually, for PID 1, we run the main loop directly
        // but we need to return from start() first
        // So we'll use a separate thread

        // Since we're in a no_std environment without threading,
        // we'll run the main loop in the calling thread
        // This means start() will never return
        self.run();
        // Never reached
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping init service...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        self.shutdown();
        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        None
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }
}

/// Service entry wrapper for the service manager
pub struct ServiceEntryWrapper {
    /// Service entry configuration
    pub entry: ServiceEntry,
    /// Service status
    pub status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    pub config: ServiceConfig,
}

impl Service for ServiceEntryWrapper {
    fn id(&self) -> &str {
        &self.entry.name
    }

    fn name(&self) -> &str {
        &self.entry.name
    }

    fn service_type(&self) -> ServiceType {
        self.entry.service_type
    }

    fn status(&self) -> ServiceStatus {
        *self.status.lock()
    }

    fn start(&self) -> ServiceResult<()> {
        if self.status().is_running() {
            return Err(ServiceError::AlreadyRunning);
        }

        log::info!("Starting service: {}", self.entry.name);

        *self.status.lock() = ServiceStatus::Starting;

        // TODO: Actually start the service process
        // This would involve fork/exec to run the service executable
        // For now, we simulate starting
        // In a real implementation, we'd use syro_syscall::user::exec

        *self.status.lock() = ServiceStatus::Running;
        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping service: {}", self.entry.name);

        *self.status.lock() = ServiceStatus::Stopping;

        // TODO: Actually stop the service process
        // This would involve sending a signal or killing the process

        *self.status.lock() = ServiceStatus::Stopped;
        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        None
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<Pid> {
        // TODO: Return actual process ID when service is running
        None
    }
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    // Initialize logging
    // For PID 1, we need to set up basic logging early
    log::info!("Syro OS Init Service v{}", env!("CARGO_PKG_VERSION"));

    // Initialize the service common library
    syro_service_common::init();

    // Create and register the init service
    let init_service = Box::new(InitService::new());
    if let Err(e) = syro_service_common::service::register_service(init_service) {
        log::error!("Failed to register init service: {:?}", e);
        return 1;
    }

    // Start the init service
    if let Err(e) = syro_service_common::service::start_service("init") {
        log::error!("Failed to start init service: {:?}", e);
        return 1;
    }

    log::info!("Init service started successfully");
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

/// Entry point for the init process
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}