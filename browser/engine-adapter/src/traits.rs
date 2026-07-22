//! Engine traits for the Syro OS browser adapter
//!
//! This module defines the core traits that all browser engines must implement.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// Engine error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    /// Engine not initialized
    NotInitialized,
    /// Engine not supported
    NotSupported,
    /// Invalid URL
    InvalidUrl,
    /// Load failed
    LoadFailed,
    /// Render failed
    RenderFailed,
    /// Out of memory
    OutOfMemory,
    /// Invalid input
    InvalidInput,
    /// Timeout
    Timeout,
    /// Permission denied
    PermissionDenied,
    /// Unknown error
    Unknown,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Engine not initialized"),
            Self::NotSupported => write!(f, "Engine not supported"),
            Self::InvalidUrl => write!(f, "Invalid URL"),
            Self::LoadFailed => write!(f, "Load failed"),
            Self::RenderFailed => write!(f, "Render failed"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::InvalidInput => write!(f, "Invalid input"),
            Self::Timeout => write!(f, "Timeout"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::Unknown => write!(f, "Unknown error"),
        }
    }
}

/// Engine result type
pub type EngineResult<T> = core::result::Result<T, EngineError>;

/// Engine capabilities
#[derive(Debug, Clone, Copy, Default)]
pub struct EngineCapabilities {
    /// Supports JavaScript
    pub javascript: bool,
    /// Supports CSS
    pub css: bool,
    /// Supports HTML5
    pub html5: bool,
    /// Supports WebAssembly
    pub wasm: bool,
    /// Supports WebGL
    pub webgl: bool,
    /// Supports WebRTC
    pub webrtc: bool,
    /// Supports Audio
    pub audio: bool,
    /// Supports Video
    pub video: bool,
    /// Supports Canvas
    pub canvas: bool,
    /// Supports SVG
    pub svg: bool,
    /// Supports MathML
    pub mathml: bool,
    /// Supports WebAuthn
    pub webauthn: bool,
}

/// Load progress
#[derive(Debug, Clone, Copy)]
pub struct LoadProgress {
    /// Progress percentage (0-100)
    pub percent: u8,
    /// Loaded bytes
    pub loaded_bytes: u64,
    /// Total bytes
    pub total_bytes: u64,
    /// Number of resources loaded
    pub resources_loaded: u32,
    /// Total resources
    pub total_resources: u32,
}

impl LoadProgress {
    /// Create a new load progress
    pub const fn new(percent: u8) -> Self {
        Self {
            percent,
            loaded_bytes: 0,
            total_bytes: 0,
            resources_loaded: 0,
            total_resources: 0,
        }
    }

    /// Check if loading is complete
    pub fn is_complete(&self) -> bool {
        self.percent >= 100
    }
}

/// Navigation action
#[derive(Debug, Clone)]
pub enum NavigationAction {
    /// Navigate to a URL
    Navigate(String),
    /// Go back
    Back,
    /// Go forward
    Forward,
    /// Reload
    Reload,
    /// Stop loading
    Stop,
}

/// Engine configuration
#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// User agent string
    pub user_agent: String,
    /// Default character encoding
    pub encoding: String,
    /// Enable JavaScript
    pub javascript_enabled: bool,
    /// Enable cookies
    pub cookies_enabled: bool,
    /// Enable local storage
    pub local_storage_enabled: bool,
    /// Enable session storage
    pub session_storage_enabled: bool,
    /// Enable cache
    pub cache_enabled: bool,
    /// Enable images
    pub images_enabled: bool,
    /// Enable CSS
    pub css_enabled: bool,
    /// Enable plugins
    pub plugins_enabled: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            user_agent: "Syro Browser/0.1".to_string(),
            encoding: "UTF-8".to_string(),
            javascript_enabled: true,
            cookies_enabled: true,
            local_storage_enabled: true,
            session_storage_enabled: true,
            cache_enabled: true,
            images_enabled: true,
            css_enabled: true,
            plugins_enabled: false,
        }
    }
}

