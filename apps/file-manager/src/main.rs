//! Syro OS File Manager
//!
//! A file manager application for browsing and managing files.

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Button, Label, Control, ControlHandler, ControlEvent,
    ContainerWidget, Widget, Layout,
    TextBox,
    Border, BorderStyle, Padding,
};
use syro_fs::{FileSystem, DirectoryEntry, FileType, path};
use syro_notify::{notify, NotificationPriority};
use syro_settings::APP_SETTINGS;

/// File manager application
pub struct FileManagerApp {
    /// Current path
    current_path: String,
    /// Directory entries
    entries: Vec<DirectoryEntry>,
    /// Selected index
    selected_index: usize,
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// List box for files
    file_list: Option<ListBox>,
    /// Path bar
    path_bar: Option<TextBox>,
    /// Status bar
    status_bar: Option<StatusBar>,
    /// Toolbar
    toolbar: Option<ToolBar>,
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
    /// Show hidden files
    pub show_hidden: bool,
    /// Sort by
    pub sort_by: SortBy,
    /// View mode
    pub view_mode: ViewMode,
}

/// Sort by options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    /// Sort by name
    Name,
    /// Sort by size
    Size,
    /// Sort by modification time
    Modified,
    /// Sort by type
    Type,
}

/// View mode options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    /// List view
    List,
    /// Grid view
    Grid,
    /// Details view
    Details,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "File Manager".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            show_hidden: false,
            sort_by: SortBy::Name,
            view_mode: ViewMode::List,
        }
    }
}

