//! Package manifest handling for Syro OS packages
//!
//! This module provides package manifest parsing, validation, and management.

use crate::{PackageResult, PackageError, PackageType, PackageArchitecture};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Package manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageManifest {
    /// Package ID (unique identifier)
    pub id: String,
    /// Package name
    pub name: String,
    /// Package version
    pub version: String,
    /// Package type
    #[serde(default = "default_package_type")]
    pub package_type: PackageType,
    /// Package architecture
    #[serde(default = "default_architecture")]
    pub architecture: PackageArchitecture,
    /// Package description
    #[serde(default)]
    pub description: String,
    /// Package author
    #[serde(default)]
    pub author: String,
    /// Package license
    #[serde(default = "default_license")]
    pub license: String,
    /// Package homepage
    #[serde(default)]
    pub homepage: String,
    /// Package repository
    #[serde(default)]
    pub repository: String,
    /// Package categories
    #[serde(default)]
    pub categories: Vec<PackageCategory>,
    /// Package dependencies
    #[serde(default)]
    pub dependencies: Vec<PackageDependency>,
    /// Package permissions
    #[serde(default)]
    pub permissions: PackagePermissions,
    /// Package entries (files)
    #[serde(default)]
    pub entries: Vec<PackageEntry>,
    /// Package metadata
    #[serde(default)]
    pub metadata: PackageMetadata,
    /// Minimum Syro ABI version
    #[serde(default)]
    pub min_abi_version: String,
    /// Required features
    #[serde(default)]
    pub required_features: Vec<String>,
    /// Optional features
    #[serde(default)]
    pub optional_features: Vec<PackageFeature>,
}

/// Default package type
fn default_package_type() -> PackageType {
    PackageType::Application
}

/// Default architecture
fn default_architecture() -> PackageArchitecture {
    PackageArchitecture::Any
}

/// Default license
fn default_license() -> String {
    "MIT".to_string()
}

