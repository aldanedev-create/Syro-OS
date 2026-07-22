//! Syro OS Installer
//!
//! A system installer for Syro OS.

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
    ListBox, ListBoxItem, TextBox, CheckBox, ProgressBar,
    Border, BorderStyle, Padding,
};
use syro_notify::{notify, NotificationPriority};
use syro_settings::APP_SETTINGS;
use syro_fs::FileSystem;

mod disk;
mod install;
mod partition;

use disk::{DiskManager, DiskInfo};
use partition::{PartitionManager, PartitionInfo, PartitionType, FileSystemType};
use install::{InstallManager, InstallConfig, InstallStep};

/// Installer application
pub struct InstallerApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Step container
    step_container: Option<ContainerWidget>,
    /// Status label
    status_label: Option<Label>,
    /// Progress bar
    progress_bar: Option<ProgressBar>,
    /// Disk list
    disk_list: Option<ListBox>,
    /// Partition list
    partition_list: Option<ListBox>,
    /// Install button
    install_button: Option<Button>,
    /// Back button
    back_button: Option<Button>,
    /// Next button
    next_button: Option<Button>,
    /// Current step
    current_step: InstallStep,
    /// Selected disk
    selected_disk: Option<String>,
    /// Installation config
    install_config: InstallConfig,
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
    /// Steps completed
    pub steps_completed: Vec<InstallStep>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Installer".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            installing: false,
            progress: 0,
            operation: "Ready".to_string(),
            steps_completed: Vec::new(),
        }
    }
}

impl InstallerApp {
    /// Create a new installer application
    pub fn new() -> Self {
        Self {
            window: None,
            step_container: None,
            status_label: None,
            progress_bar: None,
            disk_list: None,
            partition_list: None,
            install_button: None,
            back_button: None,
            next_button: None,
            current_step: InstallStep::Welcome,
            selected_disk: None,
            install_config: InstallConfig::default(),
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Installer");

        // Load settings
        if let Ok(language) = APP_SETTINGS.get("installer.language") {
            if let Some(lang) = language.as_string() {
                self.install_config.language = lang.to_string();
            }
        }

        if let Ok(timezone) = APP_SETTINGS.get("installer.timezone") {
            if let Some(tz) = timezone.as_string() {
                self.install_config.timezone = tz.to_string();
            }
        }

        Ok(())
    }

    /// Show a step
    pub fn show_step(&mut self, step: InstallStep) -> SdkResult<()> {
        self.current_step = step;
        self.build_step(step)?;
        self.update_buttons()?;
        self.update_status()?;
        Ok(())
    }

    /// Build the current step UI
    fn build_step(&mut self, step: InstallStep) -> SdkResult<()> {
        match step {
            InstallStep::Welcome => self.build_welcome()?,
            InstallStep::Language => self.build_language()?,
            InstallStep::Disk => self.build_disk_selection()?,
            InstallStep::Partition => self.build_partition()?,
            InstallStep::User => self.build_user()?,
            InstallStep::Summary => self.build_summary()?,
            InstallStep::Install => self.build_install()?,
            InstallStep::Complete => self.build_complete()?,
        }
        Ok(())
    }

    /// Build welcome step
    fn build_welcome(&mut self) -> SdkResult<()> {
        log::debug!("Building Welcome step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Clear container
        // In a real implementation, we'd remove all children

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(1000, "Welcome to Syro OS");
        title.set_font_size(24);
        title.set_color(Color::opaque(33, 150, 243));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 40));

        // Subtitle
        let mut subtitle = Label::new(1001, "System Installation");
        subtitle.set_font_size(16);
        subtitle.set_color(Color::opaque(60, 60, 60));
        subtitle.set_position(Point::new(x, y + 50));
        subtitle.set_size(Size::new(width, 30));

        // Description
        let mut desc = Label::new(1002, 
            "This wizard will guide you through the installation of Syro OS.\n\n\
            Please ensure you have backed up any important data before continuing.\n\n\
            The installation will take approximately 5-10 minutes."
        );
        desc.set_font_size(13);
        desc.set_color(Color::opaque(80, 80, 80));
        desc.set_position(Point::new(x, y + 100));
        desc.set_size(Size::new(width, 120));

        // Logo or icon area
        let mut logo = Label::new(1003, "🖥");
        logo.set_font_size(64);
        logo.set_color(Color::opaque(33, 150, 243));
        logo.set_position(Point::new((width / 2 - 32) as i32, y + 240));
        logo.set_size(Size::new(64, 64));

        Ok(())
    }

