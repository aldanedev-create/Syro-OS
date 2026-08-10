//! Theming support for the GUI toolkit
//!
//! This module provides theming including:
//! - Theme colors
//! - Theme variants (light/dark)
//! - Theme manager
//! - Theme loading and switching

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::string::ToString;
use alloc::sync::Arc;
use alloc::vec::Vec;
use crate::{Border, Color, Font, Shadow};
use spin::{Lazy, RwLock};

/// Theme variant
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeVariant {
    /// Light theme
    Light,
    /// Dark theme
    Dark,
    /// High contrast theme
    HighContrast,
}

impl Default for ThemeVariant {
    fn default() -> Self {
        Self::Light
    }
}

/// Theme colors
#[derive(Debug, Clone)]
pub struct ThemeColors {
    /// Primary color
    pub primary: Color,
    /// Secondary color
    pub secondary: Color,
    /// Background color
    pub background: Color,
    /// Foreground (text) color
    pub foreground: Color,
    /// Border color
    pub border: Color,
    /// Shadow color
    pub shadow: Color,
    /// Success color
    pub success: Color,
    /// Warning color
    pub warning: Color,
    /// Error color
    pub error: Color,
    /// Info color
    pub info: Color,
    /// Link color
    pub link: Color,
    /// Hover background
    pub hover_background: Color,
    /// Active background
    pub active_background: Color,
    /// Selected background
    pub selected_background: Color,
    /// Disabled background
    pub disabled_background: Color,
    /// Disabled foreground
    pub disabled_foreground: Color,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self::light()
    }
}

impl ThemeColors {
    /// Create light theme colors
    pub fn light() -> Self {
        Self {
            primary: Color::opaque(0x21, 0x96, 0xF3),
            secondary: Color::opaque(0x75, 0x75, 0x75),
            background: Color::opaque(0xFF, 0xFF, 0xFF),
            foreground: Color::opaque(0x21, 0x21, 0x21),
            border: Color::opaque(0xE0, 0xE0, 0xE0),
            shadow: Color::new(0, 0, 0, 64),
            success: Color::opaque(0x4C, 0xAF, 0x50),
            warning: Color::opaque(0xFF, 0x98, 0x00),
            error: Color::opaque(0xF4, 0x43, 0x36),
            info: Color::opaque(0x21, 0x96, 0xF3),
            link: Color::opaque(0x1A, 0x73, 0xE8),
            hover_background: Color::new(0, 0, 0, 12),
            active_background: Color::new(0, 0, 0, 24),
            selected_background: Color::new(0x21, 0x96, 0xF3, 48),
            disabled_background: Color::opaque(0xEE, 0xEE, 0xEE),
            disabled_foreground: Color::opaque(0x9E, 0x9E, 0x9E),
        }
    }

    /// Create dark theme colors
    pub fn dark() -> Self {
        Self {
            primary: Color::opaque(0x21, 0x96, 0xF3),
            secondary: Color::opaque(0xAE, 0xAE, 0xAE),
            background: Color::opaque(0x12, 0x12, 0x12),
            foreground: Color::opaque(0xEE, 0xEE, 0xEE),
            border: Color::opaque(0x33, 0x33, 0x33),
            shadow: Color::new(0, 0, 0, 128),
            success: Color::opaque(0x66, 0xBB, 0x6A),
            warning: Color::opaque(0xFF, 0xB7, 0x4D),
            error: Color::opaque(0xEF, 0x53, 0x50),
            info: Color::opaque(0x42, 0xA5, 0xF5),
            link: Color::opaque(0x42, 0xA5, 0xF5),
            hover_background: Color::new(0xFF, 0xFF, 0xFF, 12),
            active_background: Color::new(0xFF, 0xFF, 0xFF, 24),
            selected_background: Color::new(0x21, 0x96, 0xF3, 48),
            disabled_background: Color::opaque(0x33, 0x33, 0x33),
            disabled_foreground: Color::opaque(0x66, 0x66, 0x66),
        }
    }

