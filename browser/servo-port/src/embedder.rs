//! Servo embedder implementation for Syro OS
//!
//! This module implements the Servo embedding API for Syro OS,
//! providing the bridge between Servo and the Syro OS environment.

#[cfg(feature = "servo")]
use alloc::boxed::Box;
#[cfg(feature = "servo")]
use alloc::string::String;
#[cfg(feature = "servo")]
use alloc::sync::Arc;
#[cfg(feature = "servo")]
use alloc::vec::Vec;
#[cfg(feature = "servo")]
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

#[cfg(feature = "servo")]
use servo_crate::{
    Servo, ServoBuilder, WebView, RenderingContext,
    ServoConfig, ResourceManager as ServoResourceManager,
    NavigationState, LoadProgress as ServoLoadProgress,
    KeyState, MouseButton as ServoMouseButton,
    MouseEvent, TouchEvent,
};

#[cfg(feature = "servo")]
use syro_engine_adapter::{
    Engine, EngineConfig, EngineCapabilities, EngineResult,
    NavigationAction, LoadProgress, KeyModifiers, MouseButton,
    FindResult, EngineError,
};

#[cfg(feature = "servo")]
use crate::resources::ResourceManager;

/// Servo engine implementation
#[cfg(feature = "servo")]
pub struct ServoEngine {
    /// Servo instance
    servo: Option<Servo>,
    /// WebView instance
    webview: Option<WebView>,
    /// Servo configuration
    config: EngineConfig,
    /// Current URL
    current_url: Option<String>,
    /// Current title
    current_title: Option<String>,
    /// Load progress
    progress: AtomicU8,
    /// Loading flag
    loading: AtomicBool,
    /// Initialized flag
    initialized: AtomicBool,
    /// Zoom level
    zoom: f32,
    /// Surface width
    surface_width: u32,
    /// Surface height
    surface_height: u32,
}

#[cfg(feature = "servo")]
impl ServoEngine {
    /// Create a new Servo engine
    pub fn new() -> Self {
        Self {
            servo: None,
            webview: None,
            config: EngineConfig::default(),
            current_url: None,
            current_title: None,
            progress: AtomicU8::new(0),
            loading: AtomicBool::new(false),
            initialized: AtomicBool::new(false),
            zoom: 1.0,
            surface_width: 0,
            surface_height: 0,
        }
    }

    /// Initialize Servo with the given configuration
    fn init_servo(&mut self, config: &EngineConfig) -> EngineResult<()> {
        // Create Servo configuration
        let servo_config = ServoConfig::builder()
            .user_agent(&config.user_agent)
            .enable_javascript(config.javascript_enabled)
            .enable_cookies(config.cookies_enabled)
            .build();

        // Create resource manager
        let resource_manager = ServoResourceManager::new()
            .map_err(|_| EngineError::NotInitialized)?;

        // Create Servo instance
        let mut servo = ServoBuilder::new()
            .config(servo_config)
            .resources(resource_manager)
            .build()
            .map_err(|_| EngineError::NotInitialized)?;

        // Create WebView
        let webview = servo.create_webview()
            .map_err(|_| EngineError::NotInitialized)?;

        self.servo = Some(servo);
        self.webview = Some(webview);
        self.initialized.store(true, Ordering::Release);

        log::debug!("Servo engine initialized");
        Ok(())
    }

    /// Get the Servo instance (if initialized)
    fn servo(&self) -> EngineResult<&Servo> {
        self.servo.as_ref().ok_or(EngineError::NotInitialized)
    }

    /// Get the Servo instance (mutable)
    fn servo_mut(&mut self) -> EngineResult<&mut Servo> {
        self.servo.as_mut().ok_or(EngineError::NotInitialized)
    }

    /// Get the WebView instance (if initialized)
    fn webview(&self) -> EngineResult<&WebView> {
        self.webview.as_ref().ok_or(EngineError::NotInitialized)
    }

    /// Get the WebView instance (mutable)
    fn webview_mut(&mut self) -> EngineResult<&mut WebView> {
        self.webview.as_mut().ok_or(EngineError::NotInitialized)
    }

    /// Convert NavigationAction to Servo navigation
    fn convert_navigation_action(&self, action: NavigationAction) -> servo_crate::NavigationAction {
        match action {
            NavigationAction::Navigate(url) => servo_crate::NavigationAction::Navigate(url),
            NavigationAction::Back => servo_crate::NavigationAction::Back,
            NavigationAction::Forward => servo_crate::NavigationAction::Forward,
            NavigationAction::Reload => servo_crate::NavigationAction::Reload,
            NavigationAction::Stop => servo_crate::NavigationAction::Stop,
        }
    }

