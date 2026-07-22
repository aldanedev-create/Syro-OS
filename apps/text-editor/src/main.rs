//! Syro OS Text Editor
//!
//! A simple text editor for Syro OS.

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
use syro_fs::{FileSystem, path};
use syro_notify::{notify, NotificationPriority};
use syro_settings::APP_SETTINGS;

/// Text editor application
pub struct TextEditorApp {
    /// Current file path
    file_path: Option<String>,
    /// File content
    content: String,
    /// Modified flag
    modified: bool,
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Text area
    text_area: Option<TextBox>,
    /// Status bar
    status_bar: Option<StatusBar>,
    /// Menu bar
    menu_bar: Option<MenuBar>,
    /// Application state
    state: AppState,
    /// Undo/Redo history
    history: Vec<String>,
    /// Current history position
    history_position: usize,
    /// Max history size
    max_history: usize,
}

/// Application state
#[derive(Debug, Clone)]
pub struct AppState {
    /// Application name
    pub name: String,
    /// Application version
    pub version: String,
    /// Font size
    pub font_size: u32,
    /// Word wrap
    pub word_wrap: bool,
    /// Show line numbers
    pub show_line_numbers: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Text Editor".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            font_size: 14,
            word_wrap: true,
            show_line_numbers: false,
        }
    }
}

impl TextEditorApp {
    /// Create a new text editor application
    pub fn new() -> Self {
        Self {
            file_path: None,
            content: String::new(),
            modified: false,
            window: None,
            text_area: None,
            status_bar: None,
            menu_bar: None,
            state: AppState::default(),
            history: Vec::new(),
            history_position: 0,
            max_history: 100,
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Text Editor");

        // Load settings
        if let Ok(font_size) = APP_SETTINGS.get("editor.font_size") {
            if let Some(f) = font_size.as_uint() {
                self.state.font_size = f as u32;
            }
        }

        if let Ok(wrap) = APP_SETTINGS.get("editor.word_wrap") {
            if let Some(w) = wrap.as_bool() {
                self.state.word_wrap = w;
            }
        }

        Ok(())
    }

    /// Save history state
    fn save_history(&mut self) {
        // Don't save if unchanged
        if let Some(last) = self.history.last() {
            if last == &self.content {
                return;
            }
        }

        // Truncate history if we're not at the end
        if self.history_position < self.history.len() {
            self.history.truncate(self.history_position + 1);
        }

        // Add current state
        self.history.push(self.content.clone());
        self.history_position = self.history.len() - 1;

        // Limit history size
        if self.history.len() > self.max_history {
            self.history.remove(0);
            self.history_position -= 1;
        }
    }

    /// Create a new file
    pub fn new_file(&mut self) -> SdkResult<()> {
        if self.modified {
            // TODO: Show save prompt
            log::debug!("Unsaved changes, prompting to save");
        }

        self.file_path = None;
        self.content.clear();
        self.modified = false;
        self.history.clear();
        self.history_position = 0;
        self.update_text_area()?;
        self.update_status_bar()?;
        self.update_title()?;

        Ok(())
    }

    /// Open a file
    pub fn open_file(&mut self, path: &str) -> SdkResult<()> {
        if self.modified {
            // TODO: Show save prompt
            log::debug!("Unsaved changes, prompting to save");
        }

        let resolved = path::expand_home(path);
        let content = FileSystem::read_to_string(&resolved)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        self.file_path = Some(resolved);
        self.content = content;
        self.modified = false;
        self.history.clear();
        self.history.push(self.content.clone());
        self.history_position = 0;
        self.update_text_area()?;
        self.update_status_bar()?;
        self.update_title()?;

        log::info!("Opened file: {}", path);
        Ok(())
    }

    /// Save the current file
    pub fn save_file(&mut self) -> SdkResult<()> {
        if let Some(path) = &self.file_path {
            FileSystem::write_string(path, &self.content)
                .map_err(|_| syro_sdk::SdkError::InvalidState)?;

            self.modified = false;
            self.update_status_bar()?;
            self.update_title()?;

            let _ = notify(
                "text-editor",
                "File Saved",
                &format!("Saved: {}", path),
            );

            log::info!("Saved file: {}", path);
        } else {
            // Save as
            self.save_as()?;
        }

        Ok(())
    }

    /// Save as (prompt for file name)
    pub fn save_as(&mut self) -> SdkResult<()> {
        // TODO: Show save dialog
        // For now, use a default path
        let path = "/home/user/untitled.txt".to_string();

        FileSystem::write_string(&path, &self.content)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        self.file_path = Some(path);
        self.modified = false;
        self.update_status_bar()?;
        self.update_title()?;

        log::info!("Saved file as: {:?}", self.file_path);
        Ok(())
    }

    /// Update the text area content
    fn update_text_area(&mut self) -> SdkResult<()> {
        if let Some(ref mut area) = self.text_area {
            area.set_text(&self.content);
        }
        Ok(())
    }

    /// Update the status bar
    fn update_status_bar(&mut self) -> SdkResult<()> {
        if let Some(ref mut status) = self.status_bar {
            let path = self.file_path.as_deref().unwrap_or("Untitled");
            let modified = if self.modified { " [modified]" } else { "" };
            let lines = self.content.lines().count();
            let chars = self.content.len();
            status.set_text(&format!("{} {}  |  {} lines  |  {} characters", path, modified, lines, chars));
        }
        Ok(())
    }

    /// Update the window title
    fn update_title(&mut self) -> SdkResult<()> {
        if let Some(ref mut window) = self.window {
            let name = self.file_path.as_deref().unwrap_or("Untitled");
            let modified = if self.modified { " *" } else { "" };
            window.set_title(&format!("{}{} - {}", name, modified, self.state.name));
        }
        Ok(())
    }

    /// Handle text change
    pub fn on_text_changed(&mut self, new_text: &str) {
        self.save_history();
        self.content = new_text.to_string();
        self.modified = true;
        let _ = self.update_status_bar();
        let _ = self.update_title();
    }

    /// Cut selected text
    pub fn cut(&mut self) {
        // TODO: Implement cut with clipboard
        log::debug!("Cut");
    }

    /// Copy selected text
    pub fn copy(&mut self) {
        // TODO: Implement copy with clipboard
        log::debug!("Copy");
    }

    /// Paste text
    pub fn paste(&mut self) {
        // TODO: Implement paste from clipboard
        log::debug!("Paste");
    }

    /// Undo
    pub fn undo(&mut self) {
        if self.history_position > 0 {
            self.history_position -= 1;
            self.content = self.history[self.history_position].clone();
            self.modified = true;
            let _ = self.update_text_area();
            let _ = self.update_status_bar();
            let _ = self.update_title();
            log::debug!("Undo");
        }
    }

    /// Redo
    pub fn redo(&mut self) {
        if self.history_position + 1 < self.history.len() {
            self.history_position += 1;
            self.content = self.history[self.history_position].clone();
            self.modified = true;
            let _ = self.update_text_area();
            let _ = self.update_status_bar();
            let _ = self.update_title();
            log::debug!("Redo");
        }
    }

    /// Find text
    pub fn find(&mut self, query: &str) {
        // TODO: Implement find with highlighting
        log::debug!("Find: {}", query);
    }

    /// Replace text
    pub fn replace(&mut self, query: &str, replacement: &str) {
        // TODO: Implement replace
        log::debug!("Replace: {} -> {}", query, replacement);
    }
}

impl Application for TextEditorApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Text Editor");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(800, 600)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Start with a new file
        self.new_file()?;

