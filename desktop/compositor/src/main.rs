//! Syro OS Display Compositor
//!
//! This service manages the display, windows, and rendering including:
//! - Display management
//! - Window creation and management
//! - Rendering and compositing
//! - Input handling
//! - Cursor management
//! - Workspace management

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

mod display;
mod input;
mod renderer;

use display::DisplayManager;
use input::InputManager;
use renderer::Renderer;

/// Window information
#[derive(Debug, Clone)]
pub struct Window {
    /// Window ID
    pub id: u64,
    /// Window title
    pub title: String,
    /// Position (x, y)
    pub x: i32,
    pub y: i32,
    /// Size (width, height)
    pub width: u32,
    pub height: u32,
    /// Minimum size
    pub min_width: u32,
    pub min_height: u32,
    /// Maximum size
    pub max_width: u32,
    pub max_height: u32,
    /// Resizable flag
    pub resizable: bool,
    /// Movable flag
    pub movable: bool,
    /// Decorated flag
    pub decorated: bool,
    /// Visible flag
    pub visible: bool,
    /// Focused flag
    pub focused: bool,
    /// Minimized flag
    pub minimized: bool,
    /// Maximized flag
    pub maximized: bool,
    /// Fullscreen flag
    pub fullscreen: bool,
    /// Always on top flag
    pub always_on_top: bool,
    /// Opacity (0.0 - 1.0)
    pub opacity: f32,
    /// Background color
    pub background: (u8, u8, u8, u8),
    /// Workspace ID
    pub workspace: u32,
    /// Surface ID (for rendering)
    pub surface: u64,
    /// Application ID
    pub app_id: String,
    /// Process ID
    pub pid: u32,
}

impl Window {
    /// Create a new window
    pub fn new(id: u64, title: &str, x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            id,
            title: title.to_string(),
            x,
            y,
            width,
            height,
            min_width: 100,
            min_height: 100,
            max_width: 4096,
            max_height: 4096,
            resizable: true,
            movable: true,
            decorated: true,
            visible: true,
            focused: false,
            minimized: false,
            maximized: false,
            fullscreen: false,
            always_on_top: false,
            opacity: 1.0,
            background: (240, 240, 240, 255),
            workspace: 0,
            surface: 0,
            app_id: String::new(),
            pid: 0,
        }
    }

    /// Check if the window intersects a point
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.width as i32
            && py >= self.y && py < self.y + self.height as i32
    }

    /// Get the window rectangle
    pub fn rect(&self) -> (i32, i32, u32, u32) {
        (self.x, self.y, self.width, self.height)
    }

    /// Set the window position
    pub fn set_position(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }

    /// Set the window size
    pub fn set_size(&mut self, width: u32, height: u32) {
        self.width = width.max(self.min_width).min(self.max_width);
        self.height = height.max(self.min_height).min(self.max_height);
    }

    /// Center the window on the screen
    pub fn center_on(&mut self, screen_width: u32, screen_height: u32) {
        self.x = (screen_width as i32 - self.width as i32) / 2;
        self.y = (screen_height as i32 - self.height as i32) / 2;
    }
}

/// Compositor configuration
#[derive(Debug, Clone)]
pub struct CompositorConfig {
    /// Screen width
    pub width: u32,
    /// Screen height
    pub height: u32,
    /// Refresh rate in Hz
    pub refresh_rate: u32,
    /// Number of workspaces
    pub workspace_count: u32,
    /// Cursor theme
    pub cursor_theme: String,
    /// Default wallpaper
    pub wallpaper: String,
    /// Animation enabled
    pub animations: bool,
}

impl Default for CompositorConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            refresh_rate: 60,
            workspace_count: 4,
            cursor_theme: "default".to_string(),
            wallpaper: "default".to_string(),
            animations: true,
        }
    }
}