    /// Convert KeyModifiers to Servo key state
    fn convert_modifiers(&self, modifiers: KeyModifiers) -> servo_crate::KeyState {
        KeyState {
            shift: modifiers.shift,
            control: modifiers.ctrl,
            alt: modifiers.alt,
            meta: modifiers.meta,
        }
    }

    /// Convert MouseButton to Servo mouse button
    fn convert_mouse_button(&self, button: MouseButton) -> servo_crate::MouseButton {
        match button {
            MouseButton::Left => servo_crate::MouseButton::Left,
            MouseButton::Right => servo_crate::MouseButton::Right,
            MouseButton::Middle => servo_crate::MouseButton::Middle,
            MouseButton::Button4 => servo_crate::MouseButton::Button4,
            MouseButton::Button5 => servo_crate::MouseButton::Button5,
        }
    }

    /// Convert Servo load progress to our LoadProgress
    fn convert_progress(&self, servo_progress: ServoLoadProgress) -> LoadProgress {
        LoadProgress {
            percent: (servo_progress.percent * 100.0) as u8,
            loaded_bytes: servo_progress.loaded_bytes,
            total_bytes: servo_progress.total_bytes,
            resources_loaded: servo_progress.resources_loaded,
            total_resources: servo_progress.total_resources,
        }
    }

    /// Handle navigation state change
    fn on_navigation_state(&mut self, state: NavigationState) {
        match state {
            NavigationState::Started(url) => {
                self.loading.store(true, Ordering::Release);
                self.current_url = Some(url);
                self.progress.store(0, Ordering::Release);
                log::debug!("Navigation started: {:?}", self.current_url);
            }
            NavigationState::Progress(progress) => {
                let p = (progress * 100.0) as u8;
                self.progress.store(p, Ordering::Release);
            }
            NavigationState::Complete => {
                self.loading.store(false, Ordering::Release);
                self.progress.store(100, Ordering::Release);
                log::debug!("Navigation complete: {:?}", self.current_url);
            }
            NavigationState::Failed(error) => {
                self.loading.store(false, Ordering::Release);
                log::error!("Navigation failed: {}", error);
            }
        }
    }

    /// Handle title change
    fn on_title_change(&mut self, title: String) {
        self.current_title = Some(title);
        log::debug!("Title changed: {:?}", self.current_title);
    }
}

#[cfg(feature = "servo")]
impl Engine for ServoEngine {
    fn name(&self) -> &str {
        "Servo"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn engine_type(&self) -> syro_engine_adapter::EngineType {
        syro_engine_adapter::EngineType::Servo
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            javascript: true,
            css: true,
            html5: true,
            wasm: true,
            webgl: true,
            webrtc: false,
            audio: true,
            video: true,
            canvas: true,
            svg: true,
            mathml: true,
            webauthn: false,
        }
    }

    fn init(&mut self, config: &EngineConfig) -> EngineResult<()> {
        if self.initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        self.config = config.clone();
        self.init_servo(config)
    }

    fn shutdown(&mut self) -> EngineResult<()> {
        if !self.initialized.load(Ordering::Acquire) {
            return Ok(());
        }

        // Shutdown Servo
        if let Some(mut servo) = self.servo.take() {
            let _ = servo.shutdown();
        }
        self.webview = None;
        self.initialized.store(false, Ordering::Release);

        log::debug!("Servo engine shutdown");
        Ok(())
    }

    fn load_url(&mut self, url: &str) -> EngineResult<()> {
        let servo = self.servo_mut()?;
        let webview = self.webview_mut()?;

        // Start navigation
        servo.navigate(webview, servo_crate::NavigationAction::Navigate(url.to_string()))
            .map_err(|_| EngineError::LoadFailed)?;

        self.current_url = Some(url.to_string());
        self.loading.store(true, Ordering::Release);
        self.progress.store(0, Ordering::Release);

        Ok(())
    }

    fn load_html(&mut self, html: &str, base_url: &str) -> EngineResult<()> {
        let servo = self.servo_mut()?;
        let webview = self.webview_mut()?;

        // Load HTML directly
        servo.load_html(webview, html, base_url)
            .map_err(|_| EngineError::LoadFailed)?;

        self.current_url = Some(base_url.to_string());
        self.loading.store(false, Ordering::Release);
        self.progress.store(100, Ordering::Release);

        Ok(())
    }

