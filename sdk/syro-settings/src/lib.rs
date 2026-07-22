//! Syro OS Settings SDK
//!
//! This crate provides settings management for Syro OS applications including:
//! - Application settings
//! - User preferences
//! - System settings
//! - Schema validation
//! - Persistent storage
//! - Change notifications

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
use core::any::Any;
use core::sync::atomic::{AtomicBool, Ordering};

// Re-export SDK types
pub use syro_sdk::{SdkResult, SdkError};

/// Settings version
pub const SETTINGS_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Settings initialization state
static SETTINGS_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Initialize the settings SDK
pub fn init() -> Result<(), SettingsError> {
    if SETTINGS_INITIALIZED.load(Ordering::Acquire) {
        return Ok(());
    }

    // Initialize settings system
    // TODO: Initialize settings storage

    SETTINGS_INITIALIZED.store(true, Ordering::Release);
    log::debug!("Settings SDK initialized");
    Ok(())
}

/// Shutdown the settings SDK
pub fn shutdown() {
    if !SETTINGS_INITIALIZED.load(Ordering::Acquire) {
        return;
    }

    // Flush settings
    flush_all();

    SETTINGS_INITIALIZED.store(false, Ordering::Release);
    log::debug!("Settings SDK shutdown");
}

/// Check if the settings SDK is initialized
pub fn is_initialized() -> bool {
    SETTINGS_INITIALIZED.load(Ordering::Acquire)
}

/// Settings error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsError {
    /// Not initialized
    NotInitialized,
    /// Already initialized
    AlreadyInitialized,
    /// Setting not found
    NotFound,
    /// Invalid setting
    InvalidSetting,
    /// Invalid value
    InvalidValue,
    /// Permission denied
    PermissionDenied,
    /// Out of memory
    OutOfMemory,
    /// I/O error
    IoError,
    /// Schema error
    SchemaError,
    /// Not implemented
    NotImplemented,
    /// Already exists
    AlreadyExists,
}

impl core::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Settings SDK not initialized"),
            Self::AlreadyInitialized => write!(f, "Settings SDK already initialized"),
            Self::NotFound => write!(f, "Setting not found"),
            Self::InvalidSetting => write!(f, "Invalid setting"),
            Self::InvalidValue => write!(f, "Invalid value"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::IoError => write!(f, "I/O error"),
            Self::SchemaError => write!(f, "Schema error"),
            Self::NotImplemented => write!(f, "Not implemented"),
            Self::AlreadyExists => write!(f, "Setting already exists"),
        }
    }
}

/// Settings result type
pub type SettingsResult<T> = core::result::Result<T, SettingsError>;

/// Convert SettingsError to SdkError
impl From<SettingsError> for syro_sdk::SdkError {
    fn from(err: SettingsError) -> Self {
        match err {
            SettingsError::NotInitialized => syro_sdk::SdkError::NotInitialized,
            SettingsError::AlreadyInitialized => syro_sdk::SdkError::AlreadyInitialized,
            SettingsError::NotFound => syro_sdk::SdkError::ServiceNotFound,
            SettingsError::InvalidSetting => syro_sdk::SdkError::InvalidArgument,
            SettingsError::InvalidValue => syro_sdk::SdkError::InvalidArgument,
            SettingsError::PermissionDenied => syro_sdk::SdkError::PermissionDenied,
            SettingsError::OutOfMemory => syro_sdk::SdkError::OutOfMemory,
            SettingsError::IoError => syro_sdk::SdkError::InvalidState,
            SettingsError::SchemaError => syro_sdk::SdkError::InvalidArgument,
            SettingsError::NotImplemented => syro_sdk::SdkError::NotImplemented,
            SettingsError::AlreadyExists => syro_sdk::SdkError::InvalidArgument,
        }
    }
}

// ============================================================================
// Setting Value Types
// ============================================================================

/// Setting value
#[derive(Debug, Clone)]
pub enum SettingValue {
    /// Boolean value
    Bool(bool),
    /// Integer value
    Int(i64),
    /// Unsigned integer value
    UInt(u64),
    /// Float value
    Float(f64),
    /// String value
    String(String),
    /// Array of values
    Array(Vec<SettingValue>),
    /// Object/map of values
    Object(BTreeMap<String, SettingValue>),
    /// Null value
    Null,
}

