//! File dialogs for Syro OS applications
//!
//! This module provides file dialog functionality including:
//! - Open file dialog
//! - Save file dialog
//! - Select directory dialog
//! - File filters
//! - Multiple selection support

use crate::{FsResult, FsError, File, FileInfo, path};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

/// File dialog type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileDialogType {
    /// Open existing file(s)
    Open,
    /// Save file (create/overwrite)
    Save,
    /// Select directory
    SelectDirectory,
}

/// File filter for dialogs
#[derive(Debug, Clone)]
pub struct FileFilter {
    /// Filter name (e.g., "Text Files")
    pub name: String,
    /// Filter patterns (e.g., ["*.txt", "*.md"])
    pub patterns: Vec<String>,
    /// MIME types (e.g., ["text/plain"])
    pub mime_types: Vec<String>,
}

impl FileFilter {
    /// Create a new file filter
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            patterns: Vec::new(),
            mime_types: Vec::new(),
        }
    }

    /// Add a pattern
    pub fn pattern(mut self, pattern: &str) -> Self {
        self.patterns.push(pattern.to_string());
        self
    }

    /// Add a MIME type
    pub fn mime_type(mut self, mime_type: &str) -> Self {
        self.mime_types.push(mime_type.to_string());
        self
    }

    /// Create an all files filter
    pub fn all_files() -> Self {
        Self {
            name: "All Files".to_string(),
            patterns: vec!["*".to_string()],
            mime_types: Vec::new(),
        }
    }

    /// Create a text files filter
    pub fn text_files() -> Self {
        Self {
            name: "Text Files".to_string(),
            patterns: vec!["*.txt".to_string(), "*.md".to_string(), "*.text".to_string()],
            mime_types: vec!["text/plain".to_string()],
        }
    }

    /// Create an image files filter
    pub fn image_files() -> Self {
        Self {
            name: "Image Files".to_string(),
            patterns: vec!["*.png".to_string(), "*.jpg".to_string(), "*.jpeg".to_string(), "*.gif".to_string(), "*.bmp".to_string()],
            mime_types: vec!["image/png".to_string(), "image/jpeg".to_string(), "image/gif".to_string()],
        }
    }
}

/// File dialog configuration
#[derive(Debug, Clone)]
pub struct FileDialogConfig {
    /// Dialog title
    pub title: String,
    /// Default directory
    pub directory: String,
    /// Default file name (for save dialogs)
    pub filename: String,
    /// File filters
    pub filters: Vec<FileFilter>,
    /// Selected filter index
    pub filter_index: usize,
    /// Allow multiple selection
    pub allow_multiple: bool,
    /// Confirm overwrite (for save dialogs)
    pub confirm_overwrite: bool,
    /// Show hidden files
    pub show_hidden: bool,
    /// Show directories
    pub show_directories: bool,
    /// Show files
    pub show_files: bool,
}

impl Default for FileDialogConfig {
    fn default() -> Self {
        Self {
            title: "Select File".to_string(),
            directory: ".".to_string(),
            filename: String::new(),
            filters: vec![FileFilter::all_files()],
            filter_index: 0,
            allow_multiple: false,
            confirm_overwrite: true,
            show_hidden: false,
            show_directories: true,
            show_files: true,
        }
    }
}

/// File dialog result
#[derive(Debug, Clone)]
pub struct FileDialogResult {
    /// Selected file paths
    pub paths: Vec<String>,
    /// Selected file names
    pub names: Vec<String>,
    /// Selected directory (if applicable)
    pub directory: Option<String>,
    /// Cancelled flag
    pub cancelled: bool,
}

impl FileDialogResult {
    /// Check if a file was selected
    pub fn has_files(&self) -> bool {
        !self.paths.is_empty() && !self.cancelled
    }

    /// Get the first selected file
    pub fn first(&self) -> Option<&String> {
        self.paths.first()
    }

    /// Get the first selected file name
    pub fn first_name(&self) -> Option<&String> {
        self.names.first()
    }
}

/// File dialog
pub struct FileDialog {
    /// Dialog type
    dialog_type: FileDialogType,
    /// Dialog configuration
    config: FileDialogConfig,
    /// Result
    result: Option<FileDialogResult>,
    /// Open flag
    open: AtomicBool,
}

impl FileDialog {
    /// Create a new file dialog
    pub fn new(dialog_type: FileDialogType) -> Self {
        Self {
            dialog_type,
            config: FileDialogConfig::default(),
            result: None,
            open: AtomicBool::new(false),
        }
    }

    /// Set the title
    pub fn title(mut self, title: &str) -> Self {
        self.config.title = title.to_string();
        self
    }

    /// Set the directory
    pub fn directory(mut self, directory: &str) -> Self {
        self.config.directory = path::expand_home(directory);
        self
    }

