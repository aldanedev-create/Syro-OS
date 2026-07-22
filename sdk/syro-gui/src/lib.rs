//! Syro OS GUI Components
//!
//! This crate provides GUI components for Syro OS applications including:
//! - Window management
//! - Controls (buttons, labels, text boxes, etc.)
//! - Layout management
//! - Event handling
//! - Theming
//! - Accessibility

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod controls;
pub mod window;

// Re-export for convenience
pub use controls::{
    Button, Label, TextBox, CheckBox, RadioButton, Slider,
    ProgressBar, ComboBox, ListBox, TreeView, TabControl,
    ScrollBar, ToolTip, Menu, MenuItem, ToolBar, StatusBar,
    ControlEvent, ControlHandler,
};

pub use window::{
    Window, WindowType, WindowState, WindowStyle,
    WindowEvent, WindowHandler, WindowManager,
};

// Re-export GUI toolkit types
pub use syro_gui_toolkit::{
    Color, Point, Size, Rect, Padding, Margin, Alignment, Font,
    Border, Shadow, Theme, ThemeVariant,
};

// Re-export SDK types
pub use syro_sdk::{
    AppManifest, AppInfo, Application, ApplicationBuilder,
    Lifecycle, LifecycleState, LifecycleEvent,
};

/// GUI version
pub const GUI_VERSION: &str = env!("CARGO_PKG_VERSION");

/// GUI initialization state
static GUI_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the GUI system
pub fn init() -> Result<(), GuiError> {
    if GUI_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize GUI toolkit
    // TODO: Initialize GUI toolkit

    GUI_INITIALIZED.store(true, Ordering::Release);
    log::debug!("GUI system initialized");
    Ok(())
}

/// Shutdown the GUI system
pub fn shutdown() {
    if !GUI_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    GUI_INITIALIZED.store(false, Ordering::Release);
    log::debug!("GUI system shutdown");
}

/// Check if the GUI system is initialized
pub fn is_initialized() -> bool {
    GUI_INITIALIZED.load(Ordering::Acquire)
}

/// GUI error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuiError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// Window not found
    WindowNotFound,
    /// Control not found
    ControlNotFound,
    /// Invalid state
    InvalidState,
    /// Not implemented
    NotImplemented,
    /// Permission denied
    PermissionDenied,
}

impl core::fmt::Display for GuiError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "GUI not initialized"),
            Self::AlreadyInitialized => write!(f, "GUI already initialized"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::WindowNotFound => write!(f, "Window not found"),
            Self::ControlNotFound => write!(f, "Control not found"),
            Self::InvalidState => write!(f, "Invalid state"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::PermissionDenied => write!(f, "Permission denied"),
        }
    }
}

/// GUI result type
pub type GuiResult<T> = core::result::Result<T, GuiError>;

/// GUI configuration
#[derive(Debug, Clone)]
pub struct GuiConfig {
    /// Theme name
    pub theme: String,
    /// Default font
    pub font: Font,
    /// Default font size
    pub font_size: f32,
    /// DPI scale factor
    pub dpi_scale: f32,
    /// Animation enabled
    pub animations: bool,
    /// Accessibility enabled
    pub accessibility: bool,
}

impl Default for GuiConfig {
    fn default() -> Self {
        Self {
            theme: "default".to_string(),
            font: Font::default(),
            font_size: 12.0,
            dpi_scale: 1.0,
            animations: true,
            accessibility: true,
        }
    }
}

/// Global GUI configuration
static GUI_CONFIG: spin::Mutex<GuiConfig> = spin::Mutex::new(GuiConfig::default());

/// Get the GUI configuration
pub fn config() -> GuiConfig {
    GUI_CONFIG.lock().clone()
}

/// Set the GUI configuration
pub fn set_config(config: GuiConfig) {
    *GUI_CONFIG.lock() = config;
}

/// Get the current theme
pub fn current_theme() -> Arc<Theme> {
    // TODO: Get theme from theme manager
    Arc::new(Theme::default())
}

/// Set the current theme
pub fn set_theme(name: &str) -> GuiResult<()> {
    // TODO: Set theme from theme manager
    log::debug!("Setting theme: {}", name);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gui_init() {
        assert!(!is_initialized());

        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }

    #[test]
    fn test_gui_config() {
        let config = GuiConfig::default();
        assert_eq!(config.theme, "default");
        assert_eq!(config.font_size, 12.0);
        assert!(config.animations);
        assert!(config.accessibility);
    }
}