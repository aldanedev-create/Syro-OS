//! Syro Helix - Native Helix editor port for Syro OS
//!
//! This crate provides a native port of the Helix text editor,
//! connecting Helix's core editing logic directly to Syro OS
//! display and input drivers.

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

// Re-export Helix core types
pub use helix_core::{Rope, Selection, Transaction, Position, Range};
pub use helix_view::{Document, View, Editor, Theme};

// Syro OS integration modules
pub mod frontend;
pub mod input;
pub mod renderer;

use frontend::HelixFrontend;
use renderer::HelixRenderer;
use input::HelixInput;

/// Helix editor application
pub struct HelixApp {
    /// Editor instance
    editor: Editor,
    /// Frontend
    frontend: HelixFrontend,
    /// Renderer
    renderer: HelixRenderer,
    /// Input handler
    input_handler: HelixInput,
    /// Running flag
    running: AtomicBool,
    /// Application state
    state: AppState,
}

/// Application state
#[derive(Debug, Clone)]
pub struct AppState {
    /// Application name
    pub name: String,
    /// Application version
    pub version: String,
    /// Current file path
    pub current_file: Option<String>,
    /// Theme name
    pub theme: String,
    /// Font size
    pub font_size: u32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Syro Helix".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            current_file: None,
            theme: "default".to_string(),
            font_size: 14,
        }
    }
}

impl HelixApp {
    /// Create a new Helix application
    pub fn new() -> Self {
        // Initialize editor with default theme
        let mut editor = Editor::new();
        
        // Create a new document
        let doc = Document::new("".into());
        let doc_id = editor.add_document(doc);
        
        // Create a view
        let view = View::new(doc_id);
        editor.add_view(view);
        
        Self {
            editor,
            frontend: HelixFrontend::new(),
            renderer: HelixRenderer::new(),
            input_handler: HelixInput::new(),
            running: AtomicBool::new(false),
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> syro_sdk::SdkResult<()> {
        log::info!("Initializing Syro Helix");

        // Load settings
        if let Ok(theme) = syro_settings::APP_SETTINGS.get("editor.theme") {
            if let Some(t) = theme.as_string() {
                self.state.theme = t.to_string();
            }
        }

        if let Ok(font_size) = syro_settings::APP_SETTINGS.get("editor.font_size") {
            if let Some(f) = font_size.as_uint() {
                self.state.font_size = f as u32;
            }
        }

        // Initialize frontend
        self.frontend.init()?;

        // Initialize renderer
        self.renderer.init()?;

        // Initialize input handler
        self.input_handler.init()?;

        Ok(())
    }

    /// Open a file
    pub fn open_file(&mut self, path: &str) -> syro_sdk::SdkResult<()> {
        log::info!("Opening file: {}", path);

        // Read file content
        let content = syro_fs::FileSystem::read_to_string(path)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        // Create a new document
        let doc = Document::new(content.into());
        let doc_id = self.editor.add_document(doc);
        
        // Create a view for the document
        let view = View::new(doc_id);
        self.editor.add_view(view);

        self.state.current_file = Some(path.to_string());

        Ok(())
    }

    /// Save the current file
    pub fn save_file(&mut self) -> syro_sdk::SdkResult<()> {
        if let Some(path) = &self.state.current_file {
            let doc_id = self.editor.current_document_id();
            let doc = self.editor.document(doc_id)
                .ok_or(syro_sdk::SdkError::InvalidState)?;

            let content = doc.text().to_string();
            syro_fs::FileSystem::write_string(path, &content)
                .map_err(|_| syro_sdk::SdkError::InvalidState)?;
        }

        Ok(())
    }

    /// Run the editor
    pub fn run(&mut self) -> syro_sdk::SdkResult<()> {
        log::info!("Running Syro Helix");

        self.running.store(true, Ordering::Release);

        // Main event loop
        while self.running.load(Ordering::Acquire) {
            // Process input events
            self.input_handler.process_events();

            // Update editor state
            self.update_editor();

            // Render the editor
            self.render_editor()?;

            // Sleep for a short time to avoid busy loop
            syro_std::thread::sleep(16); // ~60 FPS
        }

        log::info!("Syro Helix exited");
        Ok(())
    }

    /// Update editor state
    fn update_editor(&mut self) {
        // Process key events
        while let Some(key) = self.input_handler.next_key() {
            // Handle key press
            self.handle_key(key);
        }
    }

    /// Handle a key press
    fn handle_key(&mut self, key: KeyEvent) {
        let doc_id = self.editor.current_document_id();
        let doc = self.editor.document_mut(doc_id);

        if let Some(doc) = doc {
            // Insert character
            if let Some(ch) = key.character {
                doc.insert_text(&ch.to_string());
            }

            // Handle special keys
            match key.keycode {
                13 => { // Enter
                    doc.insert_text("\n");
                }
                8 => { // Backspace
                    doc.backspace();
                }
                127 => { // Delete
                    doc.delete();
                }
                _ => {}
            }
        }
    }

    /// Render the editor
    fn render_editor(&mut self) -> syro_sdk::SdkResult<()> {
        let doc_id = self.editor.current_document_id();
        let doc = self.editor.document(doc_id);

        if let Some(doc) = doc {
            // Get the text content
            let text = doc.text();
            
            // Get the view
            let view = self.editor.current_view();
            
            if let Some(view) = view {
                // Render the document
                self.renderer.render_document(
                    text,
                    view.cursor_position(),
                    self.state.font_size,
                )?;
            }
        }

        Ok(())
    }

    /// Shutdown the application
    pub fn shutdown(&mut self) -> syro_sdk::SdkResult<()> {
        log::info!("Shutting down Syro Helix");

        self.running.store(false, Ordering::Release);
        self.renderer.shutdown();
        self.frontend.shutdown();

        Ok(())
    }
}

impl Default for HelixApp {
    fn default() -> Self {
        Self::new()
    }
}

/// Key event
#[derive(Debug, Clone)]
pub struct KeyEvent {
    /// Keycode
    pub keycode: u32,
    /// Character (if applicable)
    pub character: Option<char>,
    /// Modifier flags
    pub modifiers: u32,
    /// Pressed flag
    pub pressed: bool,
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