        // Main loop - just render once for now
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Text Editor running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down Text Editor");
        Ok(())
    }
}

impl TextEditorApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Text Editor UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. MENU BAR
        // ============================================================
        let mut menu_bar = MenuBar::new()
            .height(28)
            .background(Color::opaque(240, 240, 240))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        // ============================================================
        // 1a. FILE MENU
        // ============================================================
        let mut file_menu = Menu::new("File");

        let new_item = MenuItem::new("New", Some("Ctrl+N"))
            .on_click(|| {
                let _ = self.new_file();
            });
        file_menu.add_item(new_item);

        let open_item = MenuItem::new("Open...", Some("Ctrl+O"))
            .on_click(|| {
                // TODO: Show open dialog
                log::debug!("Open clicked");
            });
        file_menu.add_item(open_item);

        file_menu.add_separator();

        let save_item = MenuItem::new("Save", Some("Ctrl+S"))
            .on_click(|| {
                let _ = self.save_file();
            });
        file_menu.add_item(save_item);

        let save_as_item = MenuItem::new("Save As...", Some("Ctrl+Shift+S"))
            .on_click(|| {
                let _ = self.save_as();
            });
        file_menu.add_item(save_as_item);

        file_menu.add_separator();

        let exit_item = MenuItem::new("Exit", Some("Ctrl+Q"))
            .on_click(|| {
                log::info!("Exiting Text Editor");
                // TODO: Exit application
            });
        file_menu.add_item(exit_item);

        menu_bar.add_menu(file_menu);

        // ============================================================
        // 1b. EDIT MENU
        // ============================================================
        let mut edit_menu = Menu::new("Edit");

        let undo_item = MenuItem::new("Undo", Some("Ctrl+Z"))
            .on_click(|| {
                self.undo();
            });
        edit_menu.add_item(undo_item);

        let redo_item = MenuItem::new("Redo", Some("Ctrl+Y"))
            .on_click(|| {
                self.redo();
            });
        edit_menu.add_item(redo_item);

        edit_menu.add_separator();

        let cut_item = MenuItem::new("Cut", Some("Ctrl+X"))
            .on_click(|| {
                self.cut();
            });
        edit_menu.add_item(cut_item);

        let copy_item = MenuItem::new("Copy", Some("Ctrl+C"))
            .on_click(|| {
                self.copy();
            });
        edit_menu.add_item(copy_item);

        let paste_item = MenuItem::new("Paste", Some("Ctrl+V"))
            .on_click(|| {
                self.paste();
            });
        edit_menu.add_item(paste_item);

        edit_menu.add_separator();

        let find_item = MenuItem::new("Find...", Some("Ctrl+F"))
            .on_click(|| {
                // TODO: Show find dialog
                log::debug!("Find clicked");
            });
        edit_menu.add_item(find_item);

        let replace_item = MenuItem::new("Replace...", Some("Ctrl+H"))
            .on_click(|| {
                // TODO: Show replace dialog
                log::debug!("Replace clicked");
            });
        edit_menu.add_item(replace_item);

        menu_bar.add_menu(edit_menu);

        // ============================================================
        // 1c. VIEW MENU
        // ============================================================
        let mut view_menu = Menu::new("View");

        let word_wrap_item = MenuItem::new("Word Wrap", None)
            .checkbox(self.state.word_wrap)
            .on_click(|| {
                self.state.word_wrap = !self.state.word_wrap;
                // TODO: Update text area
                let _ = APP_SETTINGS.set("editor.word_wrap", self.state.word_wrap.into());
                log::debug!("Word wrap: {}", self.state.word_wrap);
            });
        view_menu.add_item(word_wrap_item);

        view_menu.add_separator();

        let zoom_in_item = MenuItem::new("Zoom In", Some("Ctrl++"))
            .on_click(|| {
                self.state.font_size += 1;
                // TODO: Update text area font size
                let _ = APP_SETTINGS.set("editor.font_size", (self.state.font_size as u64).into());
                log::debug!("Font size: {}", self.state.font_size);
            });
        view_menu.add_item(zoom_in_item);

        let zoom_out_item = MenuItem::new("Zoom Out", Some("Ctrl+-"))
            .on_click(|| {
                if self.state.font_size > 8 {
                    self.state.font_size -= 1;
                    let _ = APP_SETTINGS.set("editor.font_size", (self.state.font_size as u64).into());
                    log::debug!("Font size: {}", self.state.font_size);
                }
            });
        view_menu.add_item(zoom_out_item);

        let zoom_reset_item = MenuItem::new("Reset Zoom", Some("Ctrl+0"))
            .on_click(|| {
                self.state.font_size = 14;
                let _ = APP_SETTINGS.set("editor.font_size", (self.state.font_size as u64).into());
                log::debug!("Font size reset: {}", self.state.font_size);
            });
        view_menu.add_item(zoom_reset_item);

        menu_bar.add_menu(view_menu);

        // Store menu bar
        self.menu_bar = Some(menu_bar);

        // ============================================================
        // 2. TEXT AREA
        // ============================================================
        let mut text_area = TextBox::new(100)
            .multiline(true)
            .word_wrap(self.state.word_wrap)
            .font_size(self.state.font_size)
            .font_family("monospace")
            .background(Color::opaque(255, 255, 255))
            .text_color(Color::opaque(0, 0, 0))
            .border(Border::new(
                BorderStyle::None,
                0,
                Color::opaque(200, 200, 200),
            ))
            .padding(Padding::all(8));

        // Set up text change handler
        text_area.on_text_changed(|new_text| {
            self.on_text_changed(new_text);
        });

        // Store the text area reference
        self.text_area = Some(text_area);

        // ============================================================
        // 3. STATUS BAR
        // ============================================================
        let mut status_bar = StatusBar::new()
            .height(24)
            .background(Color::opaque(240, 240, 240))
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
        // 4. LAYOUT
        // ============================================================
        let menu_bar_height = 28;
        let status_bar_height = 24;

        let available_height = content_rect.height;
        let text_area_height = available_height - menu_bar_height - status_bar_height;

        // Position menu bar
        if let Some(ref mut bar) = self.menu_bar {
            bar.set_position(Point::new(
                content_rect.x,
                content_rect.y,
            ));
            bar.set_size(Size::new(
                content_rect.width,
                menu_bar_height,
            ));
        }

        // Position text area
        if let Some(ref mut area) = self.text_area {
            area.set_position(Point::new(
                content_rect.x,
                content_rect.y + menu_bar_height,
            ));
            area.set_size(Size::new(
                content_rect.width,
                text_area_height,
            ));
        }

        // Position status bar
        if let Some(ref mut status) = self.status_bar {
            status.set_position(Point::new(
                content_rect.x,
                content_rect.y + menu_bar_height + text_area_height,
            ));
            status.set_size(Size::new(
                content_rect.width,
                status_bar_height,
            ));
        }

        // ============================================================
        // 5. UPDATE INITIAL UI STATE
        // ============================================================
        // Update the text area with initial content
        if let Some(ref mut area) = self.text_area {
            area.set_text(&self.content);
        }

        // Update the status bar
        self.update_status_bar()?;

        // Update the window title
        self.update_title()?;

        log::debug!("UI created successfully");
        Ok(())
    }
}