impl SettingValue {
    /// Check if the value is a boolean
    pub fn is_bool(&self) -> bool {
        matches!(self, Self::Bool(_))
    }

    /// Check if the value is an integer
    pub fn is_int(&self) -> bool {
        matches!(self, Self::Int(_) | Self::UInt(_))
    }

    /// Check if the value is a float
    pub fn is_float(&self) -> bool {
        matches!(self, Self::Float(_))
    }

    /// Check if the value is a string
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    /// Check if the value is an array
    pub fn is_array(&self) -> bool {
        matches!(self, Self::Array(_))
    }

    /// Check if the value is an object
    pub fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }

    /// Check if the value is null
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// Get as boolean
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Get as integer
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(i) => Some(*i),
            Self::UInt(u) => Some(*u as i64),
            _ => None,
        }
    }

    /// Get as unsigned integer
    pub fn as_uint(&self) -> Option<u64> {
        match self {
            Self::UInt(u) => Some(*u),
            Self::Int(i) if *i >= 0 => Some(*i as u64),
            _ => None,
        }
    }

    /// Get as float
    pub fn as_float(&self) -> Option<f64> {
        match self {
            Self::Float(f) => Some(*f),
            Self::Int(i) => Some(*i as f64),
            Self::UInt(u) => Some(*u as f64),
            _ => None,
        }
    }

    /// Get as string
    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    /// Get as array
    pub fn as_array(&self) -> Option<&[SettingValue]> {
        match self {
            Self::Array(a) => Some(a),
            _ => None,
        }
    }

    /// Get as object
    pub fn as_object(&self) -> Option<&BTreeMap<String, SettingValue>> {
        match self {
            Self::Object(o) => Some(o),
            _ => None,
        }
    }

    /// Convert to JSON string
    pub fn to_json(&self) -> String {
        match self {
            Self::Bool(b) => format!("{}", b),
            Self::Int(i) => format!("{}", i),
            Self::UInt(u) => format!("{}", u),
            Self::Float(f) => format!("{}", f),
            Self::String(s) => format!("\"{}\"", s),
            Self::Array(a) => {
                let mut s = String::from("[");
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    s.push_str(&v.to_json());
                }
                s.push(']');
                s
            }
            Self::Object(o) => {
                let mut s = String::from("{");
                for (i, (k, v)) in o.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    s.push_str(&format!("\"{}\":{}", k, v.to_json()));
                }
                s.push('}');
                s
            }
            Self::Null => "null".to_string(),
        }
    }
}

impl From<bool> for SettingValue {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl From<i64> for SettingValue {
    fn from(v: i64) -> Self {
        Self::Int(v)
    }
}

impl From<u64> for SettingValue {
    fn from(v: u64) -> Self {
        Self::UInt(v)
    }
}

impl From<f64> for SettingValue {
    fn from(v: f64) -> Self {
        Self::Float(v)
    }
}

impl From<&str> for SettingValue {
    fn from(v: &str) -> Self {
        Self::String(v.to_string())
    }
}

impl From<String> for SettingValue {
    fn from(v: String) -> Self {
        Self::String(v)
    }
}

impl<T: Into<SettingValue>> From<Vec<T>> for SettingValue {
    fn from(v: Vec<T>) -> Self {
        Self::Array(v.into_iter().map(|x| x.into()).collect())
    }
}

// ============================================================================
// Setting Schema
// ============================================================================

/// Setting type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingType {
    /// Boolean
    Bool,
    /// Integer
    Int,
    /// Unsigned integer
    UInt,
    /// Float
    Float,
    /// String
    String,
    /// Array
    Array,
    /// Object
    Object,
    /// Any type
    Any,
}