    /// Set the filename
    pub fn filename(mut self, filename: &str) -> Self {
        self.config.filename = filename.to_string();
        self
    }

    /// Add a filter
    pub fn filter(mut self, filter: FileFilter) -> Self {
        self.config.filters.push(filter);
        self
    }

    /// Set filters
    pub fn filters(mut self, filters: Vec<FileFilter>) -> Self {
        self.config.filters = filters;
        self
    }

    /// Set allow multiple selection
    pub fn allow_multiple(mut self, allow: bool) -> Self {
        self.config.allow_multiple = allow;
        self
    }

    /// Set confirm overwrite
    pub fn confirm_overwrite(mut self, confirm: bool) -> Self {
        self.config.confirm_overwrite = confirm;
        self
    }

    /// Set show hidden files
    pub fn show_hidden(mut self, show: bool) -> Self {
        self.config.show_hidden = show;
        self
    }

    /// Open the dialog
    pub fn open(&mut self) -> FsResult<FileDialogResult> {
        self.open.store(true, Ordering::Release);

        // TODO: Implement actual dialog using GUI toolkit
        // For now, simulate a dialog
        log::debug!("Opening file dialog: {:?}", self.dialog_type);

        // Simulate result
        let result = FileDialogResult {
            paths: vec!["/home/user/document.txt".to_string()],
            names: vec!["document.txt".to_string()],
            directory: Some("/home/user".to_string()),
            cancelled: false,
        };

        self.result = Some(result.clone());
        self.open.store(false, Ordering::Release);

        Ok(result)
    }

    /// Show the dialog and get the result
    pub fn show(&mut self) -> FsResult<FileDialogResult> {
        self.open()
    }

    /// Check if the dialog is open
    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire)
    }

    /// Close the dialog
    pub fn close(&self) {
        self.open.store(false, Ordering::Release);
    }

    /// Get the dialog type
    pub fn dialog_type(&self) -> FileDialogType {
        self.dialog_type
    }

    /// Get the configuration
    pub fn config(&self) -> &FileDialogConfig {
        &self.config
    }

    /// Get the result
    pub fn result(&self) -> Option<&FileDialogResult> {
        self.result.as_ref()
    }

    /// Cancel the dialog
    pub fn cancel(&mut self) {
        self.result = Some(FileDialogResult {
            paths: Vec::new(),
            names: Vec::new(),
            directory: None,
            cancelled: true,
        });
        self.close();
    }
}

/// Open file dialog convenience function
pub fn open_file_dialog() -> FsResult<FileDialogResult> {
    let mut dialog = FileDialog::new(FileDialogType::Open);
    dialog.title("Open File");
    dialog.filter(FileFilter::all_files());
    dialog.open()
}

/// Save file dialog convenience function
pub fn save_file_dialog() -> FsResult<FileDialogResult> {
    let mut dialog = FileDialog::new(FileDialogType::Save);
    dialog.title("Save File");
    dialog.filter(FileFilter::all_files());
    dialog.confirm_overwrite(true);
    dialog.open()
}

/// Select directory dialog convenience function
pub fn select_directory_dialog() -> FsResult<FileDialogResult> {
    let mut dialog = FileDialog::new(FileDialogType::SelectDirectory);
    dialog.title("Select Directory");
    dialog.open()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_filter() {
        let filter = FileFilter::new("Text Files")
            .pattern("*.txt")
            .pattern("*.md")
            .mime_type("text/plain");

        assert_eq!(filter.name, "Text Files");
        assert_eq!(filter.patterns.len(), 2);
        assert_eq!(filter.mime_types.len(), 1);

        let all = FileFilter::all_files();
        assert_eq!(all.name, "All Files");
        assert_eq!(all.patterns, vec!["*".to_string()]);
    }

    #[test]
    fn test_file_dialog_config() {
        let config = FileDialogConfig::default();
        assert_eq!(config.title, "Select File");
        assert_eq!(config.directory, ".");
        assert!(config.show_files);
        assert!(!config.allow_multiple);
        assert_eq!(config.filters.len(), 1);
    }

    #[test]
    fn test_dialog_builder() {
        let mut dialog = FileDialog::new(FileDialogType::Open)
            .title("Test Dialog")
            .directory("/home/user")
            .filename("test.txt")
            .filter(FileFilter::text_files())
            .allow_multiple(false)
            .confirm_overwrite(true);

        assert_eq!(dialog.config.title, "Test Dialog");
        assert_eq!(dialog.config.directory, "/home/user");
        assert_eq!(dialog.config.filename, "test.txt");
        assert_eq!(dialog.config.filters.len(), 2);
        assert!(!dialog.config.allow_multiple);
        assert!(dialog.config.confirm_overwrite);

        let result = dialog.open();
        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(!result.cancelled);
        assert!(result.has_files());
    }
}