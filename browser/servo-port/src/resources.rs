//! Resource management for the Servo port
//!
//! This module manages resources required by Servo including:
//! - Fonts
//! - CSS files
//! - JavaScript files
//! - HTML templates
//! - Images and icons

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

/// Resource type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    /// Font file
    Font,
    /// CSS file
    Css,
    /// JavaScript file
    JavaScript,
    /// HTML file
    Html,
    /// Image file
    Image,
    /// Icon file
    Icon,
    /// Configuration file
    Config,
    /// Other resource
    Other,
}

impl ResourceType {
    /// Get the resource type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Font => "font",
            Self::Css => "css",
            Self::JavaScript => "js",
            Self::Html => "html",
            Self::Image => "image",
            Self::Icon => "icon",
            Self::Config => "config",
            Self::Other => "other",
        }
    }

    /// Get the file extension for the resource type
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Font => "ttf",
            Self::Css => "css",
            Self::JavaScript => "js",
            Self::Html => "html",
            Self::Image => "png",
            Self::Icon => "png",
            Self::Config => "toml",
            Self::Other => "bin",
        }
    }
}

/// Resource entry
#[derive(Debug, Clone)]
pub struct ResourceEntry {
    /// Resource name
    pub name: String,
    /// Resource type
    pub resource_type: ResourceType,
    /// Resource data
    pub data: Vec<u8>,
    /// Resource path
    pub path: Option<String>,
}

impl ResourceEntry {
    /// Create a new resource entry
    pub fn new(name: &str, resource_type: ResourceType, data: Vec<u8>) -> Self {
        Self {
            name: name.to_string(),
            resource_type,
            data,
            path: None,
        }
    }

    /// Set the resource path
    pub fn with_path(mut self, path: &str) -> Self {
        self.path = Some(path.to_string());
        self
    }

