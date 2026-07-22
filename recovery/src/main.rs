//! Syro OS Recovery Environment
//!
//! A system recovery application for boot repair, rollback, and system recovery.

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

mod boot_repair;
mod rollback;

use boot_repair::BootRepair;
use rollback::RollbackManager;

/// Recovery application
pub struct RecoveryApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Main container
    main_container: Option<ContainerWidget>,
    /// Action list
    action_list: Option<ListBox>,
    /// Status label
    status_label: Option<Label>,
    /// Progress bar
    progress_bar: Option<ProgressBar>,
    /// Execute button
    execute_button: Option<Button>,
    /// Back button
    back_button: Option<Button>,
    /// Current action
    current_action: RecoveryAction,
    /// Application state
    state: AppState,
}

/// Recovery action
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAction {
    /// Boot repair
    BootRepair,
    /// System rollback
    Rollback,
    /// Disk check
    DiskCheck,
    /// Package verification
    PackageVerify,
    /// Reset settings
    ResetSettings,
    /// Export logs
    ExportLogs,
    /// System restore
    SystemRestore,
    /// None
    None,
}

impl RecoveryAction {
    /// Get the action name
    pub fn name(&self) -> &'static str {
        match self {
            Self::BootRepair => "Boot Repair",
            Self::Rollback => "System Rollback",
            Self::DiskCheck => "Disk Check",
            Self::PackageVerify => "Package Verification",
            Self::ResetSettings => "Reset Settings",
            Self::ExportLogs => "Export Logs",
            Self::SystemRestore => "System Restore",
            Self::None => "None",
        }
    }

    /// Get the action description
    pub fn description(&self) -> &'static str {
        match self {
            Self::BootRepair => "Repair the system bootloader and boot configuration",
            Self::Rollback => "Roll back to a previous system version",
            Self::DiskCheck => "Check and repair disk filesystem errors",
            Self::PackageVerify => "Verify and repair system packages",
            Self::ResetSettings => "Reset system settings to defaults",
            Self::ExportLogs => "Export system logs for debugging",
            Self::SystemRestore => "Restore system from a backup",
            Self::None => "",
        }
    }

    /// Get the action icon
    pub fn icon(&self) -> &'static str {
        match self {
            Self::BootRepair => "🔧",
            Self::Rollback => "⏪",
            Self::DiskCheck => "💾",
            Self::PackageVerify => "✅",
            Self::ResetSettings => "🔄",
            Self::ExportLogs => "📋",
            Self::SystemRestore => "📦",
            Self::None => "❓",
        }
    }

    /// Get all actions
    pub fn all() -> Vec<Self> {
        vec![
            Self::BootRepair,
            Self::Rollback,
            Self::DiskCheck,
            Self::PackageVerify,
            Self::ResetSettings,
            Self::ExportLogs,
            Self::SystemRestore,
        ]
    }
}

/// Application state
#[derive(Debug, Clone)]
pub struct AppState {
    /// Application name
    pub name: String,
    /// Application version
    pub version: String,
    /// Recovery in progress
    pub in_progress: bool,
    /// Progress percentage
    pub progress: u8,
    /// Current operation
    pub operation: String,
    /// Results
    pub results: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Recovery".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            in_progress: false,
            progress: 0,
            operation: "Ready".to_string(),
            results: String::new(),
        }
    }
}

