//! Widget system for the GUI toolkit
//!
//! This module provides the widget system including:
//! - Base widget types
//! - Container widgets
//! - Control widgets
//! - Event handling
//! - Widget builders

use crate::{
    Rect, Point, Size, Color, Font, Border, Shadow, Padding, Margin,
    Layout, LayoutContext, LayoutConstraints, Alignment,
    GuiResult, GuiError, next_widget_id,
};
use crate::layout::LayoutResult;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::sync::Arc;
use core::cell::RefCell;
use core::any::Any;
use alloc::string::ToString;

/// Widget ID
#[derive(Debug, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WidgetId(pub u64);

impl WidgetId {
    /// Create a new widget ID
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Get the raw ID
    pub fn raw(&self) -> u64 {
        self.0
    }
}

/// Widget state
#[derive(Debug, Copy)]
pub struct WidgetState {
    /// Focused flag
    pub focused: bool,
    /// Hovered flag
    pub hovered: bool,
    /// Pressed flag
    pub pressed: bool,
    /// Disabled flag
    pub disabled: bool,
    /// Visible flag
    pub visible: bool,
    /// Dirty flag (needs redraw)
    pub dirty: bool,
}

impl Default for WidgetState {
    fn default() -> Self {
        Self {
            focused: false,
            hovered: false,
            pressed: false,
            disabled: false,
            visible: true,
            dirty: true,
        }
    }
}

/// Event types
#[derive(Debug)]
pub enum Event {
    /// Mouse enter
    MouseEnter,
    /// Mouse leave
    MouseLeave,
    /// Mouse move
    MouseMove { position: Point },
    /// Mouse down
    MouseDown { position: Point, button: MouseButton },
    /// Mouse up
    MouseUp { position: Point, button: MouseButton },
    /// Mouse click
    MouseClick { position: Point, button: MouseButton },
    /// Mouse double click
    MouseDoubleClick { position: Point, button: MouseButton },
    /// Key down
    KeyDown { keycode: u32, modifiers: KeyModifiers },
    /// Key up
    KeyUp { keycode: u32, modifiers: KeyModifiers },
    /// Key press (character)
    KeyPress { character: char, modifiers: KeyModifiers },
    /// Focus in
    FocusIn,
    /// Focus out
    FocusOut,
    /// Value changed
    ValueChanged { value: Box<dyn Any> },
    /// Action triggered
    Action,
    /// Custom event
    Custom(Box<dyn Any>),
}

/// Mouse button
#[derive(Debug, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Button4,
    Button5,
}

/// Key modifiers
#[derive(Debug,  Copy, Default)]
pub struct KeyModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

/// Event handler trait
pub trait EventHandler {
    /// Handle an event
    fn handle_event(&mut self, event: &Event) -> bool;
}

/// Widget trait
pub trait Widget: Layout + EventHandler {
    /// Get the widget ID
    fn id(&self) -> WidgetId;

    /// Get the widget state
    fn state(&self) -> WidgetState;

    /// Get the widget state (mutable)
    fn state_mut(&mut self) -> &mut WidgetState;

    /// Get the widget position
    fn position(&self) -> Point;

    /// Set the widget position
    fn set_position(&mut self, position: Point);

    /// Get the widget size
    fn size(&self) -> Size;

    /// Set the widget size
    fn set_size(&mut self, size: Size);

    /// Get the widget rectangle
    fn rect(&self) -> Rect {
        Rect::new(
            self.position().x,
            self.position().y,
            self.size().width,
            self.size().height,
        )
    }

    /// Set the widget rectangle
    fn set_rect(&mut self, rect: Rect) {
        self.set_position(Point::new(rect.x, rect.y));
        self.set_size(Size::new(rect.width, rect.height));
    }

    /// Check if the widget contains a point
    fn contains(&self, point: Point) -> bool {
        self.rect().contains(point)
    }

    /// Check if the widget is enabled
    fn is_enabled(&self) -> bool {
        !self.state().disabled
    }

    /// Set the enabled state
    fn set_enabled(&mut self, enabled: bool) {
        self.state_mut().disabled = !enabled;
    }

    /// Check if the widget is visible
    fn is_visible(&self) -> bool {
        self.state().visible
    }