    /// Create high contrast theme colors
    pub fn high_contrast() -> Self {
        Self {
            primary: Color::opaque(0xFF, 0xFF, 0xFF),
            secondary: Color::opaque(0xCC, 0xCC, 0xCC),
            background: Color::opaque(0x00, 0x00, 0x00),
            foreground: Color::opaque(0xFF, 0xFF, 0xFF),
            border: Color::opaque(0xFF, 0xFF, 0xFF),
            shadow: Color::new(0, 0, 0, 0),
            success: Color::opaque(0x00, 0xFF, 0x00),
            warning: Color::opaque(0xFF, 0xFF, 0x00),
            error: Color::opaque(0xFF, 0x00, 0x00),
            info: Color::opaque(0x00, 0xFF, 0xFF),
            link: Color::opaque(0x00, 0xFF, 0xFF),
            hover_background: Color::new(0xFF, 0xFF, 0xFF, 32),
            active_background: Color::new(0xFF, 0xFF, 0xFF, 64),
            selected_background: Color::new(0xFF, 0xFF, 0xFF, 48),
            disabled_background: Color::opaque(0x44, 0x44, 0x44),
            disabled_foreground: Color::opaque(0x88, 0x88, 0x88),
        }
    }
}

/// Theme definition
#[derive(Debug, Clone)]
pub struct Theme {
    /// Theme name
    pub name: String,
    /// Theme variant
    pub variant: ThemeVariant,
    /// Colors
    pub colors: ThemeColors,
    /// Fonts
    pub fonts: ThemeFonts,
    /// Sizes
    pub sizes: ThemeSizes,
    /// Border styles
    pub borders: ThemeBorders,
    /// Shadows
    pub shadows: ThemeShadows,
}

/// Theme fonts
#[derive(Debug, Clone)]
pub struct ThemeFonts {
    /// Default font
    pub default: Font,
    /// Heading font
    pub heading: Font,
    /// Monospace font
    pub monospace: Font,
    /// UI font
    pub ui: Font,
}

impl Default for ThemeFonts {
    fn default() -> Self {
        Self {
            default: Font::new("sans-serif", 12.0),
            heading: Font::new("sans-serif", 18.0).bold(),
            monospace: Font::new("monospace", 12.0),
            ui: Font::new("sans-serif", 12.0),
        }
    }
}

/// Theme sizes
#[derive(Debug, Clone)]
pub struct ThemeSizes {
    /// Small spacing (4px)
    pub small: u32,
    /// Medium spacing (8px)
    pub medium: u32,
    /// Large spacing (16px)
    pub large: u32,
    /// XL spacing (24px)
    pub xl: u32,
    /// XXL spacing (32px)
    pub xxl: u32,
    /// Border radius
    pub radius: u32,
    /// Border width
    pub border_width: u32,
    /// Icon size
    pub icon: u32,
    /// Control height
    pub control_height: u32,
    /// Control padding
    pub control_padding: u32,
}

impl Default for ThemeSizes {
    fn default() -> Self {
        Self {
            small: 4,
            medium: 8,
            large: 16,
            xl: 24,
            xxl: 32,
            radius: 4,
            border_width: 1,
            icon: 24,
            control_height: 36,
            control_padding: 8,
        }
    }
}

/// Theme borders
#[derive(Debug, Clone)]
pub struct ThemeBorders {
    /// Default border
    pub default: Border,
    /// Focus border
    pub focus: Border,
    /// Error border
    pub error: Border,
    /// Success border
    pub success: Border,
}

impl Default for ThemeBorders {
    fn default() -> Self {
        let border_width = 1;
        Self {
            default: Border::new(
                crate::BorderStyle::Solid,
                border_width,
                Color::opaque(0xCC, 0xCC, 0xCC),
            ),
            focus: Border::new(
                crate::BorderStyle::Solid,
                border_width,
                Color::opaque(0x21, 0x96, 0xF3),
            ),
            error: Border::new(
                crate::BorderStyle::Solid,
                border_width,
                Color::opaque(0xF4, 0x43, 0x36),
            ),
            success: Border::new(
                crate::BorderStyle::Solid,
                border_width,
                Color::opaque(0x4C, 0xAF, 0x50),
            ),
        }
    }
}

/// Theme shadows
#[derive(Debug, Clone)]
pub struct ThemeShadows {
    /// Small shadow
    pub small: Shadow,
    /// Medium shadow
    pub medium: Shadow,
    /// Large shadow
    pub large: Shadow,
}

