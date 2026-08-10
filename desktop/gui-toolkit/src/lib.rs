//! Syro OS GUI Toolkit
//!
//! This crate provides a GUI toolkit for Syro OS applications including:
//! - Widget system
//! - Layout management
//! - Theming
//! - Accessibility
//! - Event handling
//! - Application framework

#![no_std]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::any::Any;
use core::sync::atomic::{AtomicU64, Ordering};
use alloc::format;

// Module exports
pub mod accessibility;
pub mod application;
pub mod layout;
pub mod theme;
pub mod widgets;

// Re-export for convenience
pub use accessibility::{Accessible, AccessibleRole, AccessibleState};
pub use application::Application;
pub use layout::{Layout, LayoutConstraints, LayoutContext, LayoutDirection};
pub use theme::{Theme, ThemeColors, ThemeManager, ThemeVariant};
pub use widgets::{Widget, WidgetId, WidgetState, Event, EventHandler, WidgetBuilder};

/// GUI toolkit version
pub const GUI_TOOLKIT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// GUI result type
pub type GuiResult<T> = core::result::Result<T, GuiError>;

/// GUI error types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuiError {
    /// Widget not found
    WidgetNotFound,
    /// Invalid widget state
    InvalidState,
    /// Layout error
    LayoutError,
    /// Theme error
    ThemeError,
    /// Font error
    FontError,
    /// Render error
    RenderError,
    /// Out of memory
    OutOfMemory,
    /// Invalid argument
    InvalidArgument,
    /// Not implemented
    NotImplemented,
}

impl core::fmt::Display for GuiError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::WidgetNotFound => write!(f, "Widget not found"),
            Self::InvalidState => write!(f, "Invalid widget state"),
            Self::LayoutError => write!(f, "Layout error"),
            Self::ThemeError => write!(f, "Theme error"),
            Self::FontError => write!(f, "Font error"),
            Self::RenderError => write!(f, "Render error"),
            Self::OutOfMemory => write!(f, "Out of memory"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

/// Widget ID counter
static WIDGET_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Generate a new widget ID
pub fn next_widget_id() -> WidgetId {
    WidgetId(WIDGET_ID_COUNTER.fetch_add(1, Ordering::SeqCst))
}

/// Point
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    /// X coordinate
    pub x: i32,
    /// Y coordinate
    pub y: i32,
}

impl Point {
    /// Create a new point
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Size
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    /// Width
    pub width: u32,
    /// Height
    pub height: u32,
}

impl Size {
    /// Create a new size
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

/// Rectangle
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// X position
    pub x: i32,
    /// Y position
    pub y: i32,
    /// Width
    pub width: u32,
    /// Height
    pub height: u32,
}

impl Rect {
    /// Create a new rectangle
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self { x, y, width, height }
    }

    /// Check if a point is inside the rectangle
    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.x
            && point.x < self.x + self.width as i32
            && point.y >= self.y
            && point.y < self.y + self.height as i32
    }

    /// Check if this rectangle intersects another
    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.width as i32
            && self.x + self.width as i32 > other.x
            && self.y < other.y + other.height as i32
            && self.y + self.height as i32 > other.y
    }

    /// Get the center point
    pub fn center(&self) -> Point {
        Point {
            x: self.x + self.width as i32 / 2,
            y: self.y + self.height as i32 / 2,
        }
    }

    /// Inset the rectangle
    pub fn inset(&self, amount: u32) -> Self {
        Self {
            x: self.x + amount as i32,
            y: self.y + amount as i32,
            width: self.width.saturating_sub(amount * 2),
            height: self.height.saturating_sub(amount * 2),
        }
    }
}

/// Padding
#[derive(Debug, Clone, Copy)]
pub struct Padding {
    /// Top padding
    pub top: u32,
    /// Right padding
    pub right: u32,
    /// Bottom padding
    pub bottom: u32,
    /// Left padding
    pub left: u32,
}

impl Padding {
    /// Create new padding with all sides equal
    pub const fn all(value: u32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Create new padding with horizontal and vertical values
    pub const fn hv(h: u32, v: u32) -> Self {
        Self {
            top: v,
            right: h,
            bottom: v,
            left: h,
        }
    }

    /// Create zero padding
    pub const fn zero() -> Self {
        Self {
            top: 0,
            right: 0,
            bottom: 0,
            left: 0,
        }
    }
}

impl Default for Padding {
    fn default() -> Self {
        Self::zero()
    }
}

/// Margin
#[derive(Debug, Clone, Copy)]
pub struct Margin {
    /// Top margin
    pub top: u32,
    /// Right margin
    pub right: u32,
    /// Bottom margin
    pub bottom: u32,
    /// Left margin
    pub left: u32,
}

impl Margin {
    /// Create new margin with all sides equal
    pub const fn all(value: u32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Create new margin with horizontal and vertical values
    pub const fn hv(h: u32, v: u32) -> Self {
        Self {
            top: v,
            right: h,
            bottom: v,
            left: h,
        }
    }

    /// Create zero margin
    pub const fn zero() -> Self {
        Self {
            top: 0,
            right: 0,
            bottom: 0,
            left: 0,
        }
    }
}

impl Default for Margin {
    fn default() -> Self {
        Self::zero()
    }
}

/// Alignment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// Start alignment (top/left)
    Start,
    /// Center alignment
    Center,
    /// End alignment (bottom/right)
    End,
    /// Stretch to fill
    Stretch,
}

impl Default for Alignment {
    fn default() -> Self {
        Self::Start
    }
}

/// Font
#[derive(Debug, Clone)]
pub struct Font {
    /// Font family
    pub family: String,
    /// Font size in points
    pub size: f32,
    /// Bold flag
    pub bold: bool,
    /// Italic flag
    pub italic: bool,
    /// Underline flag
    pub underline: bool,
    /// Font data (if loaded)
    pub data: Option<Vec<u8>>,
}

impl Font {
    /// Create a new font
    pub fn new(family: &str, size: f32) -> Self {
        Self {
            family: family.to_string(),
            size,
            bold: false,
            italic: false,
            underline: false,
            data: None,
        }
    }

