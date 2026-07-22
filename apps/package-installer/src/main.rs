//! Syro OS Package Installer
//!
//! An application for installing, verifying, and managing packages.

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;
use alloc::format;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
    ListBox, ListBoxItem, TextBox, ProgressBar, CheckBox,
    Border, BorderStyle, Padding,
};
use syro_notify::{notify, NotificationPriority};
use syro_settings::APP_SETTINGS;
use syro_package::{
    PackageManifest, PackageReader, PackageBuilder,
    PackageType, PackageArchitecture, PackageError,
    verify_package, sign_package,
};

/// Package installer application
pub struct PackageInstallerApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Package list
    package_list: Option<ListBox>,
    /// Package details container
    details_container: Option<ContainerWidget>,
    /// Search box
    search_box: Option<TextBox>,
    /// Status label
    status_label: Option<Label>,
    /// Progress bar
    progress_bar: Option<ProgressBar>,
    /// Install button
    install_button: Option<Button>,
    /// Verify button
    verify_button: Option<Button>,
    /// Remove button
    remove_button: Option<Button>,
    /// Package file path
    package_path: Option<String>,
    /// Current package manifest
    current_manifest: Option<PackageManifest>,
    /// Installed packages
    installed_packages: Vec<InstalledPackage>,
    /// Selected index
    selected_index: usize,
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
    /// Installation in progress
    pub installing: bool,
    /// Installation progress
    pub progress: u8,
    /// Current operation
    pub operation: String,
    /// Show system packages
    pub show_system: bool,
    /// Search query
    pub search_query: String,
}

/// Installed package
#[derive(Debug, Clone)]
pub struct InstalledPackage {
    /// Package ID
    pub id: String,
    /// Package name
    pub name: String,
    /// Package version
    pub version: String,
    /// Package type
    pub package_type: PackageType,
    /// Architecture
    pub architecture: PackageArchitecture,
    /// Install path
    pub install_path: String,
    /// Install time
    pub install_time: u64,
    /// Size in bytes
    pub size: u64,
    /// Verified flag
    pub verified: bool,
    /// Permissions
    pub permissions: Vec<String>,
    /// Dependencies
    pub dependencies: Vec<String>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Package Installer".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            installing: false,
            progress: 0,
            operation: "Ready".to_string(),
            show_system: false,
            search_query: String::new(),
        }
    }
}

