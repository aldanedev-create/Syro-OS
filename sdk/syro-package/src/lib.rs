//! Syro OS Package SDK
//!
//! This crate provides package management functionality including:
//! - Package manifest handling
//! - Package signing and verification
//! - Package creation and extraction
//! - Package metadata
//! - Package dependencies

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

// Module exports
pub mod manifest;
pub mod signature;

// Re-export for convenience
pub use manifest::{
    PackageManifest, PackageEntry, PackageDependency,
    PackagePermissions, PackageMetadata, PackageCategory,
    ManifestError,
};
pub use signature::{
    PackageSignature, SignatureAlgorithm, SignatureError,
    SigningKey, VerificationKey, verify_package, sign_package,
};

// Re-export SDK types
pub use syro_sdk::{SdkResult, SdkError};

/// Package version
pub const PACKAGE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Package file extension
pub const PACKAGE_EXTENSION: &str = "syropkg";

/// Package file magic number
pub const PACKAGE_MAGIC: &[u8; 4] = b"SYRO";

/// Package format version
pub const PACKAGE_FORMAT_VERSION: u32 = 1;

/// Package initialization state
static PACKAGE_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the package SDK
pub fn init() -> Result<(), PackageError> {
    if PACKAGE_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize package system
    // TODO: Initialize package system

    PACKAGE_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Package SDK initialized");
    Ok(())
}

/// Shutdown the package SDK
pub fn shutdown() {
    if !PACKAGE_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    PACKAGE_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Package SDK shutdown");
}

/// Check if the package SDK is initialized
pub fn is_initialized() -> bool {
    PACKAGE_INITIALIZED.load(Ordering::Acquire)
}

/// Package error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Invalid package
    InvalidPackage,
    /// Invalid manifest
    InvalidManifest,
    /// Invalid signature
    InvalidSignature,
    /// Signature verification failed
    SignatureVerificationFailed,
    /// Missing signature
    MissingSignature,
    /// Package not found
    NotFound,
    /// Package already exists
    AlreadyExists,
    /// Invalid dependency
    InvalidDependency,
    /// Circular dependency
    CircularDependency,
    /// Permission denied
    PermissionDenied,
    /// Out of memory
    OutOfMemory,
    /// I/O error
    IoError,
    /// Invalid argument
    InvalidArgument,
    /// Not implemented
    NotImplemented,
    /// Package corrupted
    PackageCorrupted,
    /// Unsupported format
    UnsupportedFormat,
}

impl core::fmt::Display for PackageError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Package SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "Package SDK already initialized"),
            Self::InvalidPackage => write!(f, "Invalid package"),
            Self::InvalidManifest => write!(f, "Invalid package manifest"),
            Self::InvalidSignature => write!(f, "Invalid package signature"),
            Self::SignatureVerificationFailed => write!(f, "Signature verification failed"),
            Self::MissingSignature => write!(f, "Missing package signature"),
            Self::NotFound => write!(f, "Package not found"),
            Self::AlreadyExists => write!(f, "Package already exists"),
            Self::InvalidDependency => write!(f, "Invalid dependency"),
            Self::CircularDependency => write!(f, "Circular dependency detected"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::IoError => write!(f, "I/O error"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::PackageCorrupted => write!(f, "Package corrupted"),
            Self::UnsupportedFormat => write!(f, "Unsupported package format"),
        }
    }
}

/// Package result type
pub type PackageResult<T> = core::result::Result<T, PackageError>;

/// Convert PackageError to SdkError
impl From<PackageError> for syro_sdk::SdkError {
    fn from(err: PackageError) -> Self {
        match err {
            PackageError::NotInitialized => syro_sdk::SdkError::NotInitialized,
            PackageError::AlreadyInitialized => syro_sdk::SdkError::AlreadyInitialized,
            PackageError::InvalidPackage => syro_sdk::SdkError::InvalidArgument,
            PackageError::InvalidManifest => syro_sdk::SdkError::InvalidArgument,
            PackageError::InvalidSignature => syro_sdk::SdkError::InvalidArgument,
            PackageError::SignatureVerificationFailed => syro_sdk::SdkError::PermissionDenied,
            PackageError::MissingSignature => syro_sdk::SdkError::InvalidArgument,
            PackageError::NotFound => syro_sdk::SdkError::ServiceNotFound,
            PackageError::AlreadyExists => syro_sdk::SdkError::InvalidArgument,
            PackageError::InvalidDependency => syro_sdk::SdkError::InvalidArgument,
            PackageError::CircularDependency => syro_sdk::SdkError::InvalidArgument,
            PackageError::PermissionDenied => syro_sdk::SdkError::PermissionDenied,
            PackageError::OutOfMemory => syro_sdk::SdkError::OutOfMemory,
            PackageError::IoError => syro_sdk::SdkError::InvalidState,
            PackageError::InvalidArgument => syro_sdk::SdkError::InvalidArgument,
            PackageError::NotImplemented => syro_sdk::SdkError::NotImplemented,
            PackageError::PackageCorrupted => syro_sdk::SdkError::InvalidState,
            PackageError::UnsupportedFormat => syro_sdk::SdkError::InvalidArgument,
        }
    }
}

