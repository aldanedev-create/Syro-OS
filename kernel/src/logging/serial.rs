//! Serial port logging
//!
//! This module provides serial port output for kernel logging,
//! allowing logs to be captured via serial console or terminal.

use crate::arch::x86_64::serial::{SerialPort, COM1};
use spin::Mutex;
use lazy_static::lazy_static;
use core::fmt::Write;

/// Global serial port instance
lazy_static! {
    static ref SERIAL: Mutex<SerialPort> = Mutex::new(SerialPort::new(COM1));
}

/// Initialize serial logging
pub fn init() {
    unsafe {
        SERIAL.lock().init();
    }
    // Write a welcome message
    write("Syro OS Kernel Serial Console\n");
}

/// Write a string to the serial port
pub fn write(s: &str) {
    let mut serial = SERIAL.lock();
    serial.send_string(s);
}

/// Write a formatted string to the serial port
pub fn write_fmt(args: core::fmt::Arguments) {
    let mut serial = SERIAL.lock();
    let _ = serial.write_fmt(args);
}

/// Write a byte to the serial port
pub fn write_byte(byte: u8) {
    SERIAL.lock().send_byte(byte);
}

/// Read a byte from the serial port
pub fn read_byte() -> Option<u8> {
    SERIAL.lock().receive_byte()
}

/// Check if data is available to read
pub fn data_available() -> bool {
    SERIAL.lock().is_data_available()
}

/// Flush the serial port
pub fn flush() {
    // Serial port doesn't need flushing
}

/// Serial writer for formatting
pub struct SerialWriter;

impl Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        write(s);
        Ok(())
    }
}

/// Print to serial port
#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        $crate::logging::serial::write_fmt(format_args!($($arg)*))
    };
}

/// Print to serial port with newline
#[macro_export]
macro_rules! serial_println {
    ($($arg:tt)*) => {
        $crate::logging::serial::write_fmt(format_args!($($arg)*));
        $crate::logging::serial::write("\n");
    };
}

/// Hex dump function for serial output
pub fn hex_dump(data: &[u8], addr: u64) {
    const CHARS_PER_LINE: usize = 16;

    serial_println!("Hex dump at 0x{:x}:", addr);

    for (offset, chunk) in data.chunks(CHARS_PER_LINE).enumerate() {
        let offset_addr = addr + (offset * CHARS_PER_LINE) as u64;
        serial_print!("0x{:08x}: ", offset_addr);

        // Print hex
        for (i, byte) in chunk.iter().enumerate() {
            serial_print!("{:02x}", byte);
            if i == 7 {
                serial_print!(" ");
            }
        }

        // Add padding
        let remaining = CHARS_PER_LINE - chunk.len();
        for i in 0..remaining {
            serial_print!("  ");
            if i + chunk.len() == 7 {
                serial_print!(" ");
            }
        }

        serial_print!("  |");

        // Print ASCII
        for byte in chunk {
            if *byte >= 0x20 && *byte <= 0x7E {
                serial_print!("{}", *byte as char);
            } else {
                serial_print!(".");
            }
        }

        serial_println!("|");
    }
}

/// Serial command handler trait
pub trait SerialCommand: Send + Sync {
    /// Execute a command
    fn execute(&self, args: &[&str]) -> alloc::string::String;
}

/// Serial command registry
lazy_static! {
    static ref COMMANDS: spin::Mutex<alloc::collections::BTreeMap<alloc::string::String, Box<dyn SerialCommand>>> =
        spin::Mutex::new(alloc::collections::BTreeMap::new());
}

/// Register a serial command
pub fn register_command(name: &str, command: Box<dyn SerialCommand>) {
    COMMANDS.lock().insert(name.to_string(), command);
}

/// Process a serial command
pub fn process_command(line: &str) -> alloc::string::String {
    let mut parts = line.split_whitespace();
    let cmd_name = parts.next().unwrap_or("");

    if cmd_name.is_empty() {
        return "".to_string();
    }

    let args: Vec<&str> = parts.collect();

    // Check for help
    if cmd_name == "help" || cmd_name == "?" {
        let mut help = alloc::string::String::from("Available commands:\n");
        let commands = COMMANDS.lock();
        for name in commands.keys() {
            help.push_str(&format!("  {}\n", name));
        }
        return help;
    }

    // Execute command
    let commands = COMMANDS.lock();
    if let Some(cmd) = commands.get(cmd_name) {
        cmd.execute(&args)
    } else {
        format!("Unknown command: {}\nType 'help' for available commands", cmd_name)
    }
}

/// Serial command processor
pub fn process_serial_input() {
    while let Some(byte) = read_byte() {
        // Simple line-based processing
        static mut LINE: alloc::string::String = alloc::string::String::new();

        if byte == b'\r' || byte == b'\n' {
            if !unsafe { LINE.is_empty() } {
                let line = unsafe { core::mem::take(&mut LINE) };
                let response = process_command(&line);
                write(&response);
            }
        } else if byte == b'\x08' || byte == b'\x7f' {
            // Backspace
            unsafe {
                if !LINE.is_empty() {
                    LINE.pop();
                    write("\x08 \x08");
                }
            }
        } else if byte >= 0x20 && byte < 0x7f {
            // Printable character
            unsafe {
                LINE.push(byte as char);
                write_byte(byte);
            }
        }
    }
}