/// Setting schema
#[derive(Debug, Clone)]
pub struct SettingSchema {
    /// Setting name
    pub name: String,
    /// Setting type
    pub setting_type: SettingType,
    /// Default value
    pub default: Option<SettingValue>,
    /// Description
    pub description: String,
    /// Required flag
    pub required: bool,
    /// Minimum value (for numeric types)
    pub min: Option<SettingValue>,
    /// Maximum value (for numeric types)
    pub max: Option<SettingValue>,
    /// Allowed values (for string/enum types)
    pub allowed: Option<Vec<SettingValue>>,
    /// Pattern (for string types)
    pub pattern: Option<String>,
}

impl SettingSchema {
    /// Create a new setting schema
    pub fn new(name: &str, setting_type: SettingType) -> Self {
        Self {
            name: name.to_string(),
            setting_type,
            default: None,
            description: String::new(),
            required: false,
            min: None,
            max: None,
            allowed: None,
            pattern: None,
        }
    }

    /// Set the default value
    pub fn default(mut self, value: SettingValue) -> Self {
        self.default = Some(value);
        self
    }

    /// Set the description
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Set required flag
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set minimum value
    pub fn min(mut self, min: SettingValue) -> Self {
        self.min = Some(min);
        self
    }

    /// Set maximum value
    pub fn max(mut self, max: SettingValue) -> Self {
        self.max = Some(max);
        self
    }

    /// Set allowed values
    pub fn allowed(mut self, allowed: Vec<SettingValue>) -> Self {
        self.allowed = Some(allowed);
        self
    }

    /// Set pattern
    pub fn pattern(mut self, pattern: &str) -> Self {
        self.pattern = Some(pattern.to_string());
        self
    }

    /// Validate a value against the schema
    pub fn validate(&self, value: &SettingValue) -> SettingsResult<()> {
        // Check type
        match (self.setting_type, value) {
            (SettingType::Bool, SettingValue::Bool(_)) => {}
            (SettingType::Int, SettingValue::Int(_)) => {}
            (SettingType::Int, SettingValue::UInt(_)) => {}
            (SettingType::UInt, SettingValue::UInt(_)) => {}
            (SettingType::Float, SettingValue::Float(_)) => {}
            (SettingType::Float, SettingValue::Int(_)) => {}
            (SettingType::Float, SettingValue::UInt(_)) => {}
            (SettingType::String, SettingValue::String(_)) => {}
            (SettingType::Array, SettingValue::Array(_)) => {}
            (SettingType::Object, SettingValue::Object(_)) => {}
            (SettingType::Any, _) => {}
            _ => return Err(SettingsError::InvalidValue),
        }

        // Check numeric bounds
        if let Some(min) = &self.min {
            match (value, min) {
                (SettingValue::Int(v), SettingValue::Int(m)) if v < m => {
                    return Err(SettingsError::InvalidValue);
                }
                (SettingValue::UInt(v), SettingValue::UInt(m)) if v < m => {
                    return Err(SettingsError::InvalidValue);
                }
                (SettingValue::Float(v), SettingValue::Float(m)) if v < m => {
                    return Err(SettingsError::InvalidValue);
                }
                _ => {}
            }
        }

        if let Some(max) = &self.max {
            match (value, max) {
                (SettingValue::Int(v), SettingValue::Int(m)) if v > m => {
                    return Err(SettingsError::InvalidValue);
                }
                (SettingValue::UInt(v), SettingValue::UInt(m)) if v > m => {
                    return Err(SettingsError::InvalidValue);
                }
                (SettingValue::Float(v), SettingValue::Float(m)) if v > m => {
                    return Err(SettingsError::InvalidValue);
                }
                _ => {}
            }
        }

        // Check allowed values
        if let Some(allowed) = &self.allowed {
            if !allowed.iter().any(|a| self.values_equal(a, value)) {
                return Err(SettingsError::InvalidValue);
            }
        }

        // Check pattern
        if let Some(pattern) = &self.pattern {
            if let SettingValue::String(s) = value {
                // TODO: Implement regex pattern matching
                // For now, simple contains check
                if !s.contains(pattern) {
                    return Err(SettingsError::InvalidValue);
                }
            }
        }

        Ok(())
    }

