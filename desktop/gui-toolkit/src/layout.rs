//! Layout management for the GUI toolkit
//!
//! This module provides layout management including:
//! - Layout engines
//! - Layout constraints
//! - Layout contexts
//! - Layout directions
//! - Layout calculations


use alloc::vec::Vec;
use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::format;
use core::any::Any;

use crate::{Rect, Size, Point, Padding, Margin, Alignment};

/// Layout direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutDirection {
    /// Left to right (LTR)
    LeftToRight,
    /// Right to left (RTL)
    RightToLeft,
    /// Top to bottom (TTB)
    TopToBottom,
    /// Bottom to top (BTT)
    BottomToTop,
}

impl Default for LayoutDirection {
    fn default() -> Self {
        Self::LeftToRight
    }
}

/// Layout constraints
#[derive(Debug, Clone, Copy)]
pub struct LayoutConstraints {
    /// Minimum width
    pub min_width: u32,
    /// Maximum width
    pub max_width: u32,
    /// Minimum height
    pub min_height: u32,
    /// Maximum height
    pub max_height: u32,
}

impl LayoutConstraints {
    /// Create new layout constraints
    pub const fn new(min_width: u32, max_width: u32, min_height: u32, max_height: u32) -> Self {
        Self {
            min_width,
            max_width,
            min_height,
            max_height,
        }
    }

    /// Create infinite constraints
    pub const fn infinite() -> Self {
        Self {
            min_width: 0,
            max_width: u32::MAX,
            min_height: 0,
            max_height: u32::MAX,
        }
    }

    /// Create constraints for a fixed size
    pub const fn fixed(width: u32, height: u32) -> Self {
        Self {
            min_width: width,
            max_width: width,
            min_height: height,
            max_height: height,
        }
    }

    /// Clamp a size to the constraints
    pub fn clamp(&self, size: Size) -> Size {
        Size {
            width: size.width.max(self.min_width).min(self.max_width),
            height: size.height.max(self.min_height).min(self.max_height),
        }
    }

    /// Check if the constraints are unbounded
    pub fn is_unbounded(&self) -> bool {
        self.max_width == u32::MAX || self.max_height == u32::MAX
    }
}

impl Default for LayoutConstraints {
    fn default() -> Self {
        Self::infinite()
    }
}

/// Layout context
#[derive(Debug, Clone)]
pub struct LayoutContext {
    /// Available size
    pub available: Size,
    /// Layout constraints
    pub constraints: LayoutConstraints,
    /// Layout direction
    pub direction: LayoutDirection,
    /// DPI scale factor
    pub dpi_scale: f32,
}

impl LayoutContext {
    /// Create a new layout context
    pub fn new(available: Size, constraints: LayoutConstraints) -> Self {
        Self {
            available,
            constraints,
            direction: LayoutDirection::LeftToRight,
            dpi_scale: 1.0,
        }
    }

    /// Get the available width
    pub fn available_width(&self) -> u32 {
        self.available.width
    }

    /// Get the available height
    pub fn available_height(&self) -> u32 {
        self.available.height
    }

    /// Check if the context is in RTL mode
    pub fn is_rtl(&self) -> bool {
        self.direction == LayoutDirection::RightToLeft
    }
}

/// Layout result for a single widget
#[derive(Debug, Clone)]
pub struct LayoutResult {
    /// Position of the widget
    pub position: Point,
    /// Size of the widget
    pub size: Size,
    /// Whether the layout was successful
    pub success: bool,
}

impl LayoutResult {
    /// Create a successful layout result
    pub fn success(position: Point, size: Size) -> Self {
        Self {
            position,
            size,
            success: true,
        }
    }

    /// Create a failed layout result
    pub fn failed() -> Self {
        Self {
            position: Point::new(0, 0),
            size: Size::new(0, 0),
            success: false,
        }
    }

    /// Get the rectangle of the layout result
    pub fn rect(&self) -> Rect {
        Rect::new(self.position.x, self.position.y, self.size.width, self.size.height)
    }
}

/// Layout trait for widgets
pub trait Layout: Any {
    /// Get the preferred size of the widget
    fn preferred_size(&self, context: &LayoutContext) -> Size;