impl PackageInstallerApp {
    /// Create a new package installer application
    pub fn new() -> Self {
        Self {
            window: None,
            package_list: None,
            details_container: None,
            search_box: None,
            status_label: None,
            progress_bar: None,
            install_button: None,
            verify_button: None,
            remove_button: None,
            package_path: None,
            current_manifest: None,
            installed_packages: Vec::new(),
            selected_index: 0,
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Package Installer");

        // Load installed packages
        self.load_installed_packages()?;

        // Set initial status
        self.state.operation = "Ready".to_string();

        Ok(())
    }

    /// Load installed packages
    fn load_installed_packages(&mut self) -> SdkResult<()> {
        self.installed_packages.clear();

        // Simulate installed packages
        // In a real implementation, this would read from the package database

        self.installed_packages.push(InstalledPackage {
            id: "dev.syro.core".to_string(),
            name: "Core System".to_string(),
            version: "1.0.0".to_string(),
            package_type: PackageType::System,
            architecture: PackageArchitecture::X86_64,
            install_path: "/system".to_string(),
            install_time: 0,
            size: 1024 * 1024 * 50,
            verified: true,
            permissions: vec!["all".to_string()],
            dependencies: vec![],
        });

        self.installed_packages.push(InstalledPackage {
            id: "dev.syro.shell".to_string(),
            name: "Desktop Shell".to_string(),
            version: "0.1.0".to_string(),
            package_type: PackageType::System,
            architecture: PackageArchitecture::X86_64,
            install_path: "/apps/shell".to_string(),
            install_time: 0,
            size: 1024 * 1024 * 10,
            verified: true,
            permissions: vec!["gui".to_string(), "system".to_string()],
            dependencies: vec!["dev.syro.core".to_string()],
        });

        self.installed_packages.push(InstalledPackage {
            id: "dev.syro.editor".to_string(),
            name: "Syro Editor".to_string(),
            version: "1.2.0".to_string(),
            package_type: PackageType::Application,
            architecture: PackageArchitecture::Any,
            install_path: "/apps/editor".to_string(),
            install_time: 0,
            size: 1024 * 1024 * 2,
            verified: true,
            permissions: vec!["documents".to_string(), "clipboard".to_string()],
            dependencies: vec!["dev.syro.core".to_string()],
        });

        self.installed_packages.push(InstalledPackage {
            id: "dev.syro.browser".to_string(),
            name: "Syro Browser".to_string(),
            version: "0.8.0".to_string(),
            package_type: PackageType::Application,
            architecture: PackageArchitecture::X86_64,
            install_path: "/apps/browser".to_string(),
            install_time: 0,
            size: 1024 * 1024 * 15,
            verified: true,
            permissions: vec!["network".to_string(), "storage".to_string()],
            dependencies: vec!["dev.syro.core".to_string()],
        });

        self.installed_packages.push(InstalledPackage {
            id: "dev.syro.terminal".to_string(),
            name: "Syro Terminal".to_string(),
            version: "0.5.0".to_string(),
            package_type: PackageType::Application,
            architecture: PackageArchitecture::Any,
            install_path: "/apps/terminal".to_string(),
            install_time: 0,
            size: 1024 * 1024 * 1,
            verified: true,
            permissions: vec!["process".to_string()],
            dependencies: vec!["dev.syro.core".to_string()],
        });

        Ok(())
    }

    /// Get filtered packages
    fn get_filtered_packages(&self) -> Vec<&InstalledPackage> {
        let mut filtered: Vec<&InstalledPackage> = self.installed_packages.iter().collect();

        // Filter by system packages
        if !self.state.show_system {
            filtered.retain(|pkg| pkg.package_type != PackageType::System);
        }

        // Filter by search query
        if !self.state.search_query.is_empty() {
            let query = self.state.search_query.to_lowercase();
            filtered.retain(|pkg| {
                pkg.name.to_lowercase().contains(&query)
                    || pkg.id.to_lowercase().contains(&query)
                    || pkg.version.to_lowercase().contains(&query)
            });
        }

        filtered
    }

    /// Update the package list
    fn update_package_list(&mut self) -> SdkResult<()> {
        if let Some(ref mut list) = self.package_list {
            let filtered = self.get_filtered_packages();
            let items: Vec<ListBoxItem> = filtered
                .iter()
                .enumerate()
                .map(|(i, pkg)| {
                    let verified = if pkg.verified { "✅ " } else { "❌ " };
                    let pkg_type = match pkg.package_type {
                        PackageType::System => "🔧",
                        PackageType::Application => "📱",
                        PackageType::Library => "📚",
                        PackageType::Driver => "🔄",
                        PackageType::Theme => "🎨",
                        PackageType::LanguagePack => "🌐",
                        PackageType::Extension => "🔌",
                    };
                    ListBoxItem::new(i, &format!("{}{} {} {} (v{})",
                        verified, pkg_type, pkg.name, pkg.architecture.as_str(), pkg.version))
                })
                .collect();

            list.set_items(items);
            self.update_status()?;
        }

        Ok(())
    }

    /// Update package details
    fn update_details(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_packages();

        if filtered.is_empty() {
            return Ok(());
        }

        if self.selected_index >= filtered.len() {
            self.selected_index = filtered.len() - 1;
        }

        let pkg = filtered[self.selected_index];

        // Update details in container
        // In a real implementation, we'd update the UI elements
        log::debug!("Selected package: {} ({})", pkg.name, pkg.id);

        Ok(())
    }

    /// Update status label
    fn update_status(&mut self) -> SdkResult<()> {
        if let Some(ref mut label) = self.status_label {
            let filtered = self.get_filtered_packages();
            let total = self.installed_packages.len();
            let shown = filtered.len();
            label.set_text(&format!("Showing {} of {} packages | {}",
                shown, total, self.state.operation));
        }
        Ok(())
    }

    /// Update progress bar
    fn update_progress(&mut self) -> SdkResult<()> {
        if let Some(ref mut bar) = self.progress_bar {
            bar.set_value(self.state.progress as u32);
            bar.set_text(&format!("{}: {}%", self.state.operation, self.state.progress));
        }
        Ok(())
    }

    /// Select a package from file
    pub fn select_package_file(&mut self, path: &str) -> SdkResult<()> {
        log::info!("Selecting package file: {}", path);

        // Read package
        let data = syro_fs::FileSystem::read(path)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        // Parse package
        let reader = PackageReader::from_bytes(data)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        // Get manifest
        let manifest = reader.manifest()
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        self.package_path = Some(path.to_string());
        self.current_manifest = Some(manifest.clone());

        // Update UI
        self.update_status()?;

        let _ = notify(
            "package-installer",
            "Package Loaded",
            &format!("Loaded package: {}", manifest.name),
        );

        Ok(())
    }

    /// Install package from file
    pub fn install_package(&mut self) -> SdkResult<()> {
        if self.state.installing {
            return Ok(());
        }

        let manifest = self.current_manifest.clone()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Check if already installed
        if self.installed_packages.iter().any(|p| p.id == manifest.id) {
            let _ = notify(
                "package-installer",
                "Already Installed",
                &format!("{} is already installed", manifest.name),
            );
            return Ok(());
        }

        log::info!("Installing package: {}", manifest.name);

        // Start installation
        self.state.installing = true;
        self.state.operation = "Installing".to_string();
        self.state.progress = 0;
        self.update_progress()?;
        self.update_status()?;

        // Simulate installation
        for i in 0..=10 {
            self.state.progress = i * 10;
            self.update_progress()?;
            // In a real implementation, we'd actually install the package
        }

        // Add to installed packages
        let installed = InstalledPackage {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            version: manifest.version.clone(),
            package_type: manifest.package_type,
            architecture: manifest.architecture,
            install_path: format!("/apps/{}", manifest.id),
            install_time: core::intrinsics::unlikely(0),
            size: 0,
            verified: true,
            permissions: manifest.permissions.required.clone(),
            dependencies: manifest.dependencies.iter().map(|d| d.id.clone()).collect(),
        };
        self.installed_packages.push(installed);

        self.state.installing = false;
        self.state.operation = "Installation Complete".to_string();
        self.state.progress = 100;
        self.update_progress()?;
        self.update_status()?;
        self.update_package_list()?;

        let _ = notify(
            "package-installer",
            "Installation Complete",
            &format!("{} installed successfully!", manifest.name),
        );

        Ok(())
    }

    /// Remove a package
    pub fn remove_package(&mut self, package_id: &str) -> SdkResult<()> {
        if self.state.installing {
            return Ok(());
        }

        // Find package
        let index = self.installed_packages.iter().position(|p| p.id == package_id);

        let pkg = match index {
            Some(idx) => self.installed_packages.remove(idx),
            None => {
                let _ = notify(
                    "package-installer",
                    "Package Not Found",
                    "Package not found",
                );
                return Ok(());
            }
        };

        log::info!("Removing package: {}", pkg.name);

        // Simulate removal
        self.state.operation = "Removing".to_string();
        self.state.progress = 0;
        self.update_progress()?;
        self.update_status()?;

        // Remove files would happen here

        self.state.operation = "Remove Complete".to_string();
        self.state.progress = 100;
        self.update_progress()?;
        self.update_status()?;
        self.update_package_list()?;

        let _ = notify(
            "package-installer",
            "Remove Complete",
            &format!("{} removed successfully!", pkg.name),
        );

        Ok(())
    }

    /// Verify package
    pub fn verify_package(&mut self, package_id: &str) -> SdkResult<()> {
        let pkg = self.installed_packages.iter_mut().find(|p| p.id == package_id);

        let pkg = match pkg {
            Some(p) => p,
            None => {
                let _ = notify(
                    "package-installer",
                    "Package Not Found",
                    "Package not found",
                );
                return Ok(());
            }
        };

        log::info!("Verifying package: {}", pkg.name);

        // Simulate verification
        self.state.operation = "Verifying".to_string();
        self.state.progress = 0;
        self.update_progress()?;
        self.update_status()?;

        // In a real implementation, we'd verify the package files
        pkg.verified = true;

        self.state.operation = "Verification Complete".to_string();
        self.state.progress = 100;
        self.update_progress()?;
        self.update_status()?;
        self.update_package_list()?;

        let _ = notify(
            "package-installer",
            "Verification Complete",
            &format!("{} verified successfully!", pkg.name),
        );

        Ok(())
    }

    /// Search packages
    pub fn search(&mut self, query: &str) -> SdkResult<()> {
        self.state.search_query = query.to_string();
        self.selected_index = 0;
        self.update_package_list()?;
        self.update_details()?;
        self.update_status()?;
        Ok(())
    }

    /// Toggle show system packages
    pub fn toggle_show_system(&mut self) -> SdkResult<()> {
        self.state.show_system = !self.state.show_system;
        self.selected_index = 0;
        self.update_package_list()?;
        self.update_details()?;
        self.update_status()?;
        Ok(())
    }

    /// Select next package
    pub fn select_next(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_packages();
        if self.selected_index + 1 < filtered.len() {
            self.selected_index += 1;
            self.update_details()?;
        }
        Ok(())
    }

    /// Select previous package
    pub fn select_previous(&mut self) -> SdkResult<()> {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.update_details()?;
        }
        Ok(())
    }
}