impl FileManagerApp {
    /// Create a new file manager application
    pub fn new() -> Self {
        let current_path = FileSystem::current_dir().unwrap_or_else(|_| "/".to_string());

        Self {
            current_path,
            entries: Vec::new(),
            selected_index: 0,
            window: None,
            file_list: None,
            path_bar: None,
            status_bar: None,
            toolbar: None,
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing File Manager");

        // Load settings
        if let Ok(hidden) = APP_SETTINGS.get("file_manager.show_hidden") {
            if let Some(h) = hidden.as_bool() {
                self.state.show_hidden = h;
            }
        }

        // Load current directory
        self.load_directory(&self.current_path)?;

        Ok(())
    }

    /// Load a directory
    pub fn load_directory(&mut self, path: &str) -> SdkResult<()> {
        log::debug!("Loading directory: {}", path);

        // Resolve path
        let resolved = path::expand_home(path);

        // Read directory
        let entries = FileSystem::list_directory(&resolved)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        // Filter entries
        let mut filtered: Vec<DirectoryEntry> = entries
            .into_iter()
            .filter(|e| {
                self.state.show_hidden || !e.name.starts_with('.')
            })
            .collect();

        // Sort entries
        self.sort_entries(&mut filtered);

        self.entries = filtered;
        self.current_path = resolved;
        self.selected_index = 0;

        // Update UI
        self.update_file_list()?;
        self.update_status_bar()?;
        self.update_path_bar()?;

        Ok(())
    }

    /// Sort directory entries
    fn sort_entries(&self, entries: &mut [DirectoryEntry]) {
        match self.state.sort_by {
            SortBy::Name => {
                entries.sort_by(|a, b| a.name.cmp(&b.name));
            }
            SortBy::Size => {
                entries.sort_by(|a, b| a.size.cmp(&b.size));
            }
            SortBy::Modified => {
                // TODO: Sort by modification time
                entries.sort_by(|a, b| a.name.cmp(&b.name));
            }
            SortBy::Type => {
                entries.sort_by(|a, b| {
                    let a_type = if a.is_directory { "0" } else { "1" };
                    let b_type = if b.is_directory { "0" } else { "1" };
                    a_type.cmp(b_type)
                });
            }
        }
    }

    /// Navigate to a directory
    pub fn navigate_to(&mut self, path: &str) -> SdkResult<()> {
        let resolved = path::expand_home(path);
        self.load_directory(&resolved)
    }

    /// Navigate to parent directory
    pub fn navigate_up(&mut self) -> SdkResult<()> {
        let parent = path::dirname(&self.current_path);
        if parent != self.current_path {
            self.navigate_to(&parent)?;
        }
        Ok(())
    }

    /// Navigate to home directory
    pub fn navigate_home(&mut self) -> SdkResult<()> {
        let home = FileSystem::home_dir().unwrap_or_else(|| "/home/user".to_string());
        self.navigate_to(&home)
    }

    /// Go back to previous directory
    pub fn go_back(&mut self) -> SdkResult<()> {
        // TODO: Implement history
        Ok(())
    }

    /// Go forward to next directory
    pub fn go_forward(&mut self) -> SdkResult<()> {
        // TODO: Implement history
        Ok(())
    }

    /// Refresh the current directory
    pub fn refresh(&mut self) -> SdkResult<()> {
        self.load_directory(&self.current_path)
    }

    /// Open the selected file or directory
    pub fn open_selected(&mut self) -> SdkResult<()> {
        if self.selected_index < self.entries.len() {
            let entry = &self.entries[self.selected_index];
            if entry.is_directory {
                self.navigate_to(&entry.path)?;
            } else {
                // TODO: Open file with appropriate application
                log::info!("Opening file: {}", entry.name);
                let _ = notify(
                    "file-manager",
                    "Opening File",
                    &format!("Opening: {}", entry.name),
                );
            }
        }
        Ok(())
    }

    /// Delete the selected file or directory
    pub fn delete_selected(&mut self) -> SdkResult<()> {
        if self.selected_index < self.entries.len() {
            let entry = &self.entries[self.selected_index];
            if entry.name == "." || entry.name == ".." {
                return Ok(());
            }

            // TODO: Show confirmation dialog
            log::info!("Deleting: {}", entry.name);

            if entry.is_directory {
                FileSystem::remove_directory_all(&entry.path)
                    .map_err(|_| syro_sdk::SdkError::InvalidState)?;
            } else {
                FileSystem::delete(&entry.path)
                    .map_err(|_| syro_sdk::SdkError::InvalidState)?;
            }

            self.refresh()?;
        }
        Ok(())
    }

    /// Create a new directory
    pub fn create_directory(&mut self, name: &str) -> SdkResult<()> {
        let new_path = path::join(&self.current_path, name);
        FileSystem::create_directory(&new_path)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        self.refresh()?;
        Ok(())
    }

    /// Rename the selected file or directory
    pub fn rename_selected(&mut self, new_name: &str) -> SdkResult<()> {
        if self.selected_index < self.entries.len() {
            let entry = &self.entries[self.selected_index];
            if entry.name == "." || entry.name == ".." {
                return Ok(());
            }

            let parent = path::dirname(&entry.path);
            let new_path = path::join(&parent, new_name);

            FileSystem::move_file(&entry.path, &new_path)
                .map_err(|_| syro_sdk::SdkError::InvalidState)?;

            self.refresh()?;
        }
        Ok(())
    }

    /// Copy the selected file or directory
    pub fn copy_selected(&mut self, destination: &str) -> SdkResult<()> {
        if self.selected_index < self.entries.len() {
            let entry = &self.entries[self.selected_index];
            let dest_path = path::join(destination, &entry.name);

            FileSystem::copy(&entry.path, &dest_path)
                .map_err(|_| syro_sdk::SdkError::InvalidState)?;

            self.refresh()?;
        }
        Ok(())
    }

    /// Move the selected file or directory
    pub fn move_selected(&mut self, destination: &str) -> SdkResult<()> {
        if self.selected_index < self.entries.len() {
            let entry = &self.entries[self.selected_index];
            let dest_path = path::join(destination, &entry.name);

            FileSystem::move_file(&entry.path, &dest_path)
                .map_err(|_| syro_sdk::SdkError::InvalidState)?;

            self.refresh()?;
        }
        Ok(())
    }

    /// Update the file list UI
    fn update_file_list(&mut self) -> SdkResult<()> {
        if let Some(ref mut list) = self.file_list {
            let items: Vec<ListBoxItem> = self.entries
                .iter()
                .enumerate()
                .map(|(i, entry)| {
                    let icon = if entry.is_directory { "📁" } else { "📄" };
                    let name = if i == self.selected_index {
                        format!("▶ {} {}", icon, entry.name)
                    } else {
                        format!("  {} {}", icon, entry.name)
                    };
                    ListBoxItem::new(i, &name)
                })
                .collect();

            list.set_items(items);
        }
        Ok(())
    }

    /// Update the status bar
    fn update_status_bar(&mut self) -> SdkResult<()> {
        if let Some(ref mut status) = self.status_bar {
            let count = self.entries.len();
            let path = &self.current_path;
            status.set_text(&format!("{} items | {}", count, path));
        }
        Ok(())
    }

    /// Update the path bar
    fn update_path_bar(&mut self) -> SdkResult<()> {
        if let Some(ref mut bar) = self.path_bar {
            bar.set_text(&self.current_path);
        }
        Ok(())
    }

    /// Select the next item
    pub fn select_next(&mut self) {
        if !self.entries.is_empty() && self.selected_index < self.entries.len() - 1 {
            self.selected_index += 1;
            let _ = self.update_file_list();
        }
    }

    /// Select the previous item
    pub fn select_previous(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            let _ = self.update_file_list();
        }
    }

