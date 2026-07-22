//! Application framework for Syro OS SDK
//!
//! This module provides the core application framework including:
//! - Application creation and lifecycle
//! - Window management
//! - Event handling
//! - Service integration

use crate::{SdkResult, SdkError, AppManifest, AppInfo, lifecycle};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use syro_gui_toolkit::{Window, Widget, Color, Size, Point, Rect};

/// Application trait - main interface for Syro OS applications
pub trait Application: Send + Sync {
    /// Get the application manifest
    fn manifest(&self) -> &AppManifest;

    /// Initialize the application
    fn init(&mut self) -> SdkResult<()> {
        Ok(())
    }

    /// Create the main window
    fn create_window(&mut self) -> SdkResult<Box<dyn Window>>;

    /// Handle application events
    fn handle_event(&mut self, event: AppEvent) -> SdkResult<()>;

    /// Run the application
    fn run(&mut self) -> SdkResult<()> {
        self.init()?;

        // Create main window
        let _window = self.create_window()?;

        // Main event loop
        while !self.should_exit() {
            // Process events
            // TODO: Implement event loop

            // Yield to other tasks
            syro_std::thread::yield_now();
        }

        self.shutdown()
    }

    /// Check if the application should exit
    fn should_exit(&self) -> bool {
        false
    }

    /// Shutdown the application
    fn shutdown(&mut self) -> SdkResult<()> {
        Ok(())
    }

    /// Get the application information
    fn info(&self) -> &AppInfo {
        &self.manifest().info
    }

    /// Get the application name
    fn name(&self) -> &str {
        &self.manifest().info.name
    }

    /// Get the application ID
    fn id(&self) -> &str {
        &self.manifest().info.id
    }
}

/// Application event types
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// Application started
    Started,
    /// Application about to exit
    AboutToExit,
    /// Application paused
    Paused,
    /// Application resumed
    Resumed,
    /// Window created
    WindowCreated { window_id: u64 },
    /// Window closed
    WindowClosed { window_id: u64 },
    /// Window focused
    WindowFocused { window_id: u64 },
    /// Window unfocused
    WindowUnfocused { window_id: u64 },
    /// Custom event
    Custom(Box<dyn core::any::Any + Send>),
}

/// Window handle
#[derive(Debug, Clone)]
pub struct WindowHandle {
    /// Window ID
    pub id: u64,
    /// Window title
    pub title: String,
    /// Window position
    pub position: Point,
    /// Window size
    pub size: Size,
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
}

impl WindowHandle {
    /// Create a new window handle
    pub fn new(id: u64) -> Self {
        Self {
            id,
            title: "Window".to_string(),
            position: Point::new(100, 100),
            size: Size::new(800, 600),
            visible: true,
            focused: false,
            minimized: false,
            maximized: false,
            fullscreen: false,
        }
    }

    /// Show the window
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Hide the window
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Focus the window
    pub fn focus(&mut self) {
        self.focused = true;
    }

    /// Unfocus the window
    pub fn unfocus(&mut self) {
        self.focused = false;
    }

    /// Minimize the window
    pub fn minimize(&mut self) {
        self.minimized = true;
    }

    /// Restore the window from minimized
    pub fn restore(&mut self) {
        self.minimized = false;
    }

    /// Maximize the window
    pub fn maximize(&mut self) {
        self.maximized = true;
    }

    /// Unmaximize the window
    pub fn unmaximize(&mut self) {
        self.maximized = false;
    }

    /// Toggle fullscreen
    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
    }

    /// Get the window rectangle
    pub fn rect(&self) -> Rect {
        Rect::new(
            self.position.x,
            self.position.y,
            self.size.width,
            self.size.height,
        )
    }

    /// Set the window position
    pub fn set_position(&mut self, x: i32, y: i32) {
        self.position = Point::new(x, y);
    }

    /// Set the window size
    pub fn set_size(&mut self, width: u32, height: u32) {
        self.size = Size::new(width, height);
    }

    /// Set the window title
    pub fn set_title(&mut self, title: &str) {
        self.title = title.to_string();
    }
}

/// Window builder for creating windows
pub struct WindowBuilder {
    /// Window title
    title: String,
    /// Window position
    position: Point,
    /// Window size
    size: Size,
    /// Minimum size
    min_size: Size,
    /// Maximum size
    max_size: Size,
    /// Resizable flag
    resizable: bool,
    /// Decorated flag
    decorated: bool,
    /// Visible flag
    visible: bool,
    /// Fullscreen flag
    fullscreen: bool,
}

impl WindowBuilder {
    /// Create a new window builder
    pub fn new() -> Self {
        Self {
            title: "Window".to_string(),
            position: Point::new(100, 100),
            size: Size::new(800, 600),
            min_size: Size::new(100, 100),
            max_size: Size::new(4096, 4096),
            resizable: true,
            decorated: true,
            visible: true,
            fullscreen: false,
        }
    }

    /// Set the title
    pub fn title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    /// Set the position
    pub fn position(mut self, x: i32, y: i32) -> Self {
        self.position = Point::new(x, y);
        self
    }

    /// Set the size
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    /// Set the minimum size
    pub fn min_size(mut self, width: u32, height: u32) -> Self {
        self.min_size = Size::new(width, height);
        self
    }

