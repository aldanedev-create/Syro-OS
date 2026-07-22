//! PWA (Progressive Web App) management for the browser
//!
//! This module handles:
//! - PWA manifest parsing
//! - PWA installation
//! - Isolated storage for PWAs
//! - Permission restrictions
//! - Package integration (.syropkg generation)

#[cfg(feature = "pwa")]
use alloc::string::String;
#[cfg(feature = "pwa")]
use alloc::vec::Vec;
#[cfg(feature = "pwa")]
use alloc::collections::BTreeMap;
#[cfg(feature = "pwa")]
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "pwa")]
use spin::Mutex;

#[cfg(feature = "pwa")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "pwa")]
/// PWA manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PwaManifest {
    /// App name
    pub name: String,
    /// Short name
    pub short_name: String,
    /// Description
    pub description: Option<String>,
    /// Start URL
    pub start_url: String,
    /// Display mode
    pub display: PwaDisplay,
    /// Background color
    pub background_color: Option<String>,
    /// Theme color
    pub theme_color: Option<String>,
    /// Icons
    pub icons: Vec<PwaIcon>,
    /// Screenshots
    pub screenshots: Vec<PwaScreenshot>,
    /// Categories
    pub categories: Vec<String>,
    /// Related applications
    pub related_applications: Vec<PwaRelatedApp>,
    /// Scope
    pub scope: Option<String>,
    /// Share target
    pub share_target: Option<PwaShareTarget>,
}

#[cfg(feature = "pwa")]
/// PWA display mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PwaDisplay {
    /// Fullscreen
    Fullscreen,
    /// Standalone
    Standalone,
    /// Minimal UI
    MinimalUi,
    /// Browser UI
    Browser,
}

#[cfg(feature = "pwa")]
/// PWA icon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PwaIcon {
    /// Icon URL
    pub src: String,
    /// Sizes (e.g., "192x192")
    pub sizes: String,
    /// Type (e.g., "image/png")
    #[serde(rename = "type")]
    pub icon_type: String,
    /// Purpose (e.g., "any", "maskable")
    pub purpose: Option<String>,
}

#[cfg(feature = "pwa")]
/// PWA screenshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PwaScreenshot {
    /// Screenshot URL
    pub src: String,
    /// Sizes
    pub sizes: String,
    /// Type
    #[serde(rename = "type")]
    pub screenshot_type: String,
}

#[cfg(feature = "pwa")]
/// PWA related application
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PwaRelatedApp {
    /// Platform
    pub platform: String,
    /// URL
    pub url: Option<String>,
    /// ID
    pub id: Option<String>,
}

#[cfg(feature = "pwa")]
/// PWA share target
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PwaShareTarget {
    /// Action URL
    pub action: String,
    /// Method (GET, POST)
    pub method: String,
    /// Enctype (application/x-www-form-urlencoded, multipart/form-data)
    pub enctype: String,
    /// Share target params
    pub params: PwaShareParams,
}

#[cfg(feature = "pwa")]
/// PWA share target params
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PwaShareParams {
    /// Title
    pub title: Option<String>,
    /// Text
    pub text: Option<String>,
    /// URL
    pub url: Option<String>,
    /// Files (e.g., ["*/*"])
    pub files: Option<Vec<String>>,
}

#[cfg(feature = "pwa")]
/// PWA installation information
#[derive(Debug, Clone)]
pub struct PwaInstallInfo {
    /// App ID
    pub app_id: String,
    /// App name
    pub name: String,
    /// Version
    pub version: String,
    /// Install path
    pub install_path: String,
    /// Data path (isolated storage)
    pub data_path: String,
    /// Permissions requested
    pub permissions: Vec<String>,
    /// Installation timestamp
    pub timestamp: u64,
}

#[cfg(feature = "pwa")]
/// PWA storage (isolated storage per app)
pub struct PwaStorage {
    /// App ID
    app_id: String,
    /// Data path
    data_path: String,
    /// Storage data
    data: Mutex<BTreeMap<String, Vec<u8>>>,
}

#[cfg(feature = "pwa")]
impl PwaStorage {
    /// Create a new PWA storage
    pub fn new(app_id: &str, data_path: &str) -> Self {
        Self {
            app_id: app_id.to_string(),
            data_path: data_path.to_string(),
            data: Mutex::new(BTreeMap::new()),
        }
    }

    /// Get data from storage
    pub fn get(&self, key: &str) -> Option<Vec<u8>> {
        let data = self.data.lock();
        data.get(key).cloned()
    }

    /// Set data in storage
    pub fn set(&self, key: &str, value: Vec<u8>) {
        let mut data = self.data.lock();
        data.insert(key.to_string(), value);
    }

