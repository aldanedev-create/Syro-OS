//! Window state management for the window manager

/// Window state
#[derive(Debug, Clone)]
pub struct WindowState {
    /// Window ID (from compositor)
    pub id: u64,
    /// Window class (application ID)
    pub class: String,
    /// Window title
    pub title: String,
    /// Position
    pub x: i32,
    pub y: i32,
    /// Size
    pub width: u32,
    pub height: u32,
    /// Workspace ID
    pub workspace: u32,
    /// Visible flag
    pub visible: bool,
    /// Focused flag
    pub focused: bool,
    /// Minimized flag
    pub minimized: bool,
    /// Maximized flag
    pub maximized: bool,
    /// Fullscreen flag
    pub fullscreen: bool,
    /// Always on top flag
    pub stay_on_top: bool,
    /// Stick to workspace
    pub stick_to_workspace: bool,
    /// Opacity (0.0 - 1.0)
    pub opacity: f32,
    /// Window flags
    pub flags: WindowFlags,
}

/// Window flags
#[derive(Debug, Clone, Copy)]
pub struct WindowFlags {
    bits: u32,
}

impl WindowFlags {
    /// Empty flags
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Resizable flag
    pub const RESIZABLE: Self = Self { bits: 1 << 0 };
    /// Movable flag
    pub const MOVABLE: Self = Self { bits: 1 << 1 };
    /// Decorated flag
    pub const DECORATED: Self = Self { bits: 1 << 2 };
    /// Closeable flag
    pub const CLOSEABLE: Self = Self { bits: 1 << 3 };
    /// Minimizable flag
    pub const MINIMIZABLE: Self = Self { bits: 1 << 4 };
    /// Maximizable flag
    pub const MAXIMIZABLE: Self = Self { bits: 1 << 5 };
    /// Fullscreenable flag
    pub const FULLSCREENABLE: Self = Self { bits: 1 << 6 };

    /// Check if a flag is set
    pub fn has(&self, flag: Self) -> bool {
        (self.bits & flag.bits) != 0
    }

    /// Add a flag
    pub fn add(&mut self, flag: Self) {
        self.bits |= flag.bits;
    }

    /// Remove a flag
    pub fn remove(&mut self, flag: Self) {
        self.bits &= !flag.bits;
    }
}

impl Default for WindowFlags {
    fn default() -> Self {
        Self::empty()
    }
}

impl WindowState {
    /// Create a new window state
    pub fn new(id: u64) -> Self {
        Self {
            id,
            class: String::new(),
            title: String::new(),
            x: 0,
            y: 0,
            width: 800,
            height: 600,
            workspace: 0,
            visible: true,
            focused: false,
            minimized: false,
            maximized: false,
            fullscreen: false,
            stay_on_top: false,
            stick_to_workspace: false,
            opacity: 1.0,
            flags: WindowFlags::RESIZABLE | WindowFlags::MOVABLE | WindowFlags::DECORATED,
        }
    }

    /// Check if the window is visible on screen
    pub fn is_visible(&self) -> bool {
        self.visible && !self.minimized
    }

    /// Check if the window is active (not minimized and visible)
    pub fn is_active(&self) -> bool {
        self.is_visible() && !self.fullscreen
    }

    /// Get the window rectangle
    pub fn rect(&self) -> (i32, i32, u32, u32) {
        (self.x, self.y, self.width, self.height)
    }

    /// Check if a point is inside the window
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.width as i32
            && py >= self.y && py < self.y + self.height as i32
    }

    /// Get the window title bar area
    pub fn title_rect(&self, title_height: u32) -> (i32, i32, u32, u32) {
        (self.x, self.y, self.width, title_height)
    }

    /// Check if a point is in the title bar
    pub fn in_title_bar(&self, px: i32, py: i32, title_height: u32) -> bool {
        px >= self.x && px < self.x + self.width as i32
            && py >= self.y && py < self.y + title_height as i32
    }

    /// Check if a point is in the close button
    pub fn in_close_button(&self, px: i32, py: i32, title_height: u32) -> bool {
        let btn_size = title_height - 4;
        let btn_x = self.x + self.width as i32 - btn_size as i32 - 4;
        let btn_y = self.y + 2;
        px >= btn_x && px < btn_x + btn_size as i32
            && py >= btn_y && py < btn_y + btn_size as i32
    }

    /// Check if a point is in the minimize button
    pub fn in_minimize_button(&self, px: i32, py: i32, title_height: u32) -> bool {
        let btn_size = title_height - 4;
        let btn_x = self.x + self.width as i32 - btn_size as i32 * 2 - 8;
        let btn_y = self.y + 2;
        px >= btn_x && px < btn_x + btn_size as i32
            && py >= btn_y && py < btn_y + btn_size as i32
    }

    /// Check if a point is in the maximize button
    pub fn in_maximize_button(&self, px: i32, py: i32, title_height: u32) -> bool {
        let btn_size = title_height - 4;
        let btn_x = self.x + self.width as i32 - btn_size as i32 * 3 - 12;
        let btn_y = self.y + 2;
        px >= btn_x && px < btn_x + btn_size as i32
            && py >= btn_y && py < btn_y + btn_size as i32
    }
}

impl Default for WindowState {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_window_state() {
        let window = WindowState::new(1);
        assert_eq!(window.id, 1);
        assert!(window.visible);
        assert!(!window.focused);
        assert!(!window.minimized);
        assert!(window.flags.has(WindowFlags::RESIZABLE));
        assert!(window.flags.has(WindowFlags::MOVABLE));
        assert!(window.flags.has(WindowFlags::DECORATED));
    }

    #[test]
    fn test_window_contains() {
        let mut window = WindowState::new(1);
        window.x = 100;
        window.y = 100;
        window.width = 800;
        window.height = 600;

        assert!(window.contains(150, 150));
        assert!(!window.contains(50, 50));
        assert!(!window.contains(950, 150));
        assert!(!window.contains(150, 750));
    }

    #[test]
    fn test_window_flags() {
        let mut flags = WindowFlags::empty();
        assert!(!flags.has(WindowFlags::RESIZABLE));

        flags.add(WindowFlags::RESIZABLE);
        assert!(flags.has(WindowFlags::RESIZABLE));

        flags.remove(WindowFlags::RESIZABLE);
        assert!(!flags.has(WindowFlags::RESIZABLE));
    }
}