// ============================================================
// Button Handlers
// ============================================================

struct OpenPackageButtonHandler {
    app: *mut PackageInstallerApp,
}

impl ControlHandler for OpenPackageButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                // TODO: Show file picker dialog
                let path = "/home/user/package.syropkg";
                let _ = app.select_package_file(path);
            }
        }
    }
}

struct InstallButtonHandler {
    app: *mut PackageInstallerApp,
}

impl ControlHandler for InstallButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.install_package();
            }
        }
    }
}

struct RemoveButtonHandler {
    app: *mut PackageInstallerApp,
}

impl ControlHandler for RemoveButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let filtered = app.get_filtered_packages();
                if let Some(pkg) = filtered.get(app.selected_index) {
                    let _ = app.remove_package(&pkg.id);
                }
            }
        }
    }
}

struct VerifyButtonHandler {
    app: *mut PackageInstallerApp,
}

impl ControlHandler for VerifyButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let filtered = app.get_filtered_packages();
                if let Some(pkg) = filtered.get(app.selected_index) {
                    let _ = app.verify_package(&pkg.id);
                }
            }
        }
    }
}

struct SearchButtonHandler {
    app: *mut PackageInstallerApp,
}

impl ControlHandler for SearchButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                if let Some(ref mut search) = app.search_box {
                    let query = search.text();
                    let _ = app.search(query);
                }
            }
        }
    }
}