    /// Remove data from storage
    pub fn remove(&self, key: &str) -> Option<Vec<u8>> {
        let mut data = self.data.lock();
        data.remove(key)
    }

    /// Clear all data
    pub fn clear(&self) {
        let mut data = self.data.lock();
        data.clear();
    }

    /// Get all keys
    pub fn keys(&self) -> Vec<String> {
        let data = self.data.lock();
        data.keys().cloned().collect()
    }

    /// Check if a key exists
    pub fn exists(&self, key: &str) -> bool {
        let data = self.data.lock();
        data.contains_key(key)
    }

    /// Get the storage size
    pub fn size(&self) -> usize {
        let data = self.data.lock();
        data.values().map(|v| v.len()).sum()
    }
}

#[cfg(feature = "pwa")]
/// PWA service
pub struct PwaService {
    /// Installed PWAs
    installed: Mutex<BTreeMap<String, PwaInstallInfo>>,
    /// PWA storage instances
    storage: Mutex<BTreeMap<String, PwaStorage>>,
    /// Initialized flag
    initialized: AtomicBool,
}

#[cfg(feature = "pwa")]
impl PwaService {
    /// Create a new PWA service
    pub const fn new() -> Self {
        Self {
            installed: Mutex::new(BTreeMap::new()),
            storage: Mutex::new(BTreeMap::new()),
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the PWA service
    pub fn init(&self) {
        if self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Load installed PWAs from disk
        self.load_installed();

        self.initialized.store(true, Ordering::Release);
        log::debug!("PWA service initialized");
    }

    /// Shutdown the PWA service
    pub fn shutdown(&self) {
        if !self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Save installed PWAs
        self.save_installed();

        self.initialized.store(false, Ordering::Release);
        log::debug!("PWA service shutdown");
    }

    /// Parse a PWA manifest from JSON
    pub fn parse_manifest(&self, json: &str) -> Result<PwaManifest, &'static str> {
        serde_json::from_str(json)
            .map_err(|_| "Invalid manifest format")
    }

    /// Install a PWA from a manifest
    pub fn install_pwa(&self, manifest: &PwaManifest, base_url: &str) -> Result<PwaInstallInfo, &'static str> {
        // Generate app ID from name and URL
        let app_id = format!("{}.{}", 
            manifest.name.to_lowercase().replace(' ', "-"),
            base_url.replace("https://", "").replace("http://", "").replace('/', "-")
        );

        // Create install path
        let install_path = format!("/apps/{}", app_id);
        let data_path = format!("/apps/{}/data", app_id);

        // Create install info
        let install_info = PwaInstallInfo {
            app_id: app_id.clone(),
            name: manifest.name.clone(),
            version: "1.0.0".to_string(),
            install_path,
            data_path: data_path.clone(),
            permissions: self.detect_permissions(manifest),
            timestamp: crate::syscall::user::clock_get(0).unwrap_or(0),
        };

        // Store install info
        let mut installed = self.installed.lock();
        installed.insert(app_id.clone(), install_info.clone());

        // Create isolated storage
        let storage = PwaStorage::new(&app_id, &data_path);
        let mut storage_map = self.storage.lock();
        storage_map.insert(app_id, storage);

        log::debug!("Installed PWA: {}", manifest.name);

        // TODO: Generate .syropkg package
        // TODO: Register with package service
        // TODO: Add to launcher

        Ok(install_info)
    }

