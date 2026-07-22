//! GUI controls for Syro OS applications
//!
//! This module provides common GUI controls including:
//! - Buttons
//! - Labels
//! - Text boxes
//! - Checkboxes
//! - Radio buttons
//! - Sliders
//! - Progress bars
//! - Combo boxes
//! - List boxes
//! - Tree views
//! - Tab controls
//! - Scroll bars
//! - Tool tips
//! - Menus
//! - Tool bars
//! - Status bars

use crate::{GuiResult, GuiError, Color, Point, Size, Rect, Padding, Margin, Alignment, Font};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

/// Control ID
pub type ControlId = u64;

/// Control state
#[derive(Debug, Clone, Copy)]
pub struct ControlState {
    /// Enabled flag
    pub enabled: bool,
    /// Visible flag
    pub visible: bool,
    /// Focused flag
    pub focused: bool,
    /// Hovered flag
    pub hovered: bool,
    /// Pressed flag
    pub pressed: bool,
    /// Dirty flag (needs redraw)
    pub dirty: bool,
}

impl Default for ControlState {
    fn default() -> Self {
        Self {
            enabled: true,
            visible: true,
            focused: false,
            hovered: false,
            pressed: false,
            dirty: true,
        }
    }
}

/// Control event
#[derive(Debug, Clone)]
pub enum ControlEvent {
    /// Click event
    Click,
    /// Double click
    DoubleClick,
    /// Value changed
    ValueChanged { old_value: String, new_value: String },
    /// Selection changed
    SelectionChanged { selected: usize },
    /// Text changed
    TextChanged { old_text: String, new_text: String },
    /// Focus gained
    FocusGained,
    /// Focus lost
    FocusLost,
    /// Mouse enter
    MouseEnter,
    /// Mouse leave
    MouseLeave,
    /// Mouse down
    MouseDown { button: MouseButton, position: Point },
    /// Mouse up
    MouseUp { button: MouseButton, position: Point },
    /// Key down
    KeyDown { keycode: u32, modifiers: KeyModifiers },
    /// Key up
    KeyUp { keycode: u32, modifiers: KeyModifiers },
    /// Custom event
    Custom { id: u32, data: Vec<u8> },
}

/// Mouse button
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    /// Left button
    Left,
    /// Right button
    Right,
    /// Middle button
    Middle,
}

/// Key modifiers
#[derive(Debug, Clone, Copy)]
pub struct KeyModifiers {
    /// Shift key
    pub shift: bool,
    /// Control key
    pub ctrl: bool,
    /// Alt key
    pub alt: bool,
    /// Meta key
    pub meta: bool,
}

impl KeyModifiers {
    /// Create empty modifiers
    pub const fn empty() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }
}

/// Control handler trait
pub trait ControlHandler: Send + Sync {
    /// Handle a control event
    fn handle_event(&mut self, event: &ControlEvent);
}

/// Control trait
pub trait Control: Send + Sync {
    /// Get the control ID
    fn id(&self) -> ControlId;

    /// Get the control state
    fn state(&self) -> ControlState;

    /// Get the control state (mutable)
    fn state_mut(&mut self) -> &mut ControlState;

    /// Get the control position
    fn position(&self) -> Point;

    /// Set the control position
    fn set_position(&mut self, position: Point);

    /// Get the control size
    fn size(&self) -> Size;

    /// Set the control size
    fn set_size(&mut self, size: Size);

    /// Get the control rectangle
    fn rect(&self) -> Rect {
        Rect::new(
            self.position().x,
            self.position().y,
            self.size().width,
            self.size().height,
        )
    }

    /// Set the control rectangle
    fn set_rect(&mut self, rect: Rect) {
        self.set_position(Point::new(rect.x, rect.y));
        self.set_size(Size::new(rect.width, rect.height));
    }

    /// Get the control text
    fn text(&self) -> &str;

    /// Set the control text
    fn set_text(&mut self, text: &str);

    /// Get the control tooltip
    fn tooltip(&self) -> Option<&str>;

    /// Set the control tooltip
    fn set_tooltip(&mut self, tooltip: &str);

    /// Check if the control contains a point
    fn contains(&self, point: Point) -> bool {
        self.rect().contains(point)
    }

    /// Check if the control is enabled
    fn is_enabled(&self) -> bool {
        self.state().enabled
    }