impl PackageManifest {
    /// Create a new package manifest
    pub fn new(id: &str, name: &str, version: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            version: version.to_string(),
            package_type: PackageType::Application,
            architecture: PackageArchitecture::Any,
            description: String::new(),
            author: String::new(),
            license: "MIT".to_string(),
            homepage: String::new(),
            repository: String::new(),
            categories: Vec::new(),
            dependencies: Vec::new(),
            permissions: PackagePermissions::default(),
            entries: Vec::new(),
            metadata: PackageMetadata::default(),
            min_abi_version: "1.0.0".to_string(),
            required_features: Vec::new(),
            optional_features: Vec::new(),
        }
    }

    /// Set the description
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Set the author
    pub fn author(mut self, author: &str) -> Self {
        self.author = author.to_string();
        self
    }

    /// Set the license
    pub fn license(mut self, license: &str) -> Self {
        self.license = license.to_string();
        self
    }

    /// Set the package type
    pub fn package_type(mut self, package_type: PackageType) -> Self {
        self.package_type = package_type;
        self
    }

    /// Set the architecture
    pub fn architecture(mut self, architecture: PackageArchitecture) -> Self {
        self.architecture = architecture;
        self
    }

    /// Add a category
    pub fn category(mut self, category: PackageCategory) -> Self {
        self.categories.push(category);
        self
    }

    /// Add a dependency
    pub fn dependency(mut self, dependency: PackageDependency) -> Self {
        self.dependencies.push(dependency);
        self
    }

    /// Add an entry
    pub fn entry(mut self, entry: PackageEntry) -> Self {
        self.entries.push(entry);
        self
    }

    /// Add a required feature
    pub fn required_feature(mut self, feature: &str) -> Self {
        self.required_features.push(feature.to_string());
        self
    }

    /// Add an optional feature
    pub fn optional_feature(mut self, feature: PackageFeature) -> Self {
        self.optional_features.push(feature);
        self
    }

    /// Validate the manifest
    pub fn validate(&self) -> PackageResult<()> {
        // Check required fields
        if self.id.is_empty() {
            return Err(PackageError::InvalidManifest);
        }
        if self.name.is_empty() {
            return Err(PackageError::InvalidManifest);
        }
        if self.version.is_empty() {
            return Err(PackageError::InvalidManifest);
        }

        // Validate version format
        if !self.is_valid_version(&self.version) {
            return Err(PackageError::InvalidManifest);
        }

        // Validate dependencies
        for dep in &self.dependencies {
            if dep.id.is_empty() {
                return Err(PackageError::InvalidDependency);
            }
            if !self.is_valid_version(&dep.version) {
                return Err(PackageError::InvalidDependency);
            }
        }

        // Check for circular dependencies
        self.check_circular_dependencies()?;

        Ok(())
    }

    /// Check if a version string is valid (semver-like)
    fn is_valid_version(&self, version: &str) -> bool {
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() != 3 {
            return false;
        }
        for part in parts {
            if part.parse::<u32>().is_err() {
                return false;
            }
        }
        true
    }

    /// Check for circular dependencies
    fn check_circular_dependencies(&self) -> PackageResult<()> {
        // TODO: Implement circular dependency detection
        Ok(())
    }

    /// Parse manifest from TOML string
    pub fn from_toml(data: &str) -> PackageResult<Self> {
        toml::from_str(data)
            .map_err(|_| PackageError::InvalidManifest)
    }

    /// Parse manifest from JSON string
    pub fn from_json(data: &str) -> PackageResult<Self> {
        serde_json::from_str(data)
            .map_err(|_| PackageError::InvalidManifest)
    }

    /// Convert manifest to TOML string
    pub fn to_toml(&self) -> PackageResult<String> {
        toml::to_string(self)
            .map_err(|_| PackageError::InvalidManifest)
    }

    /// Convert manifest to JSON string
    pub fn to_json(&self) -> PackageResult<String> {
        serde_json::to_string(self)
            .map_err(|_| PackageError::InvalidManifest)
    }

    /// Check if this package is compatible with another
    pub fn compatible_with(&self, other: &Self) -> bool {
        self.architecture.matches(&other.architecture)
    }
}

/// Package category
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PackageCategory {
    /// Development tools
    Development,
    /// System utilities
    System,
    /// Graphics and design
    Graphics,
    /// Internet and networking
    Internet,
    /// Multimedia
    Multimedia,
    /// Office and productivity
    Office,
    /// Games and entertainment
    Games,
    /// Education
    Education,
    /// Science
    Science,
    /// Other
    Other,
}

/// Package dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageDependency {
    /// Dependency ID
    pub id: String,
    /// Dependency version
    pub version: String,
    /// Version constraint
    #[serde(default)]
    pub constraint: DependencyConstraint,
    /// Optional flag
    #[serde(default)]
    pub optional: bool,
}

/// Dependency constraint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DependencyConstraint {
    /// Exact version
    Exact,
    /// Compatible (>= version, < next major)
    Compatible,
    /// Minimum version (>=)
    Minimum,
    /// Maximum version (<=)
    Maximum,
    /// Any version
    Any,
}

impl Default for DependencyConstraint {
    fn default() -> Self {
        Self::Compatible
    }
}

/// Package entry (file in package)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageEntry {
    /// Source path
    pub source: String,
    /// Destination path
    pub destination: String,
    /// File permissions
    #[serde(default = "default_entry_permissions")]
    pub permissions: u32,
    /// Entry type
    #[serde(default)]
    pub entry_type: PackageEntryType,
}

/// Default entry permissions
fn default_entry_permissions() -> u32 {
    0o644
}

/// Package entry type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PackageEntryType {
    /// Regular file
    File,
    /// Directory
    Directory,
    /// Symlink
    Symlink,
}

impl Default for PackageEntryType {
    fn default() -> Self {
        Self::File
    }
}