// ============================================================
// Menu Bar Widgets
// ============================================================

/// Menu bar
pub struct MenuBar {
    menus: Vec<Menu>,
    height: u32,
    background: Color,
    border: Option<Border>,
    position: Point,
    size: Size,
}

impl MenuBar {
    pub fn new() -> Self {
        Self {
            menus: Vec::new(),
            height: 28,
            background: Color::opaque(240, 240, 240),
            border: None,
            position: Point::new(0, 0),
            size: Size::new(0, 28),
        }
    }

    pub fn height(mut self, height: u32) -> Self {
        self.height = height;
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    pub fn add_menu(&mut self, menu: Menu) {
        self.menus.push(menu);
    }

    pub fn set_position(&mut self, position: Point) {
        self.position = position;
    }

    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    pub fn render(&self) -> SdkResult<()> {
        // Render menu bar
        Ok(())
    }
}

/// Menu
pub struct Menu {
    label: String,
    items: Vec<MenuItem>,
}

impl Menu {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            items: Vec::new(),
        }
    }

    pub fn add_item(&mut self, item: MenuItem) {
        self.items.push(item);
    }

    pub fn add_separator(&mut self) {
        self.items.push(MenuItem::separator());
    }

    pub fn render(&self) -> SdkResult<()> {
        // Render menu
        Ok(())
    }
}