    /// Set the enabled state
    fn set_enabled(&mut self, enabled: bool) {
        self.state_mut().enabled = enabled;
    }

    /// Check if the control is visible
    fn is_visible(&self) -> bool {
        self.state().visible
    }

    /// Set the visible state
    fn set_visible(&mut self, visible: bool) {
        self.state_mut().visible = visible;
    }

    /// Check if the control is focused
    fn is_focused(&self) -> bool {
        self.state().focused
    }

    /// Set the focused state
    fn set_focused(&mut self, focused: bool) {
        self.state_mut().focused = focused;
    }

    /// Check if the control is dirty (needs redraw)
    fn is_dirty(&self) -> bool {
        self.state().dirty
    }

    /// Mark the control as clean (after redraw)
    fn set_clean(&mut self) {
        self.state_mut().dirty = false;
    }

    /// Mark the control as dirty (needs redraw)
    fn set_dirty(&mut self) {
        self.state_mut().dirty = true;
    }

    /// Set the control handler
    fn set_handler(&mut self, handler: Box<dyn ControlHandler>);

    /// Get the control handler (if any)
    fn handler(&self) -> Option<&dyn ControlHandler>;

    /// Render the control
    fn render(&self) -> GuiResult<()>;

    /// Handle an event
    fn handle_event(&mut self, event: &ControlEvent) -> GuiResult<()>;

    /// Get the preferred size
    fn preferred_size(&self) -> Size;

    /// Get the minimum size
    fn minimum_size(&self) -> Size {
        Size::new(20, 20)
    }

    /// Get the maximum size
    fn maximum_size(&self) -> Size {
        Size::new(u32::MAX, u32::MAX)
    }

    /// Layout the control
    fn layout(&mut self, constraints: Size) -> Size;

    /// Get the control children
    fn children(&self) -> &[Box<dyn Control>];

    /// Get the control children (mutable)
    fn children_mut(&mut self) -> &mut [Box<dyn Control>];

    /// Add a child control
    fn add_child(&mut self, child: Box<dyn Control>);

    /// Remove a child control
    fn remove_child(&mut self, id: ControlId) -> Option<Box<dyn Control>>;

    /// Find a child control by ID
    fn find_child(&self, id: ControlId) -> Option<&dyn Control>;
}

// ============================================================================
// Button Control
// ============================================================================

/// Button control
pub struct Button {
    id: ControlId,
    state: ControlState,
    position: Point,
    size: Size,
    text: String,
    tooltip: Option<String>,
    handler: Option<Box<dyn ControlHandler>>,
    icon: Option<String>,
    icon_position: ButtonIconPosition,
}

/// Button icon position
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonIconPosition {
    /// Icon on left
    Left,
    /// Icon on right
    Right,
    /// Icon on top
    Top,
    /// Icon on bottom
    Bottom,
}

impl Default for ButtonIconPosition {
    fn default() -> Self {
        Self::Left
    }
}

impl Button {
    /// Create a new button
    pub fn new(id: ControlId, text: &str) -> Self {
        Self {
            id,
            state: ControlState::default(),
            position: Point::new(0, 0),
            size: Size::new(100, 30),
            text: text.to_string(),
            tooltip: None,
            handler: None,
            icon: None,
            icon_position: ButtonIconPosition::Left,
        }
    }

    /// Set the icon
    pub fn icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_string());
        self
    }

    /// Set the icon position
    pub fn icon_position(mut self, position: ButtonIconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Click the button
    pub fn click(&mut self) {
        if self.handler.is_some() {
            let event = ControlEvent::Click;
            let _ = self.handle_event(&event);
        }
    }
}

impl Control for Button {
    fn id(&self) -> ControlId {
        self.id
    }

    fn state(&self) -> ControlState {
        self.state
    }

    fn state_mut(&mut self) -> &mut ControlState {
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

    fn text(&self) -> &str {
        &self.text
    }

    fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.set_dirty();
    }

    fn tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    fn set_tooltip(&mut self, tooltip: &str) {
        self.tooltip = Some(tooltip.to_string());
    }

    fn set_handler(&mut self, handler: Box<dyn ControlHandler>) {
        self.handler = Some(handler);
    }

    fn handler(&self) -> Option<&dyn ControlHandler> {
        self.handler.as_deref()
    }

