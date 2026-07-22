//! Project subcommand for cargo-syro
//!
//! This module handles the `cargo syro new` command for creating
//! new Syro OS projects.

use std::fs;
use std::path::{Path, PathBuf};
use colored::*;

/// Project command handler
pub struct ProjectCommand;

impl ProjectCommand {
    /// Create a new Syro OS project
    pub fn new(name: String, template: String, path: Option<PathBuf>) -> Result<(), String> {
        let project_path = path.unwrap_or_else(|| PathBuf::from(&name));

        if project_path.exists() {
            return Err(format!("Path already exists: {}", project_path.display()));
        }

        println!("{} Creating new Syro OS project: {}", "🚀".green(), name);
        println!("  Template: {}", template);
        println!("  Path: {}", project_path.display());

        // Create the project directory
        fs::create_dir_all(&project_path)
            .map_err(|e| format!("Failed to create project directory: {}", e))?;

        // Create the project based on the template
        match template.as_str() {
            "minimal" => Self::create_minimal(&project_path, &name)?,
            "app" => Self::create_app(&project_path, &name)?,
            "gui" => Self::create_gui(&project_path, &name)?,
            "library" => Self::create_library(&project_path, &name)?,
            _ => return Err(format!("Unknown template: {}", template)),
        }

        println!("{} Project created successfully!", "✅".green());
        println!("\nTo build and run the project:");
        println!("  cd {}", project_path.display());
        println!("  cargo syro build");
        println!("  cargo syro run");

        Ok(())
    }

    /// List available templates
    pub fn list_templates() -> Result<(), String> {
        println!("{} Available templates:", "📋".blue());
        println!();
        println!("  {} - Minimal Syro OS application", "minimal".green());
        println!("  {} - Full application with resources", "app".green());
        println!("  {} - GUI application with toolkit", "gui".green());
        println!("  {} - Library project", "library".green());
        println!();

        Ok(())
    }

    /// Create a minimal project
    fn create_minimal(path: &Path, name: &str) -> Result<(), String> {
        // Create src directory
        let src_dir = path.join("src");
        fs::create_dir_all(&src_dir)
            .map_err(|e| format!("Failed to create src directory: {}", e))?;

        // Create Cargo.toml
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"
authors = ["Syro OS Developer"]
description = "A minimal Syro OS application"

[dependencies]
syro-sdk = {{ version = "0.1", path = "../../sdk/syro-sdk" }}

[lib]
crate-type = ["cdylib"]

[[bin]]
name = "{}"
path = "src/main.rs"
"#,
            name, name
        );

        fs::write(path.join("Cargo.toml"), cargo_toml)
            .map_err(|e| format!("Failed to write Cargo.toml: {}", e))?;

        // Create main.rs
        let main_rs = r#"#![no_std]
#![no_main]

use syro_sdk::{Application, SdkResult};

struct MyApp;

impl Application for MyApp {
    fn name(&self) -> &str {
        "My App"
    }

    fn init(&mut self) -> SdkResult<()> {
        Ok(())
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Hello from Syro OS!");
        Ok(())
    }
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    syro_sdk::init().unwrap();

    let mut app = MyApp;
    if let Err(e) = app.run() {
        log::error!("Application error: {:?}", e);
        return 1;
    }

    0
}

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
"#;

        fs::write(src_dir.join("main.rs"), main_rs)
            .map_err(|e| format!("Failed to write main.rs: {}", e))?;

        // Create .cargo/config.toml
        let config_dir = path.join(".cargo");
        fs::create_dir_all(&config_dir)
            .map_err(|e| format!("Failed to create .cargo directory: {}", e))?;

        let config_toml = r#"[build]
target = "x86_64-unknown-syro"

[target.x86_64-unknown-syro]
linker = "rust-lld"
"#;

        fs::write(config_dir.join("config.toml"), config_toml)
            .map_err(|e| format!("Failed to write config.toml: {}", e))?;

        // Create .gitignore
        let gitignore = r#"target/
Cargo.lock
*.syropkg
"#;

        fs::write(path.join(".gitignore"), gitignore)
            .map_err(|e| format!("Failed to write .gitignore: {}", e))?;