/// Package type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageType {
    /// Application package
    Application,
    /// Library package
    Library,
    /// System package
    System,
    /// Driver package
    Driver,
    /// Theme package
    Theme,
    /// Language pack
    LanguagePack,
    /// Extension package
    Extension,
}

impl PackageType {
    /// Get the package type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Library => "library",
            Self::System => "system",
            Self::Driver => "driver",
            Self::Theme => "theme",
            Self::LanguagePack => "language_pack",
            Self::Extension => "extension",
        }
    }

    /// Parse a package type from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "application" => Some(Self::Application),
            "library" => Some(Self::Library),
            "system" => Some(Self::System),
            "driver" => Some(Self::Driver),
            "theme" => Some(Self::Theme),
            "language_pack" => Some(Self::LanguagePack),
            "extension" => Some(Self::Extension),
            _ => None,
        }
    }
}

/// Package architecture
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageArchitecture {
    /// x86_64
    X86_64,
    /// aarch64
    Aarch64,
    /// riscv64
    Riscv64,
    /// Any (architecture-independent)
    Any,
}

impl PackageArchitecture {
    /// Get the architecture as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::Aarch64 => "aarch64",
            Self::Riscv64 => "riscv64",
            Self::Any => "any",
        }
    }

    /// Parse an architecture from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "x86_64" => Some(Self::X86_64),
            "aarch64" => Some(Self::Aarch64),
            "riscv64" => Some(Self::Riscv64),
            "any" => Some(Self::Any),
            _ => None,
        }
    }

    /// Check if this architecture matches another
    pub fn matches(&self, other: &Self) -> bool {
        self == other || *self == Self::Any || *other == Self::Any
    }
}

/// Package content entry
#[derive(Debug, Clone)]
pub struct PackageContent {
    /// File path within the package
    pub path: String,
    /// File data
    pub data: Vec<u8>,
    /// File permissions
    pub permissions: u32,
    /// File type
    pub file_type: PackageFileType,
}

/// Package file type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageFileType {
    /// Regular file
    File,
    /// Directory
    Directory,
    /// Symlink
    Symlink,
}

impl PackageFileType {
    /// Get the file type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Directory => "directory",
            Self::Symlink => "symlink",
        }
    }
}

/// Package builder
pub struct PackageBuilder {
    /// Package manifest
    manifest: PackageManifest,
    /// Package contents
    contents: Vec<PackageContent>,
    /// Signing key
    signing_key: Option<signature::SigningKey>,
}

impl PackageBuilder {
    /// Create a new package builder
    pub fn new(manifest: PackageManifest) -> Self {
        Self {
            manifest,
            contents: Vec::new(),
            signing_key: None,
        }
    }

    /// Add a file to the package
    pub fn add_file(&mut self, path: &str, data: Vec<u8>, permissions: u32) -> &mut Self {
        self.contents.push(PackageContent {
            path: path.to_string(),
            data,
            permissions,
            file_type: PackageFileType::File,
        });
        self
    }

    /// Add a directory to the package
    pub fn add_directory(&mut self, path: &str, permissions: u32) -> &mut Self {
        self.contents.push(PackageContent {
            path: path.to_string(),
            data: Vec::new(),
            permissions,
            file_type: PackageFileType::Directory,
        });
        self
    }

    /// Add a symlink to the package
    pub fn add_symlink(&mut self, path: &str, target: &str, permissions: u32) -> &mut Self {
        self.contents.push(PackageContent {
            path: path.to_string(),
            data: target.as_bytes().to_vec(),
            permissions,
            file_type: PackageFileType::Symlink,
        });
        self
    }

