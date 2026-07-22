//! Syro OS Terminal Emulator
//!
//! A terminal emulator for Syro OS that integrates with Ion shell.

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use alloc::boxed::Box;

use syro_sdk::{Application, ApplicationBuilder, SdkResult, Point, Size, Color};
use syro_gui::{
    WindowBuilder, WindowHandler, WindowEvent,
    Widget, Layout,
    Border, BorderStyle, Padding,
};
use vt100::Parser;
use syro_shell_adapter::{tty, process};

/// Terminal application
pub struct TerminalApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Terminal display
    terminal_display: Option<TerminalDisplay>,
    /// Status bar
    status_bar: Option<StatusBar>,
    /// PTY master file descriptor
    pty_master: Option<i32>,
    /// PTY slave file descriptor
    pty_slave: Option<i32>,
    /// Shell process ID
    shell_pid: Option<u32>,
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
    /// Shell command
    pub shell: String,
    /// Font size
    pub font_size: u32,
    /// Foreground color
    pub foreground: Color,
    /// Background color
    pub background: Color,
    /// Cursor color
    pub cursor_color: Color,
    /// Columns
    pub columns: u32,
    /// Rows
    pub rows: u32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Terminal".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            shell: "/bin/ion".to_string(),
            font_size: 14,
            foreground: Color::opaque(220, 220, 220),
            background: Color::opaque(20, 20, 20),
            cursor_color: Color::opaque(100, 200, 100),
            columns: 80,
            rows: 24,
        }
    }
}

impl TerminalApp {
    /// Create a new terminal application
    pub fn new() -> Self {
        Self {
            window: None,
            terminal_display: None,
            status_bar: None,
            pty_master: None,
            pty_slave: None,
            shell_pid: None,
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Terminal");

        // Load settings
        if let Ok(font_size) = syro_settings::APP_SETTINGS.get("terminal.font_size") {
            if let Some(f) = font_size.as_uint() {
                self.state.font_size = f as u32;
            }
        }

        if let Ok(shell) = syro_settings::APP_SETTINGS.get("terminal.shell") {
            if let Some(s) = shell.as_string() {
                self.state.shell = s.to_string();
            }
        }

        Ok(())
    }

    /// Create a pseudo-terminal
    pub fn create_pty(&mut self) -> SdkResult<()> {
        // Open PTY
        let pty = tty::tty().open_pty()
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        self.pty_master = Some(pty.master());
        self.pty_slave = Some(pty.slave());

        log::debug!("Created PTY: master={}, slave={}", pty.master(), pty.slave());
        Ok(())
    }

    /// Spawn the shell
    pub fn spawn_shell(&mut self) -> SdkResult<()> {
        // TODO: Actually spawn the shell process
        // This would use fork/exec to start the shell with the PTY

        let shell = &self.state.shell;
        log::debug!("Spawning shell: {}", shell);

        // Simulate spawning
        self.shell_pid = Some(1);

        Ok(())
    }

    /// Write to the PTY
    pub fn write_to_pty(&self, data: &[u8]) -> SdkResult<()> {
        if let Some(master) = self.pty_master {
            // TODO: Write to PTY master
            log::debug!("Writing {} bytes to PTY", data.len());
        }
        Ok(())
    }

    /// Read from the PTY
    pub fn read_from_pty(&self) -> SdkResult<Vec<u8>> {
        if let Some(_master) = self.pty_master {
            // TODO: Read from PTY master
            log::debug!("Reading from PTY");
        }
        Ok(Vec::new())
    }

    /// Handle key input
    pub fn on_key_input(&self, keycode: u32, pressed: bool) {
        if pressed {
            // TODO: Convert key to PTY input
            log::debug!("Key: {}", keycode);
        }
    }

    /// Handle character input
    pub fn on_char_input(&self, character: char) {
        // TODO: Send character to PTY
        log::debug!("Character: {}", character);
    }

    /// Update the status bar
    pub fn update_status_bar(&mut self) -> SdkResult<()> {
        if let Some(ref mut status) = self.status_bar {
            let shell_name = self.state.shell.split('/').last().unwrap_or("shell");
            let pid = self.shell_pid.map(|p| format!("PID: {}", p)).unwrap_or_else(|| "No PID".to_string());
            status.set_text(&format!("{}  |  {}  |  {}x{}", shell_name, pid, self.state.columns, self.state.rows));
        }
        Ok(())
    }

    /// Copy selected text
    pub fn copy(&self) {
        // TODO: Implement copy
        log::debug!("Copy");
    }

    /// Paste text
    pub fn paste(&mut self) {
        // TODO: Implement paste
        log::debug!("Paste");
    }

    /// Clear the terminal
    pub fn clear(&mut self) {
        // TODO: Clear the terminal display
        log::debug!("Clear");
    }

    /// Reset the terminal
    pub fn reset(&mut self) {
        // TODO: Reset the terminal
        log::debug!("Reset");
    }
}

impl Application for TerminalApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Terminal");

