//! Input device drivers
//!
//! This module provides input device driver support for keyboard,
//! mouse, and other input devices.

use crate::drivers::{Driver, Device, DeviceId, DeviceType, DriverResult, DriverError};
use crate::drivers::manager::DriverManager;
use crate::fs::devfs::DeviceInfo;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::Mutex;

/// Input event type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEventType {
    /// Key press/release
    Key,
    /// Mouse movement
    MouseMove,
    /// Mouse button press/release
    MouseButton,
    /// Mouse wheel scroll
    MouseWheel,
    /// Touch event
    Touch,
    /// Joystick event
    Joystick,
    /// Gamepad event
    Gamepad,
    /// Unknown event
    Unknown,
}

/// Key event
#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    /// Key code (scancode or keycode)
    pub key: u16,
    /// Pressed (true) or released (false)
    pub pressed: bool,
    /// Modifier flags
    pub modifiers: KeyModifiers,
    /// Character (if applicable)
    pub character: Option<char>,
}

/// Key modifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyModifiers {
    bits: u16,
}

impl KeyModifiers {
    /// Empty modifiers
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Shift key
    pub const SHIFT: Self = Self { bits: 1 << 0 };
    /// Control key
    pub const CTRL: Self = Self { bits: 1 << 1 };
    /// Alt key
    pub const ALT: Self = Self { bits: 1 << 2 };
    /// Meta/Super key
    pub const META: Self = Self { bits: 1 << 3 };
    /// Caps Lock
    pub const CAPS_LOCK: Self = Self { bits: 1 << 4 };
    /// Num Lock
    pub const NUM_LOCK: Self = Self { bits: 1 << 5 };
    /// Scroll Lock
    pub const SCROLL_LOCK: Self = Self { bits: 1 << 6 };

    /// Check if a modifier is present
    pub fn has(&self, modif: Self) -> bool {
        (self.bits & modif.bits) != 0
    }

    /// Add a modifier
    pub fn add(&mut self, modif: Self) {
        self.bits |= modif.bits;
    }

    /// Remove a modifier
    pub fn remove(&mut self, modif: Self) {
        self.bits &= !modif.bits;
    }
}

/// Mouse event
#[derive(Debug, Clone, Copy)]
pub struct MouseEvent {
    /// X position
    pub x: i32,
    /// Y position
    pub y: i32,
    /// Relative X movement
    pub dx: i32,
    /// Relative Y movement
    pub dy: i32,
    /// Button state
    pub buttons: MouseButtons,
    /// Wheel scroll delta
    pub wheel_delta: i32,
}

/// Mouse buttons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseButtons {
    bits: u8,
}

impl MouseButtons {
    /// Empty buttons
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Left button
    pub const LEFT: Self = Self { bits: 1 << 0 };
    /// Right button
    pub const RIGHT: Self = Self { bits: 1 << 1 };
    /// Middle button
    pub const MIDDLE: Self = Self { bits: 1 << 2 };
    /// Button 4
    pub const BUTTON4: Self = Self { bits: 1 << 3 };
    /// Button 5
    pub const BUTTON5: Self = Self { bits: 1 << 4 };

    /// Check if a button is pressed
    pub fn has(&self, btn: Self) -> bool {
        (self.bits & btn.bits) != 0
    }

    /// Add a button
    pub fn add(&mut self, btn: Self) {
        self.bits |= btn.bits;
    }

    /// Remove a button
    pub fn remove(&mut self, btn: Self) {
        self.bits &= !btn.bits;
    }
}

/// Input event
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// Key event
    Key(KeyEvent),
    /// Mouse event
    Mouse(MouseEvent),
    /// Other event with data
    Other(InputEventType, Vec<u8>),
}

/// Input device trait
pub trait InputDevice: Device {
    /// Get the next input event (blocking)
    fn read_event(&self) -> DriverResult<InputEvent>;

    /// Get the next input event (non-blocking)
    fn try_read_event(&self) -> DriverResult<Option<InputEvent>>;

    /// Get the device name
    fn input_name(&self) -> &str;

    /// Get supported event types
    fn supported_events(&self) -> Vec<InputEventType>;

    /// Flush input buffer
    fn flush(&self) -> DriverResult<()>;
}