    /// Check if two values are equal
    fn values_equal(&self, a: &SettingValue, b: &SettingValue) -> bool {
        match (a, b) {
            (SettingValue::Bool(x), SettingValue::Bool(y)) => x == y,
            (SettingValue::Int(x), SettingValue::Int(y)) => x == y,
            (SettingValue::UInt(x), SettingValue::UInt(y)) => x == y,
            (SettingValue::Float(x), SettingValue::Float(y)) => x == y,
            (SettingValue::String(x), SettingValue::String(y)) => x == y,
            (SettingValue::Array(x), SettingValue::Array(y)) => {
                if x.len() != y.len() {
                    return false;
                }
                x.iter().zip(y).all(|(a, b)| self.values_equal(a, b))
            }
            (SettingValue::Object(x), SettingValue::Object(y)) => {
                if x.len() != y.len() {
                    return false;
                }
                x.iter().all(|(k, v)| {
                    y.get(k).map_or(false, |yv| self.values_equal(v, yv))
                })
            }
            (SettingValue::Null, SettingValue::Null) => true,
            _ => false,
        }
    }

    /// Get the default value
    pub fn default_value(&self) -> SettingValue {
        self.default.clone().unwrap_or_else(|| {
            match self.setting_type {
                SettingType::Bool => SettingValue::Bool(false),
                SettingType::Int => SettingValue::Int(0),
                SettingType::UInt => SettingValue::UInt(0),
                SettingType::Float => SettingValue::Float(0.0),
                SettingType::String => SettingValue::String(String::new()),
                SettingType::Array => SettingValue::Array(Vec::new()),
                SettingType::Object => SettingValue::Object(BTreeMap::new()),
                SettingType::Any => SettingValue::Null,
            }
        })
    }
}

// ============================================================================
// Settings Store
// ============================================================================

/// Setting change listener
pub trait SettingListener: Send + Sync {
    /// Called when a setting changes
    fn on_setting_changed(&self, key: &str, old_value: &SettingValue, new_value: &SettingValue);
}

/// Settings store
pub struct SettingsStore {
    /// Settings values
    values: spin::Mutex<BTreeMap<String, SettingValue>>,
    /// Setting schemas
    schemas: spin::Mutex<BTreeMap<String, SettingSchema>>,
    /// Listeners
    listeners: spin::Mutex<Vec<Box<dyn SettingListener>>>,
    /// Initialized flag
    initialized: AtomicBool,
}

impl SettingsStore {
    /// Create a new settings store
    pub const fn new() -> Self {
        Self {
            values: spin::Mutex::new(BTreeMap::new()),
            schemas: spin::Mutex::new(BTreeMap::new()),
            listeners: spin::Mutex::new(Vec::new()),
            initialized: AtomicBool::new(false),
        }
    }

    /// Initialize the store
    pub fn init(&self) {
        if self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Load settings from disk
        self.load();

        self.initialized.store(true, Ordering::Release);
        log::debug!("Settings store initialized");
    }

    /// Shutdown the store
    pub fn shutdown(&self) {
        if !self.initialized.load(Ordering::Acquire) {
            return;
        }

        // Save settings to disk
        self.save();

        self.initialized.store(false, Ordering::Release);
        log::debug!("Settings store shutdown");
    }

    /// Register a setting schema
    pub fn register_schema(&self, schema: SettingSchema) -> SettingsResult<()> {
        let mut schemas = self.schemas.lock();
        if schemas.contains_key(&schema.name) {
            return Err(SettingsError::AlreadyExists);
        }

        // Set default value if not set
        if !self.values.lock().contains_key(&schema.name) {
            self.values.lock().insert(schema.name.clone(), schema.default_value());
        }

        schemas.insert(schema.name.clone(), schema);
        Ok(())
    }

    /// Get a setting value
    pub fn get(&self, key: &str) -> SettingsResult<SettingValue> {
        let values = self.values.lock();
        values.get(key).cloned().ok_or(SettingsError::NotFound)
    }

    /// Get a setting value with a default
    pub fn get_default(&self, key: &str, default: SettingValue) -> SettingValue {
        self.values.lock().get(key).cloned().unwrap_or(default)
    }