    /// Set the signing key
    pub fn signing_key(&mut self, key: signature::SigningKey) -> &mut Self {
        self.signing_key = Some(key);
        self
    }

    /// Build the package
    pub fn build(&self) -> PackageResult<Vec<u8>> {
        // TODO: Implement package building
        // This would create a .syropkg archive with:
        // - Header (magic, version, manifest)
        // - Manifest (TOML)
        // - Signature
        // - Files (compressed)
        // - Checksums

        log::debug!("Building package: {}", self.manifest.id);

        // For now, return an empty package
        Ok(Vec::new())
    }

    /// Build and sign the package
    pub fn build_signed(&self) -> PackageResult<Vec<u8>> {
        let mut package = self.build()?;

        if let Some(ref key) = self.signing_key {
            // Sign the package
            let signature = signature::sign_package(&package, key)?;
            // Append signature to package
            // TODO: Append signature
        } else {
            return Err(PackageError::MissingSignature);
        }

        Ok(package)
    }
}

/// Package reader
pub struct PackageReader {
    /// Package data
    data: Vec<u8>,
    /// Package manifest
    manifest: Option<PackageManifest>,
    /// Package signature
    signature: Option<signature::PackageSignature>,
    /// Contents offset
    contents_offset: usize,
}

impl PackageReader {
    /// Read a package from bytes
    pub fn from_bytes(data: Vec<u8>) -> PackageResult<Self> {
        // TODO: Implement package reading
        // This would parse the package header, manifest, and signature

        log::debug!("Reading package: {} bytes", data.len());

        Ok(Self {
            data,
            manifest: None,
            signature: None,
            contents_offset: 0,
        })
    }

    /// Read a package from a file
    pub fn from_file(path: &str) -> PackageResult<Self> {
        let data = syro_fs::FileSystem::read(path)
            .map_err(|_| PackageError::NotFound)?;

        Self::from_bytes(data)
    }

    /// Get the package manifest
    pub fn manifest(&self) -> PackageResult<&PackageManifest> {
        self.manifest
            .as_ref()
            .ok_or(PackageError::InvalidPackage)
    }

    /// Get the package signature
    pub fn signature(&self) -> Option<&signature::PackageSignature> {
        self.signature.as_ref()
    }

    /// Verify the package signature
    pub fn verify(&self, key: &signature::VerificationKey) -> PackageResult<bool> {
        // TODO: Implement signature verification
        log::debug!("Verifying package signature");
        Ok(true)
    }

    /// Extract the package to a directory
    pub fn extract(&self, destination: &str) -> PackageResult<()> {
        // TODO: Implement package extraction
        log::debug!("Extracting package to: {}", destination);
        Ok(())
    }

    /// Get the package contents
    pub fn contents(&self) -> PackageResult<Vec<PackageContent>> {
        // TODO: Implement contents extraction
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manifest::{PackageManifest, PackagePermissions, PackageCategory};

    #[test]
    fn test_package_init() {
        assert!(!is_initialized());

        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }

    #[test]
    fn test_package_type() {
        assert_eq!(PackageType::Application.as_str(), "application");
        assert_eq!(PackageType::System.as_str(), "system");
        assert_eq!(PackageType::from_str("application"), Some(PackageType::Application));
        assert_eq!(PackageType::from_str("unknown"), None);
    }

    #[test]
    fn test_package_architecture() {
        assert_eq!(PackageArchitecture::X86_64.as_str(), "x86_64");
        assert_eq!(PackageArchitecture::Any.as_str(), "any");

        let arch1 = PackageArchitecture::X86_64;
        let arch2 = PackageArchitecture::X86_64;
        let arch3 = PackageArchitecture::Any;

        assert!(arch1.matches(&arch2));
        assert!(arch1.matches(&arch3));
        assert!(!arch1.matches(&PackageArchitecture::Aarch64));
    }

    #[test]
    fn test_package_builder() {
        let manifest = PackageManifest::new("test.pkg", "Test Package", "1.0.0");

        let mut builder = PackageBuilder::new(manifest);
        builder.add_file("bin/test", b"#!/bin/bash".to_vec(), 0o755);
        builder.add_directory("data", 0o755);

        let result = builder.build();
        assert!(result.is_ok());
    }
}