/// Package permissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackagePermissions {
    /// Required permissions
    pub required: Vec<String>,
    /// Optional permissions
    pub optional: Vec<String>,
}

impl Default for PackagePermissions {
    fn default() -> Self {
        Self {
            required: Vec::new(),
            optional: Vec::new(),
        }
    }
}

/// Package metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageMetadata {
    /// Metadata key-value pairs
    pub data: BTreeMap<String, String>,
}

impl Default for PackageMetadata {
    fn default() -> Self {
        Self {
            data: BTreeMap::new(),
        }
    }
}

impl PackageMetadata {
    /// Get a metadata value
    pub fn get(&self, key: &str) -> Option<&str> {
        self.data.get(key).map(|s| s.as_str())
    }

    /// Set a metadata value
    pub fn set(&mut self, key: &str, value: &str) {
        self.data.insert(key.to_string(), value.to_string());
    }
}

/// Package feature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageFeature {
    /// Feature name
    pub name: String,
    /// Feature description
    pub description: String,
    /// Feature dependencies
    pub dependencies: Vec<String>,
    /// Feature default flag
    #[serde(default)]
    pub default: bool,
}

/// Example manifest
#[cfg(feature = "examples")]
pub fn example_manifest() -> PackageManifest {
    let mut manifest = PackageManifest::new("dev.syro.example", "Example App", "1.0.0")
        .description("An example Syro OS application")
        .author("Syro OS Team")
        .license("MIT")
        .package_type(PackageType::Application)
        .architecture(PackageArchitecture::X86_64)
        .category(PackageCategory::Development)
        .required_feature("gui");

    // Add dependencies
    manifest = manifest.dependency(PackageDependency {
        id: "dev.syro.core".to_string(),
        version: "1.0.0".to_string(),
        constraint: DependencyConstraint::Compatible,
        optional: false,
    });

    // Add entries
    manifest = manifest.entry(PackageEntry {
        source: "target/release/example".to_string(),
        destination: "bin/example".to_string(),
        permissions: 0o755,
        entry_type: PackageEntryType::File,
    });

    manifest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manifest_creation() {
        let manifest = PackageManifest::new("test.pkg", "Test Package", "1.0.0")
            .description("A test package")
            .author("Test Author")
            .license("MIT");

        assert_eq!(manifest.id, "test.pkg");
        assert_eq!(manifest.name, "Test Package");
        assert_eq!(manifest.version, "1.0.0");
        assert_eq!(manifest.description, "A test package");
        assert_eq!(manifest.author, "Test Author");
        assert_eq!(manifest.license, "MIT");
    }

    #[test]
    fn test_valid_version() {
        let manifest = PackageManifest::new("test.pkg", "Test", "1.0.0");

        assert!(manifest.is_valid_version("1.0.0"));
        assert!(manifest.is_valid_version("2.3.4"));
        assert!(!manifest.is_valid_version("1.0"));
        assert!(!manifest.is_valid_version("1.0.0-alpha"));
        assert!(!manifest.is_valid_version("1.0.0.0"));
    }

    #[test]
    fn test_manifest_serialization() {
        let manifest = PackageManifest::new("test.pkg", "Test", "1.0.0")
            .description("Test description")
            .author("Test Author");

        let toml = manifest.to_toml().unwrap();
        let parsed = PackageManifest::from_toml(&toml).unwrap();

        assert_eq!(parsed.id, manifest.id);
        assert_eq!(parsed.name, manifest.name);
        assert_eq!(parsed.description, manifest.description);
        assert_eq!(parsed.author, manifest.author);
    }

    #[test]
    fn test_package_metadata() {
        let mut metadata = PackageMetadata::default();
        metadata.set("key1", "value1");
        metadata.set("key2", "value2");

        assert_eq!(metadata.get("key1"), Some("value1"));
        assert_eq!(metadata.get("key2"), Some("value2"));
        assert_eq!(metadata.get("key3"), None);
    }
}