    fn render(&self) -> GuiResult<()> {
        // TODO: Render button
        Ok(())
    }

    fn handle_event(&mut self, event: &ControlEvent) -> GuiResult<()> {
        if let Some(handler) = &mut self.handler {
            handler.handle_event(event);
        }
        Ok(())
    }

    fn preferred_size(&self) -> Size {
        let text_width = self.text.len() as u32 * 8;
        let text_height = 20;
        let padding = 20;
        let icon_width = if self.icon.is_some() { 24 } else { 0 };
        let spacing = if self.icon.is_some() { 8 } else { 0 };

        match self.icon_position {
            ButtonIconPosition::Left | ButtonIconPosition::Right => {
                Size::new(text_width + icon_width + spacing + padding, text_height + 10)
            }
            ButtonIconPosition::Top | ButtonIconPosition::Bottom => {
                Size::new(text_width.max(icon_width) + padding, text_height + icon_width + spacing + 10)
            }
        }
    }

    fn minimum_size(&self) -> Size {
        Size::new(40, 20)
    }

    fn layout(&mut self, constraints: Size) -> Size {
        let pref = self.preferred_size();
        self.size = Size::new(
            constraints.width.min(pref.width).max(self.minimum_size().width),
            constraints.height.min(pref.height).max(self.minimum_size().height),
        );
        self.size
    }

    fn children(&self) -> &[Box<dyn Control>] {
        &[]
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Control>] {
        &mut []
    }

    fn add_child(&mut self, _child: Box<dyn Control>) {
        // Buttons don't have children
    }

    fn remove_child(&mut self, _id: ControlId) -> Option<Box<dyn Control>> {
        None
    }

    fn find_child(&self, _id: ControlId) -> Option<&dyn Control> {
        None
    }
}

// ============================================================================
// Label Control
// ============================================================================

/// Label control
pub struct Label {
    id: ControlId,
    state: ControlState,
    position: Point,
    size: Size,
    text: String,
    tooltip: Option<String>,
    handler: Option<Box<dyn ControlHandler>>,
    alignment: Alignment,
    font: Option<Font>,
    color: Option<Color>,
}

impl Label {
    /// Create a new label
    pub fn new(id: ControlId, text: &str) -> Self {
        Self {
            id,
            state: ControlState::default(),
            position: Point::new(0, 0),
            size: Size::new(100, 20),
            text: text.to_string(),
            tooltip: None,
            handler: None,
            alignment: Alignment::Start,
            font: None,
            color: None,
        }
    }

    /// Set the alignment
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Set the font
    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    /// Set the color
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl Control for Label {
    fn id(&self) -> ControlId {
        self.id
    }

    fn state(&self) -> ControlState {
        self.state
    }

    fn state_mut(&mut self) -> &mut ControlState {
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

    fn text(&self) -> &str {
        &self.text
    }

    fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.set_dirty();
    }

    fn tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    fn set_tooltip(&mut self, tooltip: &str) {
        self.tooltip = Some(tooltip.to_string());
    }

    fn set_handler(&mut self, handler: Box<dyn ControlHandler>) {
        self.handler = Some(handler);
    }

    fn handler(&self) -> Option<&dyn ControlHandler> {
        self.handler.as_deref()
    }

    fn render(&self) -> GuiResult<()> {
        // TODO: Render label
        Ok(())
    }

    fn handle_event(&mut self, event: &ControlEvent) -> GuiResult<()> {
        if let Some(handler) = &mut self.handler {
            handler.handle_event(event);
        }
        Ok(())
    }

    fn preferred_size(&self) -> Size {
        let text_width = self.text.len() as u32 * 8;
        let text_height = 20;
        Size::new(text_width, text_height)
    }

    fn layout(&mut self, constraints: Size) -> Size {
        let pref = self.preferred_size();
        self.size = Size::new(
            constraints.width.min(pref.width),
            constraints.height.min(pref.height),
        );
        self.size
    }

    fn children(&self) -> &[Box<dyn Control>] {
        &[]
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Control>] {
        &mut []
    }

    fn add_child(&mut self, _child: Box<dyn Control>) {
        // Labels don't have children
    }

    fn remove_child(&mut self, _id: ControlId) -> Option<Box<dyn Control>> {
        None
    }

    fn find_child(&self, _id: ControlId) -> Option<&dyn Control> {
        None
    }
}

// ============================================================================
// TextBox Control
// ============================================================================

/// TextBox control
pub struct TextBox {
    id: ControlId,
    state: ControlState,
    position: Point,
    size: Size,
    text: String,
    tooltip: Option<String>,
    handler: Option<Box<dyn ControlHandler>>,
    placeholder: String,
    max_length: usize,
    read_only: bool,
    password_mode: bool,
    selection_start: usize,
    selection_end: usize,
}

impl TextBox {
    /// Create a new text box
    pub fn new(id: ControlId) -> Self {
        Self {
            id,
            state: ControlState::default(),
            position: Point::new(0, 0),
            size: Size::new(200, 30),
            text: String::new(),
            tooltip: None,
            handler: None,
            placeholder: String::new(),
            max_length: 0,
            read_only: false,
            password_mode: false,
            selection_start: 0,
            selection_end: 0,
        }
    }