    /// Layout the widget with given constraints
    fn layout(&mut self, context: &LayoutContext) -> LayoutResult;

    /// Get the minimum size of the widget
    fn minimum_size(&self) -> Size {
        Size::new(0, 0)
    }

    /// Get the maximum size of the widget
    fn maximum_size(&self) -> Size {
        Size::new(u32::MAX, u32::MAX)
    }
}

/// Box layout
#[derive(Debug, Clone)]
pub struct BoxLayout {
    /// Layout direction
    pub direction: LayoutDirection,
    /// Spacing between children
    pub spacing: u32,
    /// Padding around children
    pub padding: Padding,
    /// Alignment of children
    pub alignment: Alignment,
}

impl BoxLayout {
    /// Create a new box layout
    pub const fn new(direction: LayoutDirection) -> Self {
        Self {
            direction,
            spacing: 0,
            padding: Padding::zero(),
            alignment: Alignment::Start,
        }
    }

    /// Set spacing
    pub fn spacing(mut self, spacing: u32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Set padding
    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    /// Set alignment
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Layout children in the box
    pub fn layout_children(
       &self,
       children: &mut [Box<dyn crate::Widget>],
       context: &LayoutContext,
       ) -> Vec<LayoutResult> {
        let mut results = Vec::with_capacity(children.len());
        let mut offset = 0;
        let spacing = self.spacing;

        // Calculate available space for children
        let padding = self.padding;
        let available_width = context.available_width()
            .saturating_sub(padding.left + padding.right);
        let available_height = context.available_height()
            .saturating_sub(padding.top + padding.bottom);

        // Create child context
        let child_context = LayoutContext {
            available: Size::new(available_width, available_height),
            constraints: context.constraints,
            direction: context.direction,
            dpi_scale: context.dpi_scale,
        };

        // First pass: calculate preferred sizes
        let mut preferred_sizes: Vec<Size> = children
            .iter()
            .map(|child| child.preferred_size(&child_context))
            .collect();

        // Calculate total preferred size
        let is_horizontal = self.direction == LayoutDirection::LeftToRight
            || self.direction == LayoutDirection::RightToLeft;

        let total_spacing = if children.len() > 1 {
            (children.len() - 1) as u32 * spacing
        } else {
            0
        };

        let total_preferred_width = if is_horizontal {
            preferred_sizes.iter().map(|s| s.width).sum::<u32>() + total_spacing
        } else {
            preferred_sizes.iter().map(|s| s.width).max().unwrap_or(0)
        };

        let total_preferred_height = if is_horizontal {
            preferred_sizes.iter().map(|s| s.height).max().unwrap_or(0)
        } else {
            preferred_sizes.iter().map(|s| s.height).sum::<u32>() + total_spacing
        };

        // Calculate scaling factor
        let scale_width = if is_horizontal && total_preferred_width > 0 {
            available_width as f32 / total_preferred_width as f32
        } else if !is_horizontal && total_preferred_width > 0 {
            1.0
        } else {
            1.0
        };

        let scale_height = if !is_horizontal && total_preferred_height > 0 {
            available_height as f32 / total_preferred_height as f32
        } else if is_horizontal && total_preferred_height > 0 {
            1.0
        } else {
            1.0
        };

        // Second pass: layout children
        for (i, child) in children.iter_mut().enumerate() {
            let pref = preferred_sizes[i];

            // Calculate child size
            let mut child_width = if is_horizontal {
                (pref.width as f32 * scale_width) as u32
            } else {
                pref.width
            };

            let mut child_height = if is_horizontal {
                pref.height
            } else {
                (pref.height as f32 * scale_height) as u32
            };

            // Apply alignment
            let x = if is_horizontal {
                padding.left + offset
            } else {
                match self.alignment {
                    Alignment::Start => padding.left,
                    Alignment::Center => {
                        padding.left + (available_width.saturating_sub(child_width)) / 2
                    }
                    Alignment::End => padding.left + available_width.saturating_sub(child_width),
                    Alignment::Stretch => padding.left,
                }
            };

            let y = if is_horizontal {
                match self.alignment {
                    Alignment::Start => padding.top,
                    Alignment::Center => {
                        padding.top + (available_height.saturating_sub(child_height)) / 2
                    }
                    Alignment::End => padding.top + available_height.saturating_sub(child_height),
                    Alignment::Stretch => padding.top,
                }
            } else {
                padding.top + offset
            };

            if is_horizontal && self.alignment == Alignment::Stretch {
                child_height = available_height;
            }

            if !is_horizontal && self.alignment == Alignment::Stretch {
                child_width = available_width;
            }

            // Update child context with actual size
            let child_context = LayoutContext {
                available: Size::new(child_width, child_height),
                constraints: LayoutConstraints::fixed(child_width, child_height),
                direction: context.direction,
                dpi_scale: context.dpi_scale,
            };

            // Layout child
            let result = child.layout(&child_context);
            results.push(result);

            // Update offset
            if is_horizontal {
                offset += child_width + spacing;
            } else {
                offset += child_height + spacing;
            }
        }

        results
    }
}



impl Layout for BoxLayout {
    fn preferred_size(&self, _context: &LayoutContext) -> Size {
        Size::new(
            self.padding.left + self.padding.right,
            self.padding.top + self.padding.bottom,
        )
    }

