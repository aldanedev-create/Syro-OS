//! Syro OS System Monitor
//!
//! A system monitoring application for Syro OS.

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
use core::time::Duration;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
    ProgressBar, ListBox, ListBoxItem,
    Border, BorderStyle, Padding,
};
use syro_notify::notify;
use syro_settings::APP_SETTINGS;

/// System monitor application
pub struct SystemMonitorApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// CPU usage progress bar
    cpu_bar: Option<ProgressBar>,
    /// Memory usage progress bar
    memory_bar: Option<ProgressBar>,
    /// Disk usage progress bar
    disk_bar: Option<ProgressBar>,
    /// Process list
    process_list: Option<ListBox>,
    /// Status label
    status_label: Option<Label>,
    /// Refresh button
    refresh_button: Option<Button>,
    /// Kill button
    kill_button: Option<Button>,
    /// Application state
    state: AppState,
    /// Running flag
    running: bool,
}

/// Application state
#[derive(Debug, Clone)]
pub struct AppState {
    /// Application name
    pub name: String,
    /// Application version
    pub version: String,
    /// CPU usage
    pub cpu_usage: f32,
    /// Memory usage
    pub memory_usage: f32,
    /// Memory total
    pub memory_total: u64,
    /// Memory used
    pub memory_used: u64,
    /// Disk usage
    pub disk_usage: f32,
    /// Process count
    pub process_count: u32,
    /// Running processes
    pub running_processes: u32,
    /// Processes list
    pub processes: Vec<ProcessInfo>,
    /// Update interval in milliseconds
    pub update_interval: u64,
    /// Uptime in seconds
    pub uptime: u64,
}

/// Process information
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    /// Process ID
    pub pid: u32,
    /// Process name
    pub name: String,
    /// CPU usage
    pub cpu: f32,
    /// Memory usage in KB
    pub memory: u64,
    /// State
    pub state: String,
    /// Parent PID
    pub ppid: u32,
    /// User ID
    pub uid: u32,
    /// Priority
    pub priority: i32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "System Monitor".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            cpu_usage: 0.0,
            memory_usage: 0.0,
            memory_total: 8192,
            memory_used: 0,
            disk_usage: 0.0,
            process_count: 0,
            running_processes: 0,
            processes: Vec::new(),
            update_interval: 1000,
            uptime: 0,
        }
    }
}

