//! Permission management service for the browser

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;
use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;

/// Permission type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionType {
    /// Camera access
    Camera,
    /// Microphone access
    Microphone,
    /// Location access
    Location,
    /// Notifications
    Notifications,
    /// Clipboard access
    Clipboard,
    /// Storage access (local/session)
    Storage,
    /// Popup windows
    Popups,
    /// Fullscreen mode
    Fullscreen,
    /// Autoplay media
    Autoplay,
    /// Device sensors (accelerometer, etc.)
    Sensors,
    /// Payment API
    Payment,
    /// Custom permission
    Custom(u32),
}

impl PermissionType {
    /// Get the permission type as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Camera => "camera",
            Self::Microphone => "microphone",
            Self::Location => "location",
            Self::Notifications => "notifications",
            Self::Clipboard => "clipboard",
            Self::Storage => "storage",
            Self::Popups => "popups",
            Self::Fullscreen => "fullscreen",
            Self::Autoplay => "autoplay",
            Self::Sensors => "sensors",
            Self::Payment => "payment",
            Self::Custom(_) => "custom",
        }
    }

    /// Get the description of the permission
    pub fn description(&self) -> &'static str {
        match self {
            Self::Camera => "Access the camera",
            Self::Microphone => "Access the microphone",
            Self::Location => "Access your location",
            Self::Notifications => "Show notifications",
            Self::Clipboard => "Access the clipboard",
            Self::Storage => "Store data locally",
            Self::Popups => "Open popup windows",
            Self::Fullscreen => "Enter fullscreen mode",
            Self::Autoplay => "Autoplay media content",
            Self::Sensors => "Access device sensors",
            Self::Payment => "Process payments",
            Self::Custom(_) => "Custom permission",
        }
    }

    /// Get the permission level (risk level)
    pub fn level(&self) -> PermissionLevel {
        match self {
            Self::Camera => PermissionLevel::High,
            Self::Microphone => PermissionLevel::High,
            Self::Location => PermissionLevel::High,
            Self::Notifications => PermissionLevel::Medium,
            Self::Clipboard => PermissionLevel::Medium,
            Self::Storage => PermissionLevel::Low,
            Self::Popups => PermissionLevel::Medium,
            Self::Fullscreen => PermissionLevel::Medium,
            Self::Autoplay => PermissionLevel::Low,
            Self::Sensors => PermissionLevel::Medium,
            Self::Payment => PermissionLevel::Critical,
            Self::Custom(_) => PermissionLevel::Medium,
        }
    }
}

/// Permission level (risk level)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PermissionLevel {
    /// Low risk
    Low,
    /// Medium risk
    Medium,
    /// High risk
    High,
    /// Critical risk
    Critical,
}

impl PermissionLevel {
    /// Get the level as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

/// Permission status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionStatus {
    /// Permission is granted
    Granted,
    /// Permission is denied
    Denied,
    /// Permission is pending (user hasn't decided)
    Pending,
    /// Permission is not set (ask the user)
    NotSet,
}

impl PermissionStatus {
    /// Get the status as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Granted => "granted",
            Self::Denied => "denied",
            Self::Pending => "pending",
            Self::NotSet => "not_set",
        }
    }

    /// Check if the permission is granted
    pub fn is_granted(&self) -> bool {
        matches!(self, Self::Granted)
    }

    /// Check if the permission is denied
    pub fn is_denied(&self) -> bool {
        matches!(self, Self::Denied)
    }
}

/// Permission entry
#[derive(Debug, Clone)]
pub struct Permission {
    /// Permission type
    pub perm_type: PermissionType,
    /// Permission status
    pub status: PermissionStatus,
    /// Timestamp when the permission was set
    pub timestamp: u64,
    /// Whether the permission is temporary (session-only)
    pub temporary: bool,
}

impl Permission {
    /// Create a new permission entry
    pub fn new(perm_type: PermissionType, status: PermissionStatus) -> Self {
        Self {
            perm_type,
            status,
            timestamp: crate::syscall::user::clock_get(0).unwrap_or(0),
            temporary: false,
        }
    }