    /// Set the visible state
    fn set_visible(&mut self, visible: bool) {
        self.state_mut().visible = visible;
    }

    /// Check if the widget needs redraw
    fn is_dirty(&self) -> bool {
        self.state().dirty
    }

    /// Mark the widget as clean (after redraw)
    fn set_clean(&mut self) {
        self.state_mut().dirty = false;
    }

    /// Mark the widget as dirty (needs redraw)
    fn set_dirty(&mut self) {
        self.state_mut().dirty = true;
    }

    /// Render the widget
    fn render(&self, context: &RenderContext) -> GuiResult<()>;

    /// Get the widget's children
    fn children(&self) -> &[Box<dyn Widget>];

    /// Get the widget's children (mutable)
    fn children_mut(&mut self) -> &mut [Box<dyn Widget>];

    /// Add a child widget
    fn add_child(&mut self, child: Box<dyn Widget>) -> GuiResult<()>;

    /// Remove a child widget
    fn remove_child(&mut self, id: WidgetId) -> Option<Box<dyn Widget>>;

    /// Find a child widget by ID
    fn find_child(&self, id: WidgetId) -> Option<&dyn Widget> {
        for child in self.children() {
            if child.id() == id {
                return Some(child.as_ref());
            }
            if let Some(found) = child.find_child(id) {
                return Some(found);
            }
        }
        None
    }

    /// Find a child widget by ID (mutable)
    fn find_child_mut(&mut self, id: WidgetId) -> Option<&mut dyn Widget> {
        for child in self.children_mut() {
            if child.id() == id {
                return Some(child.as_mut());
            }
            if let Some(found) = child.find_child_mut(id) {
                return Some(found);
            }
        }
        None
    }
}

/// Render context for widget rendering
pub struct RenderContext {
    /// Target surface
    pub surface: u64,
    /// Clipping rectangle
    pub clip: Rect,
    /// Theme
    pub theme: Arc<crate::theme::Theme>,
    /// DPI scale
    pub dpi_scale: f32,
}

impl RenderContext {
    /// Create a new render context
    pub fn new(surface: u64, clip: Rect) -> Self {
        Self {
            surface,
            clip,
            theme: crate::theme::current_theme(),
            dpi_scale: 1.0,
        }
    }
}

/// Base widget implementation
pub struct BaseWidget {
    /// Widget ID
    id: WidgetId,
    /// Widget state
    state: WidgetState,
    /// Position
    position: Point,
    /// Size
    size: Size,
    /// Children
    children: Vec<Box<dyn Widget>>,
    /// Preferred size
    preferred_size: Size,
}

impl BaseWidget {
    /// Create a new base widget
    pub fn new() -> Self {
        Self {
            id: next_widget_id(),
            state: WidgetState::default(),
            position: Point::new(0, 0),
            size: Size::new(0, 0),
            children: Vec::new(),
            preferred_size: Size::new(0, 0),
        }
    }

    /// Set the preferred size
    pub fn with_preferred_size(mut self, size: Size) -> Self {
        self.preferred_size = size;
        self
    }

    /// Set the position
    pub fn with_position(mut self, position: Point) -> Self {
        self.position = position;
        self
    }

    /// Set the size
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl Layout for BaseWidget {
    fn preferred_size(&self, _context: &LayoutContext) -> Size {
        self.preferred_size
    }

    fn layout(&mut self, context: &LayoutContext) -> LayoutResult {
        let size = context.constraints.clamp(self.preferred_size);
        self.size = size;
        LayoutResult::success(self.position, size)
    }
}

impl EventHandler for BaseWidget {
    fn handle_event(&mut self, _event: &Event) -> bool {
        false
    }
}

impl Widget for BaseWidget {
    fn id(&self) -> WidgetId {
        self.id
    }

    fn state(&self) -> WidgetState {
        self.state
    }

    fn state_mut(&mut self) -> &mut WidgetState {
        &mut self.state
    }

    fn position(&self) -> Point {
        self.position
    }

    fn set_position(&mut self, position: Point) {
        self.position = position;
    }

    fn size(&self) -> Size {
        self.size
    }

    fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    fn render(&self, _context: &RenderContext) -> GuiResult<()> {
        Ok(())
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Widget>] {
        &mut self.children
    }