/// Menu item
pub struct MenuItem {
    label: String,
    shortcut: Option<String>,
    on_click: Option<Box<dyn Fn()>>,
    separator: bool,
    checkbox: bool,
    checked: bool,
}

impl MenuItem {
    pub fn new(label: &str, shortcut: Option<&str>) -> Self {
        Self {
            label: label.to_string(),
            shortcut: shortcut.map(|s| s.to_string()),
            on_click: None,
            separator: false,
            checkbox: false,
            checked: false,
        }
    }

    pub fn separator() -> Self {
        Self {
            label: String::new(),
            shortcut: None,
            on_click: None,
            separator: true,
            checkbox: false,
            checked: false,
        }
    }

    pub fn on_click<F>(mut self, callback: F) -> Self
    where
        F: Fn() + 'static,
    {
        self.on_click = Some(Box::new(callback));
        self
    }

    pub fn checkbox(mut self, checked: bool) -> Self {
        self.checkbox = true;
        self.checked = checked;
        self
    }

    pub fn render(&self) -> SdkResult<()> {
        // Render menu item
        Ok(())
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
    pub fn new() -> Self {
        Self {
            text: String::new(),
            height: 24,
            background: Color::opaque(240, 240, 240),
            text_color: Color::opaque(80, 80, 80),
            font_size: 11,
            border: None,
            position: Point::new(0, 0),
            size: Size::new(0, 24),
        }
    }

    pub fn height(mut self, height: u32) -> Self {
        self.height = height;
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = color;
        self
    }

    pub fn font_size(mut self, size: u32) -> Self {
        self.font_size = size;
        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
    }

    pub fn set_position(&mut self, position: Point) {
        self.position = position;
    }

    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    pub fn render(&mut self) -> SdkResult<()> {
        // Render status bar
        Ok(())
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Text Editor v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = TextEditorApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Text Editor exited successfully");
            0
        }
        Err(e) => {
            log::error!("Text Editor error: {:?}", e);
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