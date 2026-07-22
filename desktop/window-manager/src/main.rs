//! Syro OS Window Manager
//!
//! This service manages window layout and interactions including:
//! - Window placement and layout
//! - Window tiling and cascading
//! - Workspace management
//! - Window rules
//! - Focus management
//! - Window decorations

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

mod layout;
mod window;

use layout::{LayoutManager, LayoutType, TileLayout};
use window::WindowState;

/// Window rule
#[derive(Debug, Clone)]
pub struct WindowRule {
    /// Rule ID
    pub id: u64,
    /// Window class (application ID)
    pub window_class: String,
    /// Window title (regex or exact)
    pub window_title: String,
    /// Target workspace
    pub workspace: u32,
    /// Position
    pub x: Option<i32>,
    pub y: Option<i32>,
    /// Size
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// Stick to workspace
    pub stick_to_workspace: bool,
    /// Follow focus
    pub follow_focus: bool,
    /// Stay on top
    pub stay_on_top: bool,
    /// Minimized on startup
    pub minimized: bool,
    /// Maximized on startup
    pub maximized: bool,
}

impl WindowRule {
    /// Create a new window rule
    pub fn new(window_class: &str) -> Self {
        Self {
            id: 0,
            window_class: window_class.to_string(),
            window_title: String::new(),
            workspace: 0,
            x: None,
            y: None,
            width: None,
            height: None,
            stick_to_workspace: false,
            follow_focus: false,
            stay_on_top: false,
            minimized: false,
            maximized: false,
        }
    }

    /// Set the title pattern
    pub fn title(mut self, title: &str) -> Self {
        self.window_title = title.to_string();
        self
    }

    /// Set the workspace
    pub fn workspace(mut self, workspace: u32) -> Self {
        self.workspace = workspace;
        self
    }

    /// Set position
    pub fn position(mut self, x: i32, y: i32) -> Self {
        self.x = Some(x);
        self.y = Some(y);
        self
    }

    /// Set size
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    /// Stick to workspace
    pub fn stick(mut self) -> Self {
        self.stick_to_workspace = true;
        self
    }

    /// Follow focus
    pub fn follow_focus(mut self) -> Self {
        self.follow_focus = true;
        self
    }

    /// Stay on top
    pub fn on_top(mut self) -> Self {
        self.stay_on_top = true;
        self
    }

    /// Minimized on startup
    pub fn minimized(mut self) -> Self {
        self.minimized = true;
        self
    }

    /// Maximized on startup
    pub fn maximized(mut self) -> Self {
        self.maximized = true;
        self
    }
}

/// Window manager configuration
#[derive(Debug, Clone)]
pub struct WindowManagerConfig {
    /// Default layout type
    pub default_layout: LayoutType,
    /// Number of workspaces
    pub workspace_count: u32,
    /// Workspace names
    pub workspace_names: Vec<String>,
    /// Window border width
    pub border_width: u32,
    /// Window title height
    pub title_height: u32,
    /// Animation duration in milliseconds
    pub animation_duration: u64,
    /// Snap distance in pixels
    pub snap_distance: u32,
    /// Gap between windows in pixels
    pub gap: u32,
    /// Enable window snapping
    pub enable_snapping: bool,
    /// Enable animations
    pub enable_animations: bool,
}

impl Default for WindowManagerConfig {
    fn default() -> Self {
        Self {
            default_layout: LayoutType::Floating,
            workspace_count: 4,
            workspace_names: vec![
                "Workspace 1".to_string(),
                "Workspace 2".to_string(),
                "Workspace 3".to_string(),
                "Workspace 4".to_string(),
            ],
            border_width: 2,
            title_height: 28,
            animation_duration: 200,
            snap_distance: 10,
            gap: 4,
            enable_snapping: true,
            enable_animations: true,
        }
    }
}

/// Window manager service
pub struct WindowManagerService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Window manager configuration
    wm_config: WindowManagerConfig,
    /// Windows
    windows: syro_service_common::service::Mutex<BTreeMap<u64, WindowState>>,
    /// Window rules
    rules: syro_service_common::service::Mutex<Vec<WindowRule>>,
    /// Layout manager
    layout_manager: Arc<LayoutManager>,
    /// Current workspace
    current_workspace: AtomicU64,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
    /// Rule counter
    rule_counter: AtomicU64,
}