    /// Get the selected entry
    pub fn selected_entry(&self) -> Option<&DirectoryEntry> {
        self.entries.get(self.selected_index)
    }
}

impl Application for FileManagerApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running File Manager");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(800, 600)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Load initial directory
        self.load_directory(&self.current_path)?;

        // Main loop - just render once for now
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("File Manager running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down File Manager");
        Ok(())
    }
}

impl FileManagerApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating File Manager UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. TOOLBAR
        // ============================================================
        let mut toolbar = ToolBar::new()
            .height(36)
            .background(Color::opaque(230, 230, 230))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Back button
        let back_button = ToolBarButton::new("←", "Back")
            .on_click(|| {
                let _ = self.go_back();
            });
        toolbar.add_button(back_button);

        // Forward button
        let forward_button = ToolBarButton::new("→", "Forward")
            .on_click(|| {
                let _ = self.go_forward();
            });
        toolbar.add_button(forward_button);

        // Up button
        let up_button = ToolBarButton::new("↑", "Up")
            .on_click(|| {
                let _ = self.navigate_up();
            });
        toolbar.add_button(up_button);

        // Home button
        let home_button = ToolBarButton::new("🏠", "Home")
            .on_click(|| {
                let _ = self.navigate_home();
            });
        toolbar.add_button(home_button);

        // Refresh button
        let refresh_button = ToolBarButton::new("⟳", "Refresh")
            .on_click(|| {
                let _ = self.refresh();
            });
        toolbar.add_button(refresh_button);

        // Separator
        toolbar.add_separator();

        // New Folder button
        let new_folder_button = ToolBarButton::new("📁+", "New Folder")
            .on_click(|| {
                // TODO: Show new folder dialog
                log::debug!("New Folder clicked");
            });
        toolbar.add_button(new_folder_button);

        // Delete button
        let delete_button = ToolBarButton::new("🗑", "Delete")
            .on_click(|| {
                let _ = self.delete_selected();
            });
        toolbar.add_button(delete_button);

        // Separator
        toolbar.add_separator();

        // View toggle (List/Grid/Details)
        let view_button = ToolBarButton::new("☰", "View")
            .on_click(|| {
                // Toggle view mode
                self.state.view_mode = match self.state.view_mode {
                    ViewMode::List => ViewMode::Grid,
                    ViewMode::Grid => ViewMode::Details,
                    ViewMode::Details => ViewMode::List,
                };
                let _ = self.update_file_list();
                log::debug!("View mode: {:?}", self.state.view_mode);
            });
        toolbar.add_button(view_button);

        // Store toolbar
        self.toolbar = Some(toolbar);

        // ============================================================
        // 2. PATH BAR
        // ============================================================
        let mut path_bar = TextBox::new(100)
            .placeholder("Enter path...")
            .height(32)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Store the path bar reference
        self.path_bar = Some(path_bar);

        // ============================================================
        // 3. FILE LIST
        // ============================================================
        let mut file_list = ListBox::new(101)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // Set up list box events
        file_list.on_selection_changed(|index| {
            self.selected_index = index;
            let _ = self.update_status_bar();
        });

        file_list.on_double_click(|_| {
            let _ = self.open_selected();
        });

        // Store the file list reference
        self.file_list = Some(file_list);

        // ============================================================
        // 4. STATUS BAR
        // ============================================================
        let mut status_bar = StatusBar::new()
            .height(24)
            .background(Color::opaque(230, 230, 230))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ))
            .text_color(Color::opaque(80, 80, 80))
            .font_size(11);

        // Store the status bar reference
        self.status_bar = Some(status_bar);

        // ============================================================
        // 5. LAYOUT
        // ============================================================
        // Calculate sizes
        let toolbar_height = 36;
        let path_bar_height = 36;
        let status_bar_height = 24;
        let gap = 4;

        let available_height = content_rect.height;
        let list_height = available_height
            - toolbar_height
            - path_bar_height
            - status_bar_height
            - (gap * 4);

        // Position toolbar
        if let Some(ref mut toolbar) = self.toolbar {
            toolbar.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            toolbar.set_size(Size::new(
                content_rect.width,
                toolbar_height,
            ));
        }

        // Position path bar
        if let Some(ref mut bar) = self.path_bar {
            bar.set_position(Point::new(
                content_rect.x,
                content_rect.y + toolbar_height + gap,
            ));
            bar.set_size(Size::new(
                content_rect.width,
                path_bar_height,
            ));
        }

        // Position file list
        if let Some(ref mut list) = self.file_list {
            list.set_position(Point::new(
                content_rect.x,
                content_rect.y + toolbar_height + gap + path_bar_height + gap,
            ));
            list.set_size(Size::new(
                content_rect.width,
                list_height,
            ));
        }

        // Position status bar
        if let Some(ref mut status) = self.status_bar {
            status.set_position(Point::new(
                content_rect.x,
                content_rect.y + available_height - status_bar_height,
            ));
            status.set_size(Size::new(
                content_rect.width,
                status_bar_height,
            ));
        }

        log::debug!("UI created successfully");
        Ok(())
    }
}