/// Input driver trait
pub trait InputDriver: Driver {
    /// Probe an input device
    fn probe_input(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn InputDevice>>>;
}

/// PS/2 keyboard driver
pub struct Ps2KeyboardDriver;

impl Driver for Ps2KeyboardDriver {
    fn name(&self) -> &str {
        "ps2-keyboard"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // PS/2 keyboard: vendor 0, device 0
        id.vendor_id == 0 && id.device_id == 0x0001
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("PS/2 keyboard driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        if !self.supports(device.id()) {
            return Ok(false);
        }
        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Input
    }
}

impl InputDriver for Ps2KeyboardDriver {
    fn probe_input(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn InputDevice>>> {
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a keyboard device
        Ok(None)
    }
}

/// PS/2 mouse driver
pub struct Ps2MouseDriver;

impl Driver for Ps2MouseDriver {
    fn name(&self) -> &str {
        "ps2-mouse"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // PS/2 mouse: vendor 0, device 0x0002
        id.vendor_id == 0 && id.device_id == 0x0002
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("PS/2 mouse driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        if !self.supports(device.id()) {
            return Ok(false);
        }
        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Input
    }
}

impl InputDriver for Ps2MouseDriver {
    fn probe_input(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn InputDevice>>> {
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a mouse device
        Ok(None)
    }
}

/// USB HID driver
pub struct UsbHidDriver;

impl Driver for UsbHidDriver {
    fn name(&self) -> &str {
        "usb-hid"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn supports(&self, id: &DeviceId) -> bool {
        // USB HID: class 0x03
        id.class == 0x03
    }

    fn init(&self) -> DriverResult<()> {
        log::debug!("USB HID driver initialized");
        Ok(())
    }

    fn probe(&self, device: &dyn Device) -> DriverResult<bool> {
        if !self.supports(device.id()) {
            return Ok(false);
        }
        Ok(true)
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::Input
    }
}

impl InputDriver for UsbHidDriver {
    fn probe_input(&self, device: &dyn Device) -> DriverResult<Option<Arc<dyn InputDevice>>> {
        if !self.supports(device.id()) {
            return Ok(None);
        }

        // TODO: Create and return a USB HID device
        Ok(None)
    }
}

/// Input manager
pub struct InputManager {
    /// Registered input drivers
    drivers: Vec<Arc<dyn InputDriver>>,
    /// Active input devices
    devices: Vec<Arc<dyn InputDevice>>,
    /// Event handlers
    handlers: Vec<Box<dyn Fn(&InputEvent) + Send + Sync>>,
}

impl InputManager {
    /// Create a new input manager
    pub const fn new() -> Self {
        Self {
            drivers: Vec::new(),
            devices: Vec::new(),
            handlers: Vec::new(),
        }
    }

    /// Register an input driver
    pub fn register_driver(&mut self, driver: Arc<dyn InputDriver>) {
        self.drivers.push(driver);
    }

    /// Register an event handler
    pub fn register_handler<F>(&mut self, handler: F)
    where
        F: Fn(&InputEvent) + Send + Sync + 'static,
    {
        self.handlers.push(Box::new(handler));
    }

    /// Probe for input devices
    pub fn probe(&mut self, device: Arc<dyn Device>) {
        for driver in &self.drivers {
            if let Ok(Some(input_dev)) = driver.probe_input(device.as_ref()) {
                self.devices.push(input_dev);
                log::debug!("Input device attached: {}", driver.name());
            }
        }
    }

    /// Dispatch an event to all handlers
    pub fn dispatch_event(&self, event: &InputEvent) {
        for handler in &self.handlers {
            handler(event);
        }
    }

    /// Get all input devices
    pub fn devices(&self) -> &Vec<Arc<dyn InputDevice>> {
        &self.devices
    }

    /// Get an input device by name
    pub fn get_device(&self, name: &str) -> Option<Arc<dyn InputDevice>> {
        self.devices.iter().find(|d| d.input_name() == name).cloned()
    }
}

/// Global input manager
static mut INPUT_MANAGER: InputManager = InputManager::new();

/// Initialize input drivers
pub fn init() {
    let manager = unsafe { &mut INPUT_MANAGER };

    // Register input drivers
    manager.register_driver(Arc::new(Ps2KeyboardDriver));
    manager.register_driver(Arc::new(Ps2MouseDriver));
    manager.register_driver(Arc::new(UsbHidDriver));

    log::debug!("Input drivers initialized");
}

/// Get the input manager
pub fn manager() -> &'static mut InputManager {
    unsafe { &mut INPUT_MANAGER }
}

/// Register an input event handler
pub fn register_handler<F>(handler: F)
where
    F: Fn(&InputEvent) + Send + Sync + 'static,
{
    manager().register_handler(handler);
}

/// Dispatch an input event
pub fn dispatch_event(event: &InputEvent) {
    manager().dispatch_event(event);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_modifiers() {
        let mut mods = KeyModifiers::empty();
        assert!(!mods.has(KeyModifiers::SHIFT));

        mods.add(KeyModifiers::SHIFT);
        assert!(mods.has(KeyModifiers::SHIFT));

        mods.remove(KeyModifiers::SHIFT);
        assert!(!mods.has(KeyModifiers::SHIFT));
    }

    #[test]
    fn test_mouse_buttons() {
        let mut btns = MouseButtons::empty();
        assert!(!btns.has(MouseButtons::LEFT));

        btns.add(MouseButtons::LEFT);
        assert!(btns.has(MouseButtons::LEFT));
    }

    #[test]
    fn test_ps2_keyboard_driver() {
        let driver = Ps2KeyboardDriver;
        assert_eq!(driver.name(), "ps2-keyboard");

        let id = DeviceId::new(0, 0x0001, 0, 0);
        assert!(driver.supports(&id));

        let id2 = DeviceId::new(0, 0x0002, 0, 0);
        assert!(!driver.supports(&id2));
    }
}