impl Default for ThemeShadows {
    fn default() -> Self {
        Self {
            small: Shadow::new(0, 1, 3, Color::new(0, 0, 0, 32)),
            medium: Shadow::new(0, 4, 6, Color::new(0, 0, 0, 64)),
            large: Shadow::new(0, 8, 16, Color::new(0, 0, 0, 96)),
        }
    }
}

impl Theme {
    /// Create a new theme
    pub fn new(name: &str, variant: ThemeVariant) -> Self {
        let colors = match variant {
            ThemeVariant::Light => ThemeColors::light(),
            ThemeVariant::Dark => ThemeColors::dark(),
            ThemeVariant::HighContrast => ThemeColors::high_contrast(),
        };

        Self {
            name: name.to_string(),
            variant,
            colors,
            fonts: ThemeFonts::default(),
            sizes: ThemeSizes::default(),
            borders: ThemeBorders::default(),
            shadows: ThemeShadows::default(),
        }
    }

    /// Create a light theme
    pub fn light() -> Self {
        Self::new("light", ThemeVariant::Light)
    }

    /// Create a dark theme
    pub fn dark() -> Self {
        Self::new("dark", ThemeVariant::Dark)
    }

    /// Create a high contrast theme
    pub fn high_contrast() -> Self {
        Self::new("high-contrast", ThemeVariant::HighContrast)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

/// Theme manager
pub struct ThemeManager {
    /// Available themes
    themes: BTreeMap<String, Arc<Theme>>,
    /// Current theme
    current: String,
    /// Default theme name
    default_name: String,
}

impl ThemeManager {
    /// Create a new theme manager
    pub fn new() -> Self {
        let mut manager = Self {
            themes: BTreeMap::new(),
            current: "default".to_string(),
            default_name: "default".to_string(),
        };

        // Add default themes
        manager.add_theme(Theme::light());
        manager.add_theme(Theme::dark());
        manager.add_theme(Theme::high_contrast());

        manager
    }

    /// Add a theme
    pub fn add_theme(&mut self, theme: Theme) {
        let name = theme.name.clone();
        self.themes.insert(name, Arc::new(theme));
    }

    /// Remove a theme
    pub fn remove_theme(&mut self, name: &str) -> bool {
        if name == self.default_name {
            return false;
        }
        self.themes.remove(name).is_some()
    }

    /// Set the current theme
    pub fn set_theme(&mut self, name: &str) -> bool {
        if self.themes.contains_key(name) {
            self.current = name.to_string();
            true
        } else {
            false
        }
    }

    /// Get the current theme
    pub fn current(&self) -> Arc<Theme> {
        self.themes
            .get(&self.current)
            .cloned()
            .unwrap_or_else(|| self.themes.get(&self.default_name).cloned().unwrap())
    }

    /// Get a theme by name
    pub fn get(&self, name: &str) -> Option<Arc<Theme>> {
        self.themes.get(name).cloned()
    }

    /// Get all theme names
    pub fn names(&self) -> Vec<&str> {
        self.themes.keys().map(|s| s.as_str()).collect()
    }

    /// Set the default theme
    pub fn set_default(&mut self, name: &str) -> bool {
        if self.themes.contains_key(name) {
            self.default_name = name.to_string();
            true
        } else {
            false
        }
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread-safe lazy global theme manager instance
static THEME_MANAGER: Lazy<RwLock<ThemeManager>> = Lazy::new(|| RwLock::new(ThemeManager::new()));

/// Re-initialize the global theme manager to default state
pub fn init() {
    *THEME_MANAGER.write() = ThemeManager::new();
}

/// Perform an operation with read access to the global `ThemeManager`
pub fn with_manager<F, R>(f: F) -> R
where
    F: FnOnce(&ThemeManager) -> R,
{
    f(&THEME_MANAGER.read())
}

/// Perform an operation with write access to the global `ThemeManager`
pub fn with_manager_mut<F, R>(f: F) -> R
where
    F: FnOnce(&mut ThemeManager) -> R,
{
    f(&mut THEME_MANAGER.write())
}

/// Get the current theme from the global manager
pub fn current_theme() -> Arc<Theme> {
    THEME_MANAGER.read().current()
}

/// Set the current theme on the global manager
pub fn set_theme(name: &str) -> bool {
    THEME_MANAGER.write().set_theme(name)
}