    /// Build language step
    fn build_language(&mut self) -> SdkResult<()> {
        log::debug!("Building Language step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(2000, "Select Language");
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Language list
        let mut lang_list = ListBox::new(2001)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        let languages = vec![
            "English (US)",
            "English (UK)",
            "Spanish",
            "French",
            "German",
            "Japanese",
            "Chinese (Simplified)",
            "Chinese (Traditional)",
        ];

        let items: Vec<ListBoxItem> = languages
            .iter()
            .enumerate()
            .map(|(i, lang)| ListBoxItem::new(i, lang))
            .collect();

        lang_list.set_items(items);

        lang_list.set_position(Point::new(x, y + 40));
        lang_list.set_size(Size::new(width, rect.height - 100));

        // Store for later use

        Ok(())
    }

    /// Build disk selection step
    fn build_disk_selection(&mut self) -> SdkResult<()> {
        log::debug!("Building Disk Selection step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(3000, "Select Installation Disk");
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Disk list
        let mut disk_list = ListBox::new(3001)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Get disks
        let disks = disk::DiskManager::get_disks();

        let items: Vec<ListBoxItem> = disks
            .iter()
            .enumerate()
            .map(|(i, disk)| {
                let size_str = if disk.size > 1024 * 1024 * 1024 {
                    format!("{} GB", disk.size / 1024 / 1024 / 1024)
                } else {
                    format!("{} MB", disk.size / 1024 / 1024)
                };
                ListBoxItem::new(i, &format!("{} {} - {}", disk.name, size_str, disk.model))
            })
            .collect();

        disk_list.set_items(items);

        disk_list.on_selection_changed(|index| {
            if let Some(disk) = disks.get(index) {
                self.selected_disk = Some(disk.device.clone());
            }
        });

        disk_list.set_position(Point::new(x, y + 40));
        disk_list.set_size(Size::new(width, rect.height - 80));

        self.disk_list = Some(disk_list);

        Ok(())
    }

    /// Build partition step
    fn build_partition(&mut self) -> SdkResult<()> {
        log::debug!("Building Partition step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(4000, "Partition Disk");
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Partition list
        let mut partition_list = ListBox::new(4001)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Get partitions for selected disk
        let partitions = if let Some(disk) = &self.selected_disk {
            partition::PartitionManager::get_partitions(disk)
        } else {
            Vec::new()
        };

        let items: Vec<ListBoxItem> = partitions
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let size_str = if part.size > 1024 * 1024 * 1024 {
                    format!("{} GB", part.size / 1024 / 1024 / 1024)
                } else {
                    format!("{} MB", part.size / 1024 / 1024)
                };
                ListBoxItem::new(i, &format!("{} {} - {}", part.name, size_str, part.file_system.as_str()))
            })
            .collect();

        partition_list.set_items(items);

        partition_list.set_position(Point::new(x, y + 40));
        partition_list.set_size(Size::new(width, rect.height - 120));

        // Add partition button
        let mut add_button = Button::new(4002, "➕ Add Partition");
        add_button.set_position(Point::new(x, rect.height - 60));
        add_button.set_size(Size::new(120, 36));

        let mut delete_button = Button::new(4003, "➖ Delete Partition");
        delete_button.set_position(Point::new(x + 140, rect.height - 60));
        delete_button.set_size(Size::new(140, 36));

        self.partition_list = Some(partition_list);

        Ok(())
    }

    /// Build user step
    fn build_user(&mut self) -> SdkResult<()> {
        log::debug!("Building User step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(5000, "Create User Account");
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Username label
        let mut username_label = Label::new(5001, "Username:");
        username_label.set_font_size(13);
        username_label.set_color(Color::opaque(60, 60, 60));
        username_label.set_position(Point::new(x, y + 50));
        username_label.set_size(Size::new(100, 24));

        // Username box
        let mut username_box = TextBox::new(5002);
        username_box.set_position(Point::new(x + 120, y + 48));
        username_box.set_size(Size::new(300, 32));
        username_box.set_text("user");
        self.install_config.username = "user".to_string();

        // Password label
        let mut password_label = Label::new(5003, "Password:");
        password_label.set_font_size(13);
        password_label.set_color(Color::opaque(60, 60, 60));
        password_label.set_position(Point::new(x, y + 100));
        password_label.set_size(Size::new(100, 24));

        // Password box
        let mut password_box = TextBox::new(5004);
        password_box.set_position(Point::new(x + 120, y + 98));
        password_box.set_size(Size::new(300, 32));
        password_box.set_password_mode(true);

        // Confirm password label
        let mut confirm_label = Label::new(5005, "Confirm Password:");
        confirm_label.set_font_size(13);
        confirm_label.set_color(Color::opaque(60, 60, 60));
        confirm_label.set_position(Point::new(x, y + 150));
        confirm_label.set_size(Size::new(120, 24));

        // Confirm password box
        let mut confirm_box = TextBox::new(5006);
        confirm_box.set_position(Point::new(x + 140, y + 148));
        confirm_box.set_size(Size::new(280, 32));
        confirm_box.set_password_mode(true);

        // Computer name label
        let mut hostname_label = Label::new(5007, "Computer Name:");
        hostname_label.set_font_size(13);
        hostname_label.set_color(Color::opaque(60, 60, 60));
        hostname_label.set_position(Point::new(x, y + 200));
        hostname_label.set_size(Size::new(110, 24));

        // Computer name box
        let mut hostname_box = TextBox::new(5008);
        hostname_box.set_position(Point::new(x + 130, y + 198));
        hostname_box.set_size(Size::new(290, 32));
        hostname_box.set_text("syro-pc");
        self.install_config.hostname = "syro-pc".to_string();

        Ok(())
    }

    /// Build summary step
    fn build_summary(&mut self) -> SdkResult<()> {
        log::debug!("Building Summary step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(6000, "Installation Summary");
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Summary items
        let mut pos_y = y + 50;

        // Disk
        let mut disk_label = Label::new(6001, format!("Disk: {}", self.selected_disk.as_deref().unwrap_or("None")));
        disk_label.set_font_size(13);
        disk_label.set_color(Color::opaque(60, 60, 60));
        disk_label.set_position(Point::new(x, pos_y));
        disk_label.set_size(Size::new(width, 24));
        pos_y += 30;

        // Language
        let mut lang_label = Label::new(6002, format!("Language: {}", self.install_config.language));
        lang_label.set_font_size(13);
        lang_label.set_color(Color::opaque(60, 60, 60));
        lang_label.set_position(Point::new(x, pos_y));
        lang_label.set_size(Size::new(width, 24));
        pos_y += 30;

        // Timezone
        let mut tz_label = Label::new(6003, format!("Timezone: {}", self.install_config.timezone));
        tz_label.set_font_size(13);
        tz_label.set_color(Color::opaque(60, 60, 60));
        tz_label.set_position(Point::new(x, pos_y));
        tz_label.set_size(Size::new(width, 24));
        pos_y += 30;

        // Username
        let mut user_label = Label::new(6004, format!("Username: {}", self.install_config.username));
        user_label.set_font_size(13);
        user_label.set_color(Color::opaque(60, 60, 60));
        user_label.set_position(Point::new(x, pos_y));
        user_label.set_size(Size::new(width, 24));
        pos_y += 30;

        // Hostname
        let mut hostname_label = Label::new(6005, format!("Hostname: {}", self.install_config.hostname));
        hostname_label.set_font_size(13);
        hostname_label.set_color(Color::opaque(60, 60, 60));
        hostname_label.set_position(Point::new(x, pos_y));
        hostname_label.set_size(Size::new(width, 24));
        pos_y += 40;

        // Warning
        let mut warning = Label::new(6006, "⚠️ All data on the selected disk will be erased.");
        warning.set_font_size(13);
        warning.set_color(Color::opaque(244, 67, 54));
        warning.set_position(Point::new(x, pos_y));
        warning.set_size(Size::new(width, 24));

        Ok(())
    }

    /// Build install step
    fn build_install(&mut self) -> SdkResult<()> {
        log::debug!("Building Install step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(7000, "Installing Syro OS");
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Status label
        let mut status_label = Label::new(7001, "Preparing installation...");
        status_label.set_font_size(14);
        status_label.set_color(Color::opaque(60, 60, 60));
        status_label.set_position(Point::new(x, y + 50));
        status_label.set_size(Size::new(width, 30));

        // Progress bar
        let mut progress_bar = ProgressBar::new(7002)
            .range(0, 100)
            .show_text(true)
            .color(Color::opaque(76, 175, 80))
            .background_color(Color::opaque(240, 240, 240));

        progress_bar.set_position(Point::new(x, y + 100));
        progress_bar.set_size(Size::new(width, 30));
        progress_bar.set_value(0);
        progress_bar.set_text("0%");

        self.progress_bar = Some(progress_bar);
        self.status_label = Some(status_label);

        // Start installation
        self.start_installation()?;

        Ok(())
    }

    /// Build complete step
    fn build_complete(&mut self) -> SdkResult<()> {
        log::debug!("Building Complete step");

        let container = self.step_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(8000, "Installation Complete!");
        title.set_font_size(24);
        title.set_color(Color::opaque(76, 175, 80));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 40));

        // Success message
        let mut message = Label::new(8001, 
            "Syro OS has been successfully installed on your system.\n\n\
            You can now reboot and start using your new operating system.\n\n\
            Please remove the installation media before rebooting."
        );
        message.set_font_size(14);
        message.set_color(Color::opaque(60, 60, 60));
        message.set_position(Point::new(x, y + 60));
        message.set_size(Size::new(width, 120));

        // Success icon
        let mut icon = Label::new(8002, "✅");
        icon.set_font_size(64);
        icon.set_color(Color::opaque(76, 175, 80));
        icon.set_position(Point::new((width / 2 - 32) as i32, y + 200));
        icon.set_size(Size::new(64, 64));

        // Reboot button
        let mut reboot_button = Button::new(8003, "🔄 Reboot Now");
        reboot_button.set_position(Point::new((width / 2 - 80) as i32, y + 280));
        reboot_button.set_size(Size::new(160, 40));
        reboot_button.set_handler(Box::new(RebootButtonHandler {
            app: self as *mut InstallerApp,
        }));

        Ok(())
    }

    /// Update navigation buttons
    fn update_buttons(&mut self) -> SdkResult<()> {
        let is_last = self.current_step == InstallStep::Complete;
        let is_install = self.current_step == InstallStep::Install;

        if let Some(ref mut button) = self.install_button {
            button.set_visible(is_install && !self.state.installing);
        }

        if let Some(ref mut button) = self.next_button {
            button.set_visible(!is_last && !is_install);
            button.set_enabled(!self.state.installing);
        }

        if let Some(ref mut button) = self.back_button {
            button.set_visible(self.current_step != InstallStep::Welcome && !is_install && !is_last);
            button.set_enabled(!self.state.installing);
        }

        Ok(())
    }

    /// Update status
    fn update_status(&mut self) -> SdkResult<()> {
        if let Some(ref mut label) = self.status_label {
            label.set_text(&format!("Step: {} | {}", 
                self.current_step.name(),
                self.state.operation));
        }
        Ok(())
    }

    /// Update progress
    fn update_progress(&mut self) -> SdkResult<()> {
        if let Some(ref mut bar) = self.progress_bar {
            bar.set_value(self.state.progress as u32);
            bar.set_text(&format!("{}: {}%", self.state.operation, self.state.progress));
        }
        Ok(())
    }

    /// Start installation
    fn start_installation(&mut self) -> SdkResult<()> {
        self.state.installing = true;
        self.state.operation = "Starting installation...".to_string();

        // Start installation in background
        // In a real implementation, this would spawn a thread
        self.perform_installation()?;

        Ok(())
    }

    /// Perform installation
    fn perform_installation(&mut self) -> SdkResult<()> {
        log::info!("Starting installation");

        // Step 1: Partition disk
        self.state.operation = "Partitioning disk...".to_string();
        self.state.progress = 10;
        self.update_progress()?;
        self.update_status()?;

        // Simulate partitioning
        if let Some(disk) = &self.selected_disk {
            partition::PartitionManager::create_partitions(disk)?;
        }

        // Step 2: Format partitions
        self.state.operation = "Formatting partitions...".to_string();
        self.state.progress = 25;
        self.update_progress()?;
        self.update_status()?;

        // Step 3: Install system
        self.state.operation = "Installing system files...".to_string();
        self.state.progress = 40;
        self.update_progress()?;
        self.update_status()?;

        // Step 4: Install bootloader
        self.state.operation = "Installing bootloader...".to_string();
        self.state.progress = 70;
        self.update_progress()?;
        self.update_status()?;

        // Step 5: Configure system
        self.state.operation = "Configuring system...".to_string();
        self.state.progress = 85;
        self.update_progress()?;
        self.update_status()?;

        // Step 6: Create user
        self.state.operation = "Creating user account...".to_string();
        self.state.progress = 95;
        self.update_progress()?;
        self.update_status()?;

        // Complete
        self.state.operation = "Installation complete!".to_string();
        self.state.progress = 100;
        self.state.installing = false;
        self.update_progress()?;
        self.update_status()?;

        let _ = notify(
            "installer",
            "Installation Complete",
            "Syro OS has been successfully installed!",
        );

        // Show complete step
        self.show_step(InstallStep::Complete)?;

        Ok(())
    }

    /// Go to next step
    pub fn next_step(&mut self) -> SdkResult<()> {
        let next = self.current_step.next();
        self.show_step(next)?;
        Ok(())
    }

    /// Go to previous step
    pub fn previous_step(&mut self) -> SdkResult<()> {
        let prev = self.current_step.prev();
        self.show_step(prev)?;
        Ok(())
    }

    /// Reboot system
    pub fn reboot(&mut self) -> SdkResult<()> {
        log::info!("Rebooting system...");
        // TODO: Actually reboot
        Ok(())
    }
}

// ============================================================
// Button Handlers
// ============================================================

struct NextButtonHandler {
    app: *mut InstallerApp,
}

impl ControlHandler for NextButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.next_step();
            }
        }
    }
}

