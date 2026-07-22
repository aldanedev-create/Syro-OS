//! Mock engine implementation for the Syro OS browser
//!
//! This module provides a mock engine that simulates a web browser engine
//! for testing and development purposes.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use super::traits::*;
use super::EngineType;

/// Mock engine implementation
pub struct MockEngine {
    /// Engine configuration
    config: EngineConfig,
    /// Current URL
    url: Option<String>,
    /// Page title
    title: Option<String>,
    /// Load progress
    progress: AtomicU8,
    /// Loading flag
    loading: AtomicBool,
    /// Initialized flag
    initialized: AtomicBool,
    /// Zoom level
    zoom: f32,
    /// Cookies
    cookies: spin::Mutex<alloc::collections::BTreeMap<String, String>>,
}

impl MockEngine {
    /// Create a new mock engine
    pub fn new() -> Self {
        Self {
            config: EngineConfig::default(),
            url: None,
            title: None,
            progress: AtomicU8::new(0),
            loading: AtomicBool::new(false),
            initialized: AtomicBool::new(false),
            zoom: 1.0,
            cookies: spin::Mutex::new(alloc::collections::BTreeMap::new()),
        }
    }

    /// Simulate loading a page
    fn simulate_load(&mut self, url: &str) {
        self.loading.store(true, Ordering::Release);
        self.url = Some(url.to_string());

        // Simulate progress
        for p in 0..=10 {
            self.progress.store(p * 10, Ordering::Release);
            // Simulate some work
            if p == 5 {
                self.title = Some(format!("Mock Page: {}", url));
            }
        }

        self.loading.store(false, Ordering::Release);
        self.progress.store(100, Ordering::Release);
    }
}

impl Engine for MockEngine {
    fn name(&self) -> &str {
        "Mock Engine"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn engine_type(&self) -> EngineType {
        EngineType::Mock
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            javascript: false,
            css: true,
            html5: true,
            wasm: false,
            webgl: false,
            webrtc: false,
            audio: false,
            video: false,
            canvas: true,
            svg: true,
            mathml: false,
            webauthn: false,
        }
    }

    fn init(&mut self, config: &EngineConfig) -> EngineResult<()> {
        self.config = config.clone();
        self.initialized.store(true, Ordering::Release);
        log::debug!("Mock engine initialized");
        Ok(())
    }

    fn shutdown(&mut self) -> EngineResult<()> {
        self.initialized.store(false, Ordering::Release);
        log::debug!("Mock engine shutdown");
        Ok(())
    }

    fn load_url(&mut self, url: &str) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        // Validate URL
        if url.is_empty() {
            return Err(EngineError::InvalidUrl);
        }

