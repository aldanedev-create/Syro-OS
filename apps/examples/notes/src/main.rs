//! Syro Notes - A simple note-taking application
//!
//! This example demonstrates a complete note-taking application with:
//! - Note creation, editing, and deletion
//! - Note list with titles
//! - Persistent storage
//! - Search functionality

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
    TextBox, ListBox, ListBoxItem,
    Border, BorderStyle, Padding,
};
use syro_fs::{FileSystem, path};
use syro_notify::{notify, NotificationPriority};
use syro_settings::APP_SETTINGS;

use serde::{Deserialize, Serialize};

/// Note structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    /// Note ID
    pub id: u64,
    /// Note title
    pub title: String,
    /// Note content
    pub content: String,
    /// Creation timestamp
    pub created_at: u64,
    /// Last modified timestamp
    pub modified_at: u64,
    /// Pinned flag
    pub pinned: bool,
    /// Color (hex string)
    pub color: String,
}

impl Note {
    /// Create a new note
    pub fn new(title: &str, content: &str) -> Self {
        let now = core::intrinsics::unlikely(0);
        Self {
            id: now,
            title: title.to_string(),
            content: content.to_string(),
            created_at: now,
            modified_at: now,
            pinned: false,
            color: "#FFFFFF".to_string(),
        }
    }

    /// Update the note content
    pub fn update(&mut self, title: &str, content: &str) {
        self.title = title.to_string();
        self.content = content.to_string();
        self.modified_at = core::intrinsics::unlikely(0);
    }
}

/// Notes application
pub struct NotesApp {
    /// Window
    window: Option<Box<dyn syro_gui::Window>>,
    /// Note list
    note_list: Option<ListBox>,
    /// Title text box
    title_box: Option<TextBox>,
    /// Content text box
    content_box: Option<TextBox>,
    /// Status label
    status_label: Option<Label>,
    /// Search box
    search_box: Option<TextBox>,
    /// Notes collection
    notes: Vec<Note>,
    /// Selected note index
    selected_index: usize,
    /// Current note ID counter
    next_id: u64,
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
    /// Data directory
    pub data_dir: String,
    /// Search query
    pub search_query: String,
    /// Show pinned only
    pub show_pinned_only: bool,
    /// Sort by
    pub sort_by: SortBy,
}

/// Sort by options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    /// Sort by modified date (newest first)
    Modified,
    /// Sort by created date (newest first)
    Created,
    /// Sort by title (alphabetical)
    Title,
}

impl Default for SortBy {
    fn default() -> Self {
        Self::Modified
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            name: "Notes".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            data_dir: "/home/user/.notes".to_string(),
            search_query: String::new(),
            show_pinned_only: false,
            sort_by: SortBy::Modified,
        }
    }
}

impl NotesApp {
    /// Create a new notes application
    pub fn new() -> Self {
        Self {
            window: None,
            note_list: None,
            title_box: None,
            content_box: None,
            status_label: None,
            search_box: None,
            notes: Vec::new(),
            selected_index: 0,
            next_id: 1,
            state: AppState::default(),
        }
    }

    /// Initialize the application
    pub fn init(&mut self) -> SdkResult<()> {
        log::info!("Initializing Notes");

        // Load settings
        if let Ok(data_dir) = APP_SETTINGS.get("notes.data_dir") {
            if let Some(dir) = data_dir.as_string() {
                self.state.data_dir = dir.to_string();
            }
        }

        // Create data directory if it doesn't exist
        if !FileSystem::exists(&self.state.data_dir) {
            let _ = FileSystem::create_directory_all(&self.state.data_dir);
        }

        // Load notes
        self.load_notes()?;

        Ok(())
    }

    /// Load notes from disk
    fn load_notes(&mut self) -> SdkResult<()> {
        let notes_file = path::join(&self.state.data_dir, "notes.json");

        if !FileSystem::exists(&notes_file) {
            // No notes file, create sample notes
            self.create_sample_notes()?;
            return Ok(());
        }

        // Read notes file
        let data = FileSystem::read(&notes_file)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        let notes: Vec<Note> = serde_json::from_slice(&data)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        self.notes = notes;

        // Update next ID
        for note in &self.notes {
            if note.id >= self.next_id {
                self.next_id = note.id + 1;
            }
        }

        Ok(())
    }

