//! Syro OS App Store
//!
//! An application store for discovering and installing Syro OS applications.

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
    ListBox, ListBoxItem, TextBox, ProgressBar,
    Border, BorderStyle, Padding,
};
use syro_notify::{notify, NotificationPriority};
use syro_settings::APP_SETTINGS;
use syro_package::{PackageManifest, PackageReader, PackageType};

/// App Store application
pub struct StoreApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Category list
    category_list: Option<ListBox>,
    /// App list
    app_list: Option<ListBox>,
    /// App details container
    details_container: Option<ContainerWidget>,
    /// Search box
    search_box: Option<TextBox>,
    /// Status label
    status_label: Option<Label>,
    /// Current category
    current_category: String,
    /// Available apps
    apps: Vec<AppInfo>,
    /// Installed apps
    installed_apps: Vec<AppInfo>,
    /// Selected app index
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
    /// Categories
    pub categories: Vec<StoreCategory>,
    /// Show installed only
    pub show_installed: bool,
    /// Search query
    pub search_query: String,
    /// Install progress
    pub install_progress: u8,
    /// Installing flag
    pub installing: bool,
}

/// Store category
#[derive(Debug, Clone)]
pub struct StoreCategory {
    /// Category ID
    pub id: String,
    /// Category name
    pub name: String,
    /// Category icon
    pub icon: String,
}

/// App information
#[derive(Debug, Clone)]
pub struct AppInfo {
    /// App ID
    pub id: String,
    /// App name
    pub name: String,
    /// App version
    pub version: String,
    /// App description
    pub description: String,
    /// App icon
    pub icon: String,
    /// App category
    pub category: String,
    /// App author
    pub author: String,
    /// App license
    pub license: String,
    /// App size in bytes
    pub size: u64,
    /// Installed flag
    pub installed: bool,
    /// Update available flag
    pub update_available: bool,
    /// Rating (1-5)
    pub rating: f32,
    /// Downloads count
    pub downloads: u32,
    /// Permissions required
    pub permissions: Vec<String>,
    /// Screenshots
    pub screenshots: Vec<String>,
    /// Release date
    pub release_date: String,
    /// Homepage
    pub homepage: String,
    /// Repository
    pub repository: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "App Store".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            categories: Vec::new(),
            show_installed: false,
            search_query: String::new(),
            install_progress: 0,
            installing: false,
        }
    }
}