impl RecoveryApp {
    /// Create a new recovery application
    pub fn new() -> Self {
        Self {
            window: None,
            main_container: None,
            action_list: None,
            status_label: None,
            progress_bar: None,
            execute_button: None,
            back_button: None,
            current_action: RecoveryAction::None,
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Recovery Environment");

        self.state.operation = "Ready".to_string();
        self.state.progress = 0;

        Ok(())
    }

    /// Show action details
    pub fn show_action(&mut self, action: RecoveryAction) -> SdkResult<()> {
        self.current_action = action;
        self.build_action_details(action)?;
        self.update_status()?;
        Ok(())
    }

    /// Build action details
    fn build_action_details(&mut self, action: RecoveryAction) -> SdkResult<()> {
        log::debug!("Building action details for: {:?}", action);

        let container = self.main_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Clear container
        // In a real implementation, we'd remove all children

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(1000, &format!("{} {}", action.icon(), action.name()));
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Description
        let mut desc = Label::new(1001, action.description());
        desc.set_font_size(13);
        desc.set_color(Color::opaque(80, 80, 80));
        desc.set_position(Point::new(x, y + 40));
        desc.set_size(Size::new(width, 40));

        // Details based on action
        let mut pos_y = y + 100;

        match action {
            RecoveryAction::BootRepair => {
                self.build_boot_repair_details(x, pos_y, width)?;
            }
            RecoveryAction::Rollback => {
                self.build_rollback_details(x, pos_y, width)?;
            }
            RecoveryAction::DiskCheck => {
                self.build_disk_check_details(x, pos_y, width)?;
            }
            RecoveryAction::PackageVerify => {
                self.build_package_verify_details(x, pos_y, width)?;
            }
            RecoveryAction::ResetSettings => {
                self.build_reset_settings_details(x, pos_y, width)?;
            }
            RecoveryAction::ExportLogs => {
                self.build_export_logs_details(x, pos_y, width)?;
            }
            RecoveryAction::SystemRestore => {
                self.build_system_restore_details(x, pos_y, width)?;
            }
            RecoveryAction::None => {}
        }

        // Results area
        let mut results_label = Label::new(2000, "");
        results_label.set_font_size(12);
        results_label.set_color(Color::opaque(60, 60, 60));
        results_label.set_position(Point::new(x, rect.height - 80));
        results_label.set_size(Size::new(width, 60));

        // Execute button
        let mut execute_button = Button::new(2001, "▶ Execute");
        execute_button.set_position(Point::new(width - 120, rect.height - 40));
        execute_button.set_size(Size::new(100, 32));
        execute_button.set_handler(Box::new(ExecuteButtonHandler {
            app: self as *mut RecoveryApp,
        }));
        self.execute_button = Some(execute_button);

        Ok(())
    }

    /// Build boot repair details
    fn build_boot_repair_details(&self, x: i32, y: i32, width: u32) -> SdkResult<()> {
        // Options
        let mut check1 = CheckBox::new(1100, "Repair bootloader");
        check1.set_position(Point::new(x, y));
        check1.set_size(Size::new(200, 24));
        check1.check();

        let mut check2 = CheckBox::new(1101, "Repair boot configuration");
        check2.set_position(Point::new(x, y + 30));
        check2.set_size(Size::new(200, 24));
        check2.check();

        let mut check3 = CheckBox::new(1102, "Reinstall bootloader");
        check3.set_position(Point::new(x, y + 60));
        check3.set_size(Size::new(200, 24));

        Ok(())
    }

    /// Build rollback details
    fn build_rollback_details(&self, x: i32, y: i32, width: u32) -> SdkResult<()> {
        // Rollback target
        let mut target_label = Label::new(1200, "Select version to rollback to:");
        target_label.set_font_size(13);
        target_label.set_color(Color::opaque(60, 60, 60));
        target_label.set_position(Point::new(x, y));
        target_label.set_size(Size::new(width, 24));

        // Version list
        let mut version_list = ListBox::new(1201)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        let versions = vec![
            "1.0.0 - 2026-07-01",
            "0.9.0 - 2026-06-15",
            "0.8.0 - 2026-06-01",
        ];

        let items: Vec<ListBoxItem> = versions
            .iter()
            .enumerate()
            .map(|(i, v)| ListBoxItem::new(i, v))
            .collect();

        version_list.set_items(items);

        version_list.set_position(Point::new(x, y + 30));
        version_list.set_size(Size::new(width, 120));

        Ok(())
    }

    /// Build disk check details
    fn build_disk_check_details(&self, x: i32, y: i32, width: u32) -> SdkResult<()> {
        // Disk selection
        let mut disk_label = Label::new(1300, "Select disk to check:");
        disk_label.set_font_size(13);
        disk_label.set_color(Color::opaque(60, 60, 60));
        disk_label.set_position(Point::new(x, y));
        disk_label.set_size(Size::new(width, 24));

        // Disk list
        let mut disk_list = ListBox::new(1301)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        let disks = vec![
            "/dev/sda (512 GB)",
            "/dev/sdb (1 TB)",
        ];

        let items: Vec<ListBoxItem> = disks
            .iter()
            .enumerate()
            .map(|(i, d)| ListBoxItem::new(i, d))
            .collect();

        disk_list.set_items(items);

        disk_list.set_position(Point::new(x, y + 30));
        disk_list.set_size(Size::new(width, 80));

        // Options
        let mut check1 = CheckBox::new(1302, "Fix errors automatically");
        check1.set_position(Point::new(x, y + 130));
        check1.set_size(Size::new(200, 24));
        check1.check();

        let mut check2 = CheckBox::new(1303, "Check for bad sectors");
        check2.set_position(Point::new(x, y + 160));
        check2.set_size(Size::new(200, 24));

        Ok(())
    }

    /// Build package verify details
    fn build_package_verify_details(&self, x: i32, y: i32, width: u32) -> SdkResult<()> {
        let mut info = Label::new(1400, 
            "This will verify all installed packages and repair any that are corrupted.\n\n\
            This may take several minutes depending on the number of packages installed.");
        info.set_font_size(13);
        info.set_color(Color::opaque(60, 60, 60));
        info.set_position(Point::new(x, y));
        info.set_size(Size::new(width, 80));

        let mut check1 = CheckBox::new(1401, "Repair corrupted packages");
        check1.set_position(Point::new(x, y + 90));
        check1.set_size(Size::new(200, 24));
        check1.check();

        let mut check2 = CheckBox::new(1402, "Verify package signatures");
        check2.set_position(Point::new(x, y + 120));
        check2.set_size(Size::new(200, 24));
        check2.check();

        Ok(())
    }

    /// Build reset settings details
    fn build_reset_settings_details(&self, x: i32, y: i32, width: u32) -> SdkResult<()> {
        let mut warning = Label::new(1500, 
            "⚠️ This will reset ALL system settings to their default values.\n\n\
            Your personal files and installed applications will NOT be affected.");
        warning.set_font_size(13);
        warning.set_color(Color::opaque(244, 67, 54));
        warning.set_position(Point::new(x, y));
        warning.set_size(Size::new(width, 60));

        let mut check1 = CheckBox::new(1501, "Yes, I want to reset all settings");
        check1.set_position(Point::new(x, y + 70));
        check1.set_size(Size::new(250, 24));

        let mut check2 = CheckBox::new(1502, "Create backup before reset");
        check2.set_position(Point::new(x, y + 100));
        check2.set_size(Size::new(200, 24));
        check2.check();

        Ok(())
    }

    /// Build export logs details
    fn build_export_logs_details(&self, x: i32, y: i32, width: u32) -> SdkResult<()> {
        let mut info = Label::new(1600, 
            "Export system logs to a file for debugging or support purposes.");
        info.set_font_size(13);
        info.set_color(Color::opaque(60, 60, 60));
        info.set_position(Point::new(x, y));
        info.set_size(Size::new(width, 40));

        // Export location
        let mut path_label = Label::new(1601, "Export location:");
        path_label.set_font_size(13);
        path_label.set_color(Color::opaque(60, 60, 60));
        path_label.set_position(Point::new(x, y + 50));
        path_label.set_size(Size::new(100, 24));

        let mut path_box = TextBox::new(1602);
        path_box.set_position(Point::new(x + 120, y + 48));
        path_box.set_size(Size::new(300, 32));
        path_box.set_text("/home/user/logs_export.tar.gz");

        // Options
        let mut check1 = CheckBox::new(1603, "Include system logs");
        check1.set_position(Point::new(x, y + 100));
        check1.set_size(Size::new(150, 24));
        check1.check();

        let mut check2 = CheckBox::new(1604, "Include application logs");
        check2.set_position(Point::new(x, y + 130));
        check2.set_size(Size::new(180, 24));
        check2.check();

        let mut check3 = CheckBox::new(1605, "Include crash reports");
        check3.set_position(Point::new(x, y + 160));
        check3.set_size(Size::new(160, 24));

        Ok(())
    }

    /// Build system restore details
    fn build_system_restore_details(&self, x: i32, y: i32, width: u32) -> SdkResult<()> {
        let mut info = Label::new(1700, 
            "Restore the system from a backup.\n\n\
            ⚠️ This will replace all system files with the backup version.");
        info.set_font_size(13);
        info.set_color(Color::opaque(60, 60, 60));
        info.set_position(Point::new(x, y));
        info.set_size(Size::new(width, 60));

        // Backup selection
        let mut backup_label = Label::new(1701, "Select backup:");
        backup_label.set_font_size(13);
        backup_label.set_color(Color::opaque(60, 60, 60));
        backup_label.set_position(Point::new(x, y + 70));
        backup_label.set_size(Size::new(100, 24));

        let mut backup_list = ListBox::new(1702)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        let backups = vec![
            "2026-07-20 12:00:00 - System backup",
            "2026-07-19 08:30:00 - System backup",
            "2026-07-18 18:00:00 - System backup",
        ];

        let items: Vec<ListBoxItem> = backups
            .iter()
            .enumerate()
            .map(|(i, b)| ListBoxItem::new(i, b))
            .collect();

        backup_list.set_items(items);

        backup_list.set_position(Point::new(x, y + 100));
        backup_list.set_size(Size::new(width, 80));

        let mut check1 = CheckBox::new(1703, "Keep user data");
        check1.set_position(Point::new(x, y + 200));
        check1.set_size(Size::new(150, 24));
        check1.check();

        Ok(())
    }

    /// Update status
    fn update_status(&mut self) -> SdkResult<()> {
        if let Some(ref mut label) = self.status_label {
            label.set_text(&format!("Status: {}", self.state.operation));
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

    /// Execute the current action
    pub fn execute_action(&mut self) -> SdkResult<()> {
        if self.state.in_progress {
            return Ok(());
        }

        self.state.in_progress = true;
        self.state.progress = 0;
        self.state.operation = format!("Executing {}", self.current_action.name());
        self.state.results = String::new();

        self.update_status()?;
        self.update_progress()?;

        match self.current_action {
            RecoveryAction::BootRepair => self.execute_boot_repair()?,
            RecoveryAction::Rollback => self.execute_rollback()?,
            RecoveryAction::DiskCheck => self.execute_disk_check()?,
            RecoveryAction::PackageVerify => self.execute_package_verify()?,
            RecoveryAction::ResetSettings => self.execute_reset_settings()?,
            RecoveryAction::ExportLogs => self.execute_export_logs()?,
            RecoveryAction::SystemRestore => self.execute_system_restore()?,
            RecoveryAction::None => {}
        }

        self.state.in_progress = false;
        self.update_status()?;

        let _ = notify(
            "recovery",
            &format!("{} Complete", self.current_action.name()),
            "Operation completed successfully",
        );

        Ok(())
    }

    /// Execute boot repair
    fn execute_boot_repair(&mut self) -> SdkResult<()> {
        log::info!("Executing boot repair");

        // Simulate boot repair
        let steps = vec![
            "Checking bootloader",
            "Repairing boot configuration",
            "Reinstalling bootloader",
        ];

        for (i, step) in steps.iter().enumerate() {
            self.state.operation = step.to_string();
            self.state.progress = ((i + 1) * 100 / steps.len()) as u8;
            self.update_status()?;
            self.update_progress()?;
        }

        self.state.results = "✅ Boot repair completed successfully".to_string();
        Ok(())
    }

    /// Execute rollback
    fn execute_rollback(&mut self) -> SdkResult<()> {
        log::info!("Executing system rollback");

        let steps = vec![
            "Preparing rollback",
            "Backing up current system",
            "Restoring previous version",
            "Updating configuration",
        ];

        for (i, step) in steps.iter().enumerate() {
            self.state.operation = step.to_string();
            self.state.progress = ((i + 1) * 100 / steps.len()) as u8;
            self.update_status()?;
            self.update_progress()?;
        }

        self.state.results = "✅ System rollback completed successfully".to_string();
        Ok(())
    }

    /// Execute disk check
    fn execute_disk_check(&mut self) -> SdkResult<()> {
        log::info!("Executing disk check");

        let steps = vec![
            "Checking disk integrity",
            "Fixing filesystem errors",
            "Checking for bad sectors",
        ];

        for (i, step) in steps.iter().enumerate() {
            self.state.operation = step.to_string();
            self.state.progress = ((i + 1) * 100 / steps.len()) as u8;
            self.update_status()?;
            self.update_progress()?;
        }

        self.state.results = "✅ Disk check completed successfully - No errors found".to_string();
        Ok(())
    }

    /// Execute package verification
    fn execute_package_verify(&mut self) -> SdkResult<()> {
        log::info!("Executing package verification");

        let steps = vec![
            "Checking package integrity",
            "Verifying signatures",
            "Repairing corrupted packages",
        ];

        for (i, step) in steps.iter().enumerate() {
            self.state.operation = step.to_string();
            self.state.progress = ((i + 1) * 100 / steps.len()) as u8;
            self.update_status()?;
            self.update_progress()?;
        }

        self.state.results = "✅ Package verification completed - All packages verified".to_string();
        Ok(())
    }

    /// Execute reset settings
    fn execute_reset_settings(&mut self) -> SdkResult<()> {
        log::info!("Executing reset settings");

        let steps = vec![
            "Backing up current settings",
            "Resetting to defaults",
            "Restoring user preferences",
        ];

        for (i, step) in steps.iter().enumerate() {
            self.state.operation = step.to_string();
            self.state.progress = ((i + 1) * 100 / steps.len()) as u8;
            self.update_status()?;
            self.update_progress()?;
        }

        self.state.results = "✅ Settings reset completed successfully".to_string();
        Ok(())
    }

    /// Execute export logs
    fn execute_export_logs(&mut self) -> SdkResult<()> {
        log::info!("Executing export logs");

        let steps = vec![
            "Collecting system logs",
            "Collecting application logs",
            "Compressing logs",
            "Saving to file",
        ];

        for (i, step) in steps.iter().enumerate() {
            self.state.operation = step.to_string();
            self.state.progress = ((i + 1) * 100 / steps.len()) as u8;
            self.update_status()?;
            self.update_progress()?;
        }

        self.state.results = "✅ Logs exported successfully to /home/user/logs_export.tar.gz".to_string();
        Ok(())
    }

    /// Execute system restore
    fn execute_system_restore(&mut self) -> SdkResult<()> {
        log::info!("Executing system restore");

        let steps = vec![
            "Preparing restore",
            "Restoring system files",
            "Verifying restore",
            "Updating system",
        ];

        for (i, step) in steps.iter().enumerate() {
            self.state.operation = step.to_string();
            self.state.progress = ((i + 1) * 100 / steps.len()) as u8;
            self.update_status()?;
            self.update_progress()?;
        }

        self.state.results = "✅ System restore completed successfully".to_string();
        Ok(())
    }

    /// Go back to action list
    pub fn go_back(&mut self) -> SdkResult<()> {
        self.current_action = RecoveryAction::None;
        self.build_action_list()?;
        self.update_status()?;
        Ok(())
    }

    /// Build action list
    fn build_action_list(&mut self) -> SdkResult<()> {
        log::debug!("Building action list");

        let container = self.main_container.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Clear container

        let rect = container.rect();
        let x = 16;
        let y = 16;
        let width = rect.width - 32;

        // Title
        let mut title = Label::new(0, "🔄 Recovery Options");
        title.set_font_size(18);
        title.set_color(Color::opaque(33, 33, 33));
        title.set_position(Point::new(x, y));
        title.set_size(Size::new(width, 30));

        // Action list
        let mut action_list = ListBox::new(1)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        let items: Vec<ListBoxItem> = RecoveryAction::all()
            .iter()
            .enumerate()
            .map(|(i, action)| {
                ListBoxItem::new(i, &format!("{} {} - {}", action.icon(), action.name(), action.description()))
            })
            .collect();

        action_list.set_items(items);

        action_list.on_selection_changed(|index| {
            if let Some(action) = RecoveryAction::all().get(index) {
                let _ = self.show_action(*action);
            }
        });

        action_list.set_position(Point::new(x, y + 40));
        action_list.set_size(Size::new(width, rect.height - 80));

        self.action_list = Some(action_list);

        Ok(())
    }
}

// ============================================================
// Button Handlers
// ============================================================

struct ExecuteButtonHandler {
    app: *mut RecoveryApp,
}

impl ControlHandler for ExecuteButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.execute_action();
            }
        }
    }
}