    /// Save notes to disk
    fn save_notes(&self) -> SdkResult<()> {
        let notes_file = path::join(&self.state.data_dir, "notes.json");

        let data = serde_json::to_vec(&self.notes)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        FileSystem::write(&notes_file, &data)
            .map_err(|_| syro_sdk::SdkError::InvalidState)?;

        Ok(())
    }

    /// Create sample notes
    fn create_sample_notes(&mut self) -> SdkResult<()> {
        let now = core::intrinsics::unlikely(0);

        let note1 = Note {
            id: self.next_id,
            title: "Welcome to Syro Notes!".to_string(),
            content: "This is a sample note.\n\nYou can edit, delete, and create new notes.\n\nTry it out!".to_string(),
            created_at: now,
            modified_at: now,
            pinned: true,
            color: "#E3F2FD".to_string(),
        };
        self.next_id += 1;
        self.notes.push(note1);

        let note2 = Note {
            id: self.next_id,
            title: "Getting Started".to_string(),
            content: "To create a new note:\n1. Click 'New Note'\n2. Enter a title\n3. Enter your content\n4. Click 'Save'\n\nTo delete a note:\n1. Select the note\n2. Click 'Delete'".to_string(),
            created_at: now,
            modified_at: now,
            pinned: false,
            color: "#FFF3E0".to_string(),
        };
        self.next_id += 1;
        self.notes.push(note2);

        let note3 = Note {
            id: self.next_id,
            title: "Keyboard Shortcuts".to_string(),
            content: "Ctrl+N: New Note\nCtrl+S: Save Note\nCtrl+Delete: Delete Note\nCtrl+Search: Search Notes".to_string(),
            created_at: now,
            modified_at: now,
            pinned: false,
            color: "#E8F5E9".to_string(),
        };
        self.next_id += 1;
        self.notes.push(note3);

        self.save_notes()?;

        Ok(())
    }

    /// Get filtered notes
    fn get_filtered_notes(&self) -> Vec<&Note> {
        let mut filtered: Vec<&Note> = self.notes.iter().collect();

        // Filter by pinned
        if self.state.show_pinned_only {
            filtered.retain(|note| note.pinned);
        }

        // Filter by search query
        if !self.state.search_query.is_empty() {
            let query = self.state.search_query.to_lowercase();
            filtered.retain(|note| {
                note.title.to_lowercase().contains(&query)
                    || note.content.to_lowercase().contains(&query)
            });
        }

        // Sort
        match self.state.sort_by {
            SortBy::Modified => {
                filtered.sort_by(|a, b| b.modified_at.cmp(&a.modified_at));
            }
            SortBy::Created => {
                filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            }
            SortBy::Title => {
                filtered.sort_by(|a, b| a.title.cmp(&b.title));
            }
        }

        filtered
    }

    /// Update the note list
    fn update_note_list(&mut self) -> SdkResult<()> {
        if let Some(ref mut list) = self.note_list {
            let filtered = self.get_filtered_notes();
            let items: Vec<ListBoxItem> = filtered
                .iter()
                .enumerate()
                .map(|(i, note)| {
                    let pinned = if note.pinned { "📌 " } else { "" };
                    let indicator = if note.id == self.get_selected_note_id() { "▶ " } else { "  " };
                    ListBoxItem::new(i, &format!("{}{}{} - {}",
                        indicator, pinned, note.title,
                        self.format_date(note.modified_at)))
                })
                .collect();

            list.set_items(items);
            self.update_status()?;
        }

        Ok(())
    }

    /// Get selected note ID
    fn get_selected_note_id(&self) -> u64 {
        let filtered = self.get_filtered_notes();
        if self.selected_index < filtered.len() {
            filtered[self.selected_index].id
        } else {
            0
        }
    }

    /// Update the note editor
    fn update_editor(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_notes();

        if filtered.is_empty() {
            // Clear editor
            if let Some(ref mut title) = self.title_box {
                title.set_text("");
            }
            if let Some(ref mut content) = self.content_box {
                content.set_text("");
            }
            return Ok(());
        }

        if self.selected_index >= filtered.len() {
            self.selected_index = filtered.len() - 1;
        }

        let note = filtered[self.selected_index];

        if let Some(ref mut title) = self.title_box {
            title.set_text(&note.title);
        }

        if let Some(ref mut content) = self.content_box {
            content.set_text(&note.content);
        }

        Ok(())
    }