    /// Set the placeholder text
    pub fn placeholder(mut self, placeholder: &str) -> Self {
        self.placeholder = placeholder.to_string();
        self
    }

    /// Set the max length
    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = max_length;
        self
    }

    /// Set read-only
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Set password mode
    pub fn password_mode(mut self, password_mode: bool) -> Self {
        self.password_mode = password_mode;
        self
    }

    /// Get the selection
    pub fn selection(&self) -> (usize, usize) {
        (self.selection_start, self.selection_end)
    }

    /// Set the selection
    pub fn set_selection(&mut self, start: usize, end: usize) {
        self.selection_start = start;
        self.selection_end = end;
    }

    /// Append text
    pub fn append(&mut self, text: &str) {
        let new_text = format!("{}{}", self.text, text);
        self.set_text(&new_text);
    }

    /// Insert text at position
    pub fn insert(&mut self, pos: usize, text: &str) {
        if pos > self.text.len() {
            return;
        }
        let new_text = format!("{}{}{}", &self.text[..pos], text, &self.text[pos..]);
        self.set_text(&new_text);
    }

    /// Remove text
    pub fn remove(&mut self, start: usize, end: usize) {
        if start > self.text.len() || end > self.text.len() || start > end {
            return;
        }
        let new_text = format!("{}{}", &self.text[..start], &self.text[end..]);
        self.set_text(&new_text);
    }

    /// Clear the text
    pub fn clear(&mut self) {
        self.set_text("");
    }
}

impl Control for TextBox {
    fn id(&self) -> ControlId {
        self.id
    }

    fn state(&self) -> ControlState {
        self.state
    }

    fn state_mut(&mut self) -> &mut ControlState {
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

    fn text(&self) -> &str {
        &self.text
    }

    fn set_text(&mut self, text: &str) {
        let new_text = if self.max_length > 0 && text.len() > self.max_length {
            text[..self.max_length].to_string()
        } else {
            text.to_string()
        };
        
        let old_text = core::mem::replace(&mut self.text, new_text);
        self.set_dirty();

        if let Some(handler) = &mut self.handler {
            handler.handle_event(&ControlEvent::TextChanged {
                old_text,
                new_text: self.text.clone(),
            });
        }
    }

    fn tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    fn set_tooltip(&mut self, tooltip: &str) {
        self.tooltip = Some(tooltip.to_string());
    }

    fn set_handler(&mut self, handler: Box<dyn ControlHandler>) {
        self.handler = Some(handler);
    }

    fn handler(&self) -> Option<&dyn ControlHandler> {
        self.handler.as_deref()
    }

    fn render(&self) -> GuiResult<()> {
        // TODO: Render text box
        Ok(())
    }

    fn handle_event(&mut self, event: &ControlEvent) -> GuiResult<()> {
        if let Some(handler) = &mut self.handler {
            handler.handle_event(event);
        }
        Ok(())
    }

    fn preferred_size(&self) -> Size {
        Size::new(200, 30)
    }

    fn minimum_size(&self) -> Size {
        Size::new(40, 20)
    }

    fn layout(&mut self, constraints: Size) -> Size {
        self.size = Size::new(
            constraints.width.max(self.minimum_size().width),
            constraints.height.max(self.minimum_size().height),
        );
        self.size
    }

    fn children(&self) -> &[Box<dyn Control>] {
        &[]
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Control>] {
        &mut []
    }

    fn add_child(&mut self, _child: Box<dyn Control>) {
        // Text boxes don't have children
    }

    fn remove_child(&mut self, _id: ControlId) -> Option<Box<dyn Control>> {
        None
    }

    fn find_child(&self, _id: ControlId) -> Option<&dyn Control> {
        None
    }
}

// ============================================================================
// CheckBox Control
// ============================================================================

/// CheckBox control
pub struct CheckBox {
    id: ControlId,
    state: ControlState,
    position: Point,
    size: Size,
    text: String,
    tooltip: Option<String>,
    handler: Option<Box<dyn ControlHandler>>,
    checked: bool,
    check_color: Option<Color>,
}

impl CheckBox {
    /// Create a new checkbox
    pub fn new(id: ControlId, text: &str) -> Self {
        Self {
            id,
            state: ControlState::default(),
            position: Point::new(0, 0),
            size: Size::new(120, 24),
            text: text.to_string(),
            tooltip: None,
            handler: None,
            checked: false,
            check_color: None,
        }
    }