// ============================================================
// ToolBar Widget
// ============================================================

/// Toolbar widget
pub struct ToolBar {
    buttons: Vec<ToolBarButton>,
    height: u32,
    background: Color,
    border: Option<Border>,
    position: Point,
    size: Size,
}

impl ToolBar {
    /// Create a new toolbar
    pub fn new() -> Self {
        Self {
            buttons: Vec::new(),
            height: 36,
            background: Color::opaque(230, 230, 230),
            border: None,
            position: Point::new(0, 0),
            size: Size::new(0, 36),
        }
    }

    /// Set the height
    pub fn height(mut self, height: u32) -> Self {
        self.height = height;
        self
    }

    /// Set the background color
    pub fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Set the border
    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    /// Add a button
    pub fn add_button(&mut self, button: ToolBarButton) {
        self.buttons.push(button);
    }

    /// Add a separator
    pub fn add_separator(&mut self) {
        // Add a visual separator
    }

    /// Set the position
    pub fn set_position(&mut self, position: Point) {
        self.position = position;
    }

    /// Set the size
    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    /// Render the toolbar
    pub fn render(&self) -> SdkResult<()> {
        // Render toolbar
        Ok(())
    }
}

/// Toolbar button
pub struct ToolBarButton {
    label: String,
    tooltip: String,
    on_click: Option<Box<dyn Fn()>>,
}

impl ToolBarButton {
    /// Create a new toolbar button
    pub fn new(label: &str, tooltip: &str) -> Self {
        Self {
            label: label.to_string(),
            tooltip: tooltip.to_string(),
            on_click: None,
        }
    }

    /// Set the click callback
    pub fn on_click<F>(mut self, callback: F) -> Self
    where
        F: Fn() + 'static,
    {
        self.on_click = Some(Box::new(callback));
        self
    }
}