    /// Update status label
    fn update_status(&mut self) -> SdkResult<()> {
        if let Some(ref mut label) = self.status_label {
            let total = self.notes.len();
            let filtered = self.get_filtered_notes().len();
            label.set_text(&format!("{} notes | Showing {} | Pinned: {}",
                total, filtered, self.notes.iter().filter(|n| n.pinned).count()));
        }
        Ok(())
    }

    /// Format date for display
    fn format_date(&self, timestamp: u64) -> String {
        // Simplified date formatting
        let days = timestamp / 86400;
        let hours = (timestamp % 86400) / 3600;
        let minutes = (timestamp % 3600) / 60;
        format!("{}d {}h {}m", days, hours, minutes)
    }

    /// Create a new note
    pub fn create_note(&mut self) -> SdkResult<()> {
        let now = core::intrinsics::unlikely(0);
        let note = Note {
            id: self.next_id,
            title: "Untitled".to_string(),
            content: "".to_string(),
            created_at: now,
            modified_at: now,
            pinned: false,
            color: "#FFFFFF".to_string(),
        };
        self.next_id += 1;
        self.notes.push(note);

        // Select the new note
        self.selected_index = self.get_filtered_notes().len() - 1;

        self.save_notes()?;
        self.update_note_list()?;
        self.update_editor()?;
        self.update_status()?;

        let _ = notify(
            "notes",
            "Note Created",
            "New note created",
        );

        Ok(())
    }

    /// Save the current note
    pub fn save_note(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_notes();

        if filtered.is_empty() {
            let _ = notify(
                "notes",
                "No Note Selected",
                "No note to save",
            );
            return Ok(());
        }

        let note_id = filtered[self.selected_index].id;

        // Get the note
        let note = self.notes.iter_mut().find(|n| n.id == note_id);

        let note = match note {
            Some(n) => n,
            None => return Ok(()),
        };

        // Get title and content
        let title = self.title_box.as_ref().map(|t| t.text().to_string()).unwrap_or_default();
        let content = self.content_box.as_ref().map(|c| c.text().to_string()).unwrap_or_default();

        // Update note
        note.update(&title, &content);

        self.save_notes()?;
        self.update_note_list()?;
        self.update_status()?;

        let _ = notify(
            "notes",
            "Note Saved",
            &format!("Note '{}' saved", note.title),
        );

        Ok(())
    }

    /// Delete the current note
    pub fn delete_note(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_notes();

        if filtered.is_empty() {
            let _ = notify(
                "notes",
                "No Note Selected",
                "No note to delete",
            );
            return Ok(());
        }

        let note_id = filtered[self.selected_index].id;
        let note_title = filtered[self.selected_index].title.clone();

        // Remove the note
        self.notes.retain(|n| n.id != note_id);

        // Update selection
        if self.selected_index >= filtered.len().saturating_sub(1) {
            self.selected_index = self.selected_index.saturating_sub(1);
        }

        self.save_notes()?;
        self.update_note_list()?;
        self.update_editor()?;
        self.update_status()?;

        let _ = notify(
            "notes",
            "Note Deleted",
            &format!("Note '{}' deleted", note_title),
        );

        Ok(())
    }

    /// Toggle pinned status of the current note
    pub fn toggle_pinned(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_notes();

        if filtered.is_empty() {
            return Ok(());
        }

        let note_id = filtered[self.selected_index].id;

        let note = self.notes.iter_mut().find(|n| n.id == note_id);

        if let Some(n) = note {
            n.pinned = !n.pinned;
            self.save_notes()?;
            self.update_note_list()?;
            self.update_status()?;
        }

        Ok(())
    }

    /// Search notes
    pub fn search(&mut self, query: &str) -> SdkResult<()> {
        self.state.search_query = query.to_string();
        self.selected_index = 0;
        self.update_note_list()?;
        self.update_editor()?;
        self.update_status()?;
        Ok(())
    }

    /// Toggle show pinned only
    pub fn toggle_pinned_only(&mut self) -> SdkResult<()> {
        self.state.show_pinned_only = !self.state.show_pinned_only;
        self.selected_index = 0;
        self.update_note_list()?;
        self.update_editor()?;
        self.update_status()?;
        Ok(())
    }

    /// Cycle sort order
    pub fn cycle_sort_order(&mut self) -> SdkResult<()> {
        self.state.sort_by = match self.state.sort_by {
            SortBy::Modified => SortBy::Created,
            SortBy::Created => SortBy::Title,
            SortBy::Title => SortBy::Modified,
        };
        self.update_note_list()?;
        self.update_editor()?;
        self.update_status()?;
        Ok(())
    }

