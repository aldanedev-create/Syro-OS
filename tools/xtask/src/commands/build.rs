//! Build command implementation

use super::{
    CommandContext, CmdResult, BuildProfile, TargetArch,
    Output, ColorExt, command_available,
};
use anyhow::bail;

/// Execute the build command
pub fn cmd_build(
    ctx: &CommandContext,
    profile_str: &str,
    arch_str: &str,
    component: &str,
    clean: bool,
) -> CmdResult<()> {
    Output::section("Building Syro OS");

    let profile = BuildProfile::from_str(profile_str)
        .ok_or_else(|| anyhow::anyhow!("Unknown profile: {}", profile_str))?;

    let arch = TargetArch::from_str(arch_str)
        .ok_or_else(|| anyhow::anyhow!("Unknown architecture: {}", arch_str))?;

    Output::info(&format!("Profile: {}", profile_str));
    Output::info(&format!("Architecture: {}", arch_str));
    Output::info(&format!("Component: {}", component));

    if clean {
        Output::step("Cleaning before build...");
        super::cmd_build_clean(ctx, false)?;
    }

    // Determine the target triple
    let target_triple = match component {
        "kernel" | "all" => arch.kernel_target_triple(),
        _ => arch.target_triple(),
    };

    // Build the component
    match component {
        "kernel" => {
            Output::step("Building kernel...");
            ctx.run_cargo(&[
                "build",
                profile.cargo_arg(),
                "--target", target_triple,
                "--package", "kernel",
            ])?;
        }
        "services" => {
            Output::step("Building services...");
            ctx.run_cargo(&[
                "build",
                profile.cargo_arg(),
                "--target", target_triple,
                "--workspace",
                "--exclude", "kernel",
                "--exclude", "bootloader",
            ])?;
        }
        "all" => {
            Output::step("Building all components...");
            ctx.run_cargo(&[
                "build",
                profile.cargo_arg(),
                "--workspace",
                "--target", target_triple,
            ])?;
        }
        _ => {
            bail!("Unknown component: {}", component);
        }
    }

    Output::success("Build completed successfully!");
    Ok(())
}

/// Build helper: build kernel
pub fn build_kernel(ctx: &CommandContext, profile: BuildProfile, arch: TargetArch) -> CmdResult<()> {
    let target = arch.kernel_target_triple();
    ctx.run_cargo(&[
        "build",
        profile.cargo_arg(),
        "--target", target,
        "--package", "kernel",
    ])?;
    Ok(())
}

/// Build helper: build services
pub fn build_services(ctx: &CommandContext, profile: BuildProfile, arch: TargetArch) -> CmdResult<()> {
    let target = arch.target_triple();
    ctx.run_cargo(&[
        "build",
        profile.cargo_arg(),
        "--target", target,
        "--workspace",
        "--exclude", "kernel",
        "--exclude", "bootloader",
    ])?;
    Ok(())
}

/// Build helper: build bootloader
pub fn build_bootloader(ctx: &CommandContext, arch: TargetArch) -> CmdResult<()> {
    let target = "x86_64-unknown-uefi";
    ctx.run_cargo(&[
        "build",
        "--target", target,
        "--package", "bootloader",
    ])?;
    Ok(())
}

/// Build helper: build all components
pub fn build_all(ctx: &CommandContext, profile: BuildProfile, arch: TargetArch) -> CmdResult<()> {
    let target = arch.target_triple();
    ctx.run_cargo(&[
        "build",
        profile.cargo_arg(),
        "--workspace",
        "--target", target,
    ])?;
    Ok(())
}

/// Build helper: clean build artifacts
pub fn build_clean(ctx: &CommandContext, all: bool) -> CmdResult<()> {
    Output::step("Cleaning build artifacts...");

    // Clean target directory
    if ctx.file_exists("target") {
        std::fs::remove_dir_all("target")?;
        Output::progress("Removed target/");
    }

    if all {
        // Remove Cargo.lock
        if ctx.file_exists("Cargo.lock") {
            std::fs::remove_file("Cargo.lock")?;
            Output::progress("Removed Cargo.lock");
        }

        // Remove generated files
        let patterns = ["*.img", "*.iso", "*.bin", "*.efi"];
        for pattern in &patterns {
            for entry in glob::glob(pattern)? {
                if let Ok(path) = entry {
                    if path.exists() {
                        std::fs::remove_file(&path)?;
                        Output::progress(&format!("Removed {}", path.display()));
                    }
                }
            }
        }
    }

    Output::success("Clean completed!");
    Ok(())
}