/// Engine trait - the main interface for browser engines
pub trait Engine: Send + Sync {
    /// Get the engine name
    fn name(&self) -> &str;

    /// Get the engine version
    fn version(&self) -> &str;

    /// Get the engine type
    fn engine_type(&self) -> super::EngineType;

    /// Get engine capabilities
    fn capabilities(&self) -> EngineCapabilities;

    /// Initialize the engine
    fn init(&mut self, config: &EngineConfig) -> EngineResult<()>;

    /// Shutdown the engine
    fn shutdown(&mut self) -> EngineResult<()>;

    /// Load a URL
    fn load_url(&mut self, url: &str) -> EngineResult<()>;

    /// Load HTML content directly
    fn load_html(&mut self, html: &str, base_url: &str) -> EngineResult<()>;

    /// Navigate (back, forward, reload, stop)
    fn navigate(&mut self, action: NavigationAction) -> EngineResult<()>;

    /// Render the current page to a surface
    fn render(&mut self, surface: u64, width: u32, height: u32) -> EngineResult<()>;

    /// Get the page title
    fn title(&self) -> Option<String>;

    /// Get the current URL
    fn url(&self) -> Option<String>;

    /// Get the load progress
    fn load_progress(&self) -> Option<LoadProgress>;

    /// Check if the page is loaded
    fn is_loaded(&self) -> bool;

    /// Check if the page is loading
    fn is_loading(&self) -> bool;

    /// Send a key event to the engine
    fn key_event(&mut self, keycode: u32, pressed: bool, modifiers: KeyModifiers) -> EngineResult<()>;

    /// Send a mouse event to the engine
    fn mouse_event(&mut self, x: u32, y: u32, button: MouseButton, pressed: bool) -> EngineResult<()>;

    /// Send a mouse motion event to the engine
    fn mouse_motion(&mut self, x: u32, y: u32) -> EngineResult<()>;

    /// Send a mouse wheel event to the engine
    fn mouse_wheel(&mut self, delta: i32) -> EngineResult<()>;

    /// Send a touch event to the engine
    fn touch_event(&mut self, id: u32, x: u32, y: u32, pressed: bool) -> EngineResult<()>;

    /// Execute JavaScript code
    fn execute_script(&mut self, script: &str) -> EngineResult<String>;

    /// Set cookie
    fn set_cookie(&mut self, name: &str, value: &str, domain: &str, path: &str) -> EngineResult<()>;

    /// Get cookie
    fn get_cookie(&mut self, domain: &str, path: &str) -> Option<String>;

    /// Clear all cookies
    fn clear_cookies(&mut self) -> EngineResult<()>;

    /// Save a snapshot of the current page
    fn save_snapshot(&mut self) -> EngineResult<Vec<u8>>;

    /// Get the page text content
    fn text_content(&mut self) -> EngineResult<String>;

    /// Find text on the page
    fn find_text(&mut self, query: &str) -> EngineResult<Vec<FindResult>>;

    /// Set zoom level
    fn set_zoom(&mut self, zoom: f32) -> EngineResult<()>;

    /// Get zoom level
    fn zoom(&self) -> f32;

    /// Get the engine configuration
    fn config(&self) -> &EngineConfig;

    /// Update the engine configuration
    fn update_config(&mut self, config: &EngineConfig) -> EngineResult<()>;
}

/// Key modifiers for keyboard events
#[derive(Debug, Clone, Copy)]
pub struct KeyModifiers {
    /// Shift key
    pub shift: bool,
    /// Control key
    pub ctrl: bool,
    /// Alt key
    pub alt: bool,
    /// Meta key (Windows/Super)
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