    /// Set the maximum size
    pub fn max_size(mut self, width: u32, height: u32) -> Self {
        self.max_size = Size::new(width, height);
        self
    }

    /// Set resizable flag
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Set decorated flag
    pub fn decorated(mut self, decorated: bool) -> Self {
        self.decorated = decorated;
        self
    }

    /// Set visible flag
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Set fullscreen flag
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Build the window
    pub fn build(self) -> SdkResult<Box<dyn Window>> {
        // TODO: Create actual window using compositor
        Err(SdkError::NotImplemented)
    }
}

impl Default for WindowBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Application builder
pub struct ApplicationBuilder {
    /// Application manifest
    manifest: AppManifest,
    /// Application instance
    app: Option<Box<dyn Application>>,
    /// Window builder
    window_builder: Option<WindowBuilder>,
}

impl ApplicationBuilder {
    /// Create a new application builder
    pub fn new(id: &str, name: &str, version: &str) -> Self {
        Self {
            manifest: AppManifest::new(id, name, version),
            app: None,
            window_builder: None,
        }
    }

    /// Set the application instance
    pub fn app(mut self, app: Box<dyn Application>) -> Self {
        self.app = Some(app);
        self
    }

    /// Set the manifest
    pub fn manifest(mut self, manifest: AppManifest) -> Self {
        self.manifest = manifest;
        self
    }

    /// Set the window builder
    pub fn window(mut self, window_builder: WindowBuilder) -> Self {
        self.window_builder = Some(window_builder);
        self
    }

    /// Build and run the application
    pub fn build(self) -> SdkResult<()> {
        let mut app = self.app.ok_or(SdkError::InvalidState)?;

        // Run the application
        app.run()
    }

    /// Build the application without running
    pub fn build_app(self) -> SdkResult<Box<dyn Application>> {
        self.app.ok_or(SdkError::InvalidState)
    }
}

/// Application manager
pub struct AppManager {
    /// Registered applications
    apps: Vec<Box<dyn Application>>,
    /// Active application
    active: Option<usize>,
    /// Running flag
    running: AtomicBool,
}

impl AppManager {
    /// Create a new application manager
    pub const fn new() -> Self {
        Self {
            apps: Vec::new(),
            active: None,
            running: AtomicBool::new(false),
        }
    }

    /// Register an application
    pub fn register(&mut self, app: Box<dyn Application>) {
        self.apps.push(app);
    }

    /// Run an application
    pub fn run(&mut self, index: usize) -> SdkResult<()> {
        if index >= self.apps.len() {
            return Err(SdkError::InvalidArgument);
        }

        self.running.store(true, Ordering::Release);
        self.active = Some(index);

        let app = &mut self.apps[index];
        let result = app.run();

        self.running.store(false, Ordering::Release);
        self.active = None;

        result
    }

    /// Run all applications
    pub fn run_all(&mut self) -> SdkResult<()> {
        for i in 0..self.apps.len() {
            self.run(i)?;
        }
        Ok(())
    }

    /// Shutdown all applications
    pub fn shutdown_all(&mut self) -> SdkResult<()> {
        for app in &mut self.apps {
            app.shutdown()?;
        }
        Ok(())
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    /// Get the active application
    pub fn active(&self) -> Option<&dyn Application> {
        self.active.and_then(|idx| self.apps.get(idx).map(|a| a.as_ref()))
    }

    /// Get the active application (mutable)
    pub fn active_mut(&mut self) -> Option<&mut dyn Application> {
        self.active.and_then(|idx| self.apps.get_mut(idx).map(|a| a.as_mut()))
    }

    /// Get all applications
    pub fn apps(&self) -> &[Box<dyn Application>] {
        &self.apps
    }
}

impl Default for AppManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestApp {
        manifest: AppManifest,
        initialized: bool,
    }

    impl TestApp {
        fn new() -> Self {
            Self {
                manifest: AppManifest::new("test.app", "Test App", "1.0.0"),
                initialized: false,
            }
        }
    }

    impl Application for TestApp {
        fn manifest(&self) -> &AppManifest {
            &self.manifest
        }

        fn create_window(&mut self) -> SdkResult<Box<dyn Window>> {
            Err(SdkError::NotImplemented)
        }

        fn handle_event(&mut self, _event: AppEvent) -> SdkResult<()> {
            Ok(())
        }

        fn init(&mut self) -> SdkResult<()> {
            self.initialized = true;
            Ok(())
        }

        fn shutdown(&mut self) -> SdkResult<()> {
            self.initialized = false;
            Ok(())
        }
    }

    #[test]
    fn test_app_manager() {
        let mut manager = AppManager::new();

        let app = Box::new(TestApp::new());
        manager.register(app);

        assert_eq!(manager.apps().len(), 1);
        assert!(!manager.is_running());

        // Run the app
        let result = manager.run(0);
        assert!(result.is_ok());
    }

    #[test]
    fn test_window_builder() {
        let builder = WindowBuilder::new()
            .title("Test Window")
            .position(50, 50)
            .size(640, 480)
            .resizable(false);

        assert_eq!(builder.title, "Test Window");
        assert_eq!(builder.position.x, 50);
        assert_eq!(builder.position.y, 50);
        assert_eq!(builder.size.width, 640);
        assert_eq!(builder.size.height, 480);
        assert!(!builder.resizable);
    }
}