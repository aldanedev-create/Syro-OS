//! Syro theme parsing and common color structures.

use std::collections::BTreeMap;

use crate::AssetError;

/// An sRGB color with an explicit alpha channel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color {
    /// Red channel.
    pub red: u8,
    /// Green channel.
    pub green: u8,
    /// Blue channel.
    pub blue: u8,
    /// Alpha channel.
    pub alpha: u8,
}

impl Color {
    /// Parses `#RRGGBB` or `#RRGGBBAA` notation.
    pub fn parse(value: &str) -> Result<Self, AssetError> {
        let hex = value.strip_prefix('#').ok_or_else(|| AssetError::Theme(format!("expected hex color, found {value}")))?;
        let byte = |range: std::ops::Range<usize>| {
            u8::from_str_radix(&hex[range], 16)
                .map_err(|_| AssetError::Theme(format!("invalid color {value}")))
        };
        match hex.len() {
            6 => Ok(Self { red: byte(0..2)?, green: byte(2..4)?, blue: byte(4..6)?, alpha: 255 }),
            8 => Ok(Self { red: byte(0..2)?, green: byte(2..4)?, blue: byte(4..6)?, alpha: byte(6..8)? }),
            _ => Err(AssetError::Theme(format!("invalid color width for {value}"))),
        }
    }
}

/// Shared spacing values for Syro applications.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SpacingScale {
    /// Compact spacing.
    pub small: u16,
    /// Normal spacing.
    pub medium: u16,
    /// Large spacing.
    pub large: u16,
    /// Extra-large spacing.
    pub extra_large: u16,
}

/// A theme read from a Syro theme definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyroTheme {
    /// Display name.
    pub name: String,
    /// Primary application background.
    pub background: Color,
    /// Standard surface color.
    pub surface: Color,
    /// Elevated surface color.
    pub elevated_surface: Color,
    /// Main accent color.
    pub primary: Color,
    /// Secondary accent color.
    pub secondary: Color,
    /// Foreground color for primary text.
    pub text_primary: Color,
    /// Foreground color for secondary text.
    pub text_secondary: Color,
    /// Border color.
    pub border: Color,
    /// Error color.
    pub danger: Color,
    /// Warning color.
    pub warning: Color,
    /// Success color.
    pub success: Color,
    /// Default widget corner radius.
    pub corner_radius: u16,
    /// Shared spacing values.
    pub spacing: SpacingScale,
}

impl SyroTheme {
    /// Parses the subset of Syro theme TOML required by every application.
    pub fn from_toml(text: &str) -> Result<Self, AssetError> {
        let mut section = String::new();
        let mut values = BTreeMap::<String, String>::new();

        for (index, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].to_owned();
                continue;
            }
            let Some((raw_key, raw_value)) = line.split_once('=') else {
                return Err(AssetError::InvalidManifest { line: index + 1, message: "expected key = value".to_owned() });
            };
            let key = raw_key.trim();
            let raw_value = raw_value.trim();
            let value = if let Some(quoted) = raw_value.strip_prefix('"') {
                let Some(end) = quoted.find('"') else {
                    return Err(AssetError::InvalidManifest { line: index + 1, message: "unterminated quoted value".to_owned() });
                };
                &quoted[..end]
            } else {
                raw_value.split('#').next().unwrap_or("").trim()
            };
            values.insert(format!("{section}.{key}"), value.to_owned());
        }

        let value = |key: &str| values.get(key).map(String::as_str).ok_or_else(|| AssetError::Theme(format!("missing {key}")));
        let color = |key: &str| Color::parse(value(key)?);
        let number = |key: &str| value(key)?.parse::<u16>().map_err(|_| AssetError::Theme(format!("{key} is not an unsigned integer")));

        Ok(Self {
            name: value("theme.name")?.to_owned(),
            background: color("colors.background")?,
            surface: color("colors.surface")?,
            elevated_surface: color("colors.surface_variant")?,
            primary: color("colors.primary")?,
            secondary: color("colors.secondary")?,
            text_primary: color("colors.foreground")?,
            text_secondary: color("colors.on_surface_variant")?,
            border: color("colors.border")?,
            danger: color("colors.error")?,
            warning: color("colors.warning")?,
            success: color("colors.success")?,
            corner_radius: number("sizes.radius")?,
            spacing: SpacingScale {
                small: number("sizes.small")?,
                medium: number("sizes.medium")?,
                large: number("sizes.large")?,
                extra_large: number("sizes.xl")?,
            },
        })
    }
}
