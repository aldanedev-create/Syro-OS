//! Accessibility support for the GUI toolkit
//!
//! This module provides accessibility features including:
//! - Accessible roles
//! - Accessible states
//! - Accessible properties
//! - Focus management
//! - Keyboard navigation
//! - Screen reader support

use alloc::string::String;
use alloc::vec::Vec;
use alloc::boxed::Box;

/// Accessible role
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessibleRole {
    /// Application window
    Application,
    /// Dialog window
    Dialog,
    /// Alert dialog
    AlertDialog,
    /// Button
    Button,
    /// Checkbox
    Checkbox,
    /// Radio button
    Radio,
    /// Text input
    TextInput,
    /// Text area
    TextArea,
    /// Label
    Label,
    /// Link
    Link,
    /// List
    List,
    /// List item
    ListItem,
    /// Menu
    Menu,
    /// Menu item
    MenuItem,
    /// Slider
    Slider,
    /// Progress bar
    ProgressBar,
    /// Tab
    Tab,
    /// Tab panel
    TabPanel,
    /// Table
    Table,
    /// Table cell
    TableCell,
    /// Tree
    Tree,
    /// Tree item
    TreeItem,
    /// Tooltip
    Tooltip,
    /// Group
    Group,
    /// Panel
    Panel,
    /// Scroll bar
    ScrollBar,
    /// Separator
    Separator,
    /// Status bar
    StatusBar,
    /// Toolbar
    Toolbar,
    /// Window
    Window,
    /// None
    None,
}

impl AccessibleRole {
    /// Get the role name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Dialog => "dialog",
            Self::AlertDialog => "alertdialog",
            Self::Button => "button",
            Self::Checkbox => "checkbox",
            Self::Radio => "radio",
            Self::TextInput => "textinput",
            Self::TextArea => "textarea",
            Self::Label => "label",
            Self::Link => "link",
            Self::List => "list",
            Self::ListItem => "listitem",
            Self::Menu => "menu",
            Self::MenuItem => "menuitem",
            Self::Slider => "slider",
            Self::ProgressBar => "progressbar",
            Self::Tab => "tab",
            Self::TabPanel => "tabpanel",
            Self::Table => "table",
            Self::TableCell => "tablecell",
            Self::Tree => "tree",
            Self::TreeItem => "treeitem",
            Self::Tooltip => "tooltip",
            Self::Group => "group",
            Self::Panel => "panel",
            Self::ScrollBar => "scrollbar",
            Self::Separator => "separator",
            Self::StatusBar => "statusbar",
            Self::Toolbar => "toolbar",
            Self::Window => "window",
            Self::None => "none",
        }
    }
}

/// Accessible state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessibleState {
    /// Focused
    Focused,
    /// Disabled
    Disabled,
    /// Checked
    Checked,
    /// Pressed
    Pressed,
    /// Expanded
    Expanded,
    /// Collapsed
    Collapsed,
    /// Selected
    Selected,
    /// Read-only
    ReadOnly,
    /// Required
    Required,
    /// Invalid
    Invalid,
    /// Busy
    Busy,
    /// Hidden
    Hidden,
    /// Visible
    Visible,
}

impl AccessibleState {
    /// Get the state name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Focused => "focused",
            Self::Disabled => "disabled",
            Self::Checked => "checked",
            Self::Pressed => "pressed",
            Self::Expanded => "expanded",
            Self::Collapsed => "collapsed",
            Self::Selected => "selected",
            Self::ReadOnly => "readonly",
            Self::Required => "required",
            Self::Invalid => "invalid",
            Self::Busy => "busy",
            Self::Hidden => "hidden",
            Self::Visible => "visible",
        }
    }
}

/// Accessible interface
pub trait Accessible {
    /// Get the accessible role
    fn role(&self) -> AccessibleRole;

    /// Get the accessible name
    fn name(&self) -> Option<String>;

    /// Get the accessible description
    fn description(&self) -> Option<String>;