impl StoreApp {
    /// Create a new app store application
    pub fn new() -> Self {
        Self {
            window: None,
            category_list: None,
            app_list: None,
            details_container: None,
            search_box: None,
            status_label: None,
            current_category: "all".to_string(),
            apps: Vec::new(),
            installed_apps: Vec::new(),
            selected_index: 0,
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing App Store");

        // Load categories
        self.load_categories()?;

        // Load apps
        self.load_apps()?;

        // Load installed apps
        self.load_installed_apps()?;

        // Update app installed status
        self.update_installed_status();

        Ok(())
    }

    /// Load store categories
    fn load_categories(&mut self) -> SdkResult<()> {
        self.state.categories.clear();

        self.state.categories.push(StoreCategory {
            id: "all".to_string(),
            name: "All Apps".to_string(),
            icon: "📱".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "featured".to_string(),
            name: "Featured".to_string(),
            icon: "⭐".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "popular".to_string(),
            name: "Popular".to_string(),
            icon: "🔥".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "new".to_string(),
            name: "New Releases".to_string(),
            icon: "🆕".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "updates".to_string(),
            name: "Updates".to_string(),
            icon: "🔄".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "productivity".to_string(),
            name: "Productivity".to_string(),
            icon: "💼".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "development".to_string(),
            name: "Development".to_string(),
            icon: "💻".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "graphics".to_string(),
            name: "Graphics".to_string(),
            icon: "🎨".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "games".to_string(),
            name: "Games".to_string(),
            icon: "🎮".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "education".to_string(),
            name: "Education".to_string(),
            icon: "📚".to_string(),
        });

        self.state.categories.push(StoreCategory {
            id: "utilities".to_string(),
            name: "Utilities".to_string(),
            icon: "🔧".to_string(),
        });

        Ok(())
    }

    /// Load apps from repository
    fn load_apps(&mut self) -> SdkResult<()> {
        self.apps.clear();

        // App 1: Text Editor
        let mut app1 = AppInfo {
            id: "dev.syro.editor".to_string(),
            name: "Syro Editor".to_string(),
            version: "1.2.0".to_string(),
            description: "A lightweight, powerful text editor for Syro OS".to_string(),
            icon: "📝".to_string(),
            category: "productivity".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 2048 * 1024,
            installed: false,
            update_available: false,
            rating: 4.8,
            downloads: 15234,
            permissions: vec!["Documents".to_string(), "Clipboard".to_string()],
            screenshots: vec![],
            release_date: "2026-06-15".to_string(),
            homepage: "https://syro-os.org/editor".to_string(),
            repository: "https://github.com/syro-os/editor".to_string(),
        };
        self.apps.push(app1);

        // App 2: Browser
        let mut app2 = AppInfo {
            id: "dev.syro.browser".to_string(),
            name: "Syro Browser".to_string(),
            version: "0.8.0".to_string(),
            description: "Fast, secure web browser powered by Servo".to_string(),
            icon: "🌐".to_string(),
            category: "utilities".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 15360 * 1024,
            installed: false,
            update_available: false,
            rating: 4.5,
            downloads: 8765,
            permissions: vec!["Network".to_string(), "Storage".to_string()],
            screenshots: vec![],
            release_date: "2026-06-10".to_string(),
            homepage: "https://syro-os.org/browser".to_string(),
            repository: "https://github.com/syro-os/browser".to_string(),
        };
        self.apps.push(app2);

        // App 3: Terminal
        let mut app3 = AppInfo {
            id: "dev.syro.terminal".to_string(),
            name: "Syro Terminal".to_string(),
            version: "0.5.0".to_string(),
            description: "Terminal emulator with Ion shell integration".to_string(),
            icon: "⌨️".to_string(),
            category: "utilities".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 1024 * 1024,
            installed: false,
            update_available: false,
            rating: 4.7,
            downloads: 12345,
            permissions: vec!["Process".to_string()],
            screenshots: vec![],
            release_date: "2026-06-05".to_string(),
            homepage: "https://syro-os.org/terminal".to_string(),
            repository: "https://github.com/syro-os/terminal".to_string(),
        };
        self.apps.push(app3);

        // App 4: File Manager
        let mut app4 = AppInfo {
            id: "dev.syro.files".to_string(),
            name: "Syro Files".to_string(),
            version: "0.4.0".to_string(),
            description: "File manager for browsing and organizing files".to_string(),
            icon: "📁".to_string(),
            category: "productivity".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 1536 * 1024,
            installed: false,
            update_available: false,
            rating: 4.6,
            downloads: 9876,
            permissions: vec!["Filesystem".to_string()],
            screenshots: vec![],
            release_date: "2026-06-01".to_string(),
            homepage: "https://syro-os.org/files".to_string(),
            repository: "https://github.com/syro-os/files".to_string(),
        };
        self.apps.push(app4);

        // App 5: Settings
        let mut app5 = AppInfo {
            id: "dev.syro.settings".to_string(),
            name: "Syro Settings".to_string(),
            version: "0.3.0".to_string(),
            description: "System settings and configuration".to_string(),
            icon: "⚙️".to_string(),
            category: "system".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 768 * 1024,
            installed: false,
            update_available: false,
            rating: 4.4,
            downloads: 6543,
            permissions: vec!["System".to_string()],
            screenshots: vec![],
            release_date: "2026-05-20".to_string(),
            homepage: "https://syro-os.org/settings".to_string(),
            repository: "https://github.com/syro-os/settings".to_string(),
        };
        self.apps.push(app5);

        // App 6: System Monitor
        let mut app6 = AppInfo {
            id: "dev.syro.monitor".to_string(),
            name: "System Monitor".to_string(),
            version: "0.2.0".to_string(),
            description: "Monitor system resources and processes".to_string(),
            icon: "📊".to_string(),
            category: "utilities".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 512 * 1024,
            installed: false,
            update_available: false,
            rating: 4.3,
            downloads: 4321,
            permissions: vec!["System".to_string()],
            screenshots: vec![],
            release_date: "2026-05-15".to_string(),
            homepage: "https://syro-os.org/monitor".to_string(),
            repository: "https://github.com/syro-os/monitor".to_string(),
        };
        self.apps.push(app6);

        // App 7: Package Manager
        let mut app7 = AppInfo {
            id: "dev.syro.package".to_string(),
            name: "Package Manager".to_string(),
            version: "0.2.0".to_string(),
            description: "Manage packages and applications".to_string(),
            icon: "📦".to_string(),
            category: "system".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 384 * 1024,
            installed: false,
            update_available: false,
            rating: 4.2,
            downloads: 3210,
            permissions: vec!["System".to_string()],
            screenshots: vec![],
            release_date: "2026-05-10".to_string(),
            homepage: "https://syro-os.org/package".to_string(),
            repository: "https://github.com/syro-os/package".to_string(),
        };
        self.apps.push(app7);

        // App 8: Media Player
        let mut app8 = AppInfo {
            id: "dev.syro.media".to_string(),
            name: "Syro Media".to_string(),
            version: "0.1.0".to_string(),
            description: "Audio and video player for Syro OS".to_string(),
            icon: "🎵".to_string(),
            category: "graphics".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 3072 * 1024,
            installed: false,
            update_available: false,
            rating: 4.1,
            downloads: 2100,
            permissions: vec!["Media".to_string(), "Audio".to_string()],
            screenshots: vec![],
            release_date: "2026-05-01".to_string(),
            homepage: "https://syro-os.org/media".to_string(),
            repository: "https://github.com/syro-os/media".to_string(),
        };
        self.apps.push(app8);

        // App 9: Image Editor
        let mut app9 = AppInfo {
            id: "dev.syro.image".to_string(),
            name: "Syro Image".to_string(),
            version: "0.1.0".to_string(),
            description: "Simple image editing and viewing".to_string(),
            icon: "🖼️".to_string(),
            category: "graphics".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 2048 * 1024,
            installed: false,
            update_available: false,
            rating: 4.0,
            downloads: 1500,
            permissions: vec!["Documents".to_string()],
            screenshots: vec![],
            release_date: "2026-04-25".to_string(),
            homepage: "https://syro-os.org/image".to_string(),
            repository: "https://github.com/syro-os/image".to_string(),
        };
        self.apps.push(app9);

        // App 10: Calculator
        let mut app10 = AppInfo {
            id: "dev.syro.calc".to_string(),
            name: "Syro Calculator".to_string(),
            version: "0.1.0".to_string(),
            description: "Scientific calculator for Syro OS".to_string(),
            icon: "🧮".to_string(),
            category: "utilities".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 256 * 1024,
            installed: false,
            update_available: false,
            rating: 4.5,
            downloads: 2500,
            permissions: vec![],
            screenshots: vec![],
            release_date: "2026-04-20".to_string(),
            homepage: "https://syro-os.org/calc".to_string(),
            repository: "https://github.com/syro-os/calc".to_string(),
        };
        self.apps.push(app10);

        Ok(())
    }

    /// Load installed apps
    fn load_installed_apps(&mut self) -> SdkResult<()> {
        // TODO: Load from package system
        // For now, simulate some installed apps
        self.installed_apps.clear();

        // Simulate installed apps
        let mut app = AppInfo {
            id: "dev.syro.shell".to_string(),
            name: "Syro Shell".to_string(),
            version: "0.1.0".to_string(),
            description: "Syro OS desktop shell".to_string(),
            icon: "🖥️".to_string(),
            category: "system".to_string(),
            author: "Syro OS Team".to_string(),
            license: "MIT".to_string(),
            size: 1024 * 1024,
            installed: true,
            update_available: false,
            rating: 4.9,
            downloads: 0,
            permissions: vec![],
            screenshots: vec![],
            release_date: "2026-01-01".to_string(),
            homepage: "https://syro-os.org".to_string(),
            repository: "https://github.com/syro-os/shell".to_string(),
        };
        self.installed_apps.push(app);

        Ok(())
    }

    /// Update installed status for all apps
    fn update_installed_status(&mut self) {
        // Check each app against installed apps
        for app in &mut self.apps {
            app.installed = self.installed_apps.iter().any(|inst| inst.id == app.id);
        }
    }

    /// Get filtered apps
    fn get_filtered_apps(&self) -> Vec<&AppInfo> {
        let mut filtered: Vec<&AppInfo> = self.apps.iter().collect();

        // Filter by category
        if self.current_category != "all" && self.current_category != "featured" 
            && self.current_category != "popular" && self.current_category != "new" 
            && self.current_category != "updates" {
            filtered.retain(|app| app.category == self.current_category);
        }

        // Filter by installed
        if self.state.show_installed {
            filtered.retain(|app| app.installed);
        }

        // Filter by search query
        if !self.state.search_query.is_empty() {
            let query = self.state.search_query.to_lowercase();
            filtered.retain(|app| {
                app.name.to_lowercase().contains(&query)
                    || app.description.to_lowercase().contains(&query)
                    || app.author.to_lowercase().contains(&query)
            });
        }

        // Sort by rating for popular
        if self.current_category == "popular" {
            filtered.sort_by(|a, b| b.rating.partial_cmp(&a.rating).unwrap());
        }

        // Sort by date for new releases
        if self.current_category == "new" {
            filtered.sort_by(|a, b| b.release_date.cmp(&a.release_date));
        }

        // Sort by downloads for featured
        if self.current_category == "featured" {
            filtered.sort_by(|a, b| b.downloads.cmp(&a.downloads));
        }

        // Sort by update availability
        if self.current_category == "updates" {
            filtered.retain(|app| app.update_available);
        }

        filtered
    }

    /// Show apps for a category
    fn show_category(&mut self, category_id: &str) -> SdkResult<()> {
        self.current_category = category_id.to_string();
        self.selected_index = 0;
        self.update_app_list()?;
        self.update_details()?;
        self.update_status()?;
        Ok(())
    }

    /// Update the app list
    fn update_app_list(&mut self) -> SdkResult<()> {
        if let Some(ref mut list) = self.app_list {
            let filtered = self.get_filtered_apps();
            let items: Vec<ListBoxItem> = filtered
                .iter()
                .enumerate()
                .map(|(i, app)| {
                    let status = if app.installed { "✅ " } else { "" };
                    let update = if app.update_available { " 🔄" } else { "" };
                    ListBoxItem::new(i, &format!("{}{}{} - {} (v{})",
                        status, app.icon, app.name, app.category, app.version))
                })
                .collect();

            list.set_items(items);

            // Update status
            self.update_status()?;
        }

        Ok(())
    }

    /// Update app details
    fn update_details(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_apps();

        if filtered.is_empty() {
            // No apps selected
            return Ok(());
        }

        // Ensure selected index is valid
        if self.selected_index >= filtered.len() {
            self.selected_index = filtered.len() - 1;
        }

        let app = filtered[self.selected_index];

        // Update details in container
        // In a real implementation, we'd update the UI elements
        log::debug!("Selected app: {} ({})", app.name, app.id);

        Ok(())
    }

    /// Update status label
    fn update_status(&mut self) -> SdkResult<()> {
        if let Some(ref mut label) = self.status_label {
            let filtered = self.get_filtered_apps();
            let total = self.apps.len();
            let shown = filtered.len();
            let installed = self.apps.iter().filter(|app| app.installed).count();
            label.set_text(&format!("Showing {} of {} apps | {} installed | Category: {}",
                shown, total, installed, self.current_category));
        }
        Ok(())
    }

    /// Install an app
    pub fn install_app(&mut self, app_id: &str) -> SdkResult<()> {
        // Find the app
        let app = self.apps.iter_mut().find(|a| a.id == app_id);

        let app = match app {
            Some(a) => a,
            None => {
                let _ = notify(
                    "app-store",
                    "Install Failed",
                    "App not found",
                );
                return Ok(());
            }
        };

        if app.installed {
            let _ = notify(
                "app-store",
                "Already Installed",
                &format!("{} is already installed", app.name),
            );
            return Ok(());
        }

        log::info!("Installing app: {}", app.name);

        // Show progress
        self.state.installing = true;
        self.state.install_progress = 0;

        // Simulate installation progress
        for i in 0..=10 {
            self.state.install_progress = i * 10;
            // Update UI would happen here
        }

        // Mark as installed
        app.installed = true;
        self.state.installing = false;
        self.state.install_progress = 100;

        // Add to installed apps
        self.installed_apps.push(app.clone());

        let _ = notify(
            "app-store",
            "Install Complete",
            &format!("{} installed successfully!", app.name),
        );

        // Update UI
        self.update_app_list()?;
        self.update_details()?;
        self.update_status()?;

        Ok(())
    }

    /// Uninstall an app
    pub fn uninstall_app(&mut self, app_id: &str) -> SdkResult<()> {
        // Find the app
        let app = self.apps.iter_mut().find(|a| a.id == app_id);

        let app = match app {
            Some(a) => a,
            None => {
                let _ = notify(
                    "app-store",
                    "Uninstall Failed",
                    "App not found",
                );
                return Ok(());
            }
        };

        if !app.installed {
            let _ = notify(
                "app-store",
                "Not Installed",
                &format!("{} is not installed", app.name),
            );
            return Ok(());
        }

        log::info!("Uninstalling app: {}", app.name);

        // Mark as uninstalled
        app.installed = false;

        // Remove from installed apps
        self.installed_apps.retain(|a| a.id != app_id);

        let _ = notify(
            "app-store",
            "Uninstall Complete",
            &format!("{} uninstalled successfully!", app.name),
        );

        // Update UI
        self.update_app_list()?;
        self.update_details()?;
        self.update_status()?;

        Ok(())
    }

    /// Update an app
    pub fn update_app(&mut self, app_id: &str) -> SdkResult<()> {
        // Find the app
        let app = self.apps.iter_mut().find(|a| a.id == app_id);

        let app = match app {
            Some(a) => a,
            None => {
                let _ = notify(
                    "app-store",
                    "Update Failed",
                    "App not found",
                );
                return Ok(());
            }
        };

        if !app.installed {
            let _ = notify(
                "app-store",
                "Update Failed",
                &format!("{} is not installed", app.name),
            );
            return Ok(());
        }

        if !app.update_available {
            let _ = notify(
                "app-store",
                "No Update",
                &format!("{} is already up to date", app.name),
            );
            return Ok(());
        }

        log::info!("Updating app: {}", app.name);

        // Simulate update
        app.update_available = false;
        app.version = format!("{}.0", 
            app.version.split('.').next().unwrap_or("0").parse::<u32>().unwrap_or(0) + 1
        );

        let _ = notify(
            "app-store",
            "Update Complete",
            &format!("{} updated to version {}!", app.name, app.version),
        );

        // Update UI
        self.update_app_list()?;
        self.update_details()?;
        self.update_status()?;

        Ok(())
    }

    /// Search apps
    pub fn search(&mut self, query: &str) -> SdkResult<()> {
        self.state.search_query = query.to_string();
        self.selected_index = 0;
        self.update_app_list()?;
        self.update_details()?;
        self.update_status()?;
        Ok(())
    }

    /// Toggle show installed
    pub fn toggle_show_installed(&mut self) -> SdkResult<()> {
        self.state.show_installed = !self.state.show_installed;
        self.selected_index = 0;
        self.update_app_list()?;
        self.update_details()?;
        self.update_status()?;
        Ok(())
    }

    /// Select next app
    pub fn select_next(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_apps();
        if self.selected_index + 1 < filtered.len() {
            self.selected_index += 1;
            self.update_details()?;
        }
        Ok(())
    }

    /// Select previous app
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

struct InstallButtonHandler {
    app: *mut StoreApp,
    app_id: String,
}

impl InstallButtonHandler {
    fn new(app: *mut StoreApp, app_id: &str) -> Self {
        Self {
            app,
            app_id: app_id.to_string(),
        }
    }
}

impl ControlHandler for InstallButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.install_app(&self.app_id);
            }
        }
    }
}