/// Compositor service implementation
pub struct CompositorService {
    /// Service ID
    id: String,
    /// Service name
    name: String,
    /// Service status
    status: syro_service_common::service::Mutex<ServiceStatus>,
    /// Service configuration
    config: ServiceConfig,
    /// Compositor configuration
    compositor_config: CompositorConfig,
    /// Display manager
    display: Arc<display::DisplayManager>,
    /// Input manager
    input: Arc<input::InputManager>,
    /// Renderer
    renderer: Arc<renderer::Renderer>,
    /// Windows
    windows: syro_service_common::service::Mutex<BTreeMap<u64, Window>>,
    /// Window order (for Z-index)
    window_order: syro_service_common::service::Mutex<Vec<u64>>,
    /// Focused window ID
    focused_window: syro_service_common::service::Mutex<Option<u64>>,
    /// Workspaces
    workspaces: syro_service_common::service::Mutex<Vec<u32>>,
    /// Running flag
    running: AtomicBool,
    /// Started flag
    started: AtomicBool,
    /// Window counter
    window_counter: AtomicU64,
    /// Frame counter
    frame_counter: AtomicU64,
}

impl CompositorService {
    /// Create a new compositor service
    pub fn new() -> Self {
        let config = ServiceConfig::new("compositor")
            .version(env!("CARGO_PKG_VERSION"))
            .description("Syro OS Display Compositor")
            .service_type(ServiceType::System)
            .required(true)
            .startup_timeout(10000)
            .shutdown_timeout(5000);

        let display = Arc::new(display::DisplayManager::new());
        let input = Arc::new(input::InputManager::new());
        let renderer = Arc::new(renderer::Renderer::new());

        Self {
            id: "compositor".to_string(),
            name: "Compositor".to_string(),
            status: syro_service_common::service::Mutex::new(ServiceStatus::Stopped),
            config,
            compositor_config: CompositorConfig::default(),
            display,
            input,
            renderer,
            windows: syro_service_common::service::Mutex::new(BTreeMap::new()),
            window_order: syro_service_common::service::Mutex::new(Vec::new()),
            focused_window: syro_service_common::service::Mutex::new(None),
            workspaces: syro_service_common::service::Mutex::new(vec![0, 1, 2, 3]),
            running: AtomicBool::new(false),
            started: AtomicBool::new(false),
            window_counter: AtomicU64::new(1),
            frame_counter: AtomicU64::new(0),
        }
    }

    /// Load configuration
    pub fn load_config(&mut self) -> ServiceResult<()> {
        // TODO: Load configuration from /etc/compositor.toml
        self.compositor_config = CompositorConfig::default();
        self.display.set_resolution(self.compositor_config.width, self.compositor_config.height);
        Ok(())
    }

    /// Create a window
    pub fn create_window(&self, title: &str, x: i32, y: i32, width: u32, height: u32) -> ServiceResult<u64> {
        let id = self.window_counter.fetch_add(1, Ordering::SeqCst);
        let mut window = Window::new(id, title, x, y, width, height);
        
        // Center the window on screen
        window.center_on(self.compositor_config.width, self.compositor_config.height);

        // Add to window list
        let mut windows = self.windows.lock();
        windows.insert(id, window);

        // Add to window order (top)
        let mut order = self.window_order.lock();
        order.push(id);

        // Focus the new window
        self.focus_window(id)?;

        log::debug!("Created window {}: {}", id, title);
        Ok(id)
    }

    /// Destroy a window
    pub fn destroy_window(&self, id: u64) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if windows.remove(&id).is_some() {
            let mut order = self.window_order.lock();
            order.retain(|&w| w != id);

            // Update focus if needed
            let mut focused = self.focused_window.lock();
            if *focused == Some(id) {
                *focused = order.last().copied();
            }

            log::debug!("Destroyed window {}", id);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Get a window by ID
    pub fn get_window(&self, id: u64) -> Option<Window> {
        self.windows.lock().get(&id).cloned()
    }

    /// Get all windows
    pub fn get_windows(&self) -> Vec<Window> {
        self.windows.lock().values().cloned().collect()
    }

    /// Get windows on a workspace
    pub fn get_windows_on_workspace(&self, workspace: u32) -> Vec<Window> {
        self.windows.lock()
            .values()
            .filter(|w| w.workspace == workspace && w.visible && !w.minimized)
            .cloned()
            .collect()
    }

    /// Focus a window
    pub fn focus_window(&self, id: u64) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        let window = windows.get_mut(&id)
            .ok_or(ServiceError::NotFound)?;

        // Unfocus previous window
        let mut focused = self.focused_window.lock();
        if let Some(prev_id) = *focused {
            if let Some(prev) = windows.get_mut(&prev_id) {
                prev.focused = false;
            }
        }

        // Focus new window
        window.focused = true;
        *focused = Some(id);

        // Bring to front
        let mut order = self.window_order.lock();
        if let Some(pos) = order.iter().position(|&w| w == id) {
            order.remove(pos);
        }
        order.push(id);

        log::debug!("Focused window {}", id);
        Ok(())
    }