    /// Check the checkbox
    pub fn check(&mut self) {
        self.checked = true;
        self.set_dirty();
        if let Some(handler) = &mut self.handler {
            handler.handle_event(&ControlEvent::ValueChanged {
                old_value: "false".to_string(),
                new_value: "true".to_string(),
            });
        }
    }

    /// Uncheck the checkbox
    pub fn uncheck(&mut self) {
        self.checked = false;
        self.set_dirty();
        if let Some(handler) = &mut self.handler {
            handler.handle_event(&ControlEvent::ValueChanged {
                old_value: "true".to_string(),
                new_value: "false".to_string(),
            });
        }
    }

    /// Toggle the checkbox
    pub fn toggle(&mut self) {
        if self.checked {
            self.uncheck();
        } else {
            self.check();
        }
    }

    /// Get the checked state
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// Set the check color
    pub fn check_color(mut self, color: Color) -> Self {
        self.check_color = Some(color);
        self
    }
}

impl Control for CheckBox {
    fn id(&self) -> ControlId {
        self.id
    }

    fn state(&self) -> ControlState {
        self.state
    }

    fn state_mut(&mut self) -> &mut ControlState {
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

    fn text(&self) -> &str {
        &self.text
    }

    fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.set_dirty();
    }

    fn tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    fn set_tooltip(&mut self, tooltip: &str) {
        self.tooltip = Some(tooltip.to_string());
    }

    fn set_handler(&mut self, handler: Box<dyn ControlHandler>) {
        self.handler = Some(handler);
    }

    fn handler(&self) -> Option<&dyn ControlHandler> {
        self.handler.as_deref()
    }

    fn render(&self) -> GuiResult<()> {
        // TODO: Render checkbox
        Ok(())
    }

    fn handle_event(&mut self, event: &ControlEvent) -> GuiResult<()> {
        match event {
            ControlEvent::Click => {
                self.toggle();
            }
            _ => {}
        }
        if let Some(handler) = &mut self.handler {
            handler.handle_event(event);
        }
        Ok(())
    }

    fn preferred_size(&self) -> Size {
        let text_width = self.text.len() as u32 * 8;
        Size::new(text_width + 30, 24)
    }

    fn minimum_size(&self) -> Size {
        Size::new(40, 20)
    }

    fn layout(&mut self, constraints: Size) -> Size {
        let pref = self.preferred_size();
        self.size = Size::new(
            constraints.width.min(pref.width).max(self.minimum_size().width),
            constraints.height.min(pref.height).max(self.minimum_size().height),
        );
        self.size
    }

    fn children(&self) -> &[Box<dyn Control>] {
        &[]
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Control>] {
        &mut []
    }

    fn add_child(&mut self, _child: Box<dyn Control>) {
        // Checkboxes don't have children
    }

    fn remove_child(&mut self, _id: ControlId) -> Option<Box<dyn Control>> {
        None
    }