    fn add_child(&mut self, child: Box<dyn Widget>) -> GuiResult<()> {
        self.children.push(child);
        Ok(())
    }

    fn remove_child(&mut self, id: WidgetId) -> Option<Box<dyn Widget>> {
        let index = self.children.iter().position(|c| c.id() == id)?;
        Some(self.children.remove(index))
    }
}

impl Default for BaseWidget {
    fn default() -> Self {
        Self::new()
    }
}

/// Container widget
pub struct ContainerWidget {
    /// Base widget
    base: BaseWidget,
    /// Layout
    layout: Box<dyn Layout>,
    /// Padding
    padding: Padding,
    /// Background color
    background: Option<Color>,
    /// Border
    border: Option<Border>,
    /// Shadow
    shadow: Option<Shadow>,
}

impl ContainerWidget {
    /// Create a new container widget
    pub fn new() -> Self {
        Self {
            base: BaseWidget::new(),
            layout: Box::new(crate::layout::BoxLayout::new(crate::layout::LayoutDirection::TopToBottom)),
            padding: Padding::zero(),
            background: None,
            border: None,
            shadow: None,
        }
    }

    /// Set the layout
    pub fn layout(mut self, layout: Box<dyn Layout>) -> Self {
        self.layout = layout;
        self
    }

    /// Set the padding
    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    /// Set the background color
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Set the border
    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    /// Set the shadow
    pub fn shadow(mut self, shadow: Shadow) -> Self {
        self.shadow = Some(shadow);
        self
    }
}

impl Layout for ContainerWidget {
    fn preferred_size(&self, context: &LayoutContext) -> Size {
        let padding = self.padding;
        let child_context = LayoutContext {
            available: Size::new(
                context.available_width().saturating_sub(padding.left + padding.right),
                context.available_height().saturating_sub(padding.top + padding.bottom),
            ),
            constraints: context.constraints,
            direction: context.direction,
            dpi_scale: context.dpi_scale,
        };

        let mut max_width = 0;
        let mut total_height = 0;

        for child in self.base.children() {
            let size = child.preferred_size(&child_context);
            max_width = max_width.max(size.width);
            total_height += size.height;
        }

        Size::new(
            max_width + padding.left + padding.right,
            total_height + padding.top + padding.bottom,
        )
    }

    fn layout(&mut self, context: &LayoutContext) -> LayoutResult {
        let padding = self.padding;

        // Layout children
        let child_context = LayoutContext {
            available: Size::new(
                context.available_width().saturating_sub(padding.left + padding.right),
                context.available_height().saturating_sub(padding.top + padding.bottom),
            ),
            constraints: context.constraints,
            direction: context.direction,
            dpi_scale: context.dpi_scale,
        };

        let results = if let Some(box_layout) = self.layout.downcast_ref::<crate::layout::BoxLayout>() {
            box_layout.layout_children(self.base.children_mut(), &child_context)
        } else {
            Vec::new()
        };

        // Position children
        for (i, child) in self.base.children_mut().iter_mut().enumerate() {
            if let Some(result) = results.get(i) {
                child.set_position(Point::new(
                    result.position.x + padding.left as i32,
                    result.position.y + padding.top as i32,
                ));
                child.set_size(result.size);
            }
        }

        // Calculate container size
        let width = context.constraints.clamp(Size::new(
            context.available_width(),
            context.available_height(),
        ));

        self.base.set_size(width);
        LayoutResult::success(self.base.position(), self.base.size())
    }
}

impl EventHandler for ContainerWidget {
    fn handle_event(&mut self, event: &Event) -> bool {
        // Forward event to children
        for child in self.base.children_mut() {
            if child.handle_event(event) {
                return true;
            }
        }
        false
    }
}

impl Widget for ContainerWidget {
    fn id(&self) -> WidgetId {
        self.base.id()
    }

    fn state(&self) -> WidgetState {
        self.base.state()
    }

    fn state_mut(&mut self) -> &mut WidgetState {
        self.base.state_mut()
    }

    fn position(&self) -> Point {
        self.base.position()
    }

    fn set_position(&mut self, position: Point) {
        self.base.set_position(position);
    }

    fn size(&self) -> Size {
        self.base.size()
    }

    fn set_size(&mut self, size: Size) {
        self.base.set_size(size);
    }