    /// Get the resource size
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// Check if the resource is empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// Resource manager for Servo
pub struct ResourceManager {
    /// Resources
    resources: spin::Mutex<alloc::collections::BTreeMap<String, ResourceEntry>>,
    /// Resource directories
    directories: spin::Mutex<Vec<String>>,
    /// Initialized flag
    initialized: AtomicBool,
}

impl ResourceManager {
    /// Create a new resource manager
    pub const fn new() -> Self {
        Self {
            resources: spin::Mutex::new(alloc::collections::BTreeMap::new()),
            directories: spin::Mutex::new(Vec::new()),
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the resource manager
    pub fn init(&self) {
        if self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Add default resource directories
        let mut dirs = self.directories.lock();
        dirs.push("/usr/share/syro-browser/resources".to_string());
        dirs.push("/usr/lib/servo/resources".to_string());

        // Load default resources
        self.load_default_resources();

        self.initialized.store(true, Ordering::Release);
        log::debug!("Resource manager initialized");
    }

    /// Shutdown the resource manager
    pub fn shutdown(&self) {
        if !self.initialized.load(Ordering::Acquire) {
            return;
        }

        self.resources.lock().clear();
        self.initialized.store(false, Ordering::Release);
        log::debug!("Resource manager shutdown");
    }

    /// Load default resources
    fn load_default_resources(&self) {
        // These would normally be loaded from files
        // For now, we create minimal placeholder resources

        // Add default CSS
        let css = include_bytes!("resources/default.css");
        let css_entry = ResourceEntry::new(
            "default",
            ResourceType::Css,
            css.to_vec(),
        );
        self.add_resource(css_entry);

        // Add default HTML for error pages
        let error_html = include_bytes!("resources/error.html");
        let error_entry = ResourceEntry::new(
            "error",
            ResourceType::Html,
            error_html.to_vec(),
        );
        self.add_resource(error_entry);

        // Add default favicon
        let favicon = include_bytes!("resources/favicon.png");
        let favicon_entry = ResourceEntry::new(
            "favicon",
            ResourceType::Icon,
            favicon.to_vec(),
        );
        self.add_resource(favicon_entry);

        log::debug!("Loaded default resources");
    }

    /// Add a resource
    pub fn add_resource(&self, entry: ResourceEntry) {
        let mut resources = self.resources.lock();
        resources.insert(entry.name.clone(), entry);
    }

    /// Get a resource by name
    pub fn get_resource(&self, name: &str) -> Option<ResourceEntry> {
        let resources = self.resources.lock();
        resources.get(name).cloned()
    }

    /// Get a resource by name and type
    pub fn get_resource_by_type(&self, name: &str, resource_type: ResourceType) -> Option<ResourceEntry> {
        let resources = self.resources.lock();
        resources.get(name)
            .filter(|e| e.resource_type == resource_type)
            .cloned()
    }

    /// Remove a resource
    pub fn remove_resource(&self, name: &str) -> Option<ResourceEntry> {
        let mut resources = self.resources.lock();
        resources.remove(name)
    }

    /// Add a resource directory
    pub fn add_directory(&self, path: &str) {
        let mut dirs = self.directories.lock();
        dirs.push(path.to_string());
    }

    /// Get all resource directories
    pub fn directories(&self) -> Vec<String> {
        self.directories.lock().clone()
    }

    /// Load resources from a directory
    pub fn load_directory(&self, path: &str) -> Result<usize, &'static str> {
        // TODO: Implement loading resources from filesystem
        // This would read files from the given directory and add them as resources
        // For now, just return success
        log::debug!("Loading resources from directory: {}", path);
        Ok(0)
    }

    /// Check if a resource exists
    pub fn exists(&self, name: &str) -> bool {
        let resources = self.resources.lock();
        resources.contains_key(name)
    }

    /// Get all resource names
    pub fn resource_names(&self) -> Vec<String> {
        let resources = self.resources.lock();
        resources.keys().cloned().collect()
    }

    /// Get resources by type
    pub fn resources_by_type(&self, resource_type: ResourceType) -> Vec<ResourceEntry> {
        let resources = self.resources.lock();
        resources
            .values()
            .filter(|e| e.resource_type == resource_type)
            .cloned()
            .collect()
    }

    /// Get the total size of all resources
    pub fn total_size(&self) -> usize {
        let resources = self.resources.lock();
        resources.values().map(|e| e.size()).sum()
    }

    /// Get the number of resources
    pub fn count(&self) -> usize {
        let resources = self.resources.lock();
        resources.len()
    }

    /// Clear all resources
    pub fn clear(&self) {
        self.resources.lock().clear();
    }
}

impl Default for ResourceManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Global resource manager
static RESOURCE_MANAGER: ResourceManager = ResourceManager::new();

/// Initialize the resource manager
pub fn init() {
    RESOURCE_MANAGER.init();
}

/// Shutdown the resource manager
pub fn shutdown() {
    RESOURCE_MANAGER.shutdown();
}

/// Get a resource by name
pub fn get_resource(name: &str) -> Option<ResourceEntry> {
    RESOURCE_MANAGER.get_resource(name)
}

/// Get a resource by name and type
pub fn get_resource_by_type(name: &str, resource_type: ResourceType) -> Option<ResourceEntry> {
    RESOURCE_MANAGER.get_resource_by_type(name, resource_type)
}

/// Add a resource
pub fn add_resource(entry: ResourceEntry) {
    RESOURCE_MANAGER.add_resource(entry);
}

/// Add a resource directory
pub fn add_directory(path: &str) {
    RESOURCE_MANAGER.add_directory(path);
}

/// Load resources from a directory
pub fn load_directory(path: &str) -> Result<usize, &'static str> {
    RESOURCE_MANAGER.load_directory(path)
}

/// Check if a resource exists
pub fn exists(name: &str) -> bool {
    RESOURCE_MANAGER.exists(name)
}

/// Get all resource names
pub fn resource_names() -> Vec<String> {
    RESOURCE_MANAGER.resource_names()
}

/// Get the total size of all resources
pub fn total_size() -> usize {
    RESOURCE_MANAGER.total_size()
}

/// Get the number of resources
pub fn count() -> usize {
    RESOURCE_MANAGER.count()
}

/// Clear all resources
pub fn clear() {
    RESOURCE_MANAGER.clear();
}

/// Convert ResourceType to string
impl core::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_manager() {
        let manager = ResourceManager::new();
        
        // Add a resource
        let data = vec![1, 2, 3, 4];
        let entry = ResourceEntry::new("test", ResourceType::Other, data);
        manager.add_resource(entry);

        // Get the resource
        let result = manager.get_resource("test");
        assert!(result.is_some());
        assert_eq!(result.unwrap().size(), 4);

        // Remove the resource
        let removed = manager.remove_resource("test");
        assert!(removed.is_some());

        // Check it's gone
        let result = manager.get_resource("test");
        assert!(result.is_none());
    }

    #[test]
    fn test_resource_type() {
        assert_eq!(ResourceType::Font.as_str(), "font");
        assert_eq!(ResourceType::Css.as_str(), "css");
        assert_eq!(ResourceType::Html.as_str(), "html");
        assert_eq!(ResourceType::Font.extension(), "ttf");
        assert_eq!(ResourceType::Css.extension(), "css");
    }
}