    /// Set the permission as temporary
    pub fn temporary(mut self) -> Self {
        self.temporary = true;
        self
    }
}

/// Site permissions
#[derive(Debug, Clone)]
pub struct SitePermissions {
    /// Site URL
    pub url: String,
    /// Permissions map
    pub permissions: BTreeMap<PermissionType, Permission>,
}

impl SitePermissions {
    /// Create a new site permissions entry
    pub fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            permissions: BTreeMap::new(),
        }
    }

    /// Get a permission
    pub fn get(&self, perm_type: PermissionType) -> PermissionStatus {
        self.permissions
            .get(&perm_type)
            .map(|p| p.status)
            .unwrap_or(PermissionStatus::NotSet)
    }

    /// Set a permission
    pub fn set(&mut self, perm_type: PermissionType, status: PermissionStatus) {
        let perm = Permission::new(perm_type, status);
        self.permissions.insert(perm_type, perm);
    }

    /// Remove a permission
    pub fn remove(&mut self, perm_type: PermissionType) {
        self.permissions.remove(&perm_type);
    }

    /// Clear all permissions
    pub fn clear(&mut self) {
        self.permissions.clear();
    }
}

/// Permission service
pub struct PermissionService {
    /// Site permissions
    sites: Mutex<BTreeMap<String, SitePermissions>>,
    /// Initialized flag
    initialized: AtomicBool,
}