    fn render(&self, context: &RenderContext) -> GuiResult<()> {
        // Render background
        if let Some(color) = &self.background {
            // TODO: Render background rect
        }

        // Render children
        for child in self.base.children() {
            let child_context = RenderContext {
                surface: context.surface,
                clip: child.rect(),
                theme: context.theme.clone(),
                dpi_scale: context.dpi_scale,
            };
            child.render(&child_context)?;
        }

        Ok(())
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        self.base.children()
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Widget>] {
        self.base.children_mut()
    }

    fn add_child(&mut self, child: Box<dyn Widget>) -> GuiResult<()> {
        self.base.add_child(child)
    }

    fn remove_child(&mut self, id: WidgetId) -> Option<Box<dyn Widget>> {
        self.base.remove_child(id)
    }
}

impl Default for ContainerWidget {
    fn default() -> Self {
        Self::new()
    }
}

/// Button widget
pub struct ButtonWidget {
    /// Base widget
    base: BaseWidget,
    /// Label text
    label: String,
    /// Icon
    icon: Option<String>,
    /// On click callback
    on_click: Option<Box<dyn Fn() + Send + Sync>>,
}

impl ButtonWidget {
    /// Create a new button widget
    pub fn new(label: &str) -> Self {
        Self {
            base: BaseWidget::new(),
            label: label.to_string(),
            icon: None,
            on_click: None,
        }
    }

    /// Set the icon
    pub fn icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_string());
        self
    }

    /// Set the click callback
    pub fn on_click<F>(mut self, callback: F) -> Self
    where
        F: Fn() + Send + Sync + 'static,
    {
        self.on_click = Some(Box::new(callback));
        self
    }
}

impl Layout for ButtonWidget {
    fn preferred_size(&self, context: &LayoutContext) -> Size {
        // TODO: Calculate size based on text and icon
        Size::new(100, 36)
    }

    fn layout(&mut self, context: &LayoutContext) -> LayoutResult {
        let size = context.constraints.clamp(self.preferred_size(context));
        self.base.set_size(size);
        LayoutResult::success(self.base.position(), size)
    }
}

impl EventHandler for ButtonWidget {
    fn handle_event(&mut self, event: &Event) -> bool {
        match event {
            Event::MouseClick { .. } => {
                if let Some(ref callback) = self.on_click {
                    callback();
                }
                true
            }
            _ => false,
        }
    }
}

impl Widget for ButtonWidget {
    fn id(&self) -> WidgetId {
        self.base.id()
    }

    fn state(&self) -> WidgetState {
        self.base.state()
    }

    fn state_mut(&mut self) -> &mut WidgetState {
        self.base.state_mut()
    }

    fn position(&self) -> Point {
        self.base.position()
    }

    fn set_position(&mut self, position: Point) {
        self.base.set_position(position);
    }

    fn size(&self) -> Size {
        self.base.size()
    }

    fn set_size(&mut self, size: Size) {
        self.base.set_size(size);
    }

    fn render(&self, context: &RenderContext) -> GuiResult<()> {
        // TODO: Render button with label
        Ok(())
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        self.base.children()
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Widget>] {
        self.base.children_mut()
    }

    fn add_child(&mut self, child: Box<dyn Widget>) -> GuiResult<()> {
        self.base.add_child(child)
    }

    fn remove_child(&mut self, id: WidgetId) -> Option<Box<dyn Widget>> {
        self.base.remove_child(id)
    }
}

/// Label widget
pub struct LabelWidget {
    /// Base widget
    base: BaseWidget,
    /// Label text
    text: String,
    /// Font
    font: Font,
    /// Color
    color: Color,
    /// Alignment
    alignment: Alignment,
}

impl LabelWidget {
    /// Create a new label widget
    pub fn new(text: &str) -> Self {
        Self {
            base: BaseWidget::new(),
            text: text.to_string(),
            font: Font::default(),
            color: Color::opaque(0, 0, 0),
            alignment: Alignment::Start,
        }
    }

    /// Set the font
    pub fn font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }

    /// Set the color
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Set the alignment
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }
}

impl Layout for LabelWidget {
    fn preferred_size(&self, context: &LayoutContext) -> Size {
        // TODO: Calculate size based on text length and font
        Size::new(100, 20)
    }

