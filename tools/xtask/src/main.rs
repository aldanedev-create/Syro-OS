//! Syro OS Build System (xtask)
//!
//! This is the main build system for Syro OS. It handles:
//! - Building the kernel, services, and user-space components
//! - Creating bootable disk images
//! - Running tests
//! - Generating documentation
//! - Creating release artifacts
//! - Managing QEMU virtual machines
//! - Cross-compilation

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use colored::Colorize;
use syro_assets::AssetManifest;

/// Syro OS Build System
#[derive(Parser)]
#[command(name = "xtask")]
#[command(about = "Syro OS build system and task runner")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(author = "Syro OS Contributors")]
struct Cli {
    /// Verbose output
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Quiet output
    #[arg(short, long, global = true)]
    quiet: bool,

    /// Subcommand to run
    #[command(subcommand)]
    command: Commands,
}

/// Available subcommands
#[derive(Subcommand)]
enum Commands {
    /// Build components
    Build {
        /// Build type (dev, release, kernel-dev, kernel-release)
        #[arg(short, long, default_value = "dev")]
        profile: String,

        /// Target architecture
        #[arg(short, long, default_value = "x86_64")]
        arch: String,

        /// Specific component to build (kernel, services, all)
        #[arg(short, long, default_value = "all")]
        component: String,

        /// Clean before building
        #[arg(short, long)]
        clean: bool,
    },

    /// Run in QEMU
    Run {
        /// Use UEFI boot
        #[arg(long)]
        uefi: bool,

        /// Use KVM acceleration
        #[arg(long)]
        kvm: bool,

        /// Memory size in MB
        #[arg(short, long, default_value = "512")]
        memory: u32,

        /// CPU cores
        #[arg(short, long, default_value = "1")]
        cores: u32,

        /// Boot timeout in seconds
        #[arg(short, long, default_value = "30")]
        timeout: u32,

        /// Additional QEMU arguments
        #[arg(short, long)]
        qemu_args: Option<String>,
    },

    /// Run tests
    Test {
        /// Test type (unit, integration, qemu, all)
        #[arg(short, long, default_value = "all")]
        test_type: String,

        /// Specific test to run
        #[arg(short, long)]
        test: Option<String>,

        /// Run in QEMU
        #[arg(long)]
        qemu: bool,
    },

    /// Build disk image
    Image {
        /// Output path
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Bootloader type (uefi)
        #[arg(short, long, default_value = "uefi")]
        bootloader: String,

        /// Include debug symbols
        #[arg(short, long)]
        debug: bool,

        /// Release build
        #[arg(short, long)]
        release: bool,
    },

    /// Generate documentation
    Docs {
        /// Open in browser after building
        #[arg(short, long)]
        open: bool,

        /// Build for specific target
        #[arg(short, long)]
        target: Option<String>,
    },

    /// Clean build artifacts
    Clean {
        /// Clean everything including target and Cargo.lock
        #[arg(long)]
        all: bool,
    },