impl PermissionService {
    /// Create a new permission service
    pub const fn new() -> Self {
        Self {
            sites: Mutex::new(BTreeMap::new()),
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the permission service
    pub fn init(&self) {
        if self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Load permissions from disk
        self.load_permissions();

        self.initialized.store(true, Ordering::Release);
        log::debug!("Permission service initialized");
    }

    /// Shutdown the permission service
    pub fn shutdown(&self) {
        if !self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Save permissions to disk
        self.save_permissions();

        self.initialized.store(false, Ordering::Release);
        log::debug!("Permission service shutdown");
    }

    /// Normalize a URL (extract domain)
    fn normalize_url(&self, url: &str) -> String {
        // TODO: Parse URL and extract domain
        // For now, just return the URL as-is
        url.to_string()
    }

    /// Get site permissions
    fn get_site(&self, url: &str) -> SitePermissions {
        let normalized = self.normalize_url(url);
        let mut sites = self.sites.lock();
        sites
            .entry(normalized.clone())
            .or_insert_with(|| SitePermissions::new(&normalized))
            .clone()
    }

    /// Get site permissions (mutable)
    fn get_site_mut(&self, url: &str) -> &mut SitePermissions {
        let normalized = self.normalize_url(url);
        let mut sites = self.sites.lock();
        sites
            .entry(normalized.clone())
            .or_insert_with(|| SitePermissions::new(&normalized))
    }

    /// Check a permission
    pub fn check_permission(&self, url: &str, perm_type: PermissionType) -> PermissionStatus {
        let site = self.get_site(url);
        site.get(perm_type)
    }

    /// Request a permission (show prompt if not set)
    pub fn request_permission(&self, url: &str, perm_type: PermissionType) -> PermissionStatus {
        let current = self.check_permission(url, perm_type);

        match current {
            PermissionStatus::Granted => return PermissionStatus::Granted,
            PermissionStatus::Denied => return PermissionStatus::Denied,
            PermissionStatus::Pending => return PermissionStatus::Pending,
            PermissionStatus::NotSet => {
                // Show permission prompt
                // TODO: Show UI prompt
                log::debug!("Showing permission prompt for {}: {}", url, perm_type.as_str());

                // For now, default to asking (Pending)
                // In a real implementation, this would wait for user response
                PermissionStatus::Pending
            }
        }
    }

    /// Grant a permission
    pub fn grant_permission(&self, url: &str, perm_type: PermissionType) {
        let site = self.get_site_mut(url);
        site.set(perm_type, PermissionStatus::Granted);
        log::debug!("Granted permission {} for {}", perm_type.as_str(), url);
    }

    /// Deny a permission
    pub fn deny_permission(&self, url: &str, perm_type: PermissionType) {
        let site = self.get_site_mut(url);
        site.set(perm_type, PermissionStatus::Denied);
        log::debug!("Denied permission {} for {}", perm_type.as_str(), url);
    }

    /// Reset a permission (back to NotSet)
    pub fn reset_permission(&self, url: &str, perm_type: PermissionType) {
        let site = self.get_site_mut(url);
        site.remove(perm_type);
        log::debug!("Reset permission {} for {}", perm_type.as_str(), url);
    }

    /// Reset all permissions for a site
    pub fn reset_all(&self, url: &str) {
        let site = self.get_site_mut(url);
        site.clear();
        log::debug!("Reset all permissions for {}", url);
    }

    /// Get all site permissions
    pub fn get_all_sites(&self) -> Vec<SitePermissions> {
        let sites = self.sites.lock();
        sites.values().cloned().collect()
    }

    /// Get all permissions for a site
    pub fn get_site_permissions(&self, url: &str) -> Vec<(PermissionType, PermissionStatus)> {
        let site = self.get_site(url);
        site.permissions
            .iter()
            .map(|(k, v)| (*k, v.status))
            .collect()
    }

    /// Check if the service is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }

    /// Load permissions from disk
    fn load_permissions(&self) {
        // TODO: Load from ~/.config/syro-browser/permissions.json
        log::debug!("Loading permissions");
    }

    /// Save permissions to disk
    fn save_permissions(&self) {
        // TODO: Save to ~/.config/syro-browser/permissions.json
        log::debug!("Saving permissions");
    }

    /// Grant a temporary permission (session-only)
    pub fn grant_temporary(&self, url: &str, perm_type: PermissionType) {
        let site = self.get_site_mut(url);
        let mut perm = Permission::new(perm_type, PermissionStatus::Granted);
        perm.temporary = true;
        site.permissions.insert(perm_type, perm);
        log::debug!("Granted temporary permission {} for {}", perm_type.as_str(), url);
    }

    /// Check if a permission is temporary
    pub fn is_temporary(&self, url: &str, perm_type: PermissionType) -> bool {
        let site = self.get_site(url);
        site.permissions
            .get(&perm_type)
            .map(|p| p.temporary)
            .unwrap_or(false)
    }

    /// Clear temporary permissions
    pub fn clear_temporary(&self, url: &str) {
        let site = self.get_site_mut(url);
        site.permissions.retain(|_, p| !p.temporary);
        log::debug!("Cleared temporary permissions for {}", url);
    }
}

impl Default for PermissionService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permission_service() {
        let service = PermissionService::new();
        service.init();

        let url = "https://example.com";

        // Initially not set
        let status = service.check_permission(url, PermissionType::Camera);
        assert_eq!(status, PermissionStatus::NotSet);

        // Grant permission
        service.grant_permission(url, PermissionType::Camera);
        let status = service.check_permission(url, PermissionType::Camera);
        assert_eq!(status, PermissionStatus::Granted);

        // Deny permission
        service.deny_permission(url, PermissionType::Microphone);
        let status = service.check_permission(url, PermissionType::Microphone);
        assert_eq!(status, PermissionStatus::Denied);

        // Reset permission
        service.reset_permission(url, PermissionType::Camera);
        let status = service.check_permission(url, PermissionType::Camera);
        assert_eq!(status, PermissionStatus::NotSet);

        service.shutdown();
    }

    #[test]
    fn test_permission_levels() {
        assert_eq!(PermissionType::Camera.level(), PermissionLevel::High);
        assert_eq!(PermissionType::Storage.level(), PermissionLevel::Low);
        assert_eq!(PermissionType::Payment.level(), PermissionLevel::Critical);
    }
}