        self.simulate_load(url);
        log::debug!("Mock engine loading URL: {}", url);
        Ok(())
    }

    fn load_html(&mut self, html: &str, base_url: &str) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        // Parse HTML (simplified)
        let title = html
            .find("<title>")
            .and_then(|start| {
                let start = start + 7;
                html[start..].find("</title>").map(|end| {
                    html[start..start + end].to_string()
                })
            })
            .unwrap_or_else(|| "HTML Page".to_string());

        self.title = Some(title);
        self.url = Some(base_url.to_string());
        self.loading.store(false, Ordering::Release);
        self.progress.store(100, Ordering::Release);

        log::debug!("Mock engine loaded HTML from: {}", base_url);
        Ok(())
    }

    fn navigate(&mut self, action: NavigationAction) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        match action {
            NavigationAction::Navigate(url) => {
                self.load_url(&url)?;
            }
            NavigationAction::Reload => {
                if let Some(url) = &self.url {
                    self.load_url(url)?;
                }
            }
            NavigationAction::Back => {
                log::debug!("Mock engine: back navigation");
            }
            NavigationAction::Forward => {
                log::debug!("Mock engine: forward navigation");
            }
            NavigationAction::Stop => {
                self.loading.store(false, Ordering::Release);
                log::debug!("Mock engine: stopped loading");
            }
        }

        Ok(())
    }

    fn render(&mut self, _surface: u64, _width: u32, _height: u32) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        // In mock engine, we just simulate rendering
        log::debug!("Mock engine rendering to surface");
        Ok(())
    }

    fn title(&self) -> Option<String> {
        self.title.clone()
    }

    fn url(&self) -> Option<String> {
        self.url.clone()
    }

    fn load_progress(&self) -> Option<LoadProgress> {
        Some(LoadProgress::new(self.progress.load(Ordering::Acquire)))
    }

    fn is_loaded(&self) -> bool {
        !self.loading.load(Ordering::Acquire) && self.progress.load(Ordering::Acquire) == 100
    }

    fn is_loading(&self) -> bool {
        self.loading.load(Ordering::Acquire)
    }

    fn key_event(&mut self, keycode: u32, pressed: bool, modifiers: KeyModifiers) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        log::debug!("Mock engine key event: key={}, pressed={}, modifiers={:?}", 
            keycode, pressed, modifiers);
        Ok(())
    }

    fn mouse_event(&mut self, x: u32, y: u32, button: MouseButton, pressed: bool) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        log::debug!("Mock engine mouse event: x={}, y={}, button={:?}, pressed={}", 
            x, y, button, pressed);
        Ok(())
    }

    fn mouse_motion(&mut self, x: u32, y: u32) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        log::debug!("Mock engine mouse motion: x={}, y={}", x, y);
        Ok(())
    }

    fn mouse_wheel(&mut self, delta: i32) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        log::debug!("Mock engine mouse wheel: delta={}", delta);
        Ok(())
    }

    fn touch_event(&mut self, id: u32, x: u32, y: u32, pressed: bool) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        log::debug!("Mock engine touch event: id={}, x={}, y={}, pressed={}", 
            id, x, y, pressed);
        Ok(())
    }

    fn execute_script(&mut self, script: &str) -> EngineResult<String> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        log::debug!("Mock engine executing script: {}", script);
        Ok("Script executed".to_string())
    }

    fn set_cookie(&mut self, name: &str, value: &str, domain: &str, path: &str) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        let key = format!("{}|{}|{}", domain, path, name);
        let mut cookies = self.cookies.lock();
        cookies.insert(key, value.to_string());
        log::debug!("Mock engine set cookie: {}= {}", name, value);
        Ok(())
    }

    fn get_cookie(&mut self, domain: &str, path: &str) -> Option<String> {
        let prefix = format!("{}|{}|", domain, path);
        let cookies = self.cookies.lock();
        let mut result = String::new();
        
        for (key, value) in cookies.iter() {
            if key.starts_with(&prefix) {
                let name = key.split('|').last().unwrap_or("");
                if !result.is_empty() {
                    result.push(';');
                }
                result.push_str(name);
                result.push('=');
                result.push_str(value);
            }
        }

        if result.is_empty() {
            None
        } else {
            Some(result)
        }
    }

    fn clear_cookies(&mut self) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        self.cookies.lock().clear();
        log::debug!("Mock engine cleared cookies");
        Ok(())
    }

    fn save_snapshot(&mut self) -> EngineResult<Vec<u8>> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        // Mock snapshot - return a simple representation
        let content = format!(
            "Mock Snapshot\nURL: {:?}\nTitle: {:?}\n",
            self.url, self.title
        );
        Ok(content.into_bytes())
    }

    fn text_content(&mut self) -> EngineResult<String> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        // Mock text content
        Ok(format!(
            "Mock page content for URL: {:?}\nTitle: {:?}",
            self.url, self.title
        ))
    }

    fn find_text(&mut self, query: &str) -> EngineResult<Vec<FindResult>> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        // Mock find results
        if let Some(title) = &self.title {
            if title.contains(query) {
                return Ok(vec![FindResult {
                    text: title.clone(),
                    x: 10,
                    y: 10,
                    width: 100,
                    height: 20,
                    index: 0,
                }]);
            }
        }

        Ok(Vec::new())
    }

    fn set_zoom(&mut self, zoom: f32) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        self.zoom = zoom.max(0.1).min(10.0);
        log::debug!("Mock engine zoom: {}", self.zoom);
        Ok(())
    }

    fn zoom(&self) -> f32 {
        self.zoom
    }

    fn config(&self) -> &EngineConfig {
        &self.config
    }

    fn update_config(&mut self, config: &EngineConfig) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Err(EngineError::NotInitialized);
        }

        self.config = config.clone();
        log::debug!("Mock engine configuration updated");
        Ok(())
    }
}

impl Default for MockEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_engine() {
        let mut engine = MockEngine::new();
        
        // Initial state
        assert!(!engine.is_loaded());
        assert!(!engine.is_loading());
        assert!(engine.url().is_none());
        assert!(engine.title().is_none());

        // Initialize
        let config = EngineConfig::default();
        assert!(engine.init(&config).is_ok());

        // Load URL
        assert!(engine.load_url("https://syro-os.org").is_ok());
        assert!(engine.is_loading());

        // Wait for load
        // In a real test, we'd wait for the load to complete
        // For now, just check that it started
        assert!(engine.url().is_some());
    }

    #[test]
    fn test_mock_engine_cookies() {
        let mut engine = MockEngine::new();
        let config = EngineConfig::default();
        assert!(engine.init(&config).is_ok());

        assert!(engine.set_cookie("test", "value", "syro-os.org", "/").is_ok());
        
        let cookie = engine.get_cookie("syro-os.org", "/");
        assert!(cookie.is_some());
        assert!(cookie.unwrap().contains("test=value"));
    }
}