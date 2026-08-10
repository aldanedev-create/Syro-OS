//! Application framework for the GUI toolkit
//!
//! This module provides the application framework including:
//! - Application lifecycle
//! - Event loop
//! - Window management
//! - Application configuration
use alloc::string::ToString;
use crate::{GuiResult, GuiError, Widget, Rect, Size, Point};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::sync::Arc;
use core::cell::RefCell;

/// Application configuration
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Application name
    pub name: String,
    /// Application ID
    pub id: String,
    /// Application version
    pub version: String,
    /// Application icon
    pub icon: String,
    /// Default window size
    pub default_size: Size,
    /// Default window position
    pub default_position: Point,
    /// Enable accessibility
    pub accessibility: bool,
    /// Theme
    pub theme: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "Application".to_string(),
            id: "app".to_string(),
            version: "0.1.0".to_string(),
            icon: String::new(),
            default_size: Size::new(800, 600),
            default_position: Point::new(100, 100),
            accessibility: true,
            theme: "default".to_string(),
        }
    }
}

/// Application trait
pub trait Application {
    /// Get the application configuration
    fn config(&self) -> &AppConfig;

    /// Initialize the application
    fn init(&mut self) -> GuiResult<()>;

    /// Create the main window
    fn create_window(&mut self) -> GuiResult<Box<dyn Window>>;

    /// Handle application events
    fn handle_event(&mut self, event: AppEvent) -> GuiResult<()>;

    /// Run the application
    fn run(&mut self) -> GuiResult<()> {
        // Initialize
        self.init()?;

        // Create main window
        let window = self.create_window()?;

        // Event loop
        loop {
            // Process events
            // TODO: Implement event loop

            // Check for exit
            if self.should_exit() {
                break;
            }
        }

        Ok(())
    }

    /// Check if the application should exit
    fn should_exit(&self) -> bool {
        false
    }

    /// Shutdown the application
    fn shutdown(&mut self) -> GuiResult<()> {
        Ok(())
    }
}

/// Window trait
pub trait Window {
    /// Get the window ID
    fn id(&self) -> u64;

    /// Get the window title
    fn title(&self) -> &str;

    /// Set the window title
    fn set_title(&mut self, title: &str);

    /// Get the window position
    fn position(&self) -> Point;

    /// Set the window position
    fn set_position(&mut self, position: Point);

    /// Get the window size
    fn size(&self) -> Size;

    /// Set the window size
    fn set_size(&mut self, size: Size);

    /// Get the content area
    fn content_rect(&self) -> Rect;

    /// Get the root widget
    fn root(&self) -> &dyn Widget;

    /// Get the root widget (mutable)
    fn root_mut(&mut self) -> &mut dyn Widget;

    /// Show the window
    fn show(&mut self);

    /// Hide the window
    fn hide(&mut self);

    /// Close the window
    fn close(&mut self);

    /// Handle window events
    fn handle_event(&mut self, event: WindowEvent) -> GuiResult<()>;

    /// Render the window
    fn render(&mut self) -> GuiResult<()>;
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
    /// Custom event
    Custom(Box<dyn core::any::Any + Send>),
}

/// Window event types
#[derive(Debug, Clone)]
pub enum WindowEvent {
    /// Window shown
    Shown,
    /// Window hidden
    Hidden,
    /// Window moved
    Moved { position: Point },
    /// Window resized
    Resized { size: Size },
    /// Window focused
    Focused,
    /// Window unfocused
    Unfocused,
    /// Window minimized
    Minimized,
    /// Window restored
    Restored,
    /// Close requested
    CloseRequested,
    /// Key event
    Key { keycode: u32, pressed: bool, modifiers: KeyModifiers },
    /// Mouse event
    Mouse { position: Point, button: MouseButton, pressed: bool },
    /// Mouse motion
    MouseMotion { position: Point, delta: Point },
    /// Mouse wheel
    MouseWheel { delta: i32 },
    /// Touch event
    Touch { id: u32, position: Point, pressed: bool },
}

/// Key modifiers
#[derive(Debug, Clone, Copy)]
pub struct KeyModifiers {
    /// Shift key
    pub shift: bool,
    /// Control key
    pub ctrl: bool,
    /// Alt key
    pub alt: bool,
    /// Meta key
    pub meta: bool,
}

impl KeyModifiers {
    /// Create empty modifiers
    pub const fn empty() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }
}

/// Mouse button
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    /// Left button
    Left,
    /// Right button
    Right,
    /// Middle button
    Middle,
    /// Button 4
    Button4,
    /// Button 5
    Button5,
}

/// Window builder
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
    pub fn build(self) -> GuiResult<Box<dyn Window>> {
        // TODO: Create actual window
        Err(GuiError::NotImplemented)
    }
}

impl Default for WindowBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Application manager
pub struct AppManager {
    /// Registered applications
    apps: Vec<Box<dyn Application>>,
    /// Active application
    active: Option<usize>,
    /// Running flag
    running: bool,
}

impl AppManager {
    /// Create a new application manager
    pub const fn new() -> Self {
        Self {
            apps: Vec::new(),
            active: None,
            running: false,
        }
    }

    /// Register an application
    pub fn register(&mut self, app: Box<dyn Application>) -> GuiResult<()> {
        self.apps.push(app);
        Ok(())
    }

    /// Run an application
    pub fn run(&mut self, index: usize) -> GuiResult<()> {
        if index >= self.apps.len() {
            return Err(GuiError::WidgetNotFound);
        }

        self.running = true;
        self.active = Some(index);

        let app = &mut self.apps[index];
        app.run()?;

        self.running = false;
        self.active = None;

        Ok(())
    }

    /// Run all applications
    pub fn run_all(&mut self) -> GuiResult<()> {
        for i in 0..self.apps.len() {
            self.run(i)?;
        }
        Ok(())
    }

    /// Shutdown all applications
    pub fn shutdown_all(&mut self) -> GuiResult<()> {
        for app in &mut self.apps {
            app.shutdown()?;
        }
        Ok(())
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Get the active application
    pub fn active(&self) -> Option<&dyn Application> {
        self.active.and_then(|idx| self.apps.get(idx).map(|a| a.as_ref()))
    }

    /// Get the active application (mutable)
    pub fn active_mut(&mut self) -> Option<&mut dyn Application> {
        self.active.and_then(|idx| self.apps.get_mut(idx).map(|a| a.as_mut()))
    }
}

impl Default for AppManager {
    fn default() -> Self {
        Self::new()
    }
}