        Ok(())
    }

    /// Create an app project
    fn create_app(path: &Path, name: &str) -> Result<(), String> {
        Self::create_minimal(path, name)?;

        // Create additional directories
        let resources_dir = path.join("resources");
        fs::create_dir_all(&resources_dir)
            .map_err(|e| format!("Failed to create resources directory: {}", e))?;

        let icons_dir = path.join("icons");
        fs::create_dir_all(&icons_dir)
            .map_err(|e| format!("Failed to create icons directory: {}", e))?;

        // Create README.md
        let readme = format!(
            r#"# {}

A Syro OS application.

## Building

```bash
cargo syro build
```

## Running

```bash
cargo syro run
```

## Packaging

```bash
cargo syro package
```
"#,
            name
        );

        fs::write(path.join("README.md"), readme)
            .map_err(|e| format!("Failed to write README.md: {}", e))?;

        // Create a placeholder icon
        let icon_path = icons_dir.join("app.svg");
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
<rect width="128" height="128" rx="16" fill="#2196F3"/>
<text x="64" y="76" font-size="48" text-anchor="middle" fill="white" font-family="sans-serif">S</text>
</svg>"##;
        fs::write(icon_path, svg)
            .map_err(|e| format!("Failed to write icon: {}", e))?;

        // Update Cargo.toml with app-specific dependencies
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"
authors = ["Syro OS Developer"]
description = "A Syro OS application"

[dependencies]
syro-sdk = {{ version = "0.1", path = "../../sdk/syro-sdk" }}
syro-settings = {{ version = "0.1", path = "../../sdk/syro-settings" }}
syro-fs = {{ version = "0.1", path = "../../sdk/syro-fs" }}
syro-notify = {{ version = "0.1", path = "../../sdk/syro-notify" }}

[lib]
crate-type = ["cdylib"]

[[bin]]
name = "{}"
path = "src/main.rs"
"#,
            name, name
        );

        fs::write(path.join("Cargo.toml"), cargo_toml)
            .map_err(|e| format!("Failed to write Cargo.toml: {}", e))?;

        // Update main.rs with app features
        let main_rs = r#"#![no_std]
#![no_main]

use syro_sdk::{Application, SdkResult};
use syro_settings::APP_SETTINGS;
use syro_notify::notify;

struct MyApp;

impl Application for MyApp {
    fn name(&self) -> &str {
        "My App"
    }

    fn init(&mut self) -> SdkResult<()> {
        // Initialize settings
        syro_settings::init_default_schemas()?;

        // Send startup notification
        let _ = notify("my.app", "App Started", "My App is now running");

        Ok(())
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Hello from Syro OS App!");

        // Get a setting
        let theme = APP_SETTINGS.get("system.theme")
            .unwrap_or("default".into());
        log::info!("Current theme: {}", theme.as_string().unwrap_or("unknown"));

        Ok(())
    }
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    syro_sdk::init().unwrap();

    let mut app = MyApp;
    if let Err(e) = app.run() {
        log::error!("Application error: {:?}", e);
        return 1;
    }

    0
}

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
"#;

        fs::write(path.join("src/main.rs"), main_rs)
            .map_err(|e| format!("Failed to write main.rs: {}", e))?;

        Ok(())
    }

    /// Create a GUI project
    fn create_gui(path: &Path, name: &str) -> Result<(), String> {
        Self::create_app(path, name)?;

        // Update Cargo.toml with GUI dependencies
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"
authors = ["Syro OS Developer"]
description = "A GUI application for Syro OS"

[dependencies]
syro-sdk = {{ version = "0.1", path = "../../sdk/syro-sdk" }}
syro-gui = {{ version = "0.1", path = "../../sdk/syro-gui" }}
syro-settings = {{ version = "0.1", path = "../../sdk/syro-settings" }}
syro-fs = {{ version = "0.1", path = "../../sdk/syro-fs" }}
syro-notify = {{ version = "0.1", path = "../../sdk/syro-notify" }}

[lib]
crate-type = ["cdylib"]

[[bin]]
name = "{}"
path = "src/main.rs"
"#,
            name, name
        );

        fs::write(path.join("Cargo.toml"), cargo_toml)
            .map_err(|e| format!("Failed to write Cargo.toml: {}", e))?;

        // Update main.rs with GUI example
        let main_rs = r#"#![no_std]
#![no_main]

use syro_sdk::{Application, SdkResult, Point, Size};
use syro_gui::{WindowBuilder, Button, Label, Color, Control, ControlHandler, ControlEvent};

struct MyApp {
    button: Option<Button>,
    label: Option<Label>,
    click_count: u32,
}

impl MyApp {
    fn new() -> Self {
        Self {
            button: None,
            label: None,
            click_count: 0,
        }
    }
}

impl Application for MyApp {
    fn name(&self) -> &str {
        "My GUI App"
    }

    fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing GUI application");