// ============================================================
// Status Bar Widget
// ============================================================

/// Status bar widget
pub struct StatusBar {
    text: String,
    height: u32,
    background: Color,
    text_color: Color,
    font_size: u32,
    border: Option<Border>,
    position: Point,
    size: Size,
}

impl StatusBar {
    /// Create a new status bar
    pub fn new() -> Self {
        Self {
            text: String::new(),
            height: 24,
            background: Color::opaque(230, 230, 230),
            text_color: Color::opaque(80, 80, 80),
            font_size: 11,
            border: None,
            position: Point::new(0, 0),
            size: Size::new(0, 24),
        }
    }

    /// Set the height
    pub fn height(mut self, height: u32) -> Self {
        self.height = height;
        self
    }

    /// Set the background color
    pub fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Set the text color
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = color;
        self
    }

    /// Set the font size
    pub fn font_size(mut self, size: u32) -> Self {
        self.font_size = size;
        self
    }

    /// Set the border
    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    /// Set the text
    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
    }

    /// Set the position
    pub fn set_position(&mut self, position: Point) {
        self.position = position;
    }

    /// Set the size
    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    /// Render the status bar
    pub fn render(&mut self) -> SdkResult<()> {
        // Render status bar
        Ok(())
    }
}

// ============================================================
// ListBox Widget
// ============================================================

/// List box item
#[derive(Debug, Clone)]
pub struct ListBoxItem {
    /// Item ID
    pub id: usize,
    /// Item text
    pub text: String,
    /// Item icon
    pub icon: Option<String>,
    /// Selected flag
    pub selected: bool,
}

impl ListBoxItem {
    /// Create a new list box item
    pub fn new(id: usize, text: &str) -> Self {
        Self {
            id,
            text: text.to_string(),
            icon: None,
            selected: false,
        }
    }

    /// Set the icon
    pub fn with_icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_string());
        self
    }

    /// Set selected flag
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// List box widget
pub struct ListBox {
    id: usize,
    items: Vec<ListBoxItem>,
    selected_index: usize,
    background: Color,
    border: Option<Border>,
    position: Point,
    size: Size,
    on_selection_changed: Option<Box<dyn Fn(usize)>>,
    on_double_click: Option<Box<dyn Fn(usize)>>,
}

impl ListBox {
    /// Create a new list box
    pub fn new(id: usize) -> Self {
        Self {
            id,
            items: Vec::new(),
            selected_index: 0,
            background: Color::opaque(255, 255, 255),
            border: None,
            position: Point::new(0, 0),
            size: Size::new(0, 0),
            on_selection_changed: None,
            on_double_click: None,
        }
    }

    /// Set the background color
    pub fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Set the border
    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    /// Set the items
    pub fn set_items(&mut self, items: Vec<ListBoxItem>) {
        self.items = items;
        if self.selected_index >= self.items.len() {
            self.selected_index = 0;
        }
    }

    /// Set the position
    pub fn set_position(&mut self, position: Point) {
        self.position = position;
    }

    /// Set the size
    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    /// Set the selection changed callback
    pub fn on_selection_changed<F>(mut self, callback: F) -> Self
    where
        F: Fn(usize) + 'static,
    {
        self.on_selection_changed = Some(Box::new(callback));
        self
    }

    /// Set the double click callback
    pub fn on_double_click<F>(mut self, callback: F) -> Self
    where
        F: Fn(usize) + 'static,
    {
        self.on_double_click = Some(Box::new(callback));
        self
    }

    /// Select an index
    pub fn select_index(&mut self, index: usize) {
        if index < self.items.len() {
            self.selected_index = index;
            if let Some(callback) = &self.on_selection_changed {
                callback(index);
            }
        }
    }

    /// Render the list box
    pub fn render(&self) -> SdkResult<()> {
        // Render list box
        Ok(())
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS File Manager v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = FileManagerApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("File Manager exited successfully");
            0
        }
        Err(e) => {
            log::error!("File Manager error: {:?}", e);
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