        // Create PTY
        self.create_pty()?;

        // Spawn shell
        self.spawn_shell()?;

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(640, 480)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Main loop - just render once for now
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Terminal running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        log::info!("Shutting down Terminal");
        Ok(())
    }
}

impl TerminalApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Terminal UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. TERMINAL DISPLAY AREA
        // ============================================================
        // Create the terminal display widget using vt100 emulation
        let mut terminal_display = TerminalDisplay::new()
            .columns(self.state.columns)
            .rows(self.state.rows)
            .font_size(self.state.font_size)
            .foreground_color(self.state.foreground)
            .background_color(self.state.background)
            .cursor_color(self.state.cursor_color)
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(40, 40, 40),
            ))
            .padding(Padding::all(4));

        // Set up terminal display callbacks
        terminal_display.on_key_input(|keycode, pressed| {
            self.on_key_input(keycode, pressed);
        });

        terminal_display.on_char_input(|character| {
            self.on_char_input(character);
        });

        terminal_display.on_resize(|cols, rows| {
            self.state.columns = cols;
            self.state.rows = rows;
            let _ = self.update_status_bar();
            log::debug!("Terminal resized: {}x{}", cols, rows);
        });

        // Store the terminal display reference
        self.terminal_display = Some(terminal_display);

        // ============================================================
        // 2. STATUS BAR
        // ============================================================
        let mut status_bar = StatusBar::new()
            .height(24)
            .background(Color::opaque(30, 30, 30))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(40, 40, 40),
            ))
            .text_color(Color::opaque(150, 150, 150))
            .font_size(11);

        // Store the status bar reference
        self.status_bar = Some(status_bar);

        // ============================================================
        // 3. LAYOUT
        // ============================================================
        let status_bar_height = 24;
        let padding = 4;

        let available_height = content_rect.height;
        let terminal_height = available_height - status_bar_height - (padding * 2);

        // Position terminal display
        if let Some(ref mut display) = self.terminal_display {
            display.set_position(Point::new(
                content_rect.x + padding as i32,
                content_rect.y + padding as i32,
            ));
            display.set_size(Size::new(
                content_rect.width - (padding * 2),
                terminal_height,
            ));
        }

        // Position status bar
        if let Some(ref mut status) = self.status_bar {
            status.set_position(Point::new(
                content_rect.x,
                content_rect.y + padding + terminal_height,
            ));
            status.set_size(Size::new(
                content_rect.width,
                status_bar_height,
            ));
        }

        // ============================================================
        // 4. UPDATE INITIAL UI STATE
        // ============================================================
        // Update the status bar
        self.update_status_bar()?;

        // Write initial shell prompt
        if let Some(ref mut display) = self.terminal_display {
            display.write_string("Syro OS Terminal v");
            display.write_string(env!("CARGO_PKG_VERSION"));
            display.write_string("\r\n");
            display.write_string("Type 'help' for available commands\r\n");
            display.write_string("\r\n");
            display.write_string("$ ");
        }

        log::debug!("UI created successfully");
        Ok(())
    }
}

// ============================================================
// Terminal Display Widget
// ============================================================

/// Terminal display widget using vt100 emulation
pub struct TerminalDisplay {
    /// VT100 parser
    parser: Parser,
    /// Width in columns
    columns: u32,
    /// Height in rows
    rows: u32,
    /// Font size
    font_size: u32,
    /// Foreground color
    foreground_color: Color,
    /// Background color
    background_color: Color,
    /// Cursor color
    cursor_color: Color,
    /// Border
    border: Option<Border>,
    /// Padding
    padding: Padding,
    /// Position
    position: Point,
    /// Size
    size: Size,
    /// Screen buffer (character grid)
    screen: Vec<Vec<TerminalChar>>,
    /// Dirty flag (needs redraw)
    dirty: bool,
    /// Key input callback
    on_key_input: Option<Box<dyn Fn(u32, bool)>>,
    /// Character input callback
    on_char_input: Option<Box<dyn Fn(char)>>,
    /// Resize callback
    on_resize: Option<Box<dyn Fn(u32, u32)>>,
}

/// Terminal character with attributes
#[derive(Debug, Clone)]
pub struct TerminalChar {
    /// Character
    pub ch: char,
    /// Foreground color
    pub fg: Color,
    /// Background color
    pub bg: Color,
    /// Bold flag
    pub bold: bool,
    /// Italic flag
    pub italic: bool,
    /// Underline flag
    pub underline: bool,
    /// Inverse flag
    pub inverse: bool,
}

impl TerminalChar {
    /// Create a new terminal character
    pub fn new(ch: char) -> Self {
        Self {
            ch,
            fg: Color::opaque(220, 220, 220),
            bg: Color::opaque(20, 20, 20),
            bold: false,
            italic: false,
            underline: false,
            inverse: false,
        }
    }