impl SystemMonitorApp {
    /// Create a new system monitor application
    pub fn new() -> Self {
        Self {
            window: None,
            cpu_bar: None,
            memory_bar: None,
            disk_bar: None,
            process_list: None,
            status_label: None,
            refresh_button: None,
            kill_button: None,
            state: AppState::default(),
            running: false,
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing System Monitor");

        // Load settings
        if let Ok(interval) = APP_SETTINGS.get("monitor.update_interval") {
            if let Some(i) = interval.as_uint() {
                self.state.update_interval = i;
            }
        }

        // Initial update
        self.update_stats()?;

        Ok(())
    }

    /// Update system statistics
    pub fn update_stats(&mut self) -> SdkResult<()> {
        // Update uptime
        self.state.uptime += 1;

        // Simulate CPU usage with some variation
        let cpu = (core::intrinsics::unlikely(0) as f32 * 100.0) % 100.0;
        self.state.cpu_usage = 15.0 + (cpu * 0.6); // Range: 15% - 75%

        // Simulate memory usage
        self.state.memory_used = (self.state.memory_total as f32 * (0.35 + (cpu * 0.0015))) as u64;
        self.state.memory_usage = (self.state.memory_used as f32 / self.state.memory_total as f32) * 100.0;

        // Simulate disk usage with slight variation
        self.state.disk_usage = 28.0 + (cpu * 0.05);

        // Simulate process count
        let base_count = 40;
        let variation = (core::intrinsics::unlikely(0) as u32 % 10);
        self.state.process_count = base_count + variation;
        self.state.running_processes = self.state.process_count - 2 - (variation / 3);

        // Build process list with some variation
        self.build_process_list();

        // Update UI
        self.update_ui()?;

        Ok(())
    }

    /// Build the process list
    fn build_process_list(&mut self) {
        self.state.processes.clear();

        // Add some system processes
        self.state.processes.push(ProcessInfo {
            pid: 1,
            name: "init".to_string(),
            cpu: 0.5,
            memory: 4096,
            state: "Running".to_string(),
            ppid: 0,
            uid: 0,
            priority: 0,
        });

        self.state.processes.push(ProcessInfo {
            pid: 2,
            name: "kernel".to_string(),
            cpu: 1.2,
            memory: 8192,
            state: "Running".to_string(),
            ppid: 0,
            uid: 0,
            priority: -20,
        });

        self.state.processes.push(ProcessInfo {
            pid: 3,
            name: "sched".to_string(),
            cpu: 0.3,
            memory: 2048,
            state: "Running".to_string(),
            ppid: 2,
            uid: 0,
            priority: -10,
        });

        self.state.processes.push(ProcessInfo {
            pid: 10,
            name: "shell".to_string(),
            cpu: 0.3,
            memory: 2048,
            state: "Running".to_string(),
            ppid: 1,
            uid: 1000,
            priority: 0,
        });

        self.state.processes.push(ProcessInfo {
            pid: 15,
            name: "login".to_string(),
            cpu: 0.1,
            memory: 1024,
            state: "Running".to_string(),
            ppid: 1,
            uid: 0,
            priority: 0,
        });

        self.state.processes.push(ProcessInfo {
            pid: 20,
            name: "session".to_string(),
            cpu: 0.2,
            memory: 1536,
            state: "Running".to_string(),
            ppid: 15,
            uid: 1000,
            priority: 0,
        });

        // Add some user processes
        self.state.processes.push(ProcessInfo {
            pid: 100,
            name: "compositor".to_string(),
            cpu: 2.5,
            memory: 16384,
            state: "Running".to_string(),
            ppid: 20,
            uid: 1000,
            priority: 0,
        });

        self.state.processes.push(ProcessInfo {
            pid: 120,
            name: "panel".to_string(),
            cpu: 0.5,
            memory: 4096,
            state: "Running".to_string(),
            ppid: 20,
            uid: 1000,
            priority: 0,
        });

        self.state.processes.push(ProcessInfo {
            pid: 130,
            name: "browser".to_string(),
            cpu: 5.0,
            memory: 65536,
            state: "Running".to_string(),
            ppid: 20,
            uid: 1000,
            priority: 0,
        });

        self.state.processes.push(ProcessInfo {
            pid: 150,
            name: "editor".to_string(),
            cpu: 0.8,
            memory: 8192,
            state: "Running".to_string(),
            ppid: 20,
            uid: 1000,
            priority: 0,
        });

        // Add some random processes
        let names = ["file-manager", "terminal", "settings", "package", "network", "audio", "notification"];
        let states = ["Running", "Sleeping", "Idle", "Running", "Running", "Sleeping", "Running"];

        for i in 0..(self.state.process_count as usize - 10) {
            let idx = i % names.len();
            let pid = 200 + i as u32;
            self.state.processes.push(ProcessInfo {
                pid,
                name: names[idx].to_string(),
                cpu: 0.1 + (i as f32 * 0.1) % 2.0,
                memory: 1024 + (i as u64 * 256) % 4096,
                state: states[idx % states.len()].to_string(),
                ppid: 20,
                uid: if i % 2 == 0 { 1000 } else { 1001 },
                priority: if i % 3 == 0 { -5 } else { 0 },
            });
        }
    }

    /// Update the UI
    fn update_ui(&mut self) -> SdkResult<()> {
        // Update CPU bar
        if let Some(ref mut bar) = self.cpu_bar {
            let value = (self.state.cpu_usage as u32).min(100);
            bar.set_value(value);
            bar.set_text(&format!("CPU: {:.1}%", self.state.cpu_usage));
        }

        // Update memory bar
        if let Some(ref mut bar) = self.memory_bar {
            let value = self.state.memory_usage as u32;
            bar.set_value(value);
            let used_mb = self.state.memory_used / 1024;
            let total_mb = self.state.memory_total / 1024;
            bar.set_text(&format!("Memory: {} MB / {} MB ({:.1}%)", used_mb, total_mb, self.state.memory_usage));
        }

        // Update disk bar
        if let Some(ref mut bar) = self.disk_bar {
            let value = self.state.disk_usage as u32;
            bar.set_value(value);
            bar.set_text(&format!("Disk: {:.1}% used", self.state.disk_usage));
        }

        // Update process list
        if let Some(ref mut list) = self.process_list {
            let items: Vec<ListBoxItem> = self.state.processes
                .iter()
                .map(|p| {
                    let state_icon = match p.state.as_str() {
                        "Running" => "▶",
                        "Sleeping" => "💤",
                        "Idle" => "⏸",
                        _ => "●",
                    };
                    ListBoxItem::new(p.pid as usize, &format!("{} {} (PID: {}) - CPU: {:.1}% - Mem: {}KB", 
                        state_icon, p.name, p.pid, p.cpu, p.memory))
                })
                .collect();
            list.set_items(items);
        }

        // Update status label
        if let Some(ref mut label) = self.status_label {
            let uptime_hours = self.state.uptime / 3600;
            let uptime_minutes = (self.state.uptime % 3600) / 60;
            label.set_text(&format!(
                "Processes: {} | Running: {} | Uptime: {}h {}m | Interval: {}ms", 
                self.state.process_count, 
                self.state.running_processes,
                uptime_hours,
                uptime_minutes,
                self.state.update_interval
            ));
        }

        Ok(())
    }

    /// Kill a process
    pub fn kill_process(&mut self, pid: u32) -> SdkResult<()> {
        log::info!("Killing process: {}", pid);

        // Find the process name
        let process_name = self.state.processes
            .iter()
            .find(|p| p.pid == pid)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("PID {}", pid));

        // Prevent killing critical system processes
        if pid <= 10 {
            let _ = notify(
                "system-monitor",
                "Cannot Kill System Process",
                &format!("Process {} is a critical system process and cannot be killed", process_name),
            );
            return Ok(());
        }

        // TODO: Actually kill the process using syscall
        // For now, remove from the list
        self.state.processes.retain(|p| p.pid != pid);
        self.state.process_count -= 1;

        let _ = notify(
            "system-monitor",
            "Process Killed",
            &format!("Process {} (PID: {}) terminated", process_name, pid),
        );

        // Refresh the list
        self.update_ui()?;
        Ok(())
    }

