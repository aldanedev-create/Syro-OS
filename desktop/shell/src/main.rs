//! Syro OS Desktop Shell
//!
//! This service provides the desktop shell including:
//! - System panel (taskbar)
//! - Application launcher (start menu)
//! - Desktop icons
//! - System tray
//! - Notification area
//! - Window management integration

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use syro_service_common::{
    Service, ServiceType, ServiceStatus, ServiceConfig,
    ServiceResult, ServiceError,
    HealthCheck, HealthCheckResult, HealthStatus,
};

mod launcher;
mod panel;

use launcher::Launcher;
use panel::Panel;

/// Shell configuration
#[derive(Debug, Clone)]
pub struct ShellConfig {
    /// Panel position
    pub panel_position: PanelPosition,
    /// Panel size in pixels
    pub panel_size: u32,
    /// Launcher applications
    pub launcher_apps: Vec<LauncherApp>,
    /// System tray icons
    pub tray_icons: Vec<TrayIcon>,
    /// Desktop wallpaper path
    pub wallpaper: String,
    /// Show desktop icons
    pub show_desktop_icons: bool,
    /// Enable animations
    pub animations: bool,
}

/// Panel position
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelPosition {
    /// Top of screen
    Top,
    /// Bottom of screen
    Bottom,
    /// Left of screen
    Left,
    /// Right of screen
    Right,
}

impl Default for PanelPosition {
    fn default() -> Self {
        Self::Bottom
    }
}

/// Launcher application entry
#[derive(Debug, Clone)]
pub struct LauncherApp {
    /// Application ID
    pub id: String,
    /// Application name
    pub name: String,
    /// Icon path
    pub icon: String,
    /// Executable path
    pub exec: String,
    /// Arguments
    pub args: Vec<String>,
    /// Category
    pub category: String,
    /// Description
    pub description: String,
}

/// Tray icon entry
#[derive(Debug, Clone)]
pub struct TrayIcon {
    /// Icon ID
    pub id: String,
    /// Icon path
    pub icon: String,
    /// Tooltip text
    pub tooltip: String,
    /// Callback when clicked
    pub callback: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            panel_position: PanelPosition::Bottom,
            panel_size: 48,
            launcher_apps: Vec::new(),
            tray_icons: Vec::new(),
            wallpaper: "default".to_string(),
            show_desktop_icons: true,
            animations: true,
        }
    }
}

/// Shell service implementation
pub struct ShellService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Shell configuration
    shell_config: ShellConfig,
    /// Panel instance
    panel: Arc<Panel>,
    /// Launcher instance
    launcher: Arc<Launcher>,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
}

