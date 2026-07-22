//! Syro OS Filesystem SDK
//!
//! This crate provides filesystem operations for Syro OS applications including:
//! - File operations (read, write, copy, move, delete)
//! - Directory operations (create, remove, list, traverse)
//! - File dialogs (open, save, select directory)
//! - Path operations (normalize, join, split)
//! - File metadata (size, permissions, timestamps)
//! - File watching (monitor changes)

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod dialog;
pub mod file;

// Re-export for convenience
pub use dialog::{FileDialog, FileDialogType, FileDialogResult, FileFilter, FileDialogConfig};
pub use file::{File, FileMode, FileType, FilePermissions, FileMetadata, FileInfo, FileSystem, DirectoryEntry};

// Re-export SDK types
pub use syro_sdk::{SdkResult, SdkError};

/// FS version
pub const FS_VERSION: &str = env!("CARGO_PKG_VERSION");

/// FS initialization state
static FS_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the filesystem SDK
pub fn init() -> Result<(), FsError> {
    if FS_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize filesystem
    // TODO: Initialize filesystem

    FS_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Filesystem SDK initialized");
    Ok(())
}

/// Shutdown the filesystem SDK
pub fn shutdown() {
    if !FS_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    FS_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Filesystem SDK shutdown");
}

/// Check if the filesystem SDK is initialized
pub fn is_initialized() -> bool {
    FS_INITIALIZED.load(Ordering::Acquire)
}

