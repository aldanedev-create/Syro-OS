//! Tab management for the Syro OS browser

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, AtomicBool, Ordering};

/// Tab ID type
pub type TabId = u64;

/// Tab state
#[derive(Debug, Clone)]
pub struct Tab {
    /// Tab ID
    pub id: TabId,
    /// URL
    pub url: String,
    /// Title
    pub title: String,
    /// Favicon
    pub favicon: Option<Vec<u8>>,
    /// Loading flag
    pub loading: bool,
    /// Progress (0-100)
    pub progress: u8,
    /// Active flag
    pub active: bool,
    /// Private flag
    pub private: bool,
    /// History (back)
    pub history_back: Vec<String>,
    /// History (forward)
    pub history_forward: Vec<String>,
    /// Position
    pub position: u32,
}

impl Tab {
    /// Create a new tab
    pub fn new(id: TabId, url: &str) -> Self {
        Self {
            id,
            url: url.to_string(),
            title: String::new(),
            favicon: None,
            loading: false,
            progress: 0,
            active: false,
            private: false,
            history_back: Vec::new(),
            history_forward: Vec::new(),
            position: 0,
        }
    }

    /// Set the URL
    pub fn set_url(&mut self, url: &str) {
        if !self.url.is_empty() && self.url != url {
            self.history_back.push(self.url.clone());
            self.history_forward.clear();
        }
        self.url = url.to_string();
        self.title = url.to_string();
    }

    /// Go back
    pub fn go_back(&mut self) -> bool {
        if let Some(url) = self.history_back.pop() {
            self.history_forward.push(self.url.clone());
            self.url = url;
            self.title = self.url.clone();
            true
        } else {
            false
        }
    }

    /// Go forward
    pub fn go_forward(&mut self) -> bool {
        if let Some(url) = self.history_forward.pop() {
            self.history_back.push(self.url.clone());
            self.url = url;
            self.title = self.url.clone();
            true
        } else {
            false
        }
    }

    /// Check if can go back
    pub fn can_go_back(&self) -> bool {
        !self.history_back.is_empty()
    }

    /// Check if can go forward
    pub fn can_go_forward(&self) -> bool {
        !self.history_forward.is_empty()
    }

    /// Set loading state
    pub fn set_loading(&mut self, loading: bool) {
        self.loading = loading;
        if !loading {
            self.progress = 100;
        }
    }

    /// Update progress
    pub fn set_progress(&mut self, progress: u8) {
        self.progress = progress.min(100);
    }
}

/// Tab manager
pub struct TabManager {
    /// Tabs
    tabs: Vec<Tab>,
    /// Active tab ID
    active_id: Option<TabId>,
    /// Tab counter
    counter: AtomicU64,
}

impl TabManager {
    /// Create a new tab manager
    pub const fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active_id: None,
            counter: AtomicU64::new(1),
        }
    }

    /// Create a new tab
    pub fn create_tab(&mut self, url: &str) -> TabId {
        let id = self.counter.fetch_add(1, Ordering::SeqCst);
        let mut tab = Tab::new(id, url);
        
        // Deactivate all tabs
        for t in &mut self.tabs {
            t.active = false;
        }
        
        // Set as active
        tab.active = true;
        self.active_id = Some(id);

        self.tabs.push(tab);
        log::debug!("Created tab {}", id);
        id
    }

    /// Close a tab
    pub fn close_tab(&mut self, id: TabId) -> bool {
        let index = self.tabs.iter().position(|t| t.id == id);
        if let Some(idx) = index {
            self.tabs.remove(idx);
            
            // Activate another tab if the closed one was active
            if self.active_id == Some(id) {
                if !self.tabs.is_empty() {
                    let new_id = self.tabs.last().unwrap().id;
                    self.activate_tab(new_id);
                } else {
                    self.active_id = None;
                }
            }
            
            log::debug!("Closed tab {}", id);
            true
        } else {
            false
        }
    }

    /// Activate a tab
    pub fn activate_tab(&mut self, id: TabId) -> bool {
        for tab in &mut self.tabs {
            if tab.id == id {
                tab.active = true;
                self.active_id = Some(id);
            } else {
                tab.active = false;
            }
        }
        self.active_id == Some(id)
    }

    /// Get a tab by ID
    pub fn get_tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    /// Get a mutable tab by ID
    pub fn get_tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    /// Get the active tab
    pub fn active_tab(&self) -> Option<&Tab> {
        self.active_id.and_then(|id| self.get_tab(id))
    }

    /// Get the active tab (mutable)
    pub fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        self.active_id.and_then(|id| self.get_tab_mut(id))
    }

    /// Get all tabs
    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    /// Get the number of tabs
    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    /// Check if there are any tabs
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    /// Navigate to a URL in a specific tab
    pub fn navigate(&mut self, id: TabId, url: &str) -> bool {
        if let Some(tab) = self.get_tab_mut(id) {
            tab.set_url(url);
            true
        } else {
            false
        }
    }

    /// Navigate to a URL in the active tab
    pub fn navigate_active(&mut self, url: &str) -> bool {
        if let Some(tab) = self.active_tab_mut() {
            tab.set_url(url);
            true
        } else {
            false
        }
    }

    /// Go back in a tab
    pub fn go_back(&mut self, id: TabId) -> bool {
        if let Some(tab) = self.get_tab_mut(id) {
            tab.go_back()
        } else {
            false
        }
    }

    /// Go forward in a tab
    pub fn go_forward(&mut self, id: TabId) -> bool {
        if let Some(tab) = self.get_tab_mut(id) {
            tab.go_forward()
        } else {
            false
        }
    }

    /// Get the active tab ID
    pub fn active_id(&self) -> Option<TabId> {
        self.active_id
    }

    /// Move a tab to a new position
    pub fn move_tab(&mut self, id: TabId, new_position: u32) -> bool {
        let index = self.tabs.iter().position(|t| t.id == id);
        if let Some(idx) = index {
            let tab = self.tabs.remove(idx);
            let pos = new_position.min(self.tabs.len() as u32) as usize;
            self.tabs.insert(pos, tab);
            true
        } else {
            false
        }
    }
}

impl Default for TabManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tab_manager() {
        let mut manager = TabManager::new();
        assert!(manager.is_empty());

        let id1 = manager.create_tab("https://syro-os.org");
        assert_eq!(manager.len(), 1);
        assert_eq!(manager.active_id(), Some(id1));

        let id2 = manager.create_tab("https://google.com");
        assert_eq!(manager.len(), 2);
        assert_eq!(manager.active_id(), Some(id2));

        assert!(manager.close_tab(id1));
        assert_eq!(manager.len(), 1);
        assert_eq!(manager.active_id(), Some(id2));
    }

    #[test]
    fn test_tab_navigation() {
        let mut manager = TabManager::new();
        let id = manager.create_tab("https://syro-os.org");
        
        assert!(manager.navigate(id, "https://google.com"));
        let tab = manager.get_tab(id).unwrap();
        assert_eq!(tab.url, "https://google.com");
        assert_eq!(tab.history_back.len(), 1);
        
        assert!(manager.go_back(id));
        let tab = manager.get_tab(id).unwrap();
        assert_eq!(tab.url, "https://syro-os.org");
        
        assert!(manager.go_forward(id));
        let tab = manager.get_tab(id).unwrap();
        assert_eq!(tab.url, "https://google.com");
    }
}