impl ShellService {
    /// Create a new shell service
    pub fn new() -> Self {
        let config = ServiceConfig::new("shell")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Desktop Shell")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(10000)
            .shutdown_timeout(5000);

        let panel = Arc::new(Panel::new());
        let launcher = Arc::new(Launcher::new());

        Self {
            id: "shell".to_string(),
            name: "Desktop Shell".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            shell_config: ShellConfig::default(),
            panel,
            launcher,
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/shell.toml
        self.shell_config = ShellConfig::default();

        // Add default launcher apps
        self.shell_config.launcher_apps.push(LauncherApp {
            id: "terminal".to_string(),
            name: "Terminal".to_string(),
            icon: "terminal".to_string(),
            exec: "/bin/ion".to_string(),
            args: Vec::new(),
            category: "System".to_string(),
            description: "Terminal emulator".to_string(),
        });

        self.shell_config.launcher_apps.push(LauncherApp {
            id: "browser".to_string(),
            name: "Browser".to_string(),
            icon: "browser".to_string(),
            exec: "/bin/syro-browser".to_string(),
            args: Vec::new(),
            category: "Internet".to_string(),
            description: "Web browser".to_string(),
        });

        self.shell_config.launcher_apps.push(LauncherApp {
            id: "files".to_string(),
            name: "Files".to_string(),
            icon: "files".to_string(),
            exec: "/bin/syro-files".to_string(),
            args: Vec::new(),
            category: "System".to_string(),
            description: "File manager".to_string(),
        });

        self.shell_config.launcher_apps.push(LauncherApp {
            id: "settings".to_string(),
            name: "Settings".to_string(),
            icon: "settings".to_string(),
            exec: "/bin/syro-settings".to_string(),
            args: Vec::new(),
            category: "System".to_string(),
            description: "System settings".to_string(),
        });

        Ok(())
    }

    /// Initialize the desktop
    pub fn init_desktop(&self) -> ServiceResult<()> {
        log::info!("Initializing desktop...");

        // Initialize panel
        self.panel.init()?;

        // Initialize launcher
        self.launcher.init()?;

        // Add default apps to launcher
        for app in &self.shell_config.launcher_apps {
            self.launcher.add_app(app.clone())?;
        }

        // Create panel window
        let panel_window = self.create_panel_window()?;

        // Create launcher button on panel
        self.panel.add_launcher_button(panel_window)?;

        log::info!("Desktop initialized");
        Ok(())
    }

    /// Create the panel window
    fn create_panel_window(&self) -> ServiceResult<u64> {
        let (screen_width, screen_height) = self.get_screen_dimensions()?;
        let panel_size = self.shell_config.panel_size;

        let (x, y, width, height) = match self.shell_config.panel_position {
            PanelPosition::Top => (0, 0, screen_width, panel_size),
            PanelPosition::Bottom => (0, screen_height - panel_size, screen_width, panel_size),
            PanelPosition::Left => (0, 0, panel_size, screen_height),
            PanelPosition::Right => (screen_width - panel_size, 0, panel_size, screen_height),
        };

        let window_id = syro_compositor::create_window("Syro Panel", x as i32, y as i32, width, height)?;

        // Set window properties
        syro_compositor::set_opacity(window_id, 0.95)?;
        syro_compositor::set_fullscreen(window_id, false)?;

        log::debug!("Panel window created: {}", window_id);
        Ok(window_id)
    }

    /// Get screen dimensions
    fn get_screen_dimensions(&self) -> ServiceResult<(u32, u32)> {
        // TODO: Get dimensions from compositor
        Ok((1920, 1080))
    }

    /// Run the shell main loop
    pub fn run(&self) {
        log::info!("Desktop shell running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Process panel events
            self.panel.process_events();

            // Process launcher events
            self.launcher.process_events();

            // Check for new windows
            self.check_new_windows();

            syro_std::thread::sleep(100);
        }

        log::info!("Desktop shell stopping");
    }

    /// Check for new windows to manage
    fn check_new_windows(&self) {
        // TODO: Monitor for new windows and add them to the panel
        let windows = syro_compositor::get_windows();
        for window in windows {
            // Add to panel task list if not already there
            // Skip panel window itself
            // TODO: Track window tasks
        }
    }

    /// Launch an application
    pub fn launch_app(&self, app_id: &str) -> ServiceResult<()> {
        self.launcher.launch_app(app_id)
    }

    /// Toggle the launcher menu
    pub fn toggle_launcher(&self) {
        self.launcher.toggle();
    }

    /// Add a tray icon
    pub fn add_tray_icon(&self, icon: TrayIcon) -> ServiceResult<()> {
        self.panel.add_tray_icon(icon)
    }

    /// Remove a tray icon
    pub fn remove_tray_icon(&self, id: &str) -> ServiceResult<()> {
        self.panel.remove_tray_icon(id)
    }

    /// Get the current time string for the panel
    pub fn get_time_string(&self) -> String {
        let now = syro_syscall::user::clock_get(0).unwrap_or(0);
        let seconds = now / 1_000_000_000;
        let hours = (seconds / 3600) % 24;
        let minutes = (seconds / 60) % 60;
        format!("{:02}:{:02}", hours, minutes)
    }
}

impl Service for ShellService {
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

        log::info!("Starting desktop shell...");

        *self.status.lock() = ServiceStatus::Starting;

        // Load configuration
        // In a real implementation, we'd load from file

        // Initialize desktop
        if let Err(e) = self.init_desktop() {
            log::error!("Failed to initialize desktop: {:?}", e);
            return Err(e);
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

        log::info!("Stopping desktop shell...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        // Cleanup panel
        self.panel.shutdown();

        // Cleanup launcher
        self.launcher.shutdown();

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: ShellHealthCheck = ShellHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Shell health check
struct ShellHealthCheck;

impl HealthCheck for ShellHealthCheck {
    fn name(&self) -> &str {
        "shell_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("shell") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Shell service is healthy");
            }
        }
        HealthCheckResult::unhealthy("Shell service is not running")
    }
}

/// Global shell instance
static SHELL_SERVICE: ShellService = ShellService::new();

/// Initialize the shell
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(SHELL_SERVICE))
}

/// Launch an application
pub fn launch_app(app_id: &str) -> ServiceResult<()> {
    SHELL_SERVICE.launch_app(app_id)
}

/// Toggle launcher
pub fn toggle_launcher() {
    SHELL_SERVICE.toggle_launcher()
}

/// Add tray icon
pub fn add_tray_icon(icon: TrayIcon) -> ServiceResult<()> {
    SHELL_SERVICE.add_tray_icon(icon)
}

/// Remove tray icon
pub fn remove_tray_icon(id: &str) -> ServiceResult<()> {
    SHELL_SERVICE.remove_tray_icon(id)
}

/// Get time string
pub fn get_time_string() -> String {
    SHELL_SERVICE.get_time_string()
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Desktop Shell v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize shell: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("shell") {
        log::error!("Failed to start shell: {:?}", e);
        return 1;
    }

    log::info!("Desktop shell started successfully");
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