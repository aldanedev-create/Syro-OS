//! Hello Window - A simple Syro OS GUI example
//!
//! This example demonstrates how to create a window with a button
//! and label using the Syro OS GUI toolkit.

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
    Border, BorderStyle, Padding,
};
use syro_settings::APP_SETTINGS;
use syro_notify::{notify, NotificationPriority};

/// Hello Window application
pub struct HelloWindowApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Button
    button: Option<Button>,
    /// Label
    label: Option<Label>,
    /// Click counter
    click_count: u32,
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
    /// Theme
    pub theme: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Hello Window".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            theme: "default".to_string(),
        }
    }
}

impl HelloWindowApp {
    /// Create a new hello window application
    pub fn new() -> Self {
        Self {
            window: None,
            button: None,
            label: None,
            click_count: 0,
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Hello Window");

        // Load settings
        if let Ok(theme) = APP_SETTINGS.get("system.theme") {
            if let Some(theme_str) = theme.as_string() {
                self.state.theme = theme_str.to_string();
            }
        }

        // Send startup notification
        let _ = notify(
            "hello-window",
            "Application Started",
            "Hello Window is now running",
        );

        Ok(())
    }

    /// Create the main window
    pub fn create_window(&mut self) -> SdkResult<()> {
        log::info!("Creating main window");

        // Create a window builder
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(480, 320)
            .position(100, 100)
            .resizable(true)
            .visible(true)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        Ok(())
    }

    /// Create UI elements
    pub fn create_ui(&mut self) -> SdkResult<()> {
        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. MAIN CONTAINER
        // ============================================================
        let mut container = ContainerWidget::new()
            .padding(Padding::all(20))
            .background(Color::opaque(240, 240, 240))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // ============================================================
        // 2. TITLE LABEL
        // ============================================================
        let mut title_label = Label::new(1, "Hello, Syro OS!");
        title_label.set_font_size(24);
        title_label.set_color(Color::opaque(33, 150, 243));
        title_label.set_alignment(syro_gui::Alignment::Center);

        // ============================================================
        // 3. SUBTITLE LABEL
        // ============================================================
        let mut subtitle_label = Label::new(2, "Welcome to the Syro OS GUI Toolkit");
        subtitle_label.set_font_size(14);
        subtitle_label.set_color(Color::opaque(100, 100, 100));
        subtitle_label.set_alignment(syro_gui::Alignment::Center);

        // ============================================================
        // 4. CLICK LABEL
        // ============================================================
        let mut click_label = Label::new(3, "Clicks: 0");
        click_label.set_font_size(16);
        click_label.set_color(Color::opaque(33, 33, 33));
        click_label.set_alignment(syro_gui::Alignment::Center);

        // ============================================================
        // 5. BUTTON
        // ============================================================
        let mut button = Button::new(4, "Click Me!");
        button.set_size(Size::new(120, 40));
        button.set_handler(Box::new(ButtonHandler {
            app: self as *mut HelloWindowApp,
        }));

        // ============================================================
        // 6. LAYOUT
        // ============================================================
        // Calculate positions
        let center_x = content_rect.width / 2;
        let center_y = content_rect.height / 2;

        // Position title
        title_label.set_position(Point::new(
            content_rect.x + 20,
            content_rect.y + 30,
        ));
        title_label.set_size(Size::new(
            content_rect.width - 40,
            40,
        ));

        // Position subtitle
        subtitle_label.set_position(Point::new(
            content_rect.x + 20,
            content_rect.y + 70,
        ));
        subtitle_label.set_size(Size::new(
            content_rect.width - 40,
            25,
        ));

        // Position button
        button.set_position(Point::new(
            (center_x - 60) as i32,
            (center_y + 20) as i32,
        ));

        // Position click label
        click_label.set_position(Point::new(
            content_rect.x + 20,
            content_rect.y + content_rect.height - 60,
        ));
        click_label.set_size(Size::new(
            content_rect.width - 40,
            30,
        ));

        // Store the button and label
        self.button = Some(button);
        self.label = Some(click_label);

        // Add widgets to container (in a real implementation)
        // For now, we store them separately

        log::debug!("UI created successfully");
        Ok(())
    }

    /// Update the click count label
    pub fn update_click_label(&mut self) {
        if let Some(ref mut label) = self.label {
            label.set_text(&format!("Clicks: {}", self.click_count));
        }
    }

    /// Handle button click
    pub fn on_button_click(&mut self) {
        self.click_count += 1;
        self.update_click_label();

        log::info!("Button clicked! Count: {}", self.click_count);

        // Send notification on milestone
        if self.click_count == 5 {
            let _ = notify(
                "hello-window",
                "Click Milestone",
                "You've clicked the button 5 times!",
            );
        }

        if self.click_count == 10 {
            let _ = notify(
                "hello-window",
                "Click Milestone",
                "You've clicked the button 10 times!",
            );
        }

        if self.click_count == 25 {
            let _ = notify(
                "hello-window",
                "Click Milestone",
                "You've clicked the button 25 times!",
            );
        }

        // Change button text on milestone
        if let Some(ref mut button) = self.button {
            if self.click_count >= 10 && self.click_count < 20 {
                button.set_text("Keep Going!");
            } else if self.click_count >= 20 {
                button.set_text("Wow! 🎉");
            }
        }
    }

    /// Reset the counter
    pub fn reset_counter(&mut self) {
        self.click_count = 0;
        self.update_click_label();

        if let Some(ref mut button) = self.button {
            button.set_text("Click Me!");
        }

        let _ = notify(
            "hello-window",
            "Counter Reset",
            "Click counter has been reset",
        );
    }

    /// Run the application
    pub fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Hello Window");

        // Initialize
        self.init()?;

        // Create window
        self.create_window()?;

        // Main loop
        if let Some(ref mut window) = self.window {
            // Render the window
            window.render()?;
        }

        log::info!("Hello Window running successfully");
        Ok(())
    }

    /// Shutdown the application
    pub fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down Hello Window");

        let _ = notify(
            "hello-window",
            "Application Shutdown",
            "Hello Window is shutting down",
        );

        Ok(())
    }
}

// ============================================================
// Button Handler
// ============================================================

/// Button click handler
struct ButtonHandler {
    app: *mut HelloWindowApp,
}

impl ControlHandler for ButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        match event {
            ControlEvent::Click => {
                if let Some(app) = unsafe { self.app.as_mut() } {
                    app.on_button_click();
                }
            }
            _ => {}
        }
    }
}

impl Application for HelloWindowApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        self.run()
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        self.shutdown()
    }
}

// ============================================================
// Helper Functions
// ============================================================

/// Create a container with padding and background
fn create_container(width: u32, height: u32) -> ContainerWidget {
    ContainerWidget::new()
        .padding(Padding::all(16))
        .background(Color::opaque(255, 255, 255))
        .border(Border::new(
            BorderStyle::Solid,
            1,
            Color::opaque(200, 200, 200),
        ))
}

/// Create a centered label
fn create_centered_label(text: &str, font_size: u32, color: Color) -> Label {
    let mut label = Label::new(0, text);
    label.set_font_size(font_size);
    label.set_color(color);
    label.set_alignment(syro_gui::Alignment::Center);
    label
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Hello Window v{}", env!("CARGO_PKG_VERSION"));

    // Initialize the SDK
    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    // Create and run the application
    let mut app = HelloWindowApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Application exited successfully");
            0
        }
        Err(e) => {
            log::error!("Application error: {:?}", e);
            1
        }
    }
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