    fn find_child(&self, _id: ControlId) -> Option<&dyn Control> {
        None
    }
}

// ============================================================================
// Slider Control
// ============================================================================

/// Slider control
pub struct Slider {
    id: ControlId,
    state: ControlState,
    position: Point,
    size: Size,
    text: String,
    tooltip: Option<String>,
    handler: Option<Box<dyn ControlHandler>>,
    min_value: i32,
    max_value: i32,
    value: i32,
    step: i32,
    orientation: SliderOrientation,
    show_value: bool,
}

/// Slider orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderOrientation {
    /// Horizontal slider
    Horizontal,
    /// Vertical slider
    Vertical,
}

impl Default for SliderOrientation {
    fn default() -> Self {
        Self::Horizontal
    }
}

impl Slider {
    /// Create a new slider
    pub fn new(id: ControlId) -> Self {
        Self {
            id,
            state: ControlState::default(),
            position: Point::new(0, 0),
            size: Size::new(200, 30),
            text: String::new(),
            tooltip: None,
            handler: None,
            min_value: 0,
            max_value: 100,
            value: 0,
            step: 1,
            orientation: SliderOrientation::Horizontal,
            show_value: false,
        }
    }

    /// Set the range
    pub fn range(mut self, min: i32, max: i32) -> Self {
        self.min_value = min;
        self.max_value = max;
        if self.value < min {
            self.value = min;
        }
        if self.value > max {
            self.value = max;
        }
        self
    }

    /// Set the step
    pub fn step(mut self, step: i32) -> Self {
        self.step = step;
        self
    }

    /// Set the value
    pub fn set_value(&mut self, value: i32) {
        let new_value = value.max(self.min_value).min(self.max_value);
        let old_value = self.value;
        if new_value != old_value {
            self.value = new_value;
            self.set_dirty();
            if let Some(handler) = &mut self.handler {
                handler.handle_event(&ControlEvent::ValueChanged {
                    old_value: old_value.to_string(),
                    new_value: new_value.to_string(),
                });
            }
        }
    }

    /// Get the value
    pub fn value(&self) -> i32 {
        self.value
    }

    /// Set the orientation
    pub fn orientation(mut self, orientation: SliderOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Show the value label
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Increment the value
    pub fn increment(&mut self) {
        self.set_value(self.value + self.step);
    }

    /// Decrement the value
    pub fn decrement(&mut self) {
        self.set_value(self.value - self.step);
    }

    /// Get the normalized value (0.0 - 1.0)
    pub fn normalized(&self) -> f32 {
        if self.max_value == self.min_value {
            return 0.0;
        }
        (self.value - self.min_value) as f32 / (self.max_value - self.min_value) as f32
    }

    /// Set the normalized value (0.0 - 1.0)
    pub fn set_normalized(&mut self, norm: f32) {
        let value = self.min_value + (norm * (self.max_value - self.min_value) as f32) as i32;
        self.set_value(value);
    }
}

impl Control for Slider {
    fn id(&self) -> ControlId {
        self.id
    }

    fn state(&self) -> ControlState {
        self.state
    }

    fn state_mut(&mut self) -> &mut ControlState {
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

    fn text(&self) -> &str {
        &self.text
    }

    fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.set_dirty();
    }

    fn tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    fn set_tooltip(&mut self, tooltip: &str) {
        self.tooltip = Some(tooltip.to_string());
    }

    fn set_handler(&mut self, handler: Box<dyn ControlHandler>) {
        self.handler = Some(handler);
    }

    fn handler(&self) -> Option<&dyn ControlHandler> {
        self.handler.as_deref()
    }

    fn render(&self) -> GuiResult<()> {
        // TODO: Render slider
        Ok(())
    }

    fn handle_event(&mut self, event: &ControlEvent) -> GuiResult<()> {
        if let Some(handler) = &mut self.handler {
            handler.handle_event(event);
        }
        Ok(())
    }

    fn preferred_size(&self) -> Size {
        match self.orientation {
            SliderOrientation::Horizontal => Size::new(200, 30),
            SliderOrientation::Vertical => Size::new(30, 200),
        }
    }

    fn minimum_size(&self) -> Size {
        match self.orientation {
            SliderOrientation::Horizontal => Size::new(60, 20),
            SliderOrientation::Vertical => Size::new(20, 60),
        }
    }

    fn layout(&mut self, constraints: Size) -> Size {
        let pref = self.preferred_size();
        self.size = Size::new(
            constraints.width.min(pref.width).max(self.minimum_size().width),
            constraints.height.min(pref.height).max(self.minimum_size().height),
        );
        self.size
    }

