//! Download management service for the browser

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use core::cell::RefCell;
use spin::Mutex;

use crate::BROWSER_SERVICES_VERSION;

/// Download ID type
pub type DownloadId = u64;

/// Download status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadStatus {
    /// Download is pending (waiting to start)
    Pending,
    /// Download is in progress
    Downloading,
    /// Download is paused
    Paused,
    /// Download is completed
    Completed,
    /// Download failed
    Failed,
    /// Download was cancelled
    Cancelled,
}

impl DownloadStatus {
    /// Get the status as a string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Downloading => "downloading",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    /// Check if the download is active
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Pending | Self::Downloading | Self::Paused)
    }

    /// Check if the download is finished
    pub fn is_finished(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// Download entry
#[derive(Debug, Clone)]
pub struct DownloadEntry {
    /// Download ID
    pub id: DownloadId,
    /// Source URL
    pub url: String,
    /// Destination path
    pub path: String,
    /// File name
    pub filename: String,
    /// MIME type
    pub mime_type: String,
    /// Total size in bytes
    pub total_size: u64,
    /// Downloaded size in bytes
    pub downloaded_size: u64,
    /// Download status
    pub status: DownloadStatus,
    /// Start time
    pub start_time: u64,
    /// End time (if finished)
    pub end_time: Option<u64>,
    /// Speed in bytes per second
    pub speed: u64,
    /// Error message (if failed)
    pub error: Option<String>,
    /// Resume supported
    pub resume_supported: bool,
}

impl DownloadEntry {
    /// Create a new download entry
    pub fn new(id: DownloadId, url: &str, path: &str) -> Self {
        let filename = path.split('/').last().unwrap_or("download").to_string();
        Self {
            id,
            url: url.to_string(),
            path: path.to_string(),
            filename,
            mime_type: "application/octet-stream".to_string(),
            total_size: 0,
            downloaded_size: 0,
            status: DownloadStatus::Pending,
            start_time: 0,
            end_time: None,
            speed: 0,
            error: None,
            resume_supported: false,
        }
    }

    /// Get the progress percentage (0-100)
    pub fn progress(&self) -> u8 {
        if self.total_size == 0 {
            return 0;
        }
        ((self.downloaded_size * 100) / self.total_size) as u8
    }

    /// Check if the download is complete
    pub fn is_complete(&self) -> bool {
        self.status == DownloadStatus::Completed
    }
}

/// Download progress
#[derive(Debug, Clone)]
pub struct DownloadProgress {
    /// Download ID
    pub id: DownloadId,
    /// Total size
    pub total: u64,
    /// Downloaded size
    pub downloaded: u64,
    /// Progress percentage (0-100)
    pub percent: u8,
    /// Speed in bytes per second
    pub speed: u64,
    /// Estimated time remaining in seconds
    pub eta: u64,
}

/// Download service
pub struct DownloadService {
    /// Active downloads
    downloads: Mutex<BTreeMap<DownloadId, DownloadEntry>>,
    /// Download history (completed downloads)
    history: Mutex<Vec<DownloadEntry>>,
    /// Next download ID
    next_id: AtomicU64,
    /// Initialized flag
    initialized: AtomicBool,
    /// Maximum history size
    max_history: usize,
}

impl DownloadService {
    /// Create a new download service
    pub const fn new() -> Self {
        Self {
            downloads: Mutex::new(BTreeMap::new()),
            history: Mutex::new(Vec::new()),
            next_id: AtomicU64::new(1),
            initialized: AtomicBool::new(false),
            max_history: 100,
        }
    }

    /// Initialize the download service
    pub fn init(&self) {
        if self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Load download history from disk
        self.load_history();

        self.initialized.store(true, Ordering::Release);
        log::debug!("Download service initialized");
    }

    /// Shutdown the download service
    pub fn shutdown(&self) {
        if !self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Save history
        self.save_history();

        // Cancel active downloads
        let mut downloads = self.downloads.lock();
        for download in downloads.values_mut() {
            if download.status.is_active() {
                download.status = DownloadStatus::Cancelled;
                download.end_time = Some(crate::syscall::user::clock_get(0).unwrap_or(0));
            }
        }

        self.initialized.store(false, Ordering::Release);
        log::debug!("Download service shutdown");
    }

    /// Start a new download
    pub fn start_download(&self, url: &str, path: &str) -> DownloadId {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let mut entry = DownloadEntry::new(id, url, path);
        entry.status = DownloadStatus::Pending;
        entry.start_time = crate::syscall::user::clock_get(0).unwrap_or(0);

        let mut downloads = self.downloads.lock();
        downloads.insert(id, entry);

        log::debug!("Started download: {} -> {}", url, path);
        id
    }

    /// Update download progress
    pub fn update_progress(&self, id: DownloadId, downloaded: u64, total: u64) {
        let mut downloads = self.downloads.lock();
        if let Some(entry) = downloads.get_mut(&id) {
            entry.downloaded_size = downloaded;
            entry.total_size = total;
            entry.status = DownloadStatus::Downloading;

            // Calculate speed
            // TODO: Implement speed calculation
        }
    }

    /// Pause a download
    pub fn pause_download(&self, id: DownloadId) -> Result<(), &'static str> {
        let mut downloads = self.downloads.lock();
        if let Some(entry) = downloads.get_mut(&id) {
            if entry.status == DownloadStatus::Downloading || entry.status == DownloadStatus::Pending {
                entry.status = DownloadStatus::Paused;
                log::debug!("Paused download: {}", id);
                Ok(())
            } else {
                Err("Cannot pause download")
            }
        } else {
            Err("Download not found")
        }
    }

    /// Resume a download
    pub fn resume_download(&self, id: DownloadId) -> Result<(), &'static str> {
        let mut downloads = self.downloads.lock();
        if let Some(entry) = downloads.get_mut(&id) {
            if entry.status == DownloadStatus::Paused {
                entry.status = DownloadStatus::Downloading;
                log::debug!("Resumed download: {}", id);
                Ok(())
            } else {
                Err("Cannot resume download")
            }
        } else {
            Err("Download not found")
        }
    }

    /// Cancel a download
    pub fn cancel_download(&self, id: DownloadId) -> Result<(), &'static str> {
        let mut downloads = self.downloads.lock();
        if let Some(entry) = downloads.get_mut(&id) {
            if entry.status.is_active() {
                entry.status = DownloadStatus::Cancelled;
                entry.end_time = Some(crate::syscall::user::clock_get(0).unwrap_or(0));
                log::debug!("Cancelled download: {}", id);
                Ok(())
            } else {
                Err("Cannot cancel download")
            }
        } else {
            Err("Download not found")
        }
    }

    /// Complete a download
    pub fn complete_download(&self, id: DownloadId) -> Result<(), &'static str> {
        let mut downloads = self.downloads.lock();
        if let Some(entry) = downloads.get_mut(&id) {
            entry.status = DownloadStatus::Completed;
            entry.end_time = Some(crate::syscall::user::clock_get(0).unwrap_or(0));

            // Move to history
            let entry = entry.clone();
            drop(downloads);

            let mut history = self.history.lock();
            if history.len() >= self.max_history {
                history.remove(0);
            }
            history.push(entry);

            // Remove from active downloads
            let mut downloads = self.downloads.lock();
            downloads.remove(&id);

            log::debug!("Completed download: {}", id);
            Ok(())
        } else {
            Err("Download not found")
        }
    }

    /// Fail a download
    pub fn fail_download(&self, id: DownloadId, error: &str) -> Result<(), &'static str> {
        let mut downloads = self.downloads.lock();
        if let Some(entry) = downloads.get_mut(&id) {
            entry.status = DownloadStatus::Failed;
            entry.error = Some(error.to_string());
            entry.end_time = Some(crate::syscall::user::clock_get(0).unwrap_or(0));
            log::debug!("Failed download: {} - {}", id, error);
            Ok(())
        } else {
            Err("Download not found")
        }
    }

    /// Get a download entry by ID
    pub fn get_download(&self, id: DownloadId) -> Option<DownloadEntry> {
        let downloads = self.downloads.lock();
        downloads.get(&id).cloned()
    }

    /// Get download progress
    pub fn get_progress(&self, id: DownloadId) -> Option<DownloadProgress> {
        let downloads = self.downloads.lock();
        if let Some(entry) = downloads.get(&id) {
            Some(DownloadProgress {
                id: entry.id,
                total: entry.total_size,
                downloaded: entry.downloaded_size,
                percent: entry.progress(),
                speed: entry.speed,
                eta: if entry.speed > 0 {
                    (entry.total_size - entry.downloaded_size) / entry.speed
                } else {
                    0
                },
            })
        } else {
            None
        }
    }

    /// Get all active downloads
    pub fn get_active_downloads(&self) -> Vec<DownloadEntry> {
        let downloads = self.downloads.lock();
        downloads.values().cloned().collect()
    }

    /// Get download history
    pub fn get_history(&self) -> Vec<DownloadEntry> {
        let history = self.history.lock();
        history.clone()
    }

    /// Clear download history
    pub fn clear_history(&self) {
        let mut history = self.history.lock();
        history.clear();
    }

    /// Load download history from disk
    fn load_history(&self) {
        // TODO: Load from ~/.config/syro-browser/downloads.json
        log::debug!("Loading download history");
    }

    /// Save download history to disk
    fn save_history(&self) {
        // TODO: Save to ~/.config/syro-browser/downloads.json
        log::debug!("Saving download history");
    }

    /// Check if the service is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }

    /// Set the maximum history size
    pub fn set_max_history(&mut self, max: usize) {
        self.max_history = max;
    }

    /// Quarantine a downloaded file (security scan)
    pub fn quarantine_file(&self, path: &str) -> Result<bool, &'static str> {
        // TODO: Implement quarantine/security scan
        // Check file signatures, scan for malware, etc.
        log::debug!("Quarantine check: {}", path);
        Ok(true)
    }

    /// Hand off a .syropkg file to the package service
    pub fn handoff_package(&self, path: &str) -> Result<(), &'static str> {
        // TODO: Integrate with package service
        // When a .syropkg is downloaded, offer to install it
        log::debug!("Package hand-off: {}", path);
        
        // Notify user
        let notification = crate::notifications::Notification {
            id: 0,
            app_id: "syro-browser".to_string(),
            title: "Package Downloaded".to_string(),
            message: format!("Ready to install: {}", path),
            icon: "package".to_string(),
            timestamp: crate::syscall::user::clock_get(0).unwrap_or(0),
            priority: crate::notifications::NotificationPriority::High,
            actions: vec!["Install".to_string(), "Open".to_string()],
            persistent: true,
        };
        let _ = crate::notifications::send_notification(notification);

        Ok(())
    }
}

impl Default for DownloadService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_download_service() {
        let service = DownloadService::new();
        service.init();

        let id = service.start_download("https://example.com/file.pdf", "/home/user/file.pdf");
        assert!(service.get_download(id).is_some());

        let progress = service.get_progress(id);
        assert!(progress.is_some());

        service.complete_download(id).unwrap();
        assert!(service.get_download(id).is_none());

        let history = service.get_history();
        assert!(!history.is_empty());

        service.shutdown();
    }
}