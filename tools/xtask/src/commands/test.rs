//! Test command implementation

use super::{
    CommandContext, CmdResult, BuildProfile, TargetArch,
    Output, ColorExt, command_available,
};
use anyhow::bail;
use std::process::Command;

/// Execute the test command
pub fn cmd_test(
    ctx: &CommandContext,
    test_type: &str,
    specific_test: Option<&str>,
    qemu: bool,
) -> CmdResult<()> {
    Output::section("Running Tests");

    Output::info(&format!("Test type: {}", test_type));

    if let Some(test) = specific_test {
        Output::info(&format!("Specific test: {}", test));
    }

    if qemu {
        Output::info("Running in QEMU");
    }

    match test_type {
        "unit" => {
            run_unit_tests(ctx, specific_test)?;
        }
        "integration" => {
            run_integration_tests(ctx, specific_test)?;
        }
        "qemu" => {
            run_qemu_tests(ctx, specific_test)?;
        }
        "all" => {
            run_unit_tests(ctx, specific_test)?;
            run_integration_tests(ctx, specific_test)?;
            run_qemu_tests(ctx, specific_test)?;
        }
        _ => {
            bail!("Unknown test type: {}", test_type);
        }
    }

    Output::success("All tests passed!");
    Ok(())
}

/// Run unit tests
fn run_unit_tests(ctx: &CommandContext, specific_test: Option<&str>) -> CmdResult<()> {
    Output::step("Running unit tests...");

    let mut args = vec!["test", "--workspace", "--exclude", "tests/*"];

    if let Some(test) = specific_test {
        args.push("--");
        args.push(test);
        args.push("--exact");
    }

    ctx.run_cargo(&args)?;
    Output::success("Unit tests passed!");
    Ok(())
}

/// Run integration tests
fn run_integration_tests(ctx: &CommandContext, specific_test: Option<&str>) -> CmdResult<()> {
    Output::step("Running integration tests...");

    let mut args = vec!["test", "--workspace", "--test", "integration"];

    if let Some(test) = specific_test {
        args.push("--");
        args.push(test);
        args.push("--exact");
    }

    ctx.run_cargo(&args)?;
    Output::success("Integration tests passed!");
    Ok(())
}

/// Run QEMU tests
fn run_qemu_tests(ctx: &CommandContext, specific_test: Option<&str>) -> CmdResult<()> {
    Output::step("Running QEMU tests...");

    // Check if QEMU is available
    if !command_available("qemu-system-x86_64") {
        Output::warning("QEMU not found, skipping QEMU tests");
        return Ok(());
    }

    // Build the kernel for testing
    let profile = BuildProfile::KernelDev;
    let arch = TargetArch::X86_64;

    Output::progress("Building kernel for testing...");
    super::build_kernel(ctx, profile, arch)?;

    // Run the QEMU test
    let mut args = vec![
        "test",
        "--package",
        "tests-qemu",
        "--target",
        "x86_64-unknown-syro-kernel",
    ];

    if let Some(test) = specific_test {
        args.push("--");
        args.push(test);
        args.push("--exact");
    }

    ctx.run_cargo(&args)?;
    Output::success("QEMU tests passed!");
    Ok(())
}

/// Run a single test by name
pub fn run_single_test(ctx: &CommandContext, test_name: &str) -> CmdResult<()> {
    Output::step(&format!("Running test: {}", test_name));

    ctx.run_cargo(&["test", "--", test_name, "--exact"])?;
    Output::success(&format!("Test {} passed!", test_name));
    Ok(())
}

/// Run tests with coverage
pub fn run_with_coverage(ctx: &CommandContext) -> CmdResult<()> {
    Output::step("Running tests with coverage...");

    // Install cargo-tarpaulin if not available
    if !command_available("cargo-tarpaulin") {
        Output::progress("Installing cargo-tarpaulin...");
        ctx.run_cargo(&["install", "cargo-tarpaulin"])?;
    }

    let status = Command::new("cargo")
        .args(&["tarpaulin", "--workspace", "--out", "Html"])
        .status()?;

    if !status.success() {
        bail!("Coverage test failed");
    }

    Output::success("Coverage report generated in cobertura/");
    Ok(())
}

/// Run tests with sanitizers
pub fn run_with_sanitizers(ctx: &CommandContext, sanitizer: &str) -> CmdResult<()> {
    Output::step(&format!("Running tests with {} sanitizer...", sanitizer));

    let args = vec![
        "test",
        "--workspace",
        "--target",
        "x86_64-unknown-syro",
        "--",
        "-Z",
        "sanitizer",
        sanitizer,
    ];

    ctx.run_cargo(&args)?;
    Output::success(&format!("{} sanitizer tests passed!", sanitizer));
    Ok(())
}