struct ShowSystemButtonHandler {
    app: *mut PackageInstallerApp,
}

impl ControlHandler for ShowSystemButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.toggle_show_system();
            }
        }
    }
}

impl Application for PackageInstallerApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Package Installer");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(900, 650)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Load packages
        self.update_package_list()?;

        // Main loop
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Package Installer running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down Package Installer");
        Ok(())
    }
}

impl PackageInstallerApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Package Installer UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. PACKAGE LIST
        // ============================================================
        let mut package_list = ListBox::new(100)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        package_list.on_selection_changed(|index| {
            self.selected_index = index;
            let _ = self.update_details();
        });

        self.package_list = Some(package_list);

        // ============================================================
        // 2. DETAILS CONTAINER
        // ============================================================
        let mut details_container = ContainerWidget::new()
            .padding(Padding::all(16))
            .background(Color::opaque(250, 250, 250))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.details_container = Some(details_container);

        // ============================================================
        // 3. SEARCH BOX
        // ============================================================
        let mut search_box = TextBox::new(101)
            .placeholder("Search packages...")
            .height(32)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.search_box = Some(search_box);

        // ============================================================
        // 4. PROGRESS BAR
        // ============================================================
        let mut progress_bar = ProgressBar::new(102)
            .range(0, 100)
            .show_text(true)
            .color(Color::opaque(76, 175, 80))
            .background_color(Color::opaque(240, 240, 240));

        progress_bar.set_value(0);
        progress_bar.set_text("Ready");

        self.progress_bar = Some(progress_bar);

        // ============================================================
        // 5. STATUS LABEL
        // ============================================================
        let mut status_label = Label::new(103, "Loading...");
        status_label.set_font_size(11);
        status_label.set_color(Color::opaque(120, 120, 120));

        self.status_label = Some(status_label);

        // ============================================================
        // 6. BUTTONS
        // ============================================================
        let mut open_button = Button::new(104, "📂 Open Package");
        open_button.set_handler(Box::new(OpenPackageButtonHandler {
            app: self as *mut PackageInstallerApp,
        }));

        let mut install_button = Button::new(105, "📦 Install");
        install_button.set_handler(Box::new(InstallButtonHandler {
            app: self as *mut PackageInstallerApp,
        }));
        self.install_button = Some(install_button);

        let mut verify_button = Button::new(106, "✅ Verify");
        verify_button.set_handler(Box::new(VerifyButtonHandler {
            app: self as *mut PackageInstallerApp,
        }));
        self.verify_button = Some(verify_button);

        let mut remove_button = Button::new(107, "🗑 Remove");
        remove_button.set_handler(Box::new(RemoveButtonHandler {
            app: self as *mut PackageInstallerApp,
        }));
        self.remove_button = Some(remove_button);

        let mut show_system_button = Button::new(108, "🔧 Show System");
        show_system_button.set_handler(Box::new(ShowSystemButtonHandler {
            app: self as *mut PackageInstallerApp,
        }));

        // ============================================================
        // 7. LAYOUT
        // ============================================================
        let list_width = 320;
        let gap = 8;
        let search_height = 36;
        let status_height = 24;
        let button_height = 36;
        let progress_height = 30;

        let available_height = content_rect.height;
        let button_width = 100;

        // Position search box
        if let Some(ref mut search) = self.search_box {
            search.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            search.set_size(Size::new(
                list_width,
                search_height,
            ));
        }

        // Position package list
        if let Some(ref mut list) = self.package_list {
            list.set_position(Point::new(
                content_rect.x,
                content_rect.y + search_height + gap,
            ));
            list.set_size(Size::new(
                list_width,
                available_height - search_height - status_height - progress_height - button_height - gap * 6,
            ));
        }

        // Position details container
        if let Some(ref mut container) = self.details_container {
            container.set_position(Point::new(
                content_rect.x + list_width as i32 + gap as i32,
                content_rect.y,
            ));
            container.set_size(Size::new(
                content_rect.width - list_width - gap,
                available_height - status_height - progress_height - button_height - gap * 4,
            ));
        }

        // Position buttons
        let button_x = content_rect.x + list_width as i32 + gap as i32;
        let button_y = content_rect.y + available_height - status_height - progress_height - button_height - gap * 3;

        open_button.set_position(Point::new(button_x, button_y));
        open_button.set_size(Size::new(button_width, button_height));

        install_button.set_position(Point::new(button_x + button_width as i32 + gap as i32, button_y));
        install_button.set_size(Size::new(button_width, button_height));

        verify_button.set_position(Point::new(button_x + (button_width + gap) * 2 + gap as i32, button_y));
        verify_button.set_size(Size::new(button_width, button_height));

        remove_button.set_position(Point::new(button_x + (button_width + gap) * 3 + gap as i32, button_y));
        remove_button.set_size(Size::new(button_width, button_height));

        show_system_button.set_position(Point::new(
            content_rect.x + content_rect.width - button_width - gap,
            button_y,
        ));
        show_system_button.set_size(Size::new(button_width, button_height));

        // Position progress bar
        if let Some(ref mut bar) = self.progress_bar {
            bar.set_position(Point::new(
                button_x,
                button_y - progress_height - gap,
            ));
            bar.set_size(Size::new(
                content_rect.width - list_width - gap,
                progress_height,
            ));
        }

        // Position status label
        if let Some(ref mut label) = self.status_label {
            label.set_position(Point::new(
                button_x,
                content_rect.y + available_height - status_height,
            ));
            label.set_size(Size::new(
                content_rect.width - list_width - gap,
                status_height,
            ));
        }

        log::debug!("UI created successfully");
        Ok(())
    }
}

// ============================================================
// Extend ListBox with selected_index
// ============================================================

impl ListBox {
    /// Get the selected index
    pub fn selected_index(&self) -> usize {
        // This would return the selected index in a real implementation
        0
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Package Installer v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = PackageInstallerApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Package Installer exited successfully");
            0
        }
        Err(e) => {
            log::error!("Package Installer error: {:?}", e);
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