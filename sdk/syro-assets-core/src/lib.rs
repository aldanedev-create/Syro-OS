#![no_std]

extern crate alloc;

use alloc::string::String;

/// Stable logical asset identifiers shared by the runtime and host-side asset layers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssetId(&'static str);

impl AssetId {
    pub const fn new(value: &'static str) -> Self {
        Self(value)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// Fixed-size theme data that is safe to use in no_std environments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ThemeData {
    pub name: [u8; 32],
    pub background: [u8; 4],
    pub surface: [u8; 4],
    pub elevated_surface: [u8; 4],
    pub primary: [u8; 4],
    pub secondary: [u8; 4],
    pub text_primary: [u8; 4],
    pub text_secondary: [u8; 4],
    pub border: [u8; 4],
    pub danger: [u8; 4],
    pub warning: [u8; 4],
    pub success: [u8; 4],
    pub corner_radius: u16,
    pub spacing_small: u16,
    pub spacing_medium: u16,
    pub spacing_large: u16,
    pub spacing_extra_large: u16,
}

impl ThemeData {
    pub const fn default() -> Self {
        Self {
            name: [0; 32],
            background: [0x1b, 0x1b, 0x1e, 0xff],
            surface: [0x24, 0x24, 0x2c, 0xff],
            elevated_surface: [0x2d, 0x2d, 0x36, 0xff],
            primary: [0x5b, 0x7c, 0xff, 0xff],
            secondary: [0x00, 0xc2, 0x9a, 0xff],
            text_primary: [0xf4, 0xf4, 0xf5, 0xff],
            text_secondary: [0xcb, 0xd1, 0xd9, 0xff],
            border: [0x55, 0x5b, 0x66, 0xff],
            danger: [0xef, 0x44, 0x44, 0xff],
            warning: [0xff, 0xb0, 0x3a, 0xff],
            success: [0x32, 0xd3, 0x7f, 0xff],
            corner_radius: 8,
            spacing_small: 4,
            spacing_medium: 8,
            spacing_large: 12,
            spacing_extra_large: 16,
        }
    }

    pub fn from_toml_bytes(bytes: &[u8]) -> Option<Self> {
        let text = core::str::from_utf8(bytes).ok()?;
        let mut theme = Self::default();
        let mut section = "";

        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(inner) = line.strip_prefix('[').and_then(|value| value.strip_suffix(']')) {
                section = inner;
                continue;
            }
            let (key, value) = line.split_once('=')?;
            let value = value.trim().trim_matches('"');
            match (section, key.trim()) {
                ("theme", "name") => copy_text(&mut theme.name, value),
                ("colors", "background") => theme.background = parse_color(value)?,
                ("colors", "surface") => theme.surface = parse_color(value)?,
                ("colors", "surface_variant") => theme.elevated_surface = parse_color(value)?,
                ("colors", "primary") => theme.primary = parse_color(value)?,
                ("colors", "secondary") => theme.secondary = parse_color(value)?,
                ("colors", "foreground") => theme.text_primary = parse_color(value)?,
                ("colors", "on_surface_variant") => theme.text_secondary = parse_color(value)?,
                ("colors", "border") => theme.border = parse_color(value)?,
                ("colors", "error") => theme.danger = parse_color(value)?,
                ("colors", "warning") => theme.warning = parse_color(value)?,
                ("colors", "success") => theme.success = parse_color(value)?,
                ("sizes", "radius") => theme.corner_radius = value.parse().ok()?,
                ("sizes", "small") => theme.spacing_small = value.parse().ok()?,
                ("sizes", "medium") => theme.spacing_medium = value.parse().ok()?,
                ("sizes", "large") => theme.spacing_large = value.parse().ok()?,
                ("sizes", "xl") => theme.spacing_extra_large = value.parse().ok()?,
                _ => {}
            }
        }

        Some(theme)
    }
}

fn copy_text(destination: &mut [u8; 32], source: &str) {
    let bytes = source.as_bytes();
    let len = core::cmp::min(bytes.len(), destination.len());
    destination[..len].copy_from_slice(&bytes[..len]);
    for byte in &mut destination[len..] {
        *byte = 0;
    }
}

fn parse_color(value: &str) -> Option<[u8; 4]> {
    let hex = value.strip_prefix('#')?;
    let mut bytes = [0u8; 4];
    if hex.len() == 6 {
        for index in 0..3 {
            let start = index * 2;
            bytes[index] = u8::from_str_radix(&hex[start..start + 2], 16).ok()?;
        }
        bytes[3] = 0xff;
        Some(bytes)
    } else if hex.len() == 8 {
        for index in 0..4 {
            let start = index * 2;
            bytes[index] = u8::from_str_radix(&hex[start..start + 2], 16).ok()?;
        }
        Some(bytes)
    } else {
        None
    }
}

pub const ASSET_BROWSER_ICON: AssetId = AssetId::new("syro.icon.browser");
pub const ASSET_TERMINAL_ICON: AssetId = AssetId::new("syro.icon.terminal");
pub const ASSET_EDITOR_ICON: AssetId = AssetId::new("syro.icon.editor");
pub const ASSET_HOME_ICON: AssetId = AssetId::new("syro.icon.home");
pub const ASSET_FOLDER_ICON: AssetId = AssetId::new("syro.icon.folder");
pub const ASSET_FILE_ICON: AssetId = AssetId::new("syro.icon.file");
pub const ASSET_WALLPAPER_DEFAULT: AssetId = AssetId::new("syro.wallpaper.default");
pub const THEME_HIGH_CONTRAST: AssetId = AssetId::new("syro.theme.high-contrast");