/// Serial input handler
pub struct SerialInputHandler {
    /// Whether to echo input
    pub echo: bool,
}

impl SerialInputHandler {
    /// Create a new serial input handler
    pub const fn new() -> Self {
        Self { echo: true }
    }

    /// Process serial input
    pub fn process(&self) {
        while let Some(byte) = read_byte() {
            // Simple line-based processing
            static mut LINE: alloc::string::String = alloc::string::String::new();

            if byte == b'\r' || byte == b'\n' {
                if !unsafe { LINE.is_empty() } {
                    if self.echo {
                        write("\n");
                    }
                    let line = unsafe { core::mem::take(&mut LINE) };
                    let response = process_command(&line);
                    write(&response);
                    if self.echo {
                        write("$ ");
                    }
                }
            } else if byte == b'\x08' || byte == b'\x7f' {
                // Backspace
                unsafe {
                    if !LINE.is_empty() {
                        LINE.pop();
                        if self.echo {
                            write("\x08 \x08");
                        }
                    }
                }
            } else if byte >= 0x20 && byte < 0x7f {
                // Printable character
                unsafe {
                    LINE.push(byte as char);
                    if self.echo {
                        write_byte(byte);
                    }
                }
            }
        }
    }
}

/// Example serial command: system info
pub struct SysInfoCommand;

impl SerialCommand for SysInfoCommand {
    fn execute(&self, _args: &[&str]) -> alloc::string::String {
        let mut response = alloc::string::String::new();
        response.push_str("Syro OS Kernel\n");
        response.push_str(&format!("Version: {}\n", env!("CARGO_PKG_VERSION")));
        response.push_str(&format!("Built: {} {}\n", env!("BUILD_DATE"), env!("BUILD_TIME")));
        response.push_str(&format!("Git: {}\n", env!("GIT_HASH").unwrap_or("unknown")));
        response
    }
}

/// Example serial command: memory info
pub struct MemInfoCommand;

impl SerialCommand for MemInfoCommand {
    fn execute(&self, _args: &[&str]) -> alloc::string::String {
        let mut response = alloc::string::String::new();
        let total = crate::memory::frame_allocator::total_frames();
        let free = crate::memory::frame_allocator::free_frames();
        let used = crate::memory::frame_allocator::used_frames();

        response.push_str("Memory Information:\n");
        response.push_str(&format!("Total frames: {}\n", total));
        response.push_str(&format!("Free frames: {}\n", free));
        response.push_str(&format!("Used frames: {}\n", used));
        response.push_str(&format!("Total memory: {} MiB\n", total * 4096 / 1024 / 1024));
        response.push_str(&format!("Free memory: {} MiB\n", free * 4096 / 1024 / 1024));
        response.push_str(&format!("Used memory: {} MiB\n", used * 4096 / 1024 / 1024));
        response
    }
}

/// Example serial command: process list
pub struct ProcessesCommand;

impl SerialCommand for ProcessesCommand {
    fn execute(&self, _args: &[&str]) -> alloc::string::String {
        let mut response = alloc::string::String::new();
        response.push_str("Process List:\n");
        response.push_str("PID\tName\tState\n");

        let processes = crate::process::scheduler::process_list();
        for proc in processes {
            response.push_str(&format!("{}\t{}\t{:?}\n", proc.pid, proc.name, proc.state));
        }

        response
    }
}

/// Register default serial commands
pub fn register_default_commands() {
    register_command("sysinfo", Box::new(SysInfoCommand));
    register_command("sys_info", Box::new(SysInfoCommand));
    register_command("meminfo", Box::new(MemInfoCommand));
    register_command("mem_info", Box::new(MemInfoCommand));
    register_command("processes", Box::new(ProcessesCommand));
    register_command("ps", Box::new(ProcessesCommand));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serial_write() {
        // Test writing to serial (doesn't verify output, just ensures no panic)
        write("Test serial output\n");
    }

    #[test]
    fn test_hex_dump() {
        // Test hex dump (doesn't verify output, just ensures no panic)
        let data = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
                    0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F];
        hex_dump(&data, 0x1000);
    }

    #[test]
    fn test_sysinfo_command() {
        let cmd = SysInfoCommand;
        let result = cmd.execute(&[]);
        assert!(result.contains("Syro OS Kernel"));
        assert!(result.contains("Version:"));
    }

    #[test]
    fn test_command_registration() {
        register_command("test", Box::new(SysInfoCommand));

        let result = process_command("test");
        assert!(result.contains("Syro OS Kernel"));

        let result = process_command("help");
        assert!(result.contains("test"));
        assert!(result.contains("sysinfo"));
    }
}