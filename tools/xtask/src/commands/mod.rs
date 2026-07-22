//! Command modules for xtask
//!
//! This module contains all the command implementations for the xtask build system.

pub mod build;
pub mod run;
pub mod test;
pub mod release;

// Re-export command functions
pub use build::cmd_build;
pub use run::cmd_run;
pub use test::cmd_test;
pub use release::cmd_release;

use anyhow::Result;
use std::path::Path;
use std::process::Command;

/// Common command context
pub struct CommandContext {
    /// Verbose output
    pub verbose: bool,
    /// Quiet output
    pub quiet: bool,
    /// Project root path
    pub project_root: std::path::PathBuf,
}

impl CommandContext {
    /// Create a new command context
    pub fn new(verbose: bool, quiet: bool) -> Result<Self> {
        let project_root = crate::find_project_root()?;
        Ok(Self {
            verbose,
            quiet,
            project_root,
        })
    }

    /// Run a cargo command
    pub fn run_cargo(&self, args: &[&str]) -> Result<()> {
        crate::run_cargo(args)
    }

    /// Run a command
    pub fn run_cmd(&self, cmd: &str, args: &[&str]) -> Result<String> {
        crate::run_cmd(cmd, args)
    }

    /// Check if a file exists
    pub fn file_exists(&self, path: &str) -> bool {
        crate::file_exists(path)
    }

    /// Get the current timestamp
    pub fn timestamp(&self) -> String {
        crate::timestamp()
    }
}

/// Common result type
pub type CmdResult<T> = Result<T>;

/// Common build profiles
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildProfile {
    Dev,
    Release,
    KernelDev,
    KernelRelease,
}

impl BuildProfile {
    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "dev" => Some(Self::Dev),
            "release" => Some(Self::Release),
            "kernel-dev" => Some(Self::KernelDev),
            "kernel-release" => Some(Self::KernelRelease),
            _ => None,
        }
    }

    /// Get cargo profile argument
    pub fn cargo_arg(&self) -> &'static str {
        match self {
            Self::Dev => "",
            Self::Release => "--release",
            Self::KernelDev => "--profile kernel-dev",
            Self::KernelRelease => "--profile kernel-release",
        }
    }

    /// Get the target directory
    pub fn target_dir(&self) -> &'static str {
        match self {
            Self::Dev => "debug",
            Self::Release => "release",
            Self::KernelDev => "kernel-dev",
            Self::KernelRelease => "kernel-release",
        }
    }

    /// Check if this is a release build
    pub fn is_release(&self) -> bool {
        matches!(self, Self::Release | Self::KernelRelease)
    }

    /// Check if this is a kernel build
    pub fn is_kernel(&self) -> bool {
        matches!(self, Self::KernelDev | Self::KernelRelease)
    }
}

/// Common architectures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetArch {
    X86_64,
    Aarch64,
    Riscv64,
}

impl TargetArch {
    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "x86_64" => Some(Self::X86_64),
            "aarch64" => Some(Self::Aarch64),
            "riscv64" => Some(Self::Riscv64),
            _ => None,
        }
    }

    /// Get the target triple
    pub fn target_triple(&self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64-unknown-syro",
            Self::Aarch64 => "aarch64-unknown-syro",
            Self::Riscv64 => "riscv64gc-unknown-syro",
        }
    }

    /// Get the kernel target triple
    pub fn kernel_target_triple(&self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64-unknown-syro-kernel",
            Self::Aarch64 => "aarch64-unknown-syro-kernel",
            Self::Riscv64 => "riscv64gc-unknown-syro-kernel",
        }
    }

    /// Get QEMU system binary
    pub fn qemu_binary(&self) -> &'static str {
        match self {
            Self::X86_64 => "qemu-system-x86_64",
            Self::Aarch64 => "qemu-system-aarch64",
            Self::Riscv64 => "qemu-system-riscv64",
        }
    }

    /// Get QEMU machine type
    pub fn qemu_machine(&self) -> &'static str {
        match self {
            Self::X86_64 => "q35",
            Self::Aarch64 => "virt",
            Self::Riscv64 => "virt",
        }
    }
}

/// Output helper
pub struct Output;

impl Output {
    /// Print info message
    pub fn info(msg: &str) {
        println!("{} {}", "ℹ️".blue(), msg);
    }

    /// Print success message
    pub fn success(msg: &str) {
        println!("{} {}", "✅".green(), msg);
    }

    /// Print error message
    pub fn error(msg: &str) {
        eprintln!("{} {}", "❌".red(), msg);
    }

    /// Print warning message
    pub fn warning(msg: &str) {
        println!("{} {}", "⚠️".yellow(), msg);
    }

    /// Print step message
    pub fn step(msg: &str) {
        println!("{} {}", "🔨".blue(), msg);
    }

    /// Print progress message
    pub fn progress(msg: &str) {
        println!("{} {}", "⚙".yellow(), msg);
    }

    /// Print section header
    pub fn section(title: &str) {
        println!("\n{}", "━".repeat(50));
        println!("{}", title.bold().cyan());
        println!("{}", "━".repeat(50));
    }

    /// Print a horizontal rule
    pub fn rule() {
        println!("{}", "─".repeat(50));
    }
}

/// Color helper for strings
pub trait ColorExt {
    fn green(&self) -> String;
    fn red(&self) -> String;
    fn yellow(&self) -> String;
    fn blue(&self) -> String;
    fn cyan(&self) -> String;
    fn bold(&self) -> String;
    fn dim(&self) -> String;
}

impl ColorExt for str {
    fn green(&self) -> String {
        colored::Colorize::green(self).to_string()
    }
    fn red(&self) -> String {
        colored::Colorize::red(self).to_string()
    }
    fn yellow(&self) -> String {
        colored::Colorize::yellow(self).to_string()
    }
    fn blue(&self) -> String {
        colored::Colorize::blue(self).to_string()
    }
    fn cyan(&self) -> String {
        colored::Colorize::cyan(self).to_string()
    }
    fn bold(&self) -> String {
        colored::Colorize::bold(self).to_string()
    }
    fn dim(&self) -> String {
        colored::Colorize::dimmed(self).to_string()
    }
}

/// Check if a command is available
pub fn command_available(cmd: &str) -> bool {
    which::which(cmd).is_ok()
}

/// Get the number of CPU cores
pub fn num_cpus() -> usize {
    num_cpus::get()
}

/// Memory size helper
pub fn memory_size_mb() -> u64 {
    sysinfo::System::new_all().total_memory() / 1024 / 1024
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_profile() {
        assert_eq!(BuildProfile::from_str("dev"), Some(BuildProfile::Dev));
        assert_eq!(BuildProfile::from_str("release"), Some(BuildProfile::Release));
        assert_eq!(BuildProfile::from_str("kernel-dev"), Some(BuildProfile::KernelDev));
        assert_eq!(BuildProfile::from_str("unknown"), None);
    }

    #[test]
    fn test_target_arch() {
        assert_eq!(TargetArch::from_str("x86_64"), Some(TargetArch::X86_64));
        assert_eq!(TargetArch::from_str("aarch64"), Some(TargetArch::Aarch64));
        assert_eq!(TargetArch::from_str("unknown"), None);
    }
}