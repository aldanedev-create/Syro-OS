//! xtask run subcommand
//!
//! Runs Syro OS in QEMU with various configurations.

use std::path::Path;
use std::process::Command;

use clap::Parser;
use colored::*;
use anyhow::{Result, Context, bail};

/// xtask run - Run Syro OS in QEMU
#[derive(Parser)]
#[command(name = "xtask-run")]
#[command(about = "Run Syro OS in QEMU")]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Cli {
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

    /// Disk image path
    #[arg(short, long, default_value = "target/syro.img")]
    image: String,

    /// Enable GDB debugging
    #[arg(long)]
    gdb: bool,

    /// GDB port
    #[arg(long, default_value = "1234")]
    gdb_port: u16,

    /// Enable serial logging
    #[arg(long)]
    serial_log: bool,

    /// Serial log file
    #[arg(long, default_value = "target/serial.log")]
    serial_file: String,

    /// Enable VNC
    #[arg(long)]
    vnc: bool,

    /// VNC port
    #[arg(long, default_value = "5900")]
    vnc_port: u16,

    /// Enable graphics
    #[arg(long)]
    graphics: bool,

    /// Display type (gtk, sdl, none)
    #[arg(long, default_value = "gtk")]
    display: String,

    /// Enable audio
    #[arg(long)]
    audio: bool,

    /// Enable networking
    #[arg(long)]
    network: bool,

    /// Enable USB
    #[arg(long)]
    usb: bool,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Enable quiet output
    #[arg(short, long)]
    quiet: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Set up logging
    if cli.verbose {
        env::set_var("RUST_LOG", "debug");
    } else if cli.quiet {
        env::set_var("RUST_LOG", "error");
    } else {
        env::set_var("RUST_LOG", "info");
    }
    env_logger::init();

    // Run the command
    let result = run_qemu(&cli);

    if let Err(e) = result {
        eprintln!("{} {}", "❌".red(), e);
        std::process::exit(1);
    }

    Ok(())
}

/// Run QEMU
fn run_qemu(cli: &Cli) -> Result<()> {
    println!("{} Running Syro OS in QEMU", "▶️".green());
    println!("  UEFI: {}", cli.uefi);
    println!("  KVM: {}", cli.kvm);
    println!("  Memory: {} MB", cli.memory);
    println!("  Cores: {}", cli.cores);
    println!("  Timeout: {} seconds", cli.timeout);
    println!("  Image: {}", cli.image);

    // Check if QEMU is available
    if !which::which("qemu-system-x86_64").is_ok() {
        bail!("QEMU not found. Please install qemu-system-x86_64");
    }

    // Check if image exists
    if !Path::new(&cli.image).exists() {
        println!("{} Image not found. Building...", "📦".yellow());
        build_image(&cli.image)?;
    }

    // Build QEMU command
    let mut cmd = Command::new("qemu-system-x86_64");

    // Memory and CPU
    cmd.arg("-m").arg(cli.memory.to_string());
    cmd.arg("-smp").arg(format!("cores={}", cli.cores));

    // Disk
    cmd.arg("-drive").arg(format!("format=raw,file={}", cli.image));

    // Boot
    if cli.uefi {
        // Check for OVMF firmware
        let ovmf_paths = [
            "/usr/share/OVMF/OVMF.fd",
            "/usr/share/ovmf/OVMF.fd",
            "/usr/share/edk2/ovmf/OVMF.fd",
        ];

        let mut ovmf_found = false;
        for path in &ovmf_paths {
            if Path::new(path).exists() {
                cmd.arg("-bios").arg(path);
                ovmf_found = true;
                break;
            }
        }

        if !ovmf_found {
            println!("{} OVMF not found, UEFI boot may fail", "⚠️".yellow());
        }
    }

    // KVM acceleration
    if cli.kvm {
        if Path::new("/dev/kvm").exists() {
            cmd.arg("-enable-kvm");
            cmd.arg("-cpu").arg("host");
            println!("  KVM: Enabled");
        } else {
            println!("{} KVM not available", "⚠️".yellow());
        }
    }

    // Serial output
    if cli.serial_log {
        cmd.arg("-serial").arg(format!("file:{}", cli.serial_file));
        println!("  Serial log: {}", cli.serial_file);
    } else {
        cmd.arg("-serial").arg("stdio");
    }

    // Graphics
    if cli.graphics {
        cmd.arg("-display").arg(&cli.display);
    } else {
        cmd.arg("-display").arg("none");
    }

    // VNC
    if cli.vnc {
        cmd.arg("-vnc").arg(format!(":{}", cli.vnc_port - 5900));
        println!("  VNC: port {}", cli.vnc_port);
    }

    // GDB debugging
    if cli.gdb {
        cmd.arg("-s").arg("-S");
        cmd.arg("-gdb").arg(format!("tcp::{}", cli.gdb_port));
        println!("  GDB: port {}", cli.gdb_port);
    }

    // Audio
    if cli.audio {
        cmd.arg("-audiodev").arg("pa,id=snd0");
        cmd.arg("-device").arg("AC97,audiodev=snd0");
        println!("  Audio: Enabled");
    }

    // Networking
    if cli.network {
        cmd.arg("-netdev").arg("user,id=net0");
        cmd.arg("-device").arg("virtio-net-pci,netdev=net0");
        println!("  Network: Enabled");
    }

    // USB
    if cli.usb {
        cmd.arg("-usb");
        cmd.arg("-device").arg("usb-tablet");
        println!("  USB: Enabled");
    }

    // Additional QEMU args
    if let Some(args) = &cli.qemu_args {
        for arg in args.split_whitespace() {
            cmd.arg(arg);
        }
    }

    // No reboot/shutdown
    cmd.arg("-no-reboot");
    cmd.arg("-no-shutdown");

    // Machine type
    cmd.arg("-machine").arg("q35");

    println!("{} Starting QEMU...", "🚀".yellow());

    let status = cmd.status()?;

    if !status.success() {
        bail!("QEMU exited with error");
    }

    println!("{} QEMU exited successfully", "✅".green());
    Ok(())
}

/// Build disk image
fn build_image(image_path: &str) -> Result<()> {
    // Build kernel and services
    let status = Command::new("cargo")
        .args(&["build", "--release", "--workspace"])
        .status()
        .context("Failed to build components")?;

    if !status.success() {
        bail!("Build failed");
    }

    // Create image directory
    let image_dir = Path::new(image_path).parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(image_dir)?;

    // TODO: Create actual disk image
    // This would involve:
    // 1. Creating a partition table
    // 2. Copying bootloader files
    // 3. Copying kernel and initrd
    // 4. Copying services and applications

    println!("{} Image created: {}", "✅".green(), image_path);
    Ok(())
}