    fn layout(&mut self, context: &LayoutContext) -> LayoutResult {
        let size = context.constraints.clamp(context.available);

        LayoutResult::success(
            Point::new(0, 0),
            size,
        )
    }
}



impl Default for BoxLayout {
    fn default() -> Self {
        Self::new(LayoutDirection::LeftToRight)
    }
}

/// Grid layout
#[derive(Debug, Clone)]
pub struct GridLayout {
    /// Number of columns
    pub columns: u32,
    /// Number of rows
    pub rows: u32,
    /// Column spacing
    pub column_spacing: u32,
    /// Row spacing
    pub row_spacing: u32,
    /// Padding around children
    pub padding: Padding,
}

impl GridLayout {
    /// Create a new grid layout
    pub const fn new(columns: u32, rows: u32) -> Self {
        Self {
            columns,
            rows,
            column_spacing: 0,
            row_spacing: 0,
            padding: Padding::zero(),
        }
    }

    /// Set column spacing
    pub fn column_spacing(mut self, spacing: u32) -> Self {
        self.column_spacing = spacing;
        self
    }

    /// Set row spacing
    pub fn row_spacing(mut self, spacing: u32) -> Self {
        self.row_spacing = spacing;
        self
    }

    /// Set padding
    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    /// Layout children in the grid
    pub fn layout_children<T: Layout>(
        &self,
        children: &mut [T],
        context: &LayoutContext,
    ) -> Vec<LayoutResult> {
        let mut results = Vec::with_capacity(children.len());
        let cols = self.columns as usize;
        let rows = self.rows as usize;

        // Calculate cell sizes
        let padding = self.padding;
        let available_width = context.available_width()
            .saturating_sub(padding.left + padding.right);
        let available_height = context.available_height()
            .saturating_sub(padding.top + padding.bottom);

        let cell_width = if cols > 0 {
            (available_width.saturating_sub((cols - 1) as u32 * self.column_spacing)) / cols as u32
        } else {
            0
        };

        let cell_height = if rows > 0 {
            (available_height.saturating_sub((rows - 1) as u32 * self.row_spacing)) / rows as u32
        } else {
            0
        };

        let child_context = LayoutContext {
            available: Size::new(cell_width, cell_height),
            constraints: LayoutConstraints::fixed(cell_width, cell_height),
            direction: context.direction,
            dpi_scale: context.dpi_scale,
        };

        // Layout each child
        for (i, child) in children.iter_mut().enumerate() {
            let row = i / cols;
            let col = i % cols;

            let x = padding.left + col as u32 * (cell_width + self.column_spacing);
            let y = padding.top + row as u32 * (cell_height + self.row_spacing);

            let result = child.layout(&child_context);
            results.push(result);
        }

        results
    }
}

impl Default for GridLayout {
    fn default() -> Self {
        Self::new(1, 1)
    }
}