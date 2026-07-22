//! {{project-name}}
//!
//! A Syro OS application built with the Syro SDK.

#![no_std]
#![no_main]

use syro_sdk::{
    Application, ApplicationBuilder, SdkResult,
    Point, Size, Color,
};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
};
use syro_settings::APP_SETTINGS;
use syro_notify::{notify, NotificationPriority};

/// Main application structure
pub struct App {
    /// Window handle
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
    /// Current directory
    pub current_dir: String,
    /// Settings
    pub settings: AppSettings,
}

/// Application settings
#[derive(Debug, Clone)]
pub struct AppSettings {
    /// Theme preference
    pub theme: String,
    /// Startup notifications
    pub startup_notifications: bool,
    /// Auto-save interval
    pub auto_save_interval: u64,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: env!("CARGO_PKG_NAME").to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            theme: "default".to_string(),
            current_dir: "/".to_string(),
            settings: AppSettings::default(),
        }
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "default".to_string(),
            startup_notifications: true,
            auto_save_interval: 30000,
        }
    }
}

impl App {
    /// Create a new application instance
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
    pub fn initialize(&mut self) -> SdkResult<()> {
        log::info!("Initializing {}", self.state.name);
        log::info!("Version: {}", self.state.version);

        // Initialize settings
        syro_settings::init_default_schemas()?;

        // Load settings
        if let Ok(theme) = APP_SETTINGS.get("system.theme") {
            if let Some(theme_str) = theme.as_string() {
                self.state.theme = theme_str.to_string();
            }
        }

        // Send startup notification
        if self.state.settings.startup_notifications {
            let _ = notify(
                &self.state.name,
                "Application Started",
                &format!("{} is now running", self.state.name),
            );
        }

        Ok(())
    }

    /// Create the main window
    pub fn create_window(&mut self) -> SdkResult<()> {
        log::info!("Creating main window");

        // Create a window builder
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(600, 400)
            .position(100, 100)
            .visible(true)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        Ok(())
    }

    /// Create UI elements
    pub fn create_ui(&mut self) -> SdkResult<()> {
        // Create a container for UI elements
        let mut container = ContainerWidget::new()
            .padding(syro_gui::Padding::all(20))
            .background(Color::opaque(240, 240, 240));

        // Create a label
        let mut label = Label::new(1, &format!("Welcome to {}!", self.state.name));
        label.set_position(Point::new(20, 30));
        label.set_size(Size::new(560, 40));
        label.set_color(Color::opaque(33, 150, 243));
        label.set_alignment(syro_gui::Alignment::Center);

        // Create a button
        let mut button = Button::new(2, "Click Me!");
        button.set_position(Point::new(210, 150));
        button.set_size(Size::new(180, 50));
        button.set_handler(Box::new(ButtonHandler {
            app: self as *mut App,
        }));

        // Create a label for click count
        let mut click_label = Label::new(3, "Clicks: 0");
        click_label.set_position(Point::new(230, 220));
        click_label.set_size(Size::new(140, 30));
        click_label.set_alignment(syro_gui::Alignment::Center);

        // Add widgets to container
        // In a real implementation, we'd use proper layout management
        // For now, we store them directly

        self.label = Some(label);
        self.button = Some(button);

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

        // Send notification after 10 clicks
        if self.click_count == 10 {
            let _ = notify(
                &self.state.name,
                "Click Milestone",
                "You've clicked the button 10 times!",
            );
        }

        // Change button text after 5 clicks
        if self.click_count == 5 {
            if let Some(ref mut button) = self.button {
                button.set_text("Keep Going!");
            }
        }
    }

    /// Run the application
    pub fn run(&mut self) -> SdkResult<()> {
        log::info!("Running {}", self.state.name);

        // Initialize
        self.initialize()?;

        // Create window
        self.create_window()?;

        // Main event loop
        // In a real implementation, this would be handled by the GUI framework
        // For now, we just render once

        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Application running successfully");
        Ok(())
    }

    /// Shutdown the application
    pub fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down {}", self.state.name);

        // Send shutdown notification
        if self.state.settings.startup_notifications {
            let _ = notify(
                &self.state.name,
                "Application Shutdown",
                &format!("{} is shutting down", self.state.name),
            );
        }

        Ok(())
    }
}

/// Button event handler
pub struct ButtonHandler {
    app: *mut App,
}

impl ButtonHandler {
    /// Create a new button handler
    pub fn new(app: *mut App) -> Self {
        Self { app }
    }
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

impl Application for App {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.initialize()
    }

    fn run(&mut self) -> SdkResult<()> {
        self.run()
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        self.shutdown()
    }
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    // Initialize the SDK
    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    // Create and run the application
    let mut app = App::new();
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