    /// Set a setting value
    pub fn set(&self, key: &str, value: SettingValue) -> SettingsResult<()> {
        // Validate against schema
        let schemas = self.schemas.lock();
        if let Some(schema) = schemas.get(key) {
            schema.validate(&value)?;
        }

        let mut values = self.values.lock();
        let old_value = values.get(key).cloned();
        values.insert(key.to_string(), value.clone());

        // Notify listeners
        if let Some(old) = old_value {
            if !self.values_equal(&old, &value) {
                drop(values);
                self.notify_listeners(key, &old, &value);
            }
        } else {
            let default = schemas.get(key).map(|s| s.default_value()).unwrap_or(SettingValue::Null);
            drop(values);
            self.notify_listeners(key, &default, &value);
        }

        Ok(())
    }

    /// Remove a setting
    pub fn remove(&self, key: &str) -> SettingsResult<()> {
        let mut values = self.values.lock();
        if values.remove(key).is_some() {
            // Reset to default
            let schemas = self.schemas.lock();
            if let Some(schema) = schemas.get(key) {
                let default = schema.default_value();
                values.insert(key.to_string(), default);
            }
            Ok(())
        } else {
            Err(SettingsError::NotFound)
        }
    }

    /// Check if a setting exists
    pub fn has(&self, key: &str) -> bool {
        self.values.lock().contains_key(key)
    }

    /// Get all settings
    pub fn all(&self) -> BTreeMap<String, SettingValue> {
        self.values.lock().clone()
    }

    /// Get all schemas
    pub fn schemas(&self) -> BTreeMap<String, SettingSchema> {
        self.schemas.lock().clone()
    }

    /// Add a listener
    pub fn add_listener(&self, listener: Box<dyn SettingListener>) {
        self.listeners.lock().push(listener);
    }

    /// Remove all listeners
    pub fn clear_listeners(&self) {
        self.listeners.lock().clear();
    }

    /// Notify listeners of a change
    fn notify_listeners(&self, key: &str, old_value: &SettingValue, new_value: &SettingValue) {
        let listeners = self.listeners.lock();
        for listener in listeners.iter() {
            listener.on_setting_changed(key, old_value, new_value);
        }
    }

    /// Check if two values are equal
    fn values_equal(&self, a: &SettingValue, b: &SettingValue) -> bool {
        match (a, b) {
            (SettingValue::Bool(x), SettingValue::Bool(y)) => x == y,
            (SettingValue::Int(x), SettingValue::Int(y)) => x == y,
            (SettingValue::UInt(x), SettingValue::UInt(y)) => x == y,
            (SettingValue::Float(x), SettingValue::Float(y)) => x == y,
            (SettingValue::String(x), SettingValue::String(y)) => x == y,
            (SettingValue::Array(x), SettingValue::Array(y)) => {
                if x.len() != y.len() {
                    return false;
                }
                x.iter().zip(y).all(|(a, b)| self.values_equal(a, b))
            }
            (SettingValue::Object(x), SettingValue::Object(y)) => {
                if x.len() != y.len() {
                    return false;
                }
                x.iter().all(|(k, v)| {
                    y.get(k).map_or(false, |yv| self.values_equal(v, yv))
                })
            }
            (SettingValue::Null, SettingValue::Null) => true,
            _ => false,
        }
    }

    /// Load settings from disk
    fn load(&self) {
        // TODO: Load settings from disk
        // Try ~/.config/syro/settings.json
        log::debug!("Loading settings");
    }

    /// Save settings to disk
    fn save(&self) {
        // TODO: Save settings to disk
        log::debug!("Saving settings");
    }

    /// Check if initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::Acquire)
    }
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Global settings store
static SETTINGS_STORE: SettingsStore = SettingsStore::new();

/// Global application settings
pub static APP_SETTINGS: ApplicationSettings = ApplicationSettings;

// ============================================================================
// Application Settings
// ============================================================================

/// Application settings helper
pub struct ApplicationSettings;

impl ApplicationSettings {
    /// Get a setting value
    pub fn get(key: &str) -> SettingsResult<SettingValue> {
        SETTINGS_STORE.get(key)
    }

    /// Set a setting value
    pub fn set(key: &str, value: SettingValue) -> SettingsResult<()> {
        SETTINGS_STORE.set(key, value)
    }