/// Filesystem error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// File not found
    NotFound,
    /// Permission denied
    PermissionDenied,
    /// Already exists
    AlreadyExists,
    /// Is a directory
    IsDirectory,
    /// Not a directory
    NotDirectory,
    /// Invalid path
    InvalidPath,
    /// Invalid argument
    InvalidArgument,
    /// Out of memory
    OutOfMemory,
    /// I/O error
    IoError,
    /// Filesystem full
    FilesystemFull,
    /// Read-only filesystem
    ReadOnly,
    /// Directory not empty
    DirectoryNotEmpty,
    /// Name too long
    NameTooLong,
    /// Too many open files
    TooManyOpenFiles,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for FsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Filesystem SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "Filesystem SDK already initialized"),
            Self::NotFound => write!(f, "File not found"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::AlreadyExists => write!(f, "File already exists"),
            Self::IsDirectory => write!(f, "Is a directory"),
            Self::NotDirectory => write!(f, "Not a directory"),
            Self::InvalidPath => write!(f, "Invalid path"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::IoError => write!(f, "I/O error"),
            Self::FilesystemFull => write!(f, "Filesystem is full"),
            Self::ReadOnly => write!(f, "Read-only filesystem"),
            Self::DirectoryNotEmpty => write!(f, "Directory not empty"),
            Self::NameTooLong => write!(f, "Name too long"),
            Self::TooManyOpenFiles => write!(f, "Too many open files"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

/// Filesystem result type
pub type FsResult<T> = core::result::Result<T, FsError>;

/// Convert FsError to SdkError
impl From<FsError> for syro_sdk::SdkError {
    fn from(err: FsError) -> Self {
        match err {
            FsError::NotInitialized => syro_sdk::SdkError::NotInitialized,
            FsError::AlreadyInitialized => syro_sdk::SdkError::AlreadyInitialized,
            FsError::NotFound => syro_sdk::SdkError::InvalidArgument,
            FsError::PermissionDenied => syro_sdk::SdkError::PermissionDenied,
            FsError::AlreadyExists => syro_sdk::SdkError::InvalidArgument,
            FsError::IsDirectory => syro_sdk::SdkError::InvalidArgument,
            FsError::NotDirectory => syro_sdk::SdkError::InvalidArgument,
            FsError::InvalidPath => syro_sdk::SdkError::InvalidArgument,
            FsError::InvalidArgument => syro_sdk::SdkError::InvalidArgument,
            FsError::OutOfMemory => syro_sdk::SdkError::OutOfMemory,
            FsError::IoError => syro_sdk::SdkError::InvalidState,
            FsError::FilesystemFull => syro_sdk::SdkError::InvalidState,
            FsError::ReadOnly => syro_sdk::SdkError::PermissionDenied,
            FsError::DirectoryNotEmpty => syro_sdk::SdkError::InvalidArgument,
            FsError::NameTooLong => syro_sdk::SdkError::InvalidArgument,
            FsError::TooManyOpenFiles => syro_sdk::SdkError::InvalidState,
            FsError::NotImplemented => syro_sdk::SdkError::NotImplemented,
        }
    }
}

/// Path utilities
pub mod path {
    use alloc::string::String;
    use alloc::vec::Vec;

    /// Normalize a path (remove . and ..)
    pub fn normalize(path: &str) -> String {
        let parts: Vec<&str> = path.split('/').collect();
        let mut result = Vec::new();

        for part in parts {
            match part {
                "" | "." => continue,
                ".." => {
                    result.pop();
                }
                _ => result.push(part),
            }
        }

        if result.is_empty() {
            "/".to_string()
        } else {
            result.join("/")
        }
    }

    /// Join two paths
    pub fn join(a: &str, b: &str) -> String {
        if a.ends_with('/') {
            format!("{}{}", a, b)
        } else if a == "/" {
            format!("/{}", b)
        } else {
            format!("{}/{}", a, b)
        }
    }

    /// Get the directory name
    pub fn dirname(path: &str) -> String {
        if let Some(last_slash) = path.rfind('/') {
            if last_slash == 0 {
                "/".to_string()
            } else {
                path[..last_slash].to_string()
            }
        } else {
            ".".to_string()
        }
    }

    /// Get the base name
    pub fn basename(path: &str) -> String {
        if let Some(last_slash) = path.rfind('/') {
            path[last_slash + 1..].to_string()
        } else {
            path.to_string()
        }
    }

    /// Get the extension
    pub fn extension(path: &str) -> Option<String> {
        let base = basename(path);
        if let Some(last_dot) = base.rfind('.') {
            Some(base[last_dot + 1..].to_string())
        } else {
            None
        }
    }

    /// Get the file name without extension
    pub fn stem(path: &str) -> String {
        let base = basename(path);
        if let Some(last_dot) = base.rfind('.') {
            base[..last_dot].to_string()
        } else {
            base
        }
    }

    /// Check if a path is absolute
    pub fn is_absolute(path: &str) -> bool {
        path.starts_with('/')
    }

    /// Check if a path is relative
    pub fn is_relative(path: &str) -> bool {
        !is_absolute(path)
    }

    /// Expand user home directory (~)
    pub fn expand_home(path: &str) -> String {
        if path.starts_with("~/") {
            let home = crate::file::FileSystem::home_dir().unwrap_or_else(|| "/home/user".to_string());
            path.replacen("~", &home, 1)
        } else if path == "~" {
            crate::file::FileSystem::home_dir().unwrap_or_else(|| "/home/user".to_string())
        } else {
            path.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fs_init() {
        assert!(!is_initialized());

        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }

    #[test]
    fn test_path_utilities() {
        assert_eq!(path::normalize("/a/./b/../c"), "/a/c");
        assert_eq!(path::normalize("/a/b/../../c"), "/c");
        assert_eq!(path::normalize("/a//b///c"), "/a/b/c");

        assert_eq!(path::join("/a", "b"), "/a/b");
        assert_eq!(path::join("/a/", "b"), "/a/b");
        assert_eq!(path::join("/", "b"), "/b");

        assert_eq!(path::dirname("/a/b/c"), "/a/b");
        assert_eq!(path::dirname("/a"), "/");
        assert_eq!(path::dirname("file.txt"), ".");

        assert_eq!(path::basename("/a/b/c"), "c");
        assert_eq!(path::basename("/a"), "a");
        assert_eq!(path::basename("file.txt"), "file.txt");

        assert_eq!(path::extension("file.txt"), Some("txt".to_string()));
        assert_eq!(path::extension("file"), None);

        assert_eq!(path::stem("file.txt"), "file");
        assert_eq!(path::stem("file"), "file");

        assert!(path::is_absolute("/a/b"));
        assert!(!path::is_relative("/a/b"));
        assert!(path::is_relative("a/b"));
    }
}