    fn children(&self) -> &[Box<dyn Control>] {
        &[]
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Control>] {
        &mut []
    }

    fn add_child(&mut self, _child: Box<dyn Control>) {
        // Sliders don't have children
    }

    fn remove_child(&mut self, _id: ControlId) -> Option<Box<dyn Control>> {
        None
    }

    fn find_child(&self, _id: ControlId) -> Option<&dyn Control> {
        None
    }
}

// ============================================================================
// ProgressBar Control
// ============================================================================

/// ProgressBar control
pub struct ProgressBar {
    id: ControlId,
    state: ControlState,
    position: Point,
    size: Size,
    text: String,
    tooltip: Option<String>,
    handler: Option<Box<dyn ControlHandler>>,
    min_value: u32,
    max_value: u32,
    value: u32,
    show_text: bool,
    color: Option<Color>,
    background_color: Option<Color>,
}

impl ProgressBar {
    /// Create a new progress bar
    pub fn new(id: ControlId) -> Self {
        Self {
            id,
            state: ControlState::default(),
            position: Point::new(0, 0),
            size: Size::new(200, 24),
            text: String::new(),
            tooltip: None,
            handler: None,
            min_value: 0,
            max_value: 100,
            value: 0,
            show_text: false,
            color: None,
            background_color: None,
        }
    }

    /// Set the range
    pub fn range(mut self, min: u32, max: u32) -> Self {
        self.min_value = min;
        self.max_value = max;
        if self.value < min {
            self.value = min;
        }
        if self.value > max {
            self.value = max;
        }
        self
    }

    /// Set the value
    pub fn set_value(&mut self, value: u32) {
        let new_value = value.max(self.min_value).min(self.max_value);
        if new_value != self.value {
            self.value = new_value;
            self.set_dirty();
        }
    }

    /// Get the value
    pub fn value(&self) -> u32 {
        self.value
    }

    /// Get the progress percentage (0-100)
    pub fn percent(&self) -> u32 {
        if self.max_value == self.min_value {
            return 0;
        }
        ((self.value - self.min_value) * 100) / (self.max_value - self.min_value)
    }

    /// Show the value text
    pub fn show_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    /// Set the progress color
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Set the background color
    pub fn background_color(mut self, color: Color) -> Self {
        self.background_color = Some(color);
        self
    }

    /// Get the formatted text (if show_text is enabled)
    pub fn formatted_text(&self) -> String {
        format!("{}%", self.percent())
    }
}

impl Control for ProgressBar {
    fn id(&self) -> ControlId {
        self.id
    }

    fn state(&self) -> ControlState {
        self.state
    }

    fn state_mut(&mut self) -> &mut ControlState {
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

    fn text(&self) -> &str {
        &self.text
    }

    fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.set_dirty();
    }

    fn tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    fn set_tooltip(&mut self, tooltip: &str) {
        self.tooltip = Some(tooltip.to_string());
    }

    fn set_handler(&mut self, handler: Box<dyn ControlHandler>) {
        self.handler = Some(handler);
    }

    fn handler(&self) -> Option<&dyn ControlHandler> {
        self.handler.as_deref()
    }

    fn render(&self) -> GuiResult<()> {
        // TODO: Render progress bar
        Ok(())
    }

    fn handle_event(&mut self, event: &ControlEvent) -> GuiResult<()> {
        if let Some(handler) = &mut self.handler {
            handler.handle_event(event);
        }
        Ok(())
    }

    fn preferred_size(&self) -> Size {
        Size::new(200, 24)
    }

    fn minimum_size(&self) -> Size {
        Size::new(40, 16)
    }

    fn layout(&mut self, constraints: Size) -> Size {
        self.size = Size::new(
            constraints.width.max(self.minimum_size().width),
            constraints.height.max(self.minimum_size().height),
        );
        self.size
    }

    fn children(&self) -> &[Box<dyn Control>] {
        &[]
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Control>] {
        &mut []
    }

    fn add_child(&mut self, _child: Box<dyn Control>) {
        // Progress bars don't have children
    }

    fn remove_child(&mut self, _id: ControlId) -> Option<Box<dyn Control>> {
        None
    }

    fn find_child(&self, _id: ControlId) -> Option<&dyn Control> {
        None
    }
}