struct UninstallButtonHandler {
    app: *mut StoreApp,
    app_id: String,
}

impl UninstallButtonHandler {
    fn new(app: *mut StoreApp, app_id: &str) -> Self {
        Self {
            app,
            app_id: app_id.to_string(),
        }
    }
}

impl ControlHandler for UninstallButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.uninstall_app(&self.app_id);
            }
        }
    }
}

struct UpdateButtonHandler {
    app: *mut StoreApp,
    app_id: String,
}

impl UpdateButtonHandler {
    fn new(app: *mut StoreApp, app_id: &str) -> Self {
        Self {
            app,
            app_id: app_id.to_string(),
        }
    }
}

impl ControlHandler for UpdateButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.update_app(&self.app_id);
            }
        }
    }
}

struct SearchButtonHandler {
    app: *mut StoreApp,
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

struct ShowInstalledButtonHandler {
    app: *mut StoreApp,
}

impl ControlHandler for ShowInstalledButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.toggle_show_installed();
            }
        }
    }
}

impl Application for StoreApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running App Store");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(950, 700)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Show all apps by default
        self.show_category("all")?;

        // Main loop
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("App Store running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down App Store");
        Ok(())
    }
}

impl StoreApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating App Store UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. CATEGORY LIST
        // ============================================================
        let mut category_list = ListBox::new(100)
            .background(Color::opaque(245, 245, 245))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Build category items
        let items: Vec<ListBoxItem> = self.state.categories
            .iter()
            .enumerate()
            .map(|(i, cat)| {
                ListBoxItem::new(i, &format!("{} {}", cat.icon, cat.name))
            })
            .collect();

        category_list.set_items(items);

        category_list.on_selection_changed(|index| {
            if let Some(cat) = self.state.categories.get(index) {
                let _ = self.show_category(&cat.id);
            }
        });

        self.category_list = Some(category_list);

        // ============================================================
        // 2. APP LIST
        // ============================================================
        let mut app_list = ListBox::new(101)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        app_list.on_selection_changed(|index| {
            self.selected_index = index;
            let _ = self.update_details();
        });

        self.app_list = Some(app_list);

        // ============================================================
        // 3. DETAILS CONTAINER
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
        // 4. SEARCH BOX
        // ============================================================
        let mut search_box = TextBox::new(102)
            .placeholder("Search apps...")
            .height(32)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.search_box = Some(search_box);

        // ============================================================
        // 5. STATUS LABEL
        // ============================================================
        let mut status_label = Label::new(103, "Loading...");
        status_label.set_font_size(11);
        status_label.set_color(Color::opaque(120, 120, 120));

        self.status_label = Some(status_label);

        // ============================================================
        // 6. LAYOUT
        // ============================================================
        let category_width = 160;
        let gap = 8;
        let search_height = 36;
        let status_height = 24;

        let available_height = content_rect.height;
        let list_width = 280;

        // Position category list
        if let Some(ref mut list) = self.category_list {
            list.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            list.set_size(Size::new(
                category_width,
                available_height,
            ));
        }

        // Position search box
        if let Some(ref mut search) = self.search_box {
            search.set_position(Point::new(
                content_rect.x + category_width as i32 + gap as i32,
                content_rect.y,
            ));
            search.set_size(Size::new(
                list_width,
                search_height,
            ));
        }

        // Position app list
        if let Some(ref mut list) = self.app_list {
            list.set_position(Point::new(
                content_rect.x + category_width as i32 + gap as i32,
                content_rect.y + search_height + gap,
            ));
            list.set_size(Size::new(
                list_width,
                available_height - search_height - status_height - gap * 3,
            ));
        }

        // Position details container
        if let Some(ref mut container) = self.details_container {
            container.set_position(Point::new(
                content_rect.x + category_width as i32 + gap + list_width as i32 + gap as i32,
                content_rect.y,
            ));
            container.set_size(Size::new(
                content_rect.width - category_width - list_width - gap * 3,
                available_height - status_height - gap,
            ));
        }

        // Position status label
        if let Some(ref mut label) = self.status_label {
            label.set_position(Point::new(
                content_rect.x + category_width as i32 + gap as i32,
                content_rect.y + available_height - status_height,
            ));
            label.set_size(Size::new(
                content_rect.width - category_width - gap,
                status_height,
            ));
        }

        log::debug!("UI created successfully");
        Ok(())
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS App Store v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = StoreApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("App Store exited successfully");
            0
        }
        Err(e) => {
            log::error!("App Store error: {:?}", e);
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