        // Create button
        let mut button = Button::new(1, "Click me!");
        button.set_position(Point::new(140, 150));
        button.set_size(Size::new(120, 40));
        button.set_handler(Box::new(MyButtonHandler));

        // Create label
        let mut label = Label::new(2, "Welcome to Syro OS!");
        label.set_color(Color::opaque(33, 150, 243));
        label.set_position(Point::new(100, 80));
        label.set_size(Size::new(200, 30));

        self.button = Some(button);
        self.label = Some(label);

        Ok(())
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Starting GUI application");

        // Create a window
        let mut window = WindowBuilder::new()
            .title("My GUI App")
            .size(400, 300)
            .build()?;

        // Main loop
        loop {
            // Process events
            // For demo purposes, we'll just render once
            if let Some(button) = &mut self.button {
                button.render()?;
            }
            if let Some(label) = &mut self.label {
                label.render()?;
            }

            window.render()?;

            // Check for exit
            // In a real app, this would check for window close events
            break;
        }

        Ok(())
    }
}

struct MyButtonHandler;

impl ControlHandler for MyButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        match event {
            ControlEvent::Click => {
                log::info!("Button clicked!");
                // Update UI would happen here
            }
            _ => {}
        }
    }
}

#[no_mangle]
pub extern "C" fn main() -> i32 {
    syro_sdk::init().unwrap();

    let mut app = MyApp::new();
    if let Err(e) = app.run() {
        log::error!("Application error: {:?}", e);
        return 1;
    }

    0
}

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
"#;

        fs::write(path.join("src/main.rs"), main_rs)
            .map_err(|e| format!("Failed to write main.rs: {}", e))?;

        Ok(())
    }

    /// Create a library project
    fn create_library(path: &Path, name: &str) -> Result<(), String> {
        // Create src directory
        let src_dir = path.join("src");
        fs::create_dir_all(&src_dir)
            .map_err(|e| format!("Failed to create src directory: {}", e))?;

        // Create Cargo.toml
        let cargo_toml = format!(
            r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"
authors = ["Syro OS Developer"]
description = "A Syro OS library"

[dependencies]
syro-sdk = {{ version = "0.1", path = "../../sdk/syro-sdk" }}

[lib]
crate-type = ["cdylib", "rlib"]
"#,
            name
        );

        fs::write(path.join("Cargo.toml"), cargo_toml)
            .map_err(|e| format!("Failed to write Cargo.toml: {}", e))?;

        // Create lib.rs
        let lib_rs = r#"#![no_std]

use syro_sdk::SdkResult;

/// Initialize the library
pub fn init() -> SdkResult<()> {
    log::debug!("Library initialized");
    Ok(())
}

/// Get the library version
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Example function
pub fn example() -> &'static str {
    "Hello from library!"
}
"#;

        fs::write(src_dir.join("lib.rs"), lib_rs)
            .map_err(|e| format!("Failed to write lib.rs: {}", e))?;

        // Create .gitignore
        let gitignore = r#"target/
Cargo.lock
"#;

        fs::write(path.join(".gitignore"), gitignore)
            .map_err(|e| format!("Failed to write .gitignore: {}", e))?;

        // Create README.md
        let readme = format!(
            r#"# {}

A Syro OS library.

## Building

```bash
cargo build --target x86_64-unknown-syro
```

## Usage

Add this to your Cargo.toml:

```toml
[dependencies]
{} = {{ path = "path/to/{}" }}
```

## Example

```rust
use syro_lib::example;

fn main() {{
    println!("{{}}", example());
}}
```
"#,
            name, name, name
        );

        fs::write(path.join("README.md"), readme)
            .map_err(|e| format!("Failed to write README.md: {}", e))?;

        // Create .cargo/config.toml
        let config_dir = path.join(".cargo");
        fs::create_dir_all(&config_dir)
            .map_err(|e| format!("Failed to create .cargo directory: {}", e))?;

        let config_toml = r#"[build]
target = "x86_64-unknown-syro"

[target.x86_64-unknown-syro]
linker = "rust-lld"
"#;

        fs::write(config_dir.join("config.toml"), config_toml)
            .map_err(|e| format!("Failed to write config.toml: {}", e))?;

        // Create a simple example
        let examples_dir = path.join("examples");
        fs::create_dir_all(&examples_dir)
            .map_err(|e| format!("Failed to create examples directory: {}", e))?;

        let example_rs = r#"use syro_lib::example;

fn main() {
    println!("{}", example());
}
"#;

        fs::write(examples_dir.join("example.rs"), example_rs)
            .map_err(|e| format!("Failed to write example.rs: {}", e))?;

        Ok(())
    }
}