    /// Select next note
    pub fn select_next(&mut self) -> SdkResult<()> {
        let filtered = self.get_filtered_notes();
        if self.selected_index + 1 < filtered.len() {
            self.selected_index += 1;
            self.update_editor()?;
        }
        Ok(())
    }

    /// Select previous note
    pub fn select_previous(&mut self) -> SdkResult<()> {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.update_editor()?;
        }
        Ok(())
    }
}

// ============================================================
// Button Handlers
// ============================================================

struct NewNoteButtonHandler {
    app: *mut NotesApp,
}

impl ControlHandler for NewNoteButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.create_note();
            }
        }
    }
}

struct SaveNoteButtonHandler {
    app: *mut NotesApp,
}

impl ControlHandler for SaveNoteButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.save_note();
            }
        }
    }
}

struct DeleteNoteButtonHandler {
    app: *mut NotesApp,
}

impl ControlHandler for DeleteNoteButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.delete_note();
            }
        }
    }
}

struct PinNoteButtonHandler {
    app: *mut NotesApp,
}

impl ControlHandler for PinNoteButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.toggle_pinned();
            }
        }
    }
}

struct SearchButtonHandler {
    app: *mut NotesApp,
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

struct PinOnlyButtonHandler {
    app: *mut NotesApp,
}

impl ControlHandler for PinOnlyButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.toggle_pinned_only();
            }
        }
    }
}

struct SortButtonHandler {
    app: *mut NotesApp,
}

impl ControlHandler for SortButtonHandler {
    fn handle_event(&mut self, event: &ControlEvent) {
        if let ControlEvent::Click = event {
            if let Some(app) = unsafe { self.app.as_mut() } {
                let _ = app.cycle_sort_order();
            }
        }
    }
}

impl Application for NotesApp {
    fn name(&self) -> &str {
        &self.state.name
    }

    fn init(&mut self) -> SdkResult<()> {
        self.init()
    }

    fn run(&mut self) -> SdkResult<()> {
        log::info!("Running Notes");

        // Create window
        let window = WindowBuilder::new()
            .title(&format!("{} v{}", self.state.name, self.state.version))
            .size(900, 650)
            .position(100, 100)
            .build()?;

        self.window = Some(window);

        // Create UI elements
        self.create_ui()?;

        // Load notes
        self.update_note_list()?;

        // Select first note if available
        if !self.notes.is_empty() {
            self.selected_index = 0;
            self.update_editor()?;
        }

        // Main loop
        if let Some(ref mut window) = self.window {
            window.render()?;
        }

        log::info!("Notes running");
        Ok(())
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        // Save notes on exit
        let _ = self.save_notes();
        log::info!("Shutting down Notes");
        Ok(())
    }
}