impl WindowManagerService {
    /// Create a new window manager service
    pub fn new() -> Self {
        let config = ServiceConfig::new("window-manager")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Window Manager")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(5000)
            .shutdown_timeout(3000);

        let layout_manager = Arc::new(LayoutManager::new());

        Self {
            id: "window-manager".to_string(),
            name: "Window Manager".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            wm_config: WindowManagerConfig::default(),
            windows: syro_service_common::service::Mutex::new(BTreeMap::new()),
            rules: syro_service_common::service::Mutex::new(Vec::new()),
            layout_manager,
            current_workspace: AtomicU64::new(0),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
            rule_counter: AtomicU64::new(1),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/window-manager.toml
        self.wm_config = WindowManagerConfig::default();
        Ok(())
    }

    /// Add a window rule
    pub fn add_window_rule(&self, rule: WindowRule) -> ServiceResult<u64> {
        let id = self.rule_counter.fetch_add(1, Ordering::SeqCst);
        let mut rules = self.rules.lock();
        
        let mut rule_with_id = rule;
        rule_with_id.id = id;
        rules.push(rule_with_id);
        
        log::debug!("Added window rule {}", id);
        Ok(id)
    }

    /// Remove a window rule
    pub fn remove_window_rule(&self, id: u64) -> ServiceResult<()> {
        let mut rules = self.rules.lock();
        let index = rules.iter().position(|r| r.id == id)
            .ok_or(ServiceError::NotFound)?;
        rules.remove(index);
        log::debug!("Removed window rule {}", id);
        Ok(())
    }

    /// Get all window rules
    pub fn get_window_rules(&self) -> Vec<WindowRule> {
        self.rules.lock().clone()
    }

    /// Find matching rules for a window
    fn find_matching_rules(&self, window_class: &str, window_title: &str) -> Vec<WindowRule> {
        let rules = self.rules.lock();
        rules.iter()
            .filter(|r| {
                r.window_class == window_class
                    || (r.window_class == "*" || r.window_class == "all")
            })
            .cloned()
            .collect()
    }

    /// Apply rules to a window
    fn apply_rules(&self, window_id: u64, window_class: &str, window_title: &str) -> ServiceResult<()> {
        let matching_rules = self.find_matching_rules(window_class, window_title);
        
        if matching_rules.is_empty() {
            return Ok(());
        }

        let mut windows = self.windows.lock();
        let window = windows.get_mut(&window_id)
            .ok_or(ServiceError::NotFound)?;

        // Apply the first matching rule
        for rule in matching_rules {
            // Apply workspace
            window.workspace = rule.workspace;

            // Apply position
            if let (Some(x), Some(y)) = (rule.x, rule.y) {
                window.x = x;
                window.y = y;
            }

            // Apply size
            if let (Some(w), Some(h)) = (rule.width, rule.height) {
                window.width = w;
                window.height = h;
            }

            // Apply flags
            if rule.minimized {
                window.minimized = true;
                window.visible = false;
            }
            if rule.maximized {
                window.maximized = true;
            }
            window.stay_on_top = rule.stay_on_top;
            window.stick_to_workspace = rule.stick_to_workspace;

            break; // Only apply first matching rule
        }

        log::debug!("Applied rules to window {}", window_id);
        Ok(())
    }

    /// Register a window with the window manager
    pub fn register_window(&self, window_id: u64, window_class: &str, window_title: &str) -> ServiceResult<()> {
        // Get window info from compositor
        let window_info = syro_compositor::get_window(window_id)
            .ok_or(ServiceError::NotFound)?;

        // Create window state
        let mut window = WindowState::new(window_id);
        window.class = window_class.to_string();
        window.title = window_title.to_string();
        window.x = window_info.x;
        window.y = window_info.y;
        window.width = window_info.width;
        window.height = window_info.height;
        window.workspace = self.get_current_workspace();
        window.visible = window_info.visible;
        window.minimized = window_info.minimized;
        window.maximized = window_info.maximized;

        // Apply rules
        self.apply_rules(window_id, window_class, window_title)?;

        // Store window
        let mut windows = self.windows.lock();
        windows.insert(window_id, window);

        // Re-layout windows
        self.layout_windows()?;

        log::debug!("Registered window {}: {}", window_id, window_title);
        Ok(())
    }

    /// Unregister a window
    pub fn unregister_window(&self, window_id: u64) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if windows.remove(&window_id).is_some() {
            self.layout_windows()?;
            log::debug!("Unregistered window {}", window_id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Get all managed windows
    pub fn get_windows(&self) -> Vec<WindowState> {
        self.windows.lock().values().cloned().collect()
    }

    /// Get windows on a workspace
    pub fn get_windows_on_workspace(&self, workspace: u32) -> Vec<WindowState> {
        self.windows.lock()
            .values()
            .filter(|w| w.workspace == workspace || w.stick_to_workspace)
            .cloned()
            .collect()
    }

    /// Get the current workspace
    pub fn get_current_workspace(&self) -> u32 {
        self.current_workspace.load(Ordering::Acquire) as u32
    }

    /// Switch workspace
    pub fn switch_workspace(&self, workspace: u32) -> ServiceResult<()> {
        if workspace >= self.wm_config.workspace_count {
            return Err(ServiceError::InvalidArgument);
        }

        // Hide windows on current workspace
        let current = self.get_current_workspace();
        let mut windows = self.windows.lock();
        
        for (_, window) in windows.iter_mut() {
            if window.workspace == current && !window.stick_to_workspace {
                window.visible = false;
                let _ = syro_compositor::set_opacity(window.id, 0.0);
            }
        }

        // Show windows on new workspace
        for (_, window) in windows.iter_mut() {
            if window.workspace == workspace || window.stick_to_workspace {
                window.visible = true;
                let _ = syro_compositor::set_opacity(window.id, 1.0);
            }
        }

        self.current_workspace.store(workspace as u64, Ordering::Release);
        self.layout_windows()?;

        log::debug!("Switched to workspace {}", workspace);
        Ok(())
    }

    /// Layout windows
    pub fn layout_windows(&self) -> ServiceResult<()> {
        let windows = self.get_windows_on_workspace(self.get_current_workspace());
        
        // Get screen dimensions
        let (screen_width, screen_height) = self.get_screen_dimensions()?;
        
        // Layout windows
        self.layout_manager.arrange_windows(
            &windows,
            screen_width,
            screen_height,
            self.wm_config.gap,
            self.wm_config.default_layout,
        );

        // Update window positions
        let mut all_windows = self.windows.lock();
        for window in &windows {
            if let Some(w) = all_windows.get_mut(&window.id) {
                // Update compositor window position
                let _ = syro_compositor::move_window(w.id, w.x, w.y);
                let _ = syro_compositor::resize_window(w.id, w.width, w.height);
            }
        }

        Ok(())
    }

    /// Get screen dimensions
    fn get_screen_dimensions(&self) -> ServiceResult<(u32, u32)> {
        // TODO: Get screen dimensions from compositor
        Ok((1920, 1080))
    }

    /// Handle window focus change
    pub fn on_window_focus(&self, window_id: u64) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        let windows_on_workspace = self.get_windows_on_workspace(self.get_current_workspace());
        
        // Clear focus for all windows on current workspace
        for w in &windows_on_workspace {
            if let Some(window) = windows.get_mut(&w.id) {
                window.focused = false;
            }
        }

        // Set focus
        if let Some(window) = windows.get_mut(&window_id) {
            window.focused = true;
        }

        Ok(())
    }

    /// Run the window manager main loop
    pub fn run(&self) {
        log::info!("Window manager running");

        self.started.store(true, Ordering::Release);

        while self.running.load(Ordering::Acquire) {
            // Check for new windows
            self.check_new_windows();

            // Check for window changes
            self.check_window_changes();

            syro_std::thread::sleep(100);
        }

        log::info!("Window manager stopping");
    }

    /// Check for new windows
    fn check_new_windows(&self) {
        // TODO: Monitor compositor for new windows
    }

    /// Check for window changes
    fn check_window_changes(&self) {
        // TODO: Monitor compositor for window changes
    }

    /// Tile windows
    pub fn tile_windows(&self, layout: TileLayout) -> ServiceResult<()> {
        // TODO: Implement window tiling
        log::debug!("Tiling windows with layout: {:?}", layout);
        self.layout_windows()
    }

    /// Cascade windows
    pub fn cascade_windows(&self) -> ServiceResult<()> {
        // TODO: Implement window cascading
        log::debug!("Cascading windows");
        self.layout_windows()
    }

    /// Get workspace count
    pub fn get_workspace_count(&self) -> u32 {
        self.wm_config.workspace_count
    }

    /// Add a workspace
    pub fn add_workspace(&self, name: &str) -> ServiceResult<u32> {
        let mut config = self.wm_config.clone();
        let new_workspace = config.workspace_count;
        config.workspace_names.push(name.to_string());
        config.workspace_count += 1;
        self.wm_config = config;
        log::debug!("Added workspace: {}", name);
        Ok(new_workspace)
    }

    /// Remove a workspace
    pub fn remove_workspace(&self, workspace: u32) -> ServiceResult<()> {
        if workspace >= self.wm_config.workspace_count {
            return Err(ServiceError::InvalidArgument);
        }

        let mut windows = self.windows.lock();
        
        // Move windows to another workspace
        let target_workspace = if workspace == 0 { 1 } else { workspace - 1 };
        for (_, window) in windows.iter_mut() {
            if window.workspace == workspace {
                window.workspace = target_workspace;
            }
        }

        let mut config = self.wm_config.clone();
        config.workspace_names.remove(workspace as usize);
        config.workspace_count -= 1;
        self.wm_config = config;

        log::debug!("Removed workspace {}", workspace);
        Ok(())
    }

    /// Get workspace name
    pub fn get_workspace_name(&self, workspace: u32) -> Option<String> {
        self.wm_config.workspace_names
            .get(workspace as usize)
            .cloned()
    }
}

impl Service for WindowManagerService {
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

        log::info!("Starting window manager...");

        *self.status.lock() = ServiceStatus::Starting;

        // Load configuration
        // TODO: Load from file

        // Initialize layout manager
        self.layout_manager.init();

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping window manager...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: WindowManagerHealthCheck = WindowManagerHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Window manager health check
struct WindowManagerHealthCheck;

impl HealthCheck for WindowManagerHealthCheck {
    fn name(&self) -> &str {
        "window_manager_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("window-manager") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Window manager is healthy");
            }
        }
        HealthCheckResult::unhealthy("Window manager is not running")
    }
}