    /// Create modifiers with shift
    pub const fn shift() -> Self {
        Self {
            shift: true,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }

    /// Create modifiers with control
    pub const fn ctrl() -> Self {
        Self {
            shift: false,
            ctrl: true,
            alt: false,
            meta: false,
        }
    }

    /// Create modifiers with alt
    pub const fn alt() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: true,
            meta: false,
        }
    }

    /// Create modifiers with meta
    pub const fn meta() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            meta: true,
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

/// Find result
#[derive(Debug, Clone)]
pub struct FindResult {
    /// Match text
    pub text: String,
    /// X position
    pub x: u32,
    /// Y position
    pub y: u32,
    /// Width
    pub width: u32,
    /// Height
    pub height: u32,
    /// Match index
    pub index: u32,
}

/// Engine event listener trait
pub trait EngineEventListener: Send + Sync {
    /// Called when navigation starts
    fn on_navigation_start(&self, url: &str);

    /// Called when navigation completes
    fn on_navigation_complete(&self, url: &str);

    /// Called when navigation fails
    fn on_navigation_failed(&self, url: &str, error: &str);

    /// Called when load progress updates
    fn on_progress(&self, progress: &LoadProgress);

    /// Called when the title changes
    fn on_title_change(&self, title: &str);

    /// Called when the URL changes
    fn on_url_change(&self, url: &str);

    /// Called when a new window is requested
    fn on_new_window(&self, url: &str);

    /// Called when a download is requested
    fn on_download(&self, url: &str, mime_type: &str);

    /// Called when a console message is logged
    fn on_console_message(&self, level: &str, message: &str);

    /// Called when an error occurs
    fn on_error(&self, error: &str);
}

/// Engine builder for constructing engines with custom configuration
pub struct EngineBuilder {
    /// Engine type
    engine_type: super::EngineType,
    /// Engine configuration
    config: EngineConfig,
    /// Event listener
    event_listener: Option<Box<dyn EngineEventListener>>,
}

impl EngineBuilder {
    /// Create a new engine builder
    pub fn new(engine_type: super::EngineType) -> Self {
        Self {
            engine_type,
            config: EngineConfig::default(),
            event_listener: None,
        }
    }

    /// Set the engine configuration
    pub fn config(mut self, config: EngineConfig) -> Self {
        self.config = config;
        self
    }

    /// Set the user agent
    pub fn user_agent(mut self, user_agent: &str) -> Self {
        self.config.user_agent = user_agent.to_string();
        self
    }

    /// Enable/disable JavaScript
    pub fn javascript(mut self, enabled: bool) -> Self {
        self.config.javascript_enabled = enabled;
        self
    }

    /// Enable/disable cookies
    pub fn cookies(mut self, enabled: bool) -> Self {
        self.config.cookies_enabled = enabled;
        self
    }

    /// Set the event listener
    pub fn event_listener(mut self, listener: Box<dyn EngineEventListener>) -> Self {
        self.event_listener = Some(listener);
        self
    }

    /// Build the engine
    pub fn build(self) -> EngineResult<Box<dyn Engine>> {
        let mut engine = super::EngineFactory::create(self.engine_type)?;
        engine.init(&self.config)?;
        Ok(engine)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_progress() {
        let progress = LoadProgress::new(50);
        assert_eq!(progress.percent, 50);
        assert!(!progress.is_complete());

        let progress = LoadProgress::new(100);
        assert!(progress.is_complete());
    }

    #[test]
    fn test_key_modifiers() {
        let mods = KeyModifiers::empty();
        assert!(!mods.shift);
        assert!(!mods.ctrl);

        let mods = KeyModifiers::shift();
        assert!(mods.shift);
        assert!(!mods.ctrl);
    }

    #[test]
    fn test_engine_builder() {
        #[cfg(feature = "mock")]
        {
            let builder = EngineBuilder::new(super::super::EngineType::Mock)
                .user_agent("Test Browser")
                .javascript(true)
                .cookies(true);

            let result = builder.build();
            assert!(result.is_ok());
        }
    }
}