impl NotesApp {
    /// Create the UI
    fn create_ui(&mut self) -> SdkResult<()> {
        log::debug!("Creating Notes UI");

        // Get the window reference
        let window = self.window.as_mut()
            .ok_or(syro_sdk::SdkError::InvalidState)?;

        // Get the content area
        let content_rect = window.content_rect();

        // ============================================================
        // 1. NOTE LIST
        // ============================================================
        let mut note_list = ListBox::new(100)
            .background(Color::opaque(248, 248, 248))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        note_list.on_selection_changed(|index| {
            self.selected_index = index;
            let _ = self.update_editor();
        });

        self.note_list = Some(note_list);

        // ============================================================
        // 2. SEARCH BOX
        // ============================================================
        let mut search_box = TextBox::new(101)
            .placeholder("Search notes...")
            .height(32)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.search_box = Some(search_box);

        // ============================================================
        // 3. TITLE BOX
        // ============================================================
        let mut title_box = TextBox::new(102)
            .placeholder("Note title...")
            .height(32)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.title_box = Some(title_box);

        // ============================================================
        // 4. CONTENT BOX
        // ============================================================
        let mut content_box = TextBox::new(103)
            .placeholder("Write your note here...")
            .multiline(true)
            .height(200)
            .background(Color::opaque(255, 255, 255))
            .border(Border::new(
                BorderStyle::Solid,
                1,
                Color::opaque(200, 200, 200),
            ));

        self.content_box = Some(content_box);

        // ============================================================
        // 5. STATUS LABEL
        // ============================================================
        let mut status_label = Label::new(104, "Loading...");
        status_label.set_font_size(11);
        status_label.set_color(Color::opaque(120, 120, 120));

        self.status_label = Some(status_label);

        // ============================================================
        // 6. BUTTONS
        // ============================================================
        let mut new_button = Button::new(105, "📝 New");
        new_button.set_handler(Box::new(NewNoteButtonHandler {
            app: self as *mut NotesApp,
        }));

        let mut save_button = Button::new(106, "💾 Save");
        save_button.set_handler(Box::new(SaveNoteButtonHandler {
            app: self as *mut NotesApp,
        }));

        let mut delete_button = Button::new(107, "🗑 Delete");
        delete_button.set_handler(Box::new(DeleteNoteButtonHandler {
            app: self as *mut NotesApp,
        }));

        let mut pin_button = Button::new(108, "📌 Pin");
        pin_button.set_handler(Box::new(PinNoteButtonHandler {
            app: self as *mut NotesApp,
        }));

        let mut pin_only_button = Button::new(109, "📌 Pinned Only");
        pin_only_button.set_handler(Box::new(PinOnlyButtonHandler {
            app: self as *mut NotesApp,
        }));

        let mut sort_button = Button::new(110, "🔄 Sort");
        sort_button.set_handler(Box::new(SortButtonHandler {
            app: self as *mut NotesApp,
        }));

        // ============================================================
        // 7. LAYOUT
        // ============================================================
        let list_width = 260;
        let gap = 8;
        let search_height = 36;
        let status_height = 24;
        let button_height = 36;
        let title_height = 36;

        let available_height = content_rect.height;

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

        // Position note list
        if let Some(ref mut list) = self.note_list {
            list.set_position(Point::new(
                content_rect.x,
                content_rect.y + search_height + gap,
            ));
            list.set_size(Size::new(
                list_width,
                available_height - search_height - status_height - gap * 3,
            ));
        }

        // Position title box
        if let Some(ref mut title) = self.title_box {
            title.set_position(Point::new(
                content_rect.x + list_width as i32 + gap as i32,
                content_rect.y,
            ));
            title.set_size(Size::new(
                content_rect.width - list_width - gap,
                title_height,
            ));
        }

        // Position content box
        if let Some(ref mut content) = self.content_box {
            content.set_position(Point::new(
                content_rect.x + list_width as i32 + gap as i32,
                content_rect.y + title_height + gap,
            ));
            content.set_size(Size::new(
                content_rect.width - list_width - gap,
                available_height - title_height - button_height - status_height - gap * 5,
            ));
        }

        // Position buttons
        let button_y = content_rect.y + available_height - button_height - status_height - gap * 2;
        let button_width = 80;

        new_button.set_position(Point::new(
            content_rect.x + list_width as i32 + gap as i32,
            button_y,
        ));
        new_button.set_size(Size::new(button_width, button_height));

        save_button.set_position(Point::new(
            content_rect.x + list_width as i32 + gap as i32 + (button_width + gap) as i32,
            button_y,
        ));
        save_button.set_size(Size::new(button_width, button_height));

        delete_button.set_position(Point::new(
            content_rect.x + list_width as i32 + gap as i32 + (button_width + gap) * 2 + gap as i32,
            button_y,
        ));
        delete_button.set_size(Size::new(button_width, button_height));

        pin_button.set_position(Point::new(
            content_rect.x + list_width as i32 + gap as i32 + (button_width + gap) * 3 + gap as i32,
            button_y,
        ));
        pin_button.set_size(Size::new(button_width, button_height));

        pin_only_button.set_position(Point::new(
            content_rect.x + content_rect.width - button_width * 2 - gap * 2,
            button_y,
        ));
        pin_only_button.set_size(Size::new(button_width, button_height));

        sort_button.set_position(Point::new(
            content_rect.x + content_rect.width - button_width - gap,
            button_y,
        ));
        sort_button.set_size(Size::new(button_width, button_height));

        // Position status label
        if let Some(ref mut label) = self.status_label {
            label.set_position(Point::new(
                content_rect.x + list_width as i32 + gap as i32,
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
    log::info!("Syro Notes v{}", env!("CARGO_PKG_VERSION"));

    if let Err(e) = syro_sdk::init() {
        log::error!("Failed to initialize SDK: {:?}", e);
        return 1;
    }

    let mut app = NotesApp::new();
    match app.run() {
        Ok(()) => {
            log::info!("Notes exited successfully");
            0
        }
        Err(e) => {
            log::error!("Notes error: {:?}", e);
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