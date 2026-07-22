//! Serial port I/O for x86_64
//!
//! This module provides serial port communication for debugging
//! and logging purposes.

use spin::Mutex;
use lazy_static::lazy_static;

/// Serial port registers
const COM1: u16 = 0x3F8;
const COM2: u16 = 0x2F8;
const COM3: u16 = 0x3E8;
const COM4: u16 = 0x2E8;

/// Serial port register offsets
const DATA_REG: u16 = 0;
const INT_ENABLE_REG: u16 = 1;
const INT_ID_REG: u16 = 2;
const LINE_CTRL_REG: u16 = 3;
const MODEM_CTRL_REG: u16 = 4;
const LINE_STATUS_REG: u16 = 5;
const MODEM_STATUS_REG: u16 = 6;
const SCRATCH_REG: u16 = 7;

lazy_static! {
    /// Global serial port instance
    static ref SERIAL: Mutex<SerialPort> = Mutex::new(SerialPort::new(COM1));
}

/// Serial port driver
pub struct SerialPort {
    port: u16,
    initialized: bool,
}

impl SerialPort {
    /// Create a new serial port
    pub const fn new(port: u16) -> Self {
        Self {
            port,
            initialized: false,
        }
    }
    
    /// Initialize the serial port
    pub unsafe fn init(&mut self) {
        if self.initialized {
            return;
        }
        
        // Disable interrupts
        super::outb(self.port + INT_ENABLE_REG, 0x00);
        
        // Set baud rate to 115200
        // DLAB = 1 (enable divisor latch)
        super::outb(self.port + LINE_CTRL_REG, 0x80);
        // Divisor = 115200 / 115200 = 1
        super::outb(self.port + DATA_REG, 0x01);
        super::outb(self.port + INT_ENABLE_REG, 0x00);
        
        // Set line parameters: 8N1
        // DLAB = 0, 8 data bits, no parity, 1 stop bit
        super::outb(self.port + LINE_CTRL_REG, 0x03);
        
        // Enable FIFO
        super::outb(self.port + INT_ID_REG, 0xC7);
        
        // Set modem control: RTS, DTR
        super::outb(self.port + MODEM_CTRL_REG, 0x03);
        
        // Clear the buffer
        loop {
            if (super::inb(self.port + LINE_STATUS_REG) & 0x01) == 0 {
                break;
            }
            super::inb(self.port + DATA_REG);
        }
        
        self.initialized = true;
    }
    
    /// Check if the serial port is ready to send
    pub fn is_transmit_empty(&self) -> bool {
        unsafe {
            (super::inb(self.port + LINE_STATUS_REG) & 0x20) != 0
        }
    }
    
    /// Check if data is available to read
    pub fn is_data_available(&self) -> bool {
        unsafe {
            (super::inb(self.port + LINE_STATUS_REG) & 0x01) != 0
        }
    }
    
    /// Send a byte
    pub fn send_byte(&mut self, byte: u8) {
        while !self.is_transmit_empty() {
            core::hint::spin_loop();
        }
        unsafe {
            super::outb(self.port + DATA_REG, byte);
        }
    }
    
    /// Receive a byte
    pub fn receive_byte(&mut self) -> Option<u8> {
        if !self.is_data_available() {
            return None;
        }
        unsafe {
            Some(super::inb(self.port + DATA_REG))
        }
    }
    
    /// Send a string
    pub fn send_string(&mut self, s: &str) {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.send_byte(b'\r');
            }
            self.send_byte(byte);
        }
    }
}

/// Initialize serial port
pub unsafe fn init() {
    SERIAL.lock().init();
    log::debug!("Serial port initialized");
}

/// Get the global serial port
pub fn get_serial() -> &'static Mutex<SerialPort> {
    &SERIAL
}

/// Send a byte to the serial port
pub fn send_byte(byte: u8) {
    SERIAL.lock().send_byte(byte);
}

/// Receive a byte from the serial port
pub fn receive_byte() -> Option<u8> {
    SERIAL.lock().receive_byte()
}

/// Send a string to the serial port
pub fn send_string(s: &str) {
    SERIAL.lock().send_string(s);
}

/// Write to the serial port (for logging)
pub fn write(s: &str) -> core::fmt::Result {
    send_string(s);
    Ok(())
}

/// Write with newline to the serial port (for logging)
pub fn writeln(s: &str) -> core::fmt::Result {
    send_string(s);
    send_string("\n");
    Ok(())
}

/// Serial writer struct for formatting
pub struct SerialWriter;

impl core::fmt::Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        write(s)
    }
}

/// Print to serial port
#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        use core::fmt::Write;
        let mut writer = $crate::arch::x86_64::serial::SerialWriter;
        let _ = write!(writer, $($arg)*);
    };
}

/// Print to serial port with newline
#[macro_export]
macro_rules! serial_println {
    ($($arg:tt)*) => {
        serial_print!($($arg)*);
        serial_print!("\n");
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_serial_port_new() {
        let port = SerialPort::new(COM1);
        assert_eq!(port.port, COM1);
        assert!(!port.initialized);
    }
}