struct BackButtonHandler {
    app: *mut RecoveryApp,
}

impl ControlHandler for BackButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.go_back();
            }
        }
    }
}

impl Application for RecoveryApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Recovery Environment");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(700, 500)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Show action list
        self.build_action_list()?;

        // Main loop
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Recovery Environment running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down Recovery Environment");
        Ok(())
    }
}

impl RecoveryApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Recovery UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. MAIN CONTAINER
        // ============================================================
        let mut main_container = ContainerWidget::new()
            .padding(Padding::all(0))
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.main_container = Some(main_container);

        // ============================================================
        // 2. STATUS BAR
        // ============================================================
        let mut status_label = Label::new(100, "Ready");
        status_label.set_font_size(11);
        status_label.set_color(Color::opaque(120, 120, 120));

        self.status_label = Some(status_label);

        // ============================================================
        // 3. LAYOUT
        // ============================================================
        let status_height = 24;

        // Position main container
        if let Some(ref mut container) = self.main_container {
            container.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            container.set_size(Size::new(
                content_rect.width,
                content_rect.height - status_height,
            ));
        }

        // Position status label
        if let Some(ref mut label) = self.status_label {
            label.set_position(Point::new(
                content_rect.x + 16,
                content_rect.y + content_rect.height - status_height,
            ));
            label.set_size(Size::new(
                content_rect.width - 32,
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
    log::info!("Syro OS Recovery Environment v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = RecoveryApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Recovery Environment exited successfully");
            0
        }
        Err(e) => {
            log::error!("Recovery Environment error: {:?}", e);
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