    /// Create a space character
    pub fn space() -> Self {
        Self::new(' ')
    }
}

impl TerminalDisplay {
    /// Create a new terminal display
    pub fn new() -> Self {
        let cols = 80;
        let rows = 24;

        // Initialize VT100 parser
        let parser = Parser::new(rows, cols, 0);

        // Initialize screen buffer
        let screen = vec![vec![TerminalChar::space(); cols as usize]; rows as usize];

        Self {
            parser,
            columns: cols,
            rows: rows,
            font_size: 14,
            foreground_color: Color::opaque(220, 220, 220),
            background_color: Color::opaque(20, 20, 20),
            cursor_color: Color::opaque(100, 200, 100),
            border: None,
            padding: Padding::all(4),
            position: Point::new(0, 0),
            size: Size::new(0, 0),
            screen,
            dirty: true,
            on_key_input: None,
            on_char_input: None,
            on_resize: None,
        }
    }

    /// Set the number of columns
    pub fn columns(mut self, columns: u32) -> Self {
        self.columns = columns;
        self
    }

    /// Set the number of rows
    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows;
        self
    }

    /// Set the font size
    pub fn font_size(mut self, size: u32) -> Self {
        self.font_size = size;
        self
    }

    /// Set the foreground color
    pub fn foreground_color(mut self, color: Color) -> Self {
        self.foreground_color = color;
        self
    }

    /// Set the background color
    pub fn background_color(mut self, color: Color) -> Self {
        self.background_color = color;
        self
    }

    /// Set the cursor color
    pub fn cursor_color(mut self, color: Color) -> Self {
        self.cursor_color = color;
        self
    }

    /// Set the border
    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    /// Set the padding
    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    /// Set the position
    pub fn set_position(&mut self, position: Point) {
        self.position = position;
    }

    /// Set the size
    pub fn set_size(&mut self, size: Size) {
        self.size = size;
        // Update parser with new size
        // TODO: Handle resize
    }

    /// Write a string to the terminal
    pub fn write_string(&mut self, s: &str) {
        // Process the string through VT100 parser
        for ch in s.chars() {
            // For now, just append to screen
            // In a real implementation, we'd use the parser
            self.write_char(ch);
        }
        self.dirty = true;
    }

    /// Write a character to the terminal
    fn write_char(&mut self, ch: char) {
        // Simplified display - just add to screen
        // In a real implementation, this would handle all VT100 escape sequences

        // Get current cursor position
        let (row, col) = self.get_cursor_position();

        if ch == '\r' {
            // Carriage return - move to start of line
            // Implementation would handle this
            return;
        }

        if ch == '\n' {
            // Newline - move to next line
            // Implementation would handle this
            return;
        }

        if ch == '\x08' {
            // Backspace
            // Implementation would handle this
            return;
        }

        // Place character at current position
        if row < self.rows && col < self.columns {
            self.screen[row as usize][col as usize] = TerminalChar::new(ch);
        }
    }

    /// Get the current cursor position
    fn get_cursor_position(&self) -> (u32, u32) {
        // In a real implementation, this would come from the parser
        (0, 0)
    }

    /// Set key input callback
    pub fn on_key_input<F>(mut self, callback: F) -> Self
    where
        F: Fn(u32, bool) + 'static,
    {
        self.on_key_input = Some(Box::new(callback));
        self
    }

    /// Set character input callback
    pub fn on_char_input<F>(mut self, callback: F) -> Self
    where
        F: Fn(char) + 'static,
    {
        self.on_char_input = Some(Box::new(callback));
        self
    }

    /// Set resize callback
    pub fn on_resize<F>(mut self, callback: F) -> Self
    where
        F: Fn(u32, u32) + 'static,
    {
        self.on_resize = Some(Box::new(callback));
        self
    }

    /// Handle a key event
    pub fn handle_key(&self, keycode: u32, pressed: bool) {
        if let Some(callback) = &self.on_key_input {
            callback(keycode, pressed);
        }
    }

    /// Handle a character event
    pub fn handle_char(&self, character: char) {
        if let Some(callback) = &self.on_char_input {
            callback(character);
        }
    }

    /// Check if the display is dirty
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Mark as clean
    pub fn set_clean(&mut self) {
        self.dirty = false;
    }

    /// Render the terminal display
    pub fn render(&mut self) -> SdkResult<()> {
        // Render the terminal display
        // This would draw the character grid, cursor, etc.

        // For now, just clear the dirty flag
        self.dirty = false;

        Ok(())
    }
}

impl Default for TerminalDisplay {
    fn default() -> Self {
        Self::new()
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
        // Render the status bar
        // In a real implementation, this would draw the text on the screen
        log::debug!("Status bar: {}", self.text);
        Ok(())
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================
// Main Entry Point
// ============================================================

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Terminal v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = TerminalApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Terminal exited successfully");
            0
        }
        Err(e) => {
            log::error!("Terminal error: {:?}", e);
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