    /// Create a release
    Release {
        /// Release version
        #[arg(short, long)]
        version: Option<String>,

        /// Release channel (nightly, preview, stable)
        #[arg(short, long, default_value = "preview")]
        channel: String,

        /// Sign the release
        #[arg(long)]
        sign: bool,

        /// Output directory
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Manage dependencies
    Deps {
        /// Update all dependencies
        #[arg(long)]
        update: bool,

        /// Check for vulnerabilities
        #[arg(long)]
        audit: bool,

        /// Generate SBOM
        #[arg(long)]
        sbom: bool,
    },

    /// Format code
    Fmt {
        /// Check only (don't format)
        #[arg(long)]
        check: bool,
    },

    /// Run clippy
    Clippy {
        /// Fix issues automatically
        #[arg(long)]
        fix: bool,
    },

    /// Show project information
    Info,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Set up logging
    unsafe {
        if cli.verbose {
            env::set_var("RUST_LOG", "debug");
        } else if cli.quiet {
            env::set_var("RUST_LOG", "error");
        } else {
            env::set_var("RUST_LOG", "info");
        }
    }
    env_logger::init();

    // Get the project root
    let project_root = find_project_root()?;
    env::set_current_dir(&project_root)?;

    // Run the command
    match cli.command {
        Commands::Build {
            profile,
            arch,
            component,
            clean,
        } => cmd_build(&profile, &arch, &component, clean),
        Commands::Run {
            uefi,
            kvm,
            memory,
            cores,
            timeout,
            qemu_args,
        } => cmd_run(uefi, kvm, memory, cores, timeout, qemu_args.as_deref()),
        Commands::Test {
            test_type,
            test,
            qemu,
        } => cmd_test(&test_type, test.as_deref(), qemu),
        Commands::Image {
            output,
            bootloader,
            debug,
            release,
        } => cmd_image(output.as_deref(), &bootloader, debug, release),
        Commands::Docs { open, target } => cmd_docs(open, target.as_deref()),
        Commands::Clean { all } => cmd_clean(all),
        Commands::Release {
            version,
            channel,
            sign,
            output,
        } => cmd_release(version.as_deref(), &channel, sign, output.as_deref()),
        Commands::Deps {
            update,
            audit,
            sbom,
        } => cmd_deps(update, audit, sbom),
        Commands::Fmt { check } => cmd_fmt(check),
        Commands::Clippy { fix } => cmd_clippy(fix),
        Commands::Info => cmd_info(),
    }
}

// ============================================================================
// Command Implementations
// ============================================================================

/// Build command
fn cmd_build(profile: &str, arch: &str, component: &str, clean: bool) -> Result<()> {
    println!("{} Building Syro OS", "🔨".blue());
    println!("  Profile: {}", profile);
    println!("  Architecture: {}", arch);
    println!("  Component: {}", component);

    if clean {
        println!("  Cleaning before build...");
        cmd_clean(false)?;
    }

    if arch != "x86_64" {
        bail!("Only x86_64 UEFI boot is implemented; architecture '{}' has no target yet", arch);
    }

    if component == "services" {
        bail!("Userspace services are not yet linked into the boot image; build the UEFI milestone first");
    }
    if !matches!(component, "kernel" | "all") {
        bail!("Unknown component: {}", component);
    }

    let mut uefi_args = vec![
        "+nightly-2026-07-21",
        "-Z",
        "build-std=core,compiler_builtins",
        "-Z",
        "unstable-options",
        "build",
        "--package",
        "syro-uefi-loader",
        "--target",
        "x86_64-unknown-uefi",
    ];
    if matches!(profile, "release" | "kernel-release") {
        uefi_args.push("--release");
    } else if !matches!(profile, "dev" | "kernel-dev") {
        bail!("Unknown build profile: {}", profile);
    }
    println!("Building UEFI loader and linked kernel...");
    run_cargo(&uefi_args)?;
    return Ok(());

    /*
    // Kept below the milestone return as a compatibility reference for the
    // old multi-component build graph. It is intentionally unreachable until
    // those components have a real Syro target.
    let cargo_profile = "";
    let target = "x86_64-unknown-uefi";

    // Build components
    match component {
        "kernel" => {
            println!("{} Building kernel...", "⚙".yellow());
            run_cargo(&["build", cargo_profile, "--target", target])?;
        }
        "services" => {
            println!("{} Building services...", "⚙".yellow());
            run_cargo(&[
                "build",
                cargo_profile,
                "--workspace",
                "--exclude",
                "kernel",
                "--target",
                target,
            ])?;
        }
        "all" => {
            println!("{} Building all components...", "⚙".yellow());
            run_cargo(&["build", cargo_profile, "--workspace", "--target", target])?;
        }
        _ => {
            bail!("Unknown component: {}", component);
        }
    }

    println!("{} Build completed successfully!", "✅".green());
    */
    Ok(())
}

/// Run command
fn cmd_run(
    uefi: bool,
    kvm: bool,
    memory: u32,
    cores: u32,
    timeout: u32,
    qemu_args: Option<&str>,
) -> Result<()> {
    println!("{} Running Syro OS in QEMU", "▶️".green());
    println!("  UEFI: {}", uefi);
    println!("  KVM: {}", kvm);
    println!("  Memory: {} MB", memory);
    println!("  Cores: {}", cores);
    println!("  Timeout: {} seconds", timeout);

    // Check if QEMU is available
    if !which::which("qemu-system-x86_64").is_ok() {
        bail!("QEMU not found. Please install qemu-system-x86_64");
    }

    // Build the image if it doesn't exist
    let image_path = "target/syro.img";
    if !Path::new(image_path).exists() {
        println!("{} Building disk image...", "📦".yellow());
        cmd_image(Some(Path::new(image_path)), "uefi", false, false)?;
    }

    // Build QEMU command
    let mut cmd = Command::new("qemu-system-x86_64");

    cmd.arg("-m").arg(memory.to_string());
    cmd.arg("-smp").arg(format!("cores={}", cores));
    cmd.arg("-drive")
        .arg(format!("format=raw,file={}", image_path));

    if uefi {
        cmd.arg("-bios").arg("OVMF.fd");
    }

    if kvm {
        cmd.arg("-enable-kvm");
        cmd.arg("-cpu").arg("host");
    }

    cmd.arg("-serial").arg("stdio");
    cmd.arg("-no-reboot");
    cmd.arg("-no-shutdown");

    if let Some(args) = qemu_args {
        for arg in args.split_whitespace() {
            cmd.arg(arg);
        }
    }

    println!("{} Starting QEMU...", "🚀".yellow());
    let status = cmd.status()?;

    if !status.success() {
        bail!("QEMU exited with error");
    }

    println!("{} QEMU exited successfully", "✅".green());
    Ok(())
}

/// Test command
fn cmd_test(test_type: &str, specific_test: Option<&str>, qemu: bool) -> Result<()> {
    println!("{} Running tests", "🧪".blue());
    println!("  Test type: {}", test_type);

    if let Some(test) = specific_test {
        println!("  Specific test: {}", test);
    }

    if qemu {
        println!("  Running in QEMU");
    }

    match test_type {
        "unit" => {
            run_cargo(&["test", "--workspace", "--exclude", "tests/*"])?;
        }
        "integration" => {
            run_cargo(&["test", "--workspace", "--test", "integration"])?;
        }
        "qemu" => {
            // Run QEMU tests
            println!("{} Running QEMU tests...", "⚙".yellow());
            bail!("QEMU test runner is not implemented; no QEMU result is available");
        }
        "all" => {
            run_cargo(&["test", "--workspace"])?;
        }
        _ => {
            bail!("Unknown test type: {}", test_type);
        }
    }

    println!("{} All tests passed!", "✅".green());
    Ok(())
}

/// Image command
fn cmd_image(output: Option<&Path>, bootloader: &str, debug: bool, release: bool) -> Result<()> {
    println!("{} Building disk image", "📦".blue());
    println!("  Bootloader: {}", bootloader);
    println!("  Debug: {}", debug);
    println!("  Release: {}", release);

    if bootloader != "uefi" {
        bail!("Only the UEFI boot path is implemented; '{}' has no image builder", bootloader);
    }

    let output_path = output.unwrap_or(Path::new("target/syro.img"));
    let manifest = AssetManifest::load("assets", "assets/assets.toml")
        .context("Asset manifest validation failed")?;
    for entry in manifest.entries() {
        if entry.license.starts_with("unknown") {
            println!("Warning: asset {} has unverified licensing", entry.id);
        }
    }

    let profile = if release { "release" } else { "dev" };
    cmd_build(profile, "x86_64", "all", false)?;

    let artifact_dir = if release { "release" } else { "debug" };
    let mut possible_loaders = vec![
        PathBuf::from("target")
            .join("x86_64-unknown-uefi")
            .join(artifact_dir)
            .join("BOOTX64.efi"),
        PathBuf::from("/workspaces/.cargo-target")
            .join("x86_64-unknown-uefi")
            .join(artifact_dir)
            .join("BOOTX64.efi"),
    ];
    if profile == "release" {
        possible_loaders.push(PathBuf::from("/workspaces/.cargo-target")
            .join("x86_64-unknown-uefi")
            .join("release")
            .join("BOOTX64.efi"));
    }
    let loader = possible_loaders.iter().find(|path| path.is_file()).cloned();
    let Some(loader) = loader else {
        bail!("UEFI build completed without producing a BOOTX64.efi artifact in the expected locations");
    };

    let staging = Path::new("target").join("syro-esp");
    if staging.exists() {
        fs::remove_dir_all(&staging).context("Failed to clear generated EFI staging directory")?;
    }
    fs::create_dir_all(staging.join("EFI").join("BOOT"))?;
    fs::create_dir_all(staging.join("system").join("share").join("assets"))?;
    fs::create_dir_all(staging.join("system").join("share").join("assets").join("icons"))?;
    fs::create_dir_all(staging.join("system").join("share").join("assets").join("wallpapers"))?;
    fs::create_dir_all(staging.join("system").join("share").join("assets").join("themes"))?;
    fs::create_dir_all(staging.join("system").join("share").join("locale"))?;
    fs::copy(&loader, staging.join("EFI").join("BOOT").join("BOOTX64.EFI"))?;

    for icon in Path::new("assets").join("icons").read_dir().context("Failed to read icons directory")? {
        let icon = icon?;
        let path = icon.path();
        if path.is_file() {
            let destination = staging.join("system").join("share").join("assets").join("icons").join(path.file_name().unwrap());
            fs::copy(&path, destination)?;
        }
    }
    for wallpaper in Path::new("assets").join("wallpapers").read_dir().context("Failed to read wallpapers directory")? {
        let wallpaper = wallpaper?;
        let path = wallpaper.path();
        if path.is_file() {
            let destination = staging.join("system").join("share").join("assets").join("wallpapers").join(path.file_name().unwrap());
            fs::copy(&path, destination)?;
        }
    }
    for theme in Path::new("assets").join("themes").read_dir().context("Failed to read themes directory")? {
        let theme = theme?;
        let path = theme.path();
        if path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("toml") {
            let destination = staging.join("system").join("share").join("assets").join("themes").join(path.file_name().unwrap());
            fs::copy(&path, destination)?;
        }
    }

    copy_tree(Path::new("assets").join("translations"), &staging.join("system").join("share").join("locale"))?;

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    if output_path.exists() {
        fs::remove_file(output_path)?;
    }
    let image = fs::File::create(output_path)?;
    image.set_len(128 * 1024 * 1024)?;

    let mkfs = Command::new("mkfs.fat")
        .args(["-F", "32", output_path.to_str().context("Image path is not UTF-8")?])
        .status()
        .context("FAT image creation requires mkfs.fat (install dosfstools in WSL)")?;
    if !mkfs.success() {
        bail!("mkfs.fat could not format {}", output_path.display());
    }

    let image_path = output_path.to_str().context("Image path is not UTF-8")?;
    for source in [staging.join("EFI"), staging.join("system")] {
        let mcopy = Command::new("mcopy")
            .args([
                "-s",
                "-i",
                image_path,
                source.to_str().context("Staging path is not UTF-8")?,
                &format!("::/{}", source.file_name().and_then(|name| name.to_str()).unwrap_or("root")),
            ])
            .status()
            .context("Copying EFI files requires mcopy (install mtools in WSL)")?;
        if !mcopy.success() {
            bail!("mcopy could not populate {}", output_path.display());
        }
    }

    println!("UEFI image created at {}", output_path.display());
    Ok(())
}

/// Documentation command
fn cmd_docs(open: bool, target: Option<&str>) -> Result<()> {
    println!("{} Building documentation", "📚".blue());

    let mut args = vec!["doc", "--workspace", "--no-deps"];

    if let Some(target) = target {
        args.push("--target");
        args.push(target);
    }

    if open {
        args.push("--open");
    }

    run_cargo(&args)?;

    println!("{} Documentation built successfully!", "✅".green());
    Ok(())
}

/// Clean command
fn cmd_clean(all: bool) -> Result<()> {
    println!("{} Cleaning build artifacts", "🧹".yellow());

    // Clean target directory
    if Path::new("target").exists() {
        fs::remove_dir_all("target")?;
        println!("  Removed target/");
    }

    if all {
        // Remove Cargo.lock
        if Path::new("Cargo.lock").exists() {
            fs::remove_file("Cargo.lock")?;
            println!("  Removed Cargo.lock");
        }

        // Remove generated files
        let paths = ["*.img", "*.iso", "*.bin", "*.efi"];

        for pattern in &paths {
            for entry in glob::glob(pattern)? {
                if let Ok(path) = entry {
                    if path.exists() {
                        fs::remove_file(&path)?;
                        println!("  Removed {}", path.display());
                    }
                }
            }
        }
    }

    println!("{} Clean completed!", "✅".green());
    Ok(())
}

/// Release command
fn cmd_release(
    version: Option<&str>,
    channel: &str,
    sign: bool,
    output: Option<&Path>,
) -> Result<()> {
    println!("{} Creating release", "📦".blue());
    println!("  Channel: {}", channel);
    println!("  Sign: {}", sign);

    let version_str = version.unwrap_or("0.1.0");

    // Build release artifacts
    cmd_build("release", "x86_64", "all", true)?;
    cmd_image(output, "uefi", false, true)?;

    // TODO: Create release artifacts
    // This would involve:
    // 1. Copying built artifacts
    // 2. Creating checksums
    // 3. Signing artifacts
    // 4. Creating a release tarball

    println!("{} Release created successfully!", "✅".green());
    Ok(())
}

/// Dependencies command
fn cmd_deps(update: bool, audit: bool, sbom: bool) -> Result<()> {
    println!("{} Managing dependencies", "📦".blue());

    if update {
        println!("  Updating dependencies...");
        run_cargo(&["update"])?;
    }

    if audit {
        println!("  Auditing dependencies...");
        if !which::which("cargo-audit").is_ok() {
            println!("  Installing cargo-audit...");
            run_cargo(&["install", "cargo-audit"])?;
        }
        run_cargo(&["audit"])?;
    }

    if sbom {
        println!("  Generating SBOM...");
        if !which::which("cargo-sbom").is_ok() {
            println!("  Installing cargo-sbom...");
            run_cargo(&["install", "cargo-sbom"])?;
        }
        run_cargo(&["sbom", "--output", "sbom.spdx.json"])?;
    }

    println!("{} Dependency management completed!", "✅".green());
    Ok(())
}

/// Format command
fn cmd_fmt(check: bool) -> Result<()> {
    println!("{} Formatting code", "🎨".blue());

    let mut args = vec!["fmt", "--all"];

    if check {
        args.push("--check");
    }

    run_cargo(&args)?;

    if check {
        println!("{} Code formatting check passed!", "✅".green());
    } else {
        println!("{} Code formatted successfully!", "✅".green());
    }
    Ok(())
}

/// Clippy command
fn cmd_clippy(fix: bool) -> Result<()> {
    println!("{} Running Clippy", "🔍".blue());

    let mut args = vec![
        "clippy",
        "--workspace",
        "--all-targets",
        "--all-features",
        "--",
        "-D",
        "warnings",
    ];

    if fix {
        args.insert(1, "--fix");
        args.insert(2, "--allow-dirty");
        args.insert(3, "--allow-staged");
    }

    run_cargo(&args)?;

    println!("{} Clippy check passed!", "✅".green());
    Ok(())
}

/// Info command
fn cmd_info() -> Result<()> {
    println!("{} Syro OS Information", "ℹ️".blue());
    println!();

    // Project info
    println!("Project: {}", "Syro OS".bold());
    println!("Version: {}", env!("CARGO_PKG_VERSION"));
    println!();

    // System info
    let sys = sysinfo::System::new_all();
    println!("System:");
    println!(
        "  OS: {} {}",
        sysinfo::System::name().unwrap_or_else(|| "Unknown".to_string()),
        sysinfo::System::kernel_version().unwrap_or_else(|| "".to_string())
    );
    println!("  Hostname: {}", sysinfo::System::host_name().unwrap_or_else(|| "Unknown".to_string()));
    println!("  CPU: {}", sys.cpus().len());
    println!("  Memory: {} MB", sys.total_memory() / 1024 / 1024);
    println!();

    // Rust info
    println!("Rust:");
    let rustc_version = Command::new("rustc").arg("--version").output();
    if let Ok(output) = rustc_version {
        let version = String::from_utf8_lossy(&output.stdout);
        println!("  {}", version.trim());
    }
    println!();

    // Target info
    println!("Targets:");
    println!("  x86_64-unknown-uefi (UEFI loader with linked kernel)");
    println!("  x86_64-unknown-uefi (bootloader)");
    println!();

    // Commands
    println!("Available commands:");
    println!("  xtask build     - Build components");
    println!("  xtask run       - Run in QEMU");
    println!("  xtask test      - Run tests");
    println!("  xtask image     - Build disk image");
    println!("  xtask docs      - Generate documentation");
    println!("  xtask release   - Create release");
    println!("  xtask fmt       - Format code");
    println!("  xtask clippy    - Run Clippy");
    println!();

    Ok(())
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Find the project root directory
fn find_project_root() -> Result<PathBuf> {
    let current = std::env::current_dir().context("Failed to get current directory")?;

    let mut path = current.as_path();

    loop {
        if path.join("Cargo.toml").exists() {
            // Check if it's the workspace root by looking for a workspace declaration
            let content = fs::read_to_string(path.join("Cargo.toml"))?;
            if content.contains("[workspace]") {
                return Ok(path.to_path_buf());
            }
        }
        if let Some(parent) = path.parent() {
            path = parent;
        } else {
            bail!("Could not find project root (workspace Cargo.toml)");
        }
    }
}

/// Run a cargo command
fn run_cargo(args: &[&str]) -> Result<()> {
    let mut cmd = Command::new("cargo");
    cmd.args(args);
    let status = cmd.status().context("Failed to run cargo command")?;

    if !status.success() {
        bail!("Cargo command failed");
    }

    Ok(())
}

/// Run a command and capture output
fn run_cmd(cmd: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(cmd)
        .args(args)
        .output()
        .context(format!("Failed to run command: {}", cmd))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("Command failed: {}", stderr);
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Check if a file exists
fn file_exists(path: &str) -> bool {
    Path::new(path).exists()
}

/// Get the current timestamp
fn timestamp() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string()
}

/// Create a directory if it doesn't exist
fn create_dir(path: &str) -> Result<()> {
    if !Path::new(path).exists() {
        fs::create_dir_all(path).context(format!("Failed to create directory: {}", path))?;
    }
    Ok(())
}

/// Copy a file
fn copy_file(src: &str, dst: &str) -> Result<()> {
    fs::copy(src, dst).context(format!("Failed to copy {} to {}", src, dst))?;
    Ok(())
}

/// Copy a generated runtime-data tree into an image staging directory.
fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
    if source.is_file() {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(source, destination).with_context(|| {
            format!("Failed to copy {} to {}", source.display(), destination.display())
        })?;
        return Ok(());
    }

    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)
        .with_context(|| format!("Failed to read asset tree {}", source.display()))?
    {
        let entry = entry?;
        let child_destination = destination.join(entry.file_name());
        copy_tree(&entry.path(), &child_destination)?;
    }
    Ok(())
}

/// Remove a file if it exists
fn remove_file(path: &str) -> Result<()> {
    if Path::new(path).exists() {
        fs::remove_file(path).context(format!("Failed to remove file: {}", path))?;
    }
    Ok(())
}

/// Remove a directory if it exists
fn remove_dir(path: &str) -> Result<()> {
    if Path::new(path).exists() {
        fs::remove_dir_all(path).context(format!("Failed to remove directory: {}", path))?;
    }
    Ok(())
}

/// Get the size of a file
fn file_size(path: &str) -> Result<u64> {
    let metadata = fs::metadata(path).context(format!("Failed to get file metadata: {}", path))?;
    Ok(metadata.len())
}

/// Calculate SHA-256 hash of a file
fn sha256_file(path: &str) -> Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;

    let mut file = fs::File::open(path).context(format!("Failed to open file: {}", path))?;

    let mut hasher = Sha256::new();
    let mut buffer = [0; 8192];

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_project_root() {
        let root = find_project_root();
        assert!(root.is_ok());
    }

    #[test]
    fn test_file_helpers() {
        // Test file_exists
        assert!(file_exists("Cargo.toml"));
        assert!(!file_exists("nonexistent_file"));
    }
}