    /// Remove a setting
    pub fn remove(key: &str) -> SettingsResult<()> {
        SETTINGS_STORE.remove(key)
    }

    /// Check if a setting exists
    pub fn has(key: &str) -> bool {
        SETTINGS_STORE.has(key)
    }

    /// Get all settings
    pub fn all() -> BTreeMap<String, SettingValue> {
        SETTINGS_STORE.all()
    }

    /// Register a schema
    pub fn register_schema(schema: SettingSchema) -> SettingsResult<()> {
        SETTINGS_STORE.register_schema(schema)
    }

    /// Add a listener
    pub fn add_listener(listener: Box<dyn SettingListener>) {
        SETTINGS_STORE.add_listener(listener)
    }

    /// Flush settings to disk
    pub fn flush() {
        // TODO: Flush settings
        log::debug!("Flushing settings");
    }
}

/// Flush all settings
pub fn flush_all() {
    APP_SETTINGS.flush();
}

/// Initialize settings with default schemas
pub fn init_default_schemas() -> SettingsResult<()> {
    // System settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("system.theme", SettingType::String)
            .default("default".into())
            .description("System theme name")
            .allowed(vec!["default".into(), "dark".into(), "light".into(), "high-contrast".into()])
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("system.language", SettingType::String)
            .default("en-US".into())
            .description("System language")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("system.timezone", SettingType::String)
            .default("UTC".into())
            .description("System timezone")
    )?;

    // Desktop settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("desktop.wallpaper", SettingType::String)
            .default("default".into())
            .description("Desktop wallpaper")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("desktop.animations", SettingType::Bool)
            .default(true.into())
            .description("Enable desktop animations")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("desktop.auto_hide_panel", SettingType::Bool)
            .default(false.into())
            .description("Auto-hide the panel")
    )?;

    // Window settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("window.snap_distance", SettingType::UInt)
            .default(10.into())
            .description("Window snap distance in pixels")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("window.enable_snapping", SettingType::Bool)
            .default(true.into())
            .description("Enable window snapping")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("window.animation_duration", SettingType::UInt)
            .default(200.into())
            .description("Window animation duration in milliseconds")
    )?;

    // Browser settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("browser.home_page", SettingType::String)
            .default("syro://home".into())
            .description("Browser home page")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("browser.search_engine", SettingType::String)
            .default("https://www.google.com/search?q={query}".into())
            .description("Browser search engine URL")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("browser.javascript_enabled", SettingType::Bool)
            .default(true.into())
            .description("Enable JavaScript in browser")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("browser.cookies_enabled", SettingType::Bool)
            .default(true.into())
            .description("Enable cookies in browser")
    )?;

    // Privacy settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("privacy.do_not_track", SettingType::Bool)
            .default(false.into())
            .description("Enable Do Not Track")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("privacy.clear_history_on_exit", SettingType::Bool)
            .default(false.into())
            .description("Clear browsing history on exit")
    )?;

    // Notification settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("notifications.enabled", SettingType::Bool)
            .default(true.into())
            .description("Enable notifications")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("notifications.popup_duration", SettingType::UInt)
            .default(5000.into())
            .description("Notification popup duration in milliseconds")
    )?;

    // Audio settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("audio.master_volume", SettingType::UInt)
            .default(70.into())
            .description("Master volume (0-100)")
            .min(0.into())
            .max(100.into())
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("audio.muted", SettingType::Bool)
            .default(false.into())
            .description("Master mute state")
    )?;

    // Security settings
    SETTINGS_STORE.register_schema(
        SettingSchema::new("security.automatic_updates", SettingType::Bool)
            .default(true.into())
            .description("Automatically install security updates")
    )?;

    SETTINGS_STORE.register_schema(
        SettingSchema::new("security.telemetry", SettingType::Bool)
            .default(false.into())
            .description("Share anonymous telemetry data")
    )?;

    Ok(())
}

// ============================================================================
// Application Settings Macros
// ============================================================================