    /// Uninstall a PWA
    pub fn uninstall_pwa(&self, app_id: &str) -> Result<(), &'static str> {
        let mut installed = self.installed.lock();
        if installed.remove(app_id).is_some() {
            let mut storage = self.storage.lock();
            storage.remove(app_id);
            log::debug!("Uninstalled PWA: {}", app_id);
            Ok(())
        } else {
            Err("PWA not found")
        }
    }

    /// Detect permissions needed by the PWA
    fn detect_permissions(&self, manifest: &PwaManifest) -> Vec<String> {
        let mut perms = Vec::new();

        // Detect based on manifest features
        if manifest.share_target.is_some() {
            perms.push("share".to_string());
        }

        if manifest.categories.contains(&"social".to_string()) {
            perms.push("network".to_string());
        }

        // TODO: Detect more permissions from manifest

        perms
    }

    /// Get installed PWA
    pub fn get_installed(&self, app_id: &str) -> Option<PwaInstallInfo> {
        let installed = self.installed.lock();
        installed.get(app_id).cloned()
    }

    /// List all installed PWAs
    pub fn list_installed(&self) -> Vec<PwaInstallInfo> {
        let installed = self.installed.lock();
        installed.values().cloned().collect()
    }

    /// Get storage for a PWA
    pub fn get_storage(&self, app_id: &str) -> Option<PwaStorage> {
        let storage = self.storage.lock();
        storage.get(app_id).cloned()
    }

    /// Set a permission for a PWA
    pub fn set_permission(&self, app_id: &str, permission: &str, granted: bool) -> Result<(), &'static str> {
        let mut installed = self.installed.lock();
        if let Some(info) = installed.get_mut(app_id) {
            if granted {
                if !info.permissions.contains(&permission.to_string()) {
                    info.permissions.push(permission.to_string());
                }
            } else {
                info.permissions.retain(|p| p != permission);
            }
            log::debug!("Set permission {} for PWA {}: {}", permission, app_id, granted);
            Ok(())
        } else {
            Err("PWA not found")
        }
    }

    /// Check if a PWA has a permission
    pub fn has_permission(&self, app_id: &str, permission: &str) -> bool {
        let installed = self.installed.lock();
        installed
            .get(app_id)
            .map(|info| info.permissions.contains(&permission.to_string()))
            .unwrap_or(false)
    }

    /// Generate a .syropkg package from a PWA
    pub fn generate_package(&self, app_id: &str) -> Result<Vec<u8>, &'static str> {
        let installed = self.installed.lock();
        let info = installed.get(app_id).ok_or("PWA not found")?;

        // TODO: Actually generate the .syropkg package
        // This would include:
        // - manifest.toml
        // - permissions.toml
        // - signatures/
        // - bin/ (if any)
        // - resources/
        // - icons/
        // - licenses/

        log::debug!("Generating package for PWA: {}", info.name);
        Ok(Vec::new())
    }

    /// Load installed PWAs from disk
    fn load_installed(&self) {
        // TODO: Load from ~/.config/syro-browser/pwas.json
        log::debug!("Loading installed PWAs");
    }

    /// Save installed PWAs to disk
    fn save_installed(&self) {
        // TODO: Save to ~/.config/syro-browser/pwas.json
        log::debug!("Saving installed PWAs");
    }

    /// Check if the service is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }

    /// Create a PWA package for integration with package service
    pub fn create_package_for_install(&self, app_id: &str) -> Result<String, &'static str> {
        let installed = self.installed.lock();
        let info = installed.get(app_id).ok_or("PWA not found")?;

        // TODO: Create package and return path
        let package_path = format!("/tmp/{}.syropkg", app_id);
        log::debug!("Created package for PWA: {} at {}", info.name, package_path);

        // TODO: Call package service to install
        // syro_package_service::install_package(&package_path);

        Ok(package_path)
    }
}

#[cfg(feature = "pwa")]
impl Default for PwaService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(feature = "pwa"))]
/// PWA service stub (when PWA feature is disabled)
pub struct PwaService;

#[cfg(not(feature = "pwa"))]
impl PwaService {
    pub fn new() -> Self {
        Self
    }

    pub fn init(&self) {}
    pub fn shutdown(&self) {}
    pub fn is_initialized(&self) -> bool { false }
}

#[cfg(test)]
#[cfg(feature = "pwa")]
mod tests {
    use super::*;

    #[test]
    fn test_pwa_manifest_parse() {
        let json = r#"{
            "name": "Test App",
            "short_name": "Test",
            "description": "A test PWA",
            "start_url": "/",
            "display": "standalone",
            "icons": [
                {
                    "src": "icon.png",
                    "sizes": "192x192",
                    "type": "image/png"
                }
            ],
            "categories": ["utility"]
        }"#;

        let service = PwaService::new();
        let manifest = service.parse_manifest(json).unwrap();
        assert_eq!(manifest.name, "Test App");
        assert_eq!(manifest.short_name, "Test");
        assert_eq!(manifest.display, PwaDisplay::Standalone);
        assert_eq!(manifest.icons.len(), 1);
    }

    #[test]
    fn test_pwa_install() {
        let service = PwaService::new();
        service.init();

        let json = r#"{
            "name": "Test App",
            "short_name": "Test",
            "start_url": "/",
            "display": "standalone",
            "icons": []
        }"#;

        let manifest = service.parse_manifest(json).unwrap();
        let result = service.install_pwa(&manifest, "https://example.com");
        assert!(result.is_ok());

        let info = result.unwrap();
        assert_eq!(info.name, "Test App");

        service.shutdown();
    }

    #[test]
    fn test_pwa_storage() {
        let storage = PwaStorage::new("test-app", "/apps/test-app/data");
        assert!(storage.get("test").is_none());

        storage.set("test".to_string(), vec![1, 2, 3]);
        assert_eq!(storage.get("test"), Some(vec![1, 2, 3]));

        storage.remove("test");
        assert!(storage.get("test").is_none());
    }
}