    /// Refresh the monitor
    pub fn refresh(&mut self) -> SdkResult<()> {
        self.update_stats()
    }

    /// Toggle auto-refresh
    pub fn toggle_auto_refresh(&mut self) {
        self.running = !self.running;
        let _ = notify(
            "system-monitor",
            if self.running { "Auto-Refresh Enabled" } else { "Auto-Refresh Disabled" },
            &format!("Auto-refresh is now {}", if self.running { "enabled" } else { "disabled" }),
        );
    }
}

// ============================================================
// Button Handlers
// ============================================================

/// Refresh button handler
struct RefreshButtonHandler {
    app: *mut SystemMonitorApp,
}

impl ControlHandler for RefreshButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.refresh();
            }
        }
    }
}

/// Kill button handler
struct KillButtonHandler {
    app: *mut SystemMonitorApp,
}

impl ControlHandler for KillButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                // Get selected process
                if let Some(ref list) = app.process_list {
                    let selected = list.selected_index();
                    if let Some(process) = app.state.processes.get(selected) {
                        let _ = app.kill_process(process.pid);
                    }
                }
            }
        }
    }
}

/// Auto-refresh toggle button handler
struct AutoRefreshButtonHandler {
    app: *mut SystemMonitorApp,
}

impl ControlHandler for AutoRefreshButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                app.toggle_auto_refresh();
            }
        }
    }
}

impl Application for SystemMonitorApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running System Monitor");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(700, 580)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Initial update
        self.update_stats()?;

        // Start auto-refresh
        self.running = true;

        // Main loop
        while let Some(ref mut window) = self.window {
            if self.running {
                let _ = self.update_stats();
            }
            
            window.render()?;
            
            // Sleep for the update interval
            // In a real implementation, we'd use a timer
            let _ = syro_std::thread::sleep(self.state.update_interval);
            
            // Check for exit
            // In a real implementation, we'd check for window close events
            // For now, break after 100 iterations for demo
            static mut COUNT: u32 = 0;
            unsafe {
                COUNT += 1;
                if COUNT > 100 {
                    break;
                }
            }
        }

        log::info!("System Monitor running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        self.running = false;
        log::info!("Shutting down System Monitor");
        Ok(())
    }
}