    /// Get the accessible value
    fn value(&self) -> Option<String>;

    /// Get accessible states
    fn states(&self) -> Vec<AccessibleState>;

    /// Get accessible children
    fn children(&self) -> Vec<&dyn Accessible>;

    /// Get the parent accessible
    fn parent(&self) -> Option<&dyn Accessible>;

    /// Set focus to this accessible
    fn set_focus(&self);

    /// Activate this accessible (like clicking)
    fn activate(&self);

    /// Expand this accessible (if collapsible)
    fn expand(&self);

    /// Collapse this accessible (if collapsible)
    fn collapse(&self);

    /// Get the bounding rectangle
    fn bounds(&self) -> crate::Rect;
}

/// Accessible registry
pub struct AccessibleRegistry {
    /// Accessible objects
    objects: Vec<Box<dyn Accessible>>,
    /// Focused object
    focused: Option<usize>,
}

impl AccessibleRegistry {
    /// Create a new accessible registry
    pub const fn new() -> Self {
        Self {
            objects: Vec::new(),
            focused: None,
        }
    }

    /// Register an accessible object
    pub fn register(&mut self, object: Box<dyn Accessible>) {
        self.objects.push(object);
    }

    /// Unregister an accessible object
    pub fn unregister(&mut self, index: usize) {
        self.objects.remove(index);
    }

    /// Get the focused accessible
    pub fn focused(&self) -> Option<&dyn Accessible> {
        self.focused.and_then(|idx| self.objects.get(idx).map(|o| o.as_ref()))
    }

    /// Set the focused accessible
    pub fn set_focused(&mut self, index: usize) {
        self.focused = Some(index);
    }

    /// Get all accessible objects
    pub fn objects(&self) -> &[Box<dyn Accessible>] {
        &self.objects
    }

    /// Find accessible by role
    pub fn find_by_role(&self, role: AccessibleRole) -> Vec<&dyn Accessible> {
        self.objects
            .iter()
            .filter(|o| o.role() == role)
            .map(|o| o.as_ref())
            .collect()
    }

    /// Find accessible by name
    pub fn find_by_name(&self, name: &str) -> Vec<&dyn Accessible> {
        self.objects
            .iter()
            .filter(|o| o.name().map_or(false, |n| n == name))
            .map(|o| o.as_ref())
            .collect()
    }
}

impl Default for AccessibleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Keyboard navigation handler
pub struct KeyboardNavigation {
    /// Tab order
    tab_order: Vec<usize>,
    /// Current focus index
    current: Option<usize>,
}

impl KeyboardNavigation {
    /// Create a new keyboard navigation handler
    pub const fn new() -> Self {
        Self {
            tab_order: Vec::new(),
            current: None,
        }
    }

    /// Set the tab order
    pub fn set_tab_order(&mut self, order: Vec<usize>) {
        self.tab_order = order;
    }

    /// Get the next focus target
    pub fn next(&mut self) -> Option<usize> {
        if let Some(current) = self.current {
            let index = self.tab_order.iter().position(|&i| i == current)?;
            self.current = self.tab_order.get(index + 1).copied();
        } else {
            self.current = self.tab_order.first().copied();
        }
        self.current
    }

    /// Get the previous focus target
    pub fn previous(&mut self) -> Option<usize> {
        if let Some(current) = self.current {
            let index = self.tab_order.iter().position(|&i| i == current)?;
            if index > 0 {
                self.current = self.tab_order.get(index - 1).copied();
            } else {
                self.current = self.tab_order.last().copied();
            }
        } else {
            self.current = self.tab_order.last().copied();
        }
        self.current
    }

    /// Get the current focus target
    pub fn current(&self) -> Option<usize> {
        self.current
    }

    /// Set the current focus target
    pub fn set_current(&mut self, index: usize) {
        self.current = Some(index);
    }
}

impl Default for KeyboardNavigation {
    fn default() -> Self {
        Self::new()
    }
}