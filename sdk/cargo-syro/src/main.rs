//! Cargo Syro - Cargo subcommand for Syro OS development
//!
//! This tool provides Syro OS-specific development commands:
//! - `cargo syro new` - Create a new Syro OS project
//! - `cargo syro build` - Build a Syro OS project
//! - `cargo syro run` - Run a Syro OS project
//! - `cargo syro package` - Create a .syropkg package
//! - `cargo syro verify` - Verify a .syropkg package
//! - `cargo syro publish` - Publish to a repository

use std::path::PathBuf;
use std::process::Command;
use clap::{Parser, Subcommand};
use colored::*;

mod package;
mod project;

use package::PackageCommand;
use project::ProjectCommand;

/// Cargo Syro - Syro OS development tool
#[derive(Parser)]
#[command(name = "cargo-syro")]
#[command(about = "Cargo subcommand for Syro OS development")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(author = "Syro OS Contributors")]
struct Cli {
    /// Subcommand to run
    #[command(subcommand)]
    command: Commands,

    /// Verbose output
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Quiet output
    #[arg(short, long, global = true)]
    quiet: bool,
}

/// Available subcommands
#[derive(Subcommand)]
enum Commands {
    /// Create a new Syro OS project
    New {
        /// Project name
        name: String,

        /// Project template (default: minimal)
        #[arg(short, long, default_value = "minimal")]
        template: String,

        /// Path to create the project in
        #[arg(short, long)]
        path: Option<PathBuf>,
    },

    /// Build a Syro OS project
    Build {
        /// Target architecture
        #[arg(short, long, default_value = "x86_64-unknown-syro")]
        target: String,

        /// Release build
        #[arg(short, long)]
        release: bool,

        /// Package name (if workspace)
        #[arg(short, long)]
        package: Option<String>,
    },

    /// Run a Syro OS project
    Run {
        /// Target architecture
        #[arg(short, long, default_value = "x86_64-unknown-syro")]
        target: String,

        /// Release build
        #[arg(short, long)]
        release: bool,

        /// Package name (if workspace)
        #[arg(short, long)]
        package: Option<String>,

        /// Arguments to pass to the program
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },

    /// Create a .syropkg package
    Package {
        /// Package output file
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Sign the package with a key
        #[arg(short, long)]
        sign: Option<String>,

        /// Release build
        #[arg(short, long)]
        release: bool,
    },

    /// Verify a .syropkg package
    Verify {
        /// Package file to verify
        #[arg(short, long)]
        file: PathBuf,

        /// Verification key file
        #[arg(short, long)]
        key: Option<PathBuf>,
    },

    /// Publish a package to a repository
    Publish {
        /// Package file to publish
        #[arg(short, long)]
        file: PathBuf,

        /// Repository URL
        #[arg(short, long)]
        repository: String,

        /// API key
        #[arg(short, long)]
        api_key: Option<String>,
    },

    /// List available templates
    Templates,

    /// Show version information
    Version,
}

fn main() {
    let cli = Cli::parse();

    // Set up logging
    if cli.verbose {
        std::env::set_var("RUST_LOG", "debug");
    } else if cli.quiet {
        std::env::set_var("RUST_LOG", "error");
    } else {
        std::env::set_var("RUST_LOG", "info");
    }

    env_logger::init();

    // Run the command
    let result = match cli.command {
        Commands::New { name, template, path } => {
            ProjectCommand::new(name, template, path)
        }
        Commands::Build { target, release, package } => {
            // Build command
            println!("{} Building Syro OS project", "⛏".blue());
            println!("  Target: {}", target);
            println!("  Release: {}", release);
            if let Some(pkg) = package {
                println!("  Package: {}", pkg);
            }
            Ok(())
        }
        Commands::Run { target, release, package, args } => {
            // Run command
            println!("{} Running Syro OS project", "▶️".green());
            println!("  Target: {}", target);
            println!("  Release: {}", release);
            if let Some(pkg) = package {
                println!("  Package: {}", pkg);
            }
            if !args.is_empty() {
                println!("  Args: {}", args.join(" "));
            }
            Ok(())
        }
        Commands::Package { output, sign, release } => {
            PackageCommand::package(output, sign, release)
        }
        Commands::Verify { file, key } => {
            PackageCommand::verify(file, key)
        }
        Commands::Publish { file, repository, api_key } => {
            PackageCommand::publish(file, repository, api_key)
        }
        Commands::Templates => {
            ProjectCommand::list_templates()
        }
        Commands::Version => {
            println!("cargo-syro v{}", env!("CARGO_PKG_VERSION"));
            println!("Syro SDK v{}", syro_sdk::SDK_VERSION);
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("{} {}", "Error:".red(), e);
        std::process::exit(1);
    }
}

/// Find the project root directory
fn find_project_root() -> Result<PathBuf, String> {
    let current = std::env::current_dir()
        .map_err(|e| format!("Failed to get current directory: {}", e))?;

    let mut path = current.as_path();

    loop {
        if path.join("Cargo.toml").exists() {
            return Ok(path.to_path_buf());
        }
        if let Some(parent) = path.parent() {
            path = parent;
        } else {
            return Err("Could not find project root (Cargo.toml)".to_string());
        }
    }
}

/// Check if a target is supported
fn is_supported_target(target: &str) -> bool {
    match target {
        "x86_64-unknown-syro" => true,
        "x86_64-unknown-syro-kernel" => true,
        "x86_64-unknown-uefi" => true,
        "x86_64-unknown-none" => true,
        "aarch64-unknown-syro" => true,
        "riscv64gc-unknown-syro" => true,
        _ => false,
    }
}

/// Get the target triple for the current system
fn host_target() -> String {
    std::env::var("TARGET").unwrap_or_else(|_| {
        if cfg!(target_os = "linux") {
            "x86_64-unknown-linux-gnu".to_string()
        } else if cfg!(target_os = "macos") {
            "x86_64-apple-darwin".to_string()
        } else if cfg!(target_os = "windows") {
            "x86_64-pc-windows-msvc".to_string()
        } else {
            "x86_64-unknown-linux-gnu".to_string()
        }
    })
}

/// Run a cargo command
fn run_cargo_command(args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(args)
        .status()
        .map_err(|e| format!("Failed to run cargo: {}", e))?;

    if !status.success() {
        return Err("Cargo command failed".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_supported_target() {
        assert!(is_supported_target("x86_64-unknown-syro"));
        assert!(is_supported_target("x86_64-unknown-syro-kernel"));
        assert!(!is_supported_target("x86_64-unknown-linux-gnu"));
    }
}