    fn navigate(&mut self, action: NavigationAction) -> EngineResult<()> {
        let servo = self.servo_mut()?;
        let webview = self.webview_mut()?;

        let servo_action = self.convert_navigation_action(action);
        servo.navigate(webview, servo_action)
            .map_err(|_| EngineError::LoadFailed)?;

        Ok(())
    }

    fn render(&mut self, surface: u64, width: u32, height: u32) -> EngineResult<()> {
        let webview = self.webview()?;

        self.surface_width = width;
        self.surface_height = height;

        // Render the webview to the surface
        // TODO: Connect Servo rendering to Syro OS surface
        // This requires implementing the rendering bridge
        // between Servo's rendering backend and Syro OS compositor

        log::debug!("Rendering to surface {} ({}x{})", surface, width, height);
        Ok(())
    }

    fn title(&self) -> Option<String> {
        self.current_title.clone()
    }

    fn url(&self) -> Option<String> {
        self.current_url.clone()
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
        let webview = self.webview_mut()?;
        let key_state = self.convert_modifiers(modifiers);

        webview.on_key_event(keycode, pressed, key_state)
            .map_err(|_| EngineError::InputFailed)?;

        Ok(())
    }

    fn mouse_event(&mut self, x: u32, y: u32, button: MouseButton, pressed: bool) -> EngineResult<()> {
        let webview = self.webview_mut()?;
        let servo_button = self.convert_mouse_button(button);

        webview.on_mouse_event(x, y, servo_button, pressed)
            .map_err(|_| EngineError::InputFailed)?;

        Ok(())
    }

    fn mouse_motion(&mut self, x: u32, y: u32) -> EngineResult<()> {
        let webview = self.webview_mut()?;

        webview.on_mouse_move(x, y)
            .map_err(|_| EngineError::InputFailed)?;

        Ok(())
    }

    fn mouse_wheel(&mut self, delta: i32) -> EngineResult<()> {
        let webview = self.webview_mut()?;

        webview.on_mouse_wheel(delta)
            .map_err(|_| EngineError::InputFailed)?;

        Ok(())
    }

    fn touch_event(&mut self, id: u32, x: u32, y: u32, pressed: bool) -> EngineResult<()> {
        let webview = self.webview_mut()?;

        webview.on_touch_event(id, x, y, pressed)
            .map_err(|_| EngineError::InputFailed)?;

        Ok(())
    }

    fn execute_script(&mut self, script: &str) -> EngineResult<String> {
        let webview = self.webview_mut()?;

        let result = webview.execute_script(script)
            .map_err(|_| EngineError::LoadFailed)?;

        Ok(result)
    }

    fn set_cookie(&mut self, name: &str, value: &str, domain: &str, path: &str) -> EngineResult<()> {
        let servo = self.servo_mut()?;

        servo.set_cookie(name, value, domain, path)
            .map_err(|_| EngineError::LoadFailed)?;

        Ok(())
    }

    fn get_cookie(&mut self, domain: &str, path: &str) -> Option<String> {
        let servo = self.servo()?;
        servo.get_cookie(domain, path).ok()
    }

    fn clear_cookies(&mut self) -> EngineResult<()> {
        let servo = self.servo_mut()?;

        servo.clear_cookies()
            .map_err(|_| EngineError::LoadFailed)?;

        Ok(())
    }

    fn save_snapshot(&mut self) -> EngineResult<Vec<u8>> {
        let webview = self.webview()?;

        webview.save_snapshot()
            .map_err(|_| EngineError::RenderFailed)
    }

    fn text_content(&mut self) -> EngineResult<String> {
        let webview = self.webview()?;

        webview.text_content()
            .map_err(|_| EngineError::LoadFailed)
    }

    fn find_text(&mut self, query: &str) -> EngineResult<Vec<FindResult>> {
        let webview = self.webview()?;

        let results = webview.find_text(query)
            .map_err(|_| EngineError::LoadFailed)?;

        // Convert Servo find results to our format
        Ok(results.into_iter().map(|r| FindResult {
            text: r.text,
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
            index: r.index,
        }).collect())
    }

    fn set_zoom(&mut self, zoom: f32) -> EngineResult<()> {
        let webview = self.webview_mut()?;

        webview.set_zoom(zoom)
            .map_err(|_| EngineError::NotSupported)?;

        self.zoom = zoom;
        Ok(())
    }

