//! Syro OS Shell Commands
//!
//! This crate provides built-in commands for the Syro OS shell.
//! Commands are organized by category:
//! - Filesystem operations
//! - Process management
//! - System information
//! - User management
//! - Package management
//! - Service management
//! - Security
//! - Text processing

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![feature(panic_info_message)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

mod builtins;

use builtins::{
    // Filesystem commands
    cmd_ls, cmd_cd, cmd_pwd, cmd_mkdir, cmd_rmdir, cmd_rm,
    cmd_cp, cmd_mv, cmd_cat, cmd_touch, cmd_chmod, cmd_chown,
    // Process commands
    cmd_ps, cmd_kill, cmd_jobs, cmd_fg, cmd_bg,
    // System commands
    cmd_uname, cmd_whoami, cmd_uptime, cmd_date, cmd_sysinfo,
    // Package commands
    cmd_pkg,
    // Service commands
    cmd_service,
    // Security commands
    cmd_cap, cmd_audit,
    // Text processing
    cmd_echo, cmd_help,
};

/// Command handler type
pub type CommandHandler = fn(args: &[String]) -> i32;

/// Command registry
struct CommandRegistry {
    commands: alloc::collections::BTreeMap<String, CommandHandler>,
    aliases: alloc::collections::BTreeMap<String, String>,
}

impl CommandRegistry {
    /// Create a new command registry
    pub const fn new() -> Self {
        Self {
            commands: alloc::collections::BTreeMap::new(),
            aliases: alloc::collections::BTreeMap::new(),
        }
    }

    /// Register a command
    pub fn register(&mut self, name: &str, handler: CommandHandler) {
        self.commands.insert(name.to_string(), handler);
    }

    /// Register an alias
    pub fn alias(&mut self, alias: &str, target: &str) {
        self.aliases.insert(alias.to_string(), target.to_string());
    }

    /// Execute a command
    pub fn execute(&self, name: &str, args: &[String]) -> i32 {
        // Resolve alias
        let cmd_name = self.aliases.get(name).unwrap_or(&name.to_string());

        if let Some(handler) = self.commands.get(cmd_name) {
            handler(args)
        } else {
            // Check if it's an external command
            // TODO: Implement external command execution
            log::error!("Command not found: {}", name);
            127
        }
    }

    /// Check if a command exists
    pub fn exists(&self, name: &str) -> bool {
        let cmd_name = self.aliases.get(name).unwrap_or(&name.to_string());
        self.commands.contains_key(cmd_name)
    }

    /// List all commands
    pub fn list(&self) -> Vec<&str> {
        self.commands.keys().map(|s| s.as_str()).collect()
    }

    /// List all aliases
    pub fn list_aliases(&self) -> Vec<(&str, &str)> {
        self.aliases
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }
}

fn build_registry() -> CommandRegistry {
    let mut registry = CommandRegistry::new();

    // Filesystem commands
    registry.register("ls", cmd_ls);
    registry.register("cd", cmd_cd);
    registry.register("pwd", cmd_pwd);
    registry.register("mkdir", cmd_mkdir);
    registry.register("rmdir", cmd_rmdir);
    registry.register("rm", cmd_rm);
    registry.register("cp", cmd_cp);
    registry.register("mv", cmd_mv);
    registry.register("cat", cmd_cat);
    registry.register("touch", cmd_touch);
    registry.register("chmod", cmd_chmod);
    registry.register("chown", cmd_chown);

    // Process commands
    registry.register("ps", cmd_ps);
    registry.register("kill", cmd_kill);
    registry.register("jobs", cmd_jobs);
    registry.register("fg", cmd_fg);
    registry.register("bg", cmd_bg);

    // System commands
    registry.register("uname", cmd_uname);
    registry.register("whoami", cmd_whoami);
    registry.register("uptime", cmd_uptime);
    registry.register("date", cmd_date);
    registry.register("sysinfo", cmd_sysinfo);

    // Package commands
    registry.register("pkg", cmd_pkg);

    // Service commands
    registry.register("service", cmd_service);

    // Security commands
    registry.register("cap", cmd_cap);
    registry.register("audit", cmd_audit);

    // Text processing
    registry.register("echo", cmd_echo);
    registry.register("help", cmd_help);

    // Aliases
    registry.alias("?", "help");
    registry.alias("l", "ls");
    registry.alias("ll", "ls");
    registry.alias("la", "ls");

    registry
}

/// Command execution entry point
pub fn execute_command(name: &str, args: &[String]) -> i32 {
    let commands = build_registry();
    commands.execute(name, args)
}

/// Main entry point
#[no_mangle]
pub extern "C" fn main() -> i32 {
    log::info!("Syro OS Commands v{}", env!("CARGO_PKG_VERSION"));

    // Get command line arguments
    let args: Vec<String> = syro_std::env::args().collect();

    if args.len() < 2 {
        print_usage();
        return 0;
    }

    // First argument is the command name
    let cmd = &args[1];
    let cmd_args = &args[2..];

    // Execute the command
    execute_command(cmd, cmd_args)
}

/// Print usage information
fn print_usage() {
    println!("Syro OS Shell Commands");
    println!("");
    println!("Usage: syro-command <command> [args]");
    println!("");
    println!("Available commands:");
    println!("");
    println!("  Filesystem:");
    println!("    ls, cd, pwd, mkdir, rmdir, rm, cp, mv, cat, touch, chmod, chown");
    println!("");
    println!("  Process:");
    println!("    ps, kill, jobs, fg, bg");
    println!("");
    println!("  System:");
    println!("    uname, whoami, uptime, date, sysinfo");
    println!("");
    println!("  Package:");
    println!("    pkg");
    println!("");
    println!("  Service:");
    println!("    service");
    println!("");
    println!("  Security:");
    println!("    cap, audit");
    println!("");
    println!("  General:");
    println!("    echo, help");
    println!("");
    println!("Use 'help <command>' for detailed help.");
}

/// Panic handler
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    if let Some(location) = info.location() {
        log::error!("Panic at {}:{}:{}", 
            location.file(), 
            location.line(), 
            location.column()
        );
    }
    if let Some(message) = info.message() {
        log::error!("Panic message: {}", message);
    }
    loop {
        unsafe { core::arch::x86_64::hlt(); }
    }
}

/// Out of memory handler
#[alloc_error_handler]
fn alloc_error_handler(layout: alloc::alloc::Layout) -> ! {
    log::error!("Out of memory: requested {} bytes with alignment {}",
        layout.size(),
        layout.align()
    );
    panic!("Out of memory");
}

/// Entry point
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let exit_code = main();
    syro_std::sys::exit(exit_code);
}