/// Get a setting with a default value
#[macro_export]
macro_rules! setting_get {
    ($key:expr, $default:expr) => {
        $crate::APP_SETTINGS.get($key).unwrap_or_else(|_| $default.into())
    };
}

/// Set a setting
#[macro_export]
macro_rules! setting_set {
    ($key:expr, $value:expr) => {
        $crate::APP_SETTINGS.set($key, $value.into())
    };
}

/// Get a boolean setting
#[macro_export]
macro_rules! setting_bool {
    ($key:expr, $default:expr) => {
        $crate::setting_get!($key, $default).as_bool().unwrap_or($default)
    };
}

/// Get an integer setting
#[macro_export]
macro_rules! setting_int {
    ($key:expr, $default:expr) => {
        $crate::setting_get!($key, $default).as_int().unwrap_or($default)
    };
}

/// Get a string setting
#[macro_export]
macro_rules! setting_string {
    ($key:expr, $default:expr) => {
        $crate::setting_get!($key, $default).as_string().unwrap_or($default).to_string()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_init() {
        assert!(!is_initialized());

        let result = init();
        assert!(result.is_ok());
        assert!(is_initialized());

        shutdown();
        assert!(!is_initialized());
    }

    #[test]
    fn test_setting_value() {
        let v = SettingValue::Bool(true);
        assert!(v.is_bool());
        assert_eq!(v.as_bool(), Some(true));

        let v = SettingValue::Int(42);
        assert!(v.is_int());
        assert_eq!(v.as_int(), Some(42));

        let v = SettingValue::String("hello".to_string());
        assert!(v.is_string());
        assert_eq!(v.as_string(), Some("hello"));

        let v = SettingValue::Array(vec![SettingValue::Int(1), SettingValue::Int(2)]);
        assert!(v.is_array());
        assert_eq!(v.as_array().map(|a| a.len()), Some(2));
    }

    #[test]
    fn test_setting_schema() {
        let schema = SettingSchema::new("test", SettingType::String)
            .default("default".into())
            .description("Test setting")
            .required(true)
            .allowed(vec!["a".into(), "b".into(), "c".into()]);

        assert_eq!(schema.name, "test");
        assert_eq!(schema.default_value(), SettingValue::String("default".to_string()));
        assert!(schema.required);

        let value = SettingValue::String("a".to_string());
        assert!(schema.validate(&value).is_ok());

        let value = SettingValue::String("invalid".to_string());
        assert!(schema.validate(&value).is_err());
    }

    #[test]
    fn test_settings_store() {
        let store = SettingsStore::new();
        store.init();

        let schema = SettingSchema::new("test", SettingType::Int)
            .default(0.into())
            .min(0.into())
            .max(100.into());

        store.register_schema(schema).unwrap();

        assert!(store.has("test"));
        assert_eq!(store.get("test").unwrap(), SettingValue::Int(0));

        store.set("test", SettingValue::Int(42)).unwrap();
        assert_eq!(store.get("test").unwrap(), SettingValue::Int(42));

        store.set("test", SettingValue::Int(150)).unwrap_err();

        store.shutdown();
    }

    #[test]
    fn test_default_schemas() {
        init_default_schemas().unwrap();

        assert!(APP_SETTINGS.has("system.theme"));
        assert!(APP_SETTINGS.has("desktop.wallpaper"));
        assert!(APP_SETTINGS.has("window.snap_distance"));
        assert!(APP_SETTINGS.has("browser.home_page"));

        assert_eq!(
            APP_SETTINGS.get("system.theme").unwrap(),
            SettingValue::String("default".to_string())
        );
    }

    #[test]
    fn test_macros() {
        init_default_schemas().unwrap();

        let value = setting_get!("system.theme", "dark");
        assert_eq!(value, SettingValue::String("default".to_string()));

        setting_set!("system.theme", "dark").unwrap();
        let value = setting_string!("system.theme", "default");
        assert_eq!(value, "dark");

        setting_set!("desktop.animations", false).unwrap();
        let value = setting_bool!("desktop.animations", true);
        assert_eq!(value, false);

        setting_set!("window.snap_distance", 20).unwrap();
        let value = setting_int!("window.snap_distance", 10);
        assert_eq!(value, 20);
    }
}