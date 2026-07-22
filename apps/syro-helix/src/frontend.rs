//! Syro Helix frontend - native UI for Helix editor

use crate::{HelixApp, KeyEvent};
use syro_sdk::{Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    ContainerWidget, Widget, Layout,
    Border, BorderStyle, Padding,
};
use alloc::boxed::Box;

/// Helix frontend
pub struct HelixFrontend {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Initialized flag
    initialized: bool,
}

impl HelixFrontend {
    /// Create a new frontend
    pub fn new() -> Self {
        Self {
            window: None,
            initialized: false,
        }
    }

    /// Initialize the frontend
    pub fn init(&mut self) -> syro_sdk::SdkResult<()> {
        if self.initialized {
            return Ok(());
        }

        log::debug!("Initializing Helix frontend");

        // Create the main window
        let window = WindowBuilder::new()
            .title("Syro Helix")
            .size(800, 600)
            .position(100, 100)
            .resizable(true)
            .visible(true)
            .build()?;

        self.window = Some(window);
        self.initialized = true;

        Ok(())
    }

    /// Shutdown the frontend
    pub fn shutdown(&mut self) {
        if !self.initialized {
            return;
        }

        self.initialized = false;
        log::debug!("Helix frontend shutdown");
    }

    /// Get the window
    pub fn window(&mut self) -> Option<&mut Box<dyn syro_gui::Window>> {
        self.window.as_mut()
    }

    /// Get the content area
    pub fn content_rect(&self) -> Option<syro_gui::Rect> {
        self.window.as_ref().map(|w| w.content_rect())
    }

    /// Check if initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
}

impl Default for HelixFrontend {
    fn default() -> Self {
        Self::new()
    }
}