    /// Move a window
    pub fn move_window(&self, id: u64, x: i32, y: i32) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if let Some(window) = windows.get_mut(&id) {
            window.set_position(x, y);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Resize a window
    pub fn resize_window(&self, id: u64, width: u32, height: u32) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if let Some(window) = windows.get_mut(&id) {
            window.set_size(width, height);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Minimize a window
    pub fn minimize_window(&self, id: u64) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if let Some(window) = windows.get_mut(&id) {
            window.minimized = true;
            window.visible = false;
            
            // Focus next window
            let order = self.window_order.lock();
            if let Some(&next_id) = order.iter().rev().find(|&&w| w != id) {
                drop(order);
                let _ = self.focus_window(next_id);
            }
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Restore a minimized window
    pub fn restore_window(&self, id: u64) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if let Some(window) = windows.get_mut(&id) {
            window.minimized = false;
            window.visible = true;
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Maximize a window
    pub fn maximize_window(&self, id: u64) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if let Some(window) = windows.get_mut(&id) {
            if window.maximized {
                // Restore to previous size
                window.maximized = false;
                window.set_size(window.width, window.height);
            } else {
                // Maximize
                window.maximized = true;
                window.x = 0;
                window.y = 0;
                window.width = self.compositor_config.width;
                window.height = self.compositor_config.height;
            }
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Set window fullscreen
    pub fn set_fullscreen(&self, id: u64, fullscreen: bool) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if let Some(window) = windows.get_mut(&id) {
            window.fullscreen = fullscreen;
            if fullscreen {
                window.x = 0;
                window.y = 0;
                window.width = self.compositor_config.width;
                window.height = self.compositor_config.height;
            }
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Set window opacity
    pub fn set_opacity(&self, id: u64, opacity: f32) -> ServiceResult<()> {
        let mut windows = self.windows.lock();
        if let Some(window) = windows.get_mut(&id) {
            window.opacity = opacity.max(0.0).min(1.0);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Switch workspace
    pub fn switch_workspace(&self, workspace: u32) -> ServiceResult<()> {
        let workspaces = self.workspaces.lock();
        if workspaces.contains(&workspace) {
            // TODO: Hide/show windows based on workspace
            log::debug!("Switched to workspace {}", workspace);
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }

    /// Get the focused window
    pub fn get_focused_window(&self) -> Option<u64> {
        *self.focused_window.lock()
    }

    /// Get the current workspace
    pub fn get_current_workspace(&self) -> u32 {
        // TODO: Track current workspace
        0
    }

    /// Render a frame
    pub fn render_frame(&self) -> ServiceResult<()> {
        let frame_count = self.frame_counter.fetch_add(1, Ordering::SeqCst);

        // Get all visible windows
        let windows = self.windows.lock();
        let order = self.window_order.lock();
        
        let visible_windows: Vec<&Window> = order
            .iter()
            .filter_map(|id| windows.get(id))
            .filter(|w| w.visible && !w.minimized)
            .collect();

        // Render windows
        for window in visible_windows {
            // TODO: Render each window
            // For now, just track the frame
        }

        // Update display
        self.display.present()?;

        if frame_count % 60 == 0 {
            log::debug!("Rendered frame {}", frame_count);
        }

        Ok(())
    }

    /// Run the compositor main loop
    pub fn run(&self) {
        log::info!("Compositor running");

        self.started.store(true, Ordering::Release);

        let frame_duration = 1_000_000_000 / self.compositor_config.refresh_rate;

        while self.running.load(Ordering::Acquire) {
            let start = syro_syscall::user::clock_get(0).unwrap_or(0);

            // Process input events
            self.input.process_events();

            // Render frame
            let _ = self.render_frame();

            // Calculate sleep time
            let elapsed = syro_syscall::user::clock_get(0).unwrap_or(0).saturating_sub(start);
            if elapsed < frame_duration {
                let sleep_ms = (frame_duration - elapsed) / 1_000_000;
                syro_std::thread::sleep(sleep_ms);
            }
        }

        log::info!("Compositor stopping");
    }
}

impl Service for CompositorService {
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

        log::info!("Starting compositor...");

        *self.status.lock() = ServiceStatus::Starting;

        // Initialize display
        self.display.init(self.compositor_config.width, self.compositor_config.height)?;

        // Initialize input
        self.input.init()?;

        // Initialize renderer
        self.renderer.init()?;

        // Create default windows
        // For now, create a sample window
        let _ = self.create_window("Syro Desktop", 100, 100, 800, 600);

        self.running.store(true, Ordering::Release);
        *self.status.lock() = ServiceStatus::Running;

        self.run();

        Ok(())
    }

    fn stop(&self) -> ServiceResult<()> {
        if !self.status().is_running() {
            return Err(ServiceError::NotRunning);
        }

        log::info!("Stopping compositor...");

        self.running.store(false, Ordering::Release);
        *self.status.lock() = ServiceStatus::Stopped;

        // Cleanup
        self.display.shutdown()?;

        Ok(())
    }

    fn health_check(&self) -> Option<&dyn HealthCheck> {
        static HEALTH_CHECK: CompositorHealthCheck = CompositorHealthCheck;
        Some(&HEALTH_CHECK)
    }

    fn config(&self) -> &ServiceConfig {
        &self.config
    }

    fn pid(&self) -> Option<syro_abi::Pid> {
        Some(syro_std::sys::getpid())
    }
}

/// Compositor health check
struct CompositorHealthCheck;

impl HealthCheck for CompositorHealthCheck {
    fn name(&self) -> &str {
        "compositor_health"
    }

    fn check(&self) -> HealthCheckResult {
        if let Some(service) = syro_service_common::service::get_service("compositor") {
            if service.status().is_running() {
                return HealthCheckResult::healthy("Compositor is healthy");
            }
        }
        HealthCheckResult::unhealthy("Compositor is not running")
    }
}

/// Global compositor instance
static COMPOSITOR_SERVICE: CompositorService = CompositorService::new();

/// Initialize the compositor
pub fn init() -> ServiceResult<()> {
    syro_service_common::init();
    syro_service_common::service::register_service(Arc::new(COMPOSITOR_SERVICE))
}

/// Create a window
pub fn create_window(title: &str, x: i32, y: i32, width: u32, height: u32) -> ServiceResult<u64> {
    COMPOSITOR_SERVICE.create_window(title, x, y, width, height)
}

/// Destroy a window
pub fn destroy_window(id: u64) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.destroy_window(id)
}

/// Get a window
pub fn get_window(id: u64) -> Option<Window> {
    COMPOSITOR_SERVICE.get_window(id)
}

/// Get all windows
pub fn get_windows() -> Vec<Window> {
    COMPOSITOR_SERVICE.get_windows()
}

/// Focus a window
pub fn focus_window(id: u64) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.focus_window(id)
}

/// Move a window
pub fn move_window(id: u64, x: i32, y: i32) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.move_window(id, x, y)
}

/// Resize a window
pub fn resize_window(id: u64, width: u32, height: u32) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.resize_window(id, width, height)
}

/// Minimize a window
pub fn minimize_window(id: u64) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.minimize_window(id)
}

/// Restore a window
pub fn restore_window(id: u64) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.restore_window(id)
}

/// Maximize a window
pub fn maximize_window(id: u64) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.maximize_window(id)
}

/// Set fullscreen
pub fn set_fullscreen(id: u64, fullscreen: bool) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.set_fullscreen(id, fullscreen)
}

/// Set opacity
pub fn set_opacity(id: u64, opacity: f32) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.set_opacity(id, opacity)
}

/// Switch workspace
pub fn switch_workspace(workspace: u32) -> ServiceResult<()> {
    COMPOSITOR_SERVICE.switch_workspace(workspace)
}

/// Get focused window
pub fn get_focused_window() -> Option<u64> {
    COMPOSITOR_SERVICE.get_focused_window()
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Compositor v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = init() {
        log::error!("Failed to initialize compositor: {:?}", e);
        return 1;
    }

    if let Err(e) = syro_service_common::service::start_service("compositor") {
        log::error!("Failed to start compositor: {:?}", e);
        return 1;
    }

    log::info!("Compositor started successfully");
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