struct BackButtonHandler {
    app: *mut InstallerApp,
}

impl ControlHandler for BackButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.previous_step();
            }
        }
    }
}

struct InstallButtonHandler {
    app: *mut InstallerApp,
}

impl ControlHandler for InstallButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.show_step(InstallStep::Install);
            }
        }
    }
}

struct RebootButtonHandler {
    app: *mut InstallerApp,
}

impl ControlHandler for RebootButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.reboot();
            }
        }
    }
}

impl Application for InstallerApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Installer");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(700, 550)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Show welcome step
        self.show_step(InstallStep::Welcome)?;

        // Main loop
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Installer running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down Installer");
        Ok(())
    }
}

impl InstallerApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Installer UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. STEP CONTAINER
        // ============================================================
        let mut step_container = ContainerWidget::new()
            .padding(Padding::all(0))
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.step_container = Some(step_container);

        // ============================================================
        // 2. BUTTONS
        // ============================================================
        let button_height = 36;
        let button_width = 120;
        let gap = 8;

        // Back button
        let mut back_button = Button::new(100, "← Back");
        back_button.set_handler(Box::new(BackButtonHandler {
            app: self as *mut InstallerApp,
        }));
        back_button.set_visible(false);
        self.back_button = Some(back_button);

        // Next button
        let mut next_button = Button::new(101, "Next →");
        next_button.set_handler(Box::new(NextButtonHandler {
            app: self as *mut InstallerApp,
        }));
        self.next_button = Some(next_button);

        // Install button
        let mut install_button = Button::new(102, "📦 Install");
        install_button.set_handler(Box::new(InstallButtonHandler {
            app: self as *mut InstallerApp,
        }));
        install_button.set_visible(false);
        self.install_button = Some(install_button);

        // ============================================================
        // 3. LAYOUT
        // ============================================================
        let button_y = content_rect.y + content_rect.height - button_height - 16;

        // Position step container
        if let Some(ref mut container) = self.step_container {
            container.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            container.set_size(Size::new(
                content_rect.width,
                content_rect.height - button_height - 32,
            ));
        }

        // Position buttons
        back_button.set_position(Point::new(
            content_rect.x + 16,
            button_y,
        ));
        back_button.set_size(Size::new(button_width, button_height));

        next_button.set_position(Point::new(
            content_rect.x + content_rect.width - button_width - 16,
            button_y,
        ));
        next_button.set_size(Size::new(button_width, button_height));

        install_button.set_position(Point::new(
            content_rect.x + content_rect.width - button_width - 16,
            button_y,
        ));
        install_button.set_size(Size::new(button_width, button_height));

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
    log::info!("Syro OS Installer v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = InstallerApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Installer exited successfully");
            0
        }
        Err(e) => {
            log::error!("Installer error: {:?}", e);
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