impl SystemMonitorApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating System Monitor UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. CPU SECTION
        // ============================================================
        let mut cpu_label = Label::new(1, "CPU Usage");
        cpu_label.set_font_size(14);
        cpu_label.set_color(Color::opaque(33, 33, 33));
        cpu_label.set_position(Point::new(
            content_rect.x + 16,
            content_rect.y + 16,
        ));
        cpu_label.set_size(Size::new(200, 24));

        let mut cpu_bar = ProgressBar::new(2)
            .range(0, 100)
            .show_text(true)
            .color(Color::opaque(33, 150, 243))
            .background_color(Color::opaque(240, 240, 240));

        cpu_bar.set_position(Point::new(
            content_rect.x + 16,
            content_rect.y + 44,
        ));
        cpu_bar.set_size(Size::new(
            content_rect.width - 32,
            24,
        ));

        self.cpu_bar = Some(cpu_bar);

        // ============================================================
        // 2. MEMORY SECTION
        // ============================================================
        let mut memory_label = Label::new(3, "Memory Usage");
        memory_label.set_font_size(14);
        memory_label.set_color(Color::opaque(33, 33, 33));
        memory_label.set_position(Point::new(
            content_rect.x + 16,
            content_rect.y + 88,
        ));
        memory_label.set_size(Size::new(200, 24));

        let mut memory_bar = ProgressBar::new(4)
            .range(0, 100)
            .show_text(true)
            .color(Color::opaque(76, 175, 80))
            .background_color(Color::opaque(240, 240, 240));

        memory_bar.set_position(Point::new(
            content_rect.x + 16,
            content_rect.y + 116,
        ));
        memory_bar.set_size(Size::new(
            content_rect.width - 32,
            24,
        ));

        self.memory_bar = Some(memory_bar);

        // ============================================================
        // 3. DISK SECTION
        // ============================================================
        let mut disk_label = Label::new(5, "Disk Usage");
        disk_label.set_font_size(14);
        disk_label.set_color(Color::opaque(33, 33, 33));
        disk_label.set_position(Point::new(
            content_rect.x + 16,
            content_rect.y + 160,
        ));
        disk_label.set_size(Size::new(200, 24));

        let mut disk_bar = ProgressBar::new(6)
            .range(0, 100)
            .show_text(true)
            .color(Color::opaque(255, 152, 0))
            .background_color(Color::opaque(240, 240, 240));

        disk_bar.set_position(Point::new(
            content_rect.x + 16,
            content_rect.y + 188,
        ));
        disk_bar.set_size(Size::new(
            content_rect.width - 32,
            24,
        ));

        self.disk_bar = Some(disk_bar);

        // ============================================================
        // 4. CONTROL BUTTONS
        // ============================================================
        let button_y = content_rect.y + 232;

        // Refresh button
        let mut refresh_button = Button::new(7, "🔄 Refresh");
        refresh_button.set_position(Point::new(
            content_rect.x + 16,
            button_y,
        ));
        refresh_button.set_size(Size::new(100, 32));
        refresh_button.set_handler(Box::new(RefreshButtonHandler {
            app: self as *mut SystemMonitorApp,
        }));
        self.refresh_button = Some(refresh_button);

        // Kill button
        let mut kill_button = Button::new(8, "✖ Kill Process");
        kill_button.set_position(Point::new(
            content_rect.x + 126,
            button_y,
        ));
        kill_button.set_size(Size::new(120, 32));
        kill_button.set_handler(Box::new(KillButtonHandler {
            app: self as *mut SystemMonitorApp,
        }));
        self.kill_button = Some(kill_button);

        // Auto-refresh toggle button
        let mut auto_refresh_button = Button::new(9, "⏸ Auto-Refresh");
        auto_refresh_button.set_position(Point::new(
            content_rect.x + 256,
            button_y,
        ));
        auto_refresh_button.set_size(Size::new(130, 32));
        auto_refresh_button.set_handler(Box::new(AutoRefreshButtonHandler {
            app: self as *mut SystemMonitorApp,
        }));
        // Store for later use

        // ============================================================
        // 5. PROCESS LIST SECTION
        // ============================================================
        let process_list_y = button_y + 40;

        let mut process_label = Label::new(10, "Processes (double-click to view details)");
        process_label.set_font_size(13);
        process_label.set_color(Color::opaque(33, 33, 33));
        process_label.set_position(Point::new(
            content_rect.x + 16,
            process_list_y,
        ));
        process_label.set_size(Size::new(400, 22));

        let mut process_list = ListBox::new(11)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        process_list.set_position(Point::new(
            content_rect.x + 16,
            process_list_y + 26,
        ));
        process_list.set_size(Size::new(
            content_rect.width - 32,
            content_rect.height - process_list_y - 60,
        ));

        process_list.on_double_click(|index| {
            // Show process details
            log::debug!("Process double-clicked: {}", index);
            // In a real implementation, this would show a dialog with process details
        });

        process_list.on_selection_changed(|index| {
            log::trace!("Process selected: {}", index);
        });

        self.process_list = Some(process_list);

        // ============================================================
        // 6. STATUS BAR
        // ============================================================
        let status_y = content_rect.y + content_rect.height - 28;

        let mut status_label = Label::new(12, "Loading...");
        status_label.set_font_size(11);
        status_label.set_color(Color::opaque(120, 120, 120));
        status_label.set_position(Point::new(
            content_rect.x + 16,
            status_y,
        ));
        status_label.set_size(Size::new(
            content_rect.width - 32,
            24,
        ));

        self.status_label = Some(status_label);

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
        // For now, return 0 as placeholder
        0
    }
}

// ============================================================
// Thread sleep helper (placeholder)
// ============================================================

mod syro_std {
    pub mod thread {
        pub fn sleep(_ms: u64) {
            // In a real implementation, this would sleep
            // For now, just return
        }
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS System Monitor v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = SystemMonitorApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("System Monitor exited successfully");
            0
        }
        Err(e) => {
            log::error!("System Monitor error: {:?}", e);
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