/// Global window manager instance
static WINDOW_MANAGER_SERVICE: WindowManagerService = WindowManagerService::new();

/// Initialize the window manager
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(WINDOW_MANAGER_SERVICE))
}

/// Register a window
pub fn register_window(window_id: u64, window_class: &str, window_title: &str) -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.register_window(window_id, window_class, window_title)
}

/// Unregister a window
pub fn unregister_window(window_id: u64) -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.unregister_window(window_id)
}

/// Add a window rule
pub fn add_window_rule(rule: WindowRule) -> ServiceResult<u64> {
    WINDOW_MANAGER_SERVICE.add_window_rule(rule)
}

/// Remove a window rule
pub fn remove_window_rule(id: u64) -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.remove_window_rule(id)
}

/// Get window rules
pub fn get_window_rules() -> Vec<WindowRule> {
    WINDOW_MANAGER_SERVICE.get_window_rules()
}

/// Switch workspace
pub fn switch_workspace(workspace: u32) -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.switch_workspace(workspace)
}

/// Get current workspace
pub fn get_current_workspace() -> u32 {
    WINDOW_MANAGER_SERVICE.get_current_workspace()
}

/// Layout windows
pub fn layout_windows() -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.layout_windows()
}

/// Tile windows
pub fn tile_windows(layout: TileLayout) -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.tile_windows(layout)
}

/// Cascade windows
pub fn cascade_windows() -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.cascade_windows()
}

/// Add workspace
pub fn add_workspace(name: &str) -> ServiceResult<u32> {
    WINDOW_MANAGER_SERVICE.add_workspace(name)
}

/// Remove workspace
pub fn remove_workspace(workspace: u32) -> ServiceResult<()> {
    WINDOW_MANAGER_SERVICE.remove_workspace(workspace)
}

/// Get workspace name
pub fn get_workspace_name(workspace: u32) -> Option<String> {
    WINDOW_MANAGER_SERVICE.get_workspace_name(workspace)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Window Manager v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize window manager: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("window-manager") {
        log::error!("Failed to start window manager: {:?}", e);
        return 1;
    }

    log::info!("Window manager started successfully");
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