    fn layout(&mut self, context: &LayoutContext) -> LayoutResult {
        let size = context.constraints.clamp(self.preferred_size(context));
        self.base.set_size(size);
        LayoutResult::success(self.base.position(), size)
    }
}

impl EventHandler for LabelWidget {
    fn handle_event(&mut self, _event: &Event) -> bool {
        false
    }
}

impl Widget for LabelWidget {
    fn id(&self) -> WidgetId {
        self.base.id()
    }

    fn state(&self) -> WidgetState {
        self.base.state()
    }

    fn state_mut(&mut self) -> &mut WidgetState {
        self.base.state_mut()
    }

    fn position(&self) -> Point {
        self.base.position()
    }

    fn set_position(&mut self, position: Point) {
        self.base.set_position(position);
    }

    fn size(&self) -> Size {
        self.base.size()
    }

    fn set_size(&mut self, size: Size) {
        self.base.set_size(size);
    }

    fn render(&self, context: &RenderContext) -> GuiResult<()> {
        // TODO: Render text
        Ok(())
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        self.base.children()
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Widget>] {
        self.base.children_mut()
    }

    fn add_child(&mut self, child: Box<dyn Widget>) -> GuiResult<()> {
        self.base.add_child(child)
    }

    fn remove_child(&mut self, id: WidgetId) -> Option<Box<dyn Widget>> {
        self.base.remove_child(id)
    }
}

/// Widget builder
pub struct WidgetBuilder {
    /// Widget type
    widget_type: WidgetType,
    /// Properties
    properties: WidgetProperties,
}

/// Widget type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetType {
    Button,
    Label,
    Container,
    TextInput,
    Checkbox,
    Radio,
    Slider,
    ProgressBar,
    Tab,
    List,
    Tree,
    Window,
    Panel,
}

/// Widget properties
#[derive(Debug, Clone)]
pub struct WidgetProperties {
    pub position: Point,
    pub size: Size,
    pub padding: Padding,
    pub margin: Margin,
    pub background: Option<Color>,
    pub foreground: Option<Color>,
    pub border: Option<Border>,
    pub shadow: Option<Shadow>,
    pub font: Font,
}

impl Default for WidgetProperties {
    fn default() -> Self {
        Self {
            position: Point::new(0, 0),
            size: Size::new(0, 0),
            padding: Padding::zero(),
            margin: Margin::zero(),
            background: None,
            foreground: None,
            border: None,
            shadow: None,
            font: Font::default(),
        }
    }
}

impl WidgetBuilder {
    /// Create a new widget builder
    pub fn new(widget_type: WidgetType) -> Self {
        Self {
            widget_type,
            properties: WidgetProperties::default(),
        }
    }

    /// Set the position
    pub fn position(mut self, x: i32, y: i32) -> Self {
        self.properties.position = Point::new(x, y);
        self
    }

    /// Set the size
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.properties.size = Size::new(width, height);
        self
    }

    /// Set the padding
    pub fn padding(mut self, padding: Padding) -> Self {
        self.properties.padding = padding;
        self
    }

    /// Set the margin
    pub fn margin(mut self, margin: Margin) -> Self {
        self.properties.margin = margin;
        self
    }

    /// Set the background
    pub fn background(mut self, color: Color) -> Self {
        self.properties.background = Some(color);
        self
    }

    /// Set the foreground
    pub fn foreground(mut self, color: Color) -> Self {
        self.properties.foreground = Some(color);
        self
    }

    /// Set the border
    pub fn border(mut self, border: Border) -> Self {
        self.properties.border = Some(border);
        self
    }

    /// Set the shadow
    pub fn shadow(mut self, shadow: Shadow) -> Self {
        self.properties.shadow = Some(shadow);
        self
    }

    /// Set the font
    pub fn font(mut self, font: Font) -> Self {
        self.properties.font = font;
        self
    }

    /// Build the widget
    pub fn build(self) -> Box<dyn Widget> {
        match self.widget_type {
            WidgetType::Button => Box::new(ButtonWidget::new("Button")),
            WidgetType::Label => Box::new(LabelWidget::new("Label")),
            WidgetType::Container => Box::new(ContainerWidget::new()),
            _ => Box::new(BaseWidget::new()),
        }
    }
}