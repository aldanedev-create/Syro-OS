//! Release command implementation

use super::{
    CommandContext, CmdResult, BuildProfile, TargetArch,
    Output, ColorExt, command_available,
};
use anyhow::bail;
use std::path::Path;
use std::fs;

/// Execute the release command
pub fn cmd_release(
    ctx: &CommandContext,
    version: Option<&str>,
    channel: &str,
    sign: bool,
    output: Option<&Path>,
) -> CmdResult<()> {
    Output::section("Creating Release");

    let version_str = version.unwrap_or("0.1.0");
    Output::info(&format!("Version: {}", version_str));
    Output::info(&format!("Channel: {}", channel));
    Output::info(&format!("Sign: {}", sign));

    // Validate channel
    match channel {
        "nightly" | "preview" | "stable" | "lts" => {}
        _ => bail!("Invalid channel: {}", channel),
    }

    // Build release artifacts
    let arch = TargetArch::X86_64;
    let profile = BuildProfile::Release;

    Output::step("Building release artifacts...");
    super::build_kernel(ctx, profile, arch)?;
    super::build_services(ctx, profile, arch)?;
    super::build_bootloader(ctx, arch)?;

    // Create disk image
    let image_path = output.unwrap_or(Path::new("target/syro-release.img"));
    Output::step(&format!("Creating disk image: {}", image_path.display()));
    super::cmd_build_image(ctx, Some(image_path), "limine", false, true)?;

    // Create checksums
    Output::step("Creating checksums...");
    let checksum_file = image_path.with_extension("sha256");
    let checksum = sha256_file(image_path.to_str().unwrap())?;
    fs::write(&checksum_file, format!("{}  {}\n", checksum, image_path.display()))?;
    Output::progress(&format!("Checksum saved to: {}", checksum_file.display()));

    // Sign the release if requested
    if sign {
        Output::step("Signing release...");
        let signature_file = image_path.with_extension("sig");
        sign_file(image_path.to_str().unwrap(), &signature_file)?;
        Output::progress(&format!("Signature saved to: {}", signature_file.display()));
    }

    // Create release manifest
    Output::step("Creating release manifest...");
    let manifest = create_release_manifest(version_str, channel, image_path)?;
    let manifest_path = image_path.parent().unwrap().join("release.toml");
    fs::write(&manifest_path, manifest)?;
    Output::progress(&format!("Manifest saved to: {}", manifest_path.display()));

    Output::success(&format!("Release {} created successfully!", version_str));
    Ok(())
}

/// Helper: create release manifest
fn create_release_manifest(version: &str, channel: &str, image_path: &Path) -> Result<String, anyhow::Error> {
    let metadata = fs::metadata(image_path)?;
    let size = metadata.len();
    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");

    let manifest = format!(
        r#"[release]
version = "{}"
channel = "{}"
date = "{}"
size = {}
image = "{}"
checksum = "{}"

[build]
profile = "release"
architecture = "x86_64"
bootloader = "limine"

[system]
kernel_version = "{}"
abi_version = "1.0.0"
"#,
        version,
        channel,
        timestamp,
        size,
        image_path.file_name().unwrap().to_string_lossy(),
        sha256_file(image_path.to_str().unwrap())?,
        env!("CARGO_PKG_VERSION")
    );

    Ok(manifest)
}

/// Helper: sign a file
fn sign_file(file_path: &str, signature_path: &Path) -> Result<(), anyhow::Error> {
    // Check if gpg is available
    if !command_available("gpg") {
        bail!("GPG not found. Please install GPG for signing.");
    }

    let status = std::process::Command::new("gpg")
        .args(&["--detach-sign", "--armor", file_path])
        .status()?;

    if !status.success() {
        bail!("Failed to sign file");
    }

    // Move signature to expected location
    let default_sig = format!("{}.asc", file_path);
    if Path::new(&default_sig).exists() {
        fs::rename(&default_sig, signature_path)?;
    }

    Ok(())
}

/// Helper: calculate SHA-256 hash
fn sha256_file(path: &str) -> Result<String, anyhow::Error> {
    use sha2::{Sha256, Digest};
    use std::io::Read;

    let mut file = fs::File::open(path)?;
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

/// Create a nightly release
pub fn cmd_release_nightly(ctx: &CommandContext) -> CmdResult<()> {
    let version = format!("nightly-{}", chrono::Local::now().format("%Y%m%d"));
    cmd_release(ctx, Some(&version), "nightly", false, None)
}

/// Create a preview release
pub fn cmd_release_preview(ctx: &CommandContext, version: &str) -> CmdResult<()> {
    cmd_release(ctx, Some(version), "preview", false, None)
}

/// Create a stable release
pub fn cmd_release_stable(ctx: &CommandContext, version: &str) -> CmdResult<()> {
    cmd_release(ctx, Some(version), "stable", true, None)
}

/// Create an LTS release
pub fn cmd_release_lts(ctx: &CommandContext, version: &str) -> CmdResult<()> {
    cmd_release(ctx, Some(version), "lts", true, None)
}

/// Generate release notes
pub fn generate_release_notes(ctx: &CommandContext, version: &str) -> CmdResult<String> {
    Output::step("Generating release notes...");

    // TODO: Generate release notes from git log
    let notes = format!(
        r#"# Syro OS Release {}

## Features
- Kernel: Improved memory management
- Services: Better IPC performance
- Desktop: New theme system
- Browser: Enhanced Servo integration

## Bug Fixes
- Fixed bootloader compatibility issues
- Fixed memory leak in process manager
- Fixed network stack timing issues

## Known Issues
- GPU acceleration not yet supported
- Wi-Fi drivers limited to selected hardware

## Upgrade Notes
- Backup your data before upgrading
- Update package repository before installing
"#,
        version
    );

    Ok(notes)
}