    /// Set bold
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Set italic
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Set underline
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    /// Load font data
    pub fn load_data(mut self, data: Vec<u8>) -> Self {
        self.data = Some(data);
        self
    }
}

impl Default for Font {
    fn default() -> Self {
        Self::new("sans-serif", 12.0)
    }
}

/// Color
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Red component (0-255)
    pub r: u8,
    /// Green component (0-255)
    pub g: u8,
    /// Blue component (0-255)
    pub b: u8,
    /// Alpha component (0-255)
    pub a: u8,
}

impl Color {
    /// Create a new color
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Create an opaque color
    pub const fn opaque(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Create a transparent color
    pub const fn transparent(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Create a color from a hex string (#RRGGBB or #RRGGBBAA)
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Self::opaque(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Self::new(r, g, b, a))
            }
            _ => None,
        }
    }

    /// Get the color as a hex string
    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    /// Check if the color is transparent
    pub fn is_transparent(&self) -> bool {
        self.a == 0
    }

    /// Check if the color is opaque
    pub fn is_opaque(&self) -> bool {
        self.a == 255
    }

    /// Blend two colors
    pub fn blend(&self, other: &Color) -> Color {
        let a1 = self.a as f32 / 255.0;
        let a2 = other.a as f32 / 255.0;
        let a = a1 + a2 * (1.0 - a1);

        if a == 0.0 {
            return Color::new(0, 0, 0, 0);
        }

        Color {
            r: ((self.r as f32 * a1 + other.r as f32 * a2 * (1.0 - a1)) / a) as u8,
            g: ((self.g as f32 * a1 + other.g as f32 * a2 * (1.0 - a1)) / a) as u8,
            b: ((self.b as f32 * a1 + other.b as f32 * a2 * (1.0 - a1)) / a) as u8,
            a: (a * 255.0) as u8,
        }
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::opaque(0, 0, 0)
    }
}

/// Border style
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderStyle {
    /// No border
    None,
    /// Solid border
    Solid,
    /// Dashed border
    Dashed,
    /// Dotted border
    Dotted,
    /// Double border
    Double,
    /// Rounded border
    Rounded,
}

impl Default for BorderStyle {
    fn default() -> Self {
        Self::None
    }
}

/// Border
#[derive(Debug, Clone)]
pub struct Border {
    /// Border style
    pub style: BorderStyle,
    /// Border width
    pub width: u32,
    /// Border color
    pub color: Color,
    /// Corner radius
    pub radius: u32,
}

impl Border {
    /// Create a new border
    pub fn new(style: BorderStyle, width: u32, color: Color) -> Self {
        Self {
            style,
            width,
            color,
            radius: 0,
        }
    }

    /// Set corner radius
    pub fn with_radius(mut self, radius: u32) -> Self {
        self.radius = radius;
        self
    }
}

impl Default for Border {
    fn default() -> Self {
        Self::new(BorderStyle::None, 0, Color::opaque(0, 0, 0))
    }
}

/// Shadow
#[derive(Debug, Clone)]
pub struct Shadow {
    /// Shadow offset X
    pub offset_x: i32,
    /// Shadow offset Y
    pub offset_y: i32,
    /// Shadow blur radius
    pub blur: u32,
    /// Shadow spread
    pub spread: u32,
    /// Shadow color
    pub color: Color,
}

impl Shadow {
    /// Create a new shadow
    pub fn new(offset_x: i32, offset_y: i32, blur: u32, color: Color) -> Self {
        Self {
            offset_x,
            offset_y,
            blur,
            spread: 0,
            color,
        }
    }

    /// Set spread
    pub fn with_spread(mut self, spread: u32) -> Self {
        self.spread = spread;
        self
    }
}

impl Default for Shadow {
    fn default() -> Self {
        Self::new(0, 2, 4, Color::new(0, 0, 0, 64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect() {
        let rect = Rect::new(10, 20, 100, 50);
        assert!(rect.contains(Point::new(50, 40)));
        assert!(!rect.contains(Point::new(0, 0)));
        assert!(!rect.contains(Point::new(150, 40)));

        let other = Rect::new(50, 30, 100, 50);
        assert!(rect.intersects(&other));
    }

    #[test]
    fn test_color_from_hex() {
        let color = Color::from_hex("#ff0000").unwrap();
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
        assert_eq!(color.a, 255);

        let color = Color::from_hex("#ff000080").unwrap();
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
        assert_eq!(color.a, 128);
    }

    #[test]
    fn test_color_blend() {
        let c1 = Color::opaque(255, 0, 0);
        let c2 = Color::new(0, 0, 255, 128);
        let blended = c1.blend(&c2);
        assert!(blended.r > 0);
        assert!(blended.b > 0);
        assert!(blended.a > 0);
    }
}