    fn zoom(&self) -> f32 {
        self.zoom
    }

    fn config(&self) -> &EngineConfig {
        &self.config
    }

    fn update_config(&mut self, config: &EngineConfig) -> EngineResult<()> {
        // Servo doesn't support updating config at runtime
        // We need to reinitialize
        self.config = config.clone();
        self.shutdown()?;
        self.init(config)
    }
}

#[cfg(feature = "servo")]
impl Default for ServoEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(feature = "servo"))]
pub struct ServoEngine;

#[cfg(not(feature = "servo"))]
impl ServoEngine {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(not(feature = "servo"))]
impl syro_engine_adapter::Engine for ServoEngine {
    fn name(&self) -> &str {
        "Servo (disabled)"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn engine_type(&self) -> syro_engine_adapter::EngineType {
        syro_engine_adapter::EngineType::Servo
    }

    fn capabilities(&self) -> syro_engine_adapter::EngineCapabilities {
        syro_engine_adapter::EngineCapabilities::default()
    }

    fn init(&mut self, _config: &syro_engine_adapter::EngineConfig) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn shutdown(&mut self) -> syro_engine_adapter::EngineResult<()> {
        Ok(())
    }

    fn load_url(&mut self, _url: &str) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn load_html(&mut self, _html: &str, _base_url: &str) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn navigate(&mut self, _action: syro_engine_adapter::NavigationAction) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn render(&mut self, _surface: u64, _width: u32, _height: u32) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn title(&self) -> Option<String> {
        None
    }

    fn url(&self) -> Option<String> {
        None
    }

    fn load_progress(&self) -> Option<syro_engine_adapter::LoadProgress> {
        None
    }

    fn is_loaded(&self) -> bool {
        false
    }

    fn is_loading(&self) -> bool {
        false
    }

    fn key_event(&mut self, _keycode: u32, _pressed: bool, _modifiers: syro_engine_adapter::KeyModifiers) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn mouse_event(&mut self, _x: u32, _y: u32, _button: syro_engine_adapter::MouseButton, _pressed: bool) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn mouse_motion(&mut self, _x: u32, _y: u32) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn mouse_wheel(&mut self, _delta: i32) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn touch_event(&mut self, _id: u32, _x: u32, _y: u32, _pressed: bool) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn execute_script(&mut self, _script: &str) -> syro_engine_adapter::EngineResult<String> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn set_cookie(&mut self, _name: &str, _value: &str, _domain: &str, _path: &str) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn get_cookie(&mut self, _domain: &str, _path: &str) -> Option<String> {
        None
    }

    fn clear_cookies(&mut self) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn save_snapshot(&mut self) -> syro_engine_adapter::EngineResult<Vec<u8>> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn text_content(&mut self) -> syro_engine_adapter::EngineResult<String> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn find_text(&mut self, _query: &str) -> syro_engine_adapter::EngineResult<Vec<syro_engine_adapter::FindResult>> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn set_zoom(&mut self, _zoom: f32) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }

    fn zoom(&self) -> f32 {
        1.0
    }

    fn config(&self) -> &syro_engine_adapter::EngineConfig {
        static CONFIG: syro_engine_adapter::EngineConfig = syro_engine_adapter::EngineConfig {
            user_agent: String::new(),
            encoding: String::new(),
            javascript_enabled: false,
            cookies_enabled: false,
            local_storage_enabled: false,
            session_storage_enabled: false,
            cache_enabled: false,
            images_enabled: false,
            css_enabled: false,
            plugins_enabled: false,
        };
        &CONFIG
    }

    fn update_config(&mut self, _config: &syro_engine_adapter::EngineConfig) -> syro_engine_adapter::EngineResult<()> {
        Err(syro_engine_adapter::EngineError::NotSupported)
    }
}

#[cfg(test)]
#[cfg(feature = "servo")]
mod tests {
    use super::*;

    #[test]
    fn test_servo_engine_creation() {
        let engine = ServoEngine::new();
        assert_eq!(engine.name(), "Servo");
        assert!(engine.url().is_none());
        assert!(engine.title().is_none());
        assert!(!engine.is_loaded());
        assert!(!engine.is_loading());
    }

    #[test]
    fn test_servo_engine_init_shutdown() {
        let mut engine = ServoEngine::new();
        let config = EngineConfig::default();

        assert!(engine.init(&config).is_ok());
        assert!(engine.shutdown().is_ok());
    }
}