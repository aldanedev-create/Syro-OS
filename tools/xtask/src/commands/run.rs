//! Run (QEMU) command implementation

use super::{
    CommandContext, CmdResult, TargetArch,
    Output, ColorExt, command_available,
};
use anyhow::bail;
use std::process::Command;

/// Execute the run command
pub fn cmd_run(
    ctx: &CommandContext,
    uefi: bool,
    kvm: bool,
    memory: u32,
    cores: u32,
    timeout: u32,
    qemu_args: Option<&str>,
) -> CmdResult<()> {
    Output::section("Running Syro OS in QEMU");

    let arch = TargetArch::X86_64; // Currently only x86_64 is supported for run

    // Check if QEMU is available
    let qemu_bin = arch.qemu_binary();
    if !command_available(qemu_bin) {
        bail!("QEMU not found. Please install {}", qemu_bin);
    }

    Output::info(&format!("QEMU: {}", qemu_bin));
    Output::info(&format!("UEFI: {}", uefi));
    Output::info(&format!("KVM: {}", kvm));
    Output::info(&format!("Memory: {} MB", memory));
    Output::info(&format!("Cores: {}", cores));
    Output::info(&format!("Timeout: {} seconds", timeout));

    // Build the image if it doesn't exist
    let image_path = "target/syro.img";
    if !ctx.file_exists(image_path) {
        Output::step("Building disk image...");
        super::cmd_build_image(ctx, Some(image_path), "limine", false, false)?;
    }

    // Build QEMU command
    let mut cmd = Command::new(qemu_bin);

    cmd.arg("-m").arg(memory.to_string());
    cmd.arg("-smp").arg(format!("cores={}", cores));
    cmd.arg("-drive").arg(format!("format=raw,file={}", image_path));

    if uefi {
        // Check for OVMF firmware
        let ovmf_paths = [
            "/usr/share/OVMF/OVMF.fd",
            "/usr/share/ovmf/OVMF.fd",
            "/usr/share/edk2/ovmf/OVMF.fd",
        ];

        let mut ovmf_found = false;
        for path in &ovmf_paths {
            if std::path::Path::new(path).exists() {
                cmd.arg("-bios").arg(path);
                ovmf_found = true;
                break;
            }
        }

        if !ovmf_found {
            bail!("OVMF firmware not found for UEFI boot");
        }
    }

    if kvm {
        // Check if KVM is available
        if std::path::Path::new("/dev/kvm").exists() {
            cmd.arg("-enable-kvm");
            cmd.arg("-cpu").arg("host");
        } else {
            Output::warning("KVM not available, using TCG");
        }
    }

    cmd.arg("-serial").arg("stdio");
    cmd.arg("-no-reboot");
    cmd.arg("-no-shutdown");

    if let Some(args) = qemu_args {
        for arg in args.split_whitespace() {
            cmd.arg(arg);
        }
    }

    // Add display options
    cmd.arg("-display").arg("gtk");

    // Add network options
    cmd.arg("-netdev").arg("user,id=net0");
    cmd.arg("-device").arg("virtio-net-pci,netdev=net0");

    Output::step("Starting QEMU...");
    let status = cmd.status()?;

    if !status.success() {
        bail!("QEMU exited with error");
    }

    Output::success("QEMU exited successfully");
    Ok(())
}

/// Run with GDB debugging
pub fn cmd_run_debug(
    ctx: &CommandContext,
    uefi: bool,
    memory: u32,
    cores: u32,
    gdb_port: u16,
) -> CmdResult<()> {
    Output::section("Running Syro OS with GDB debugging");

    let qemu_args = Some(&format!("-s -S -gdb tcp::{}", gdb_port));
    cmd_run(ctx, uefi, false, memory, cores, 0, qemu_args)
}

/// Run with serial logging
pub fn cmd_run_serial(
    ctx: &CommandContext,
    uefi: bool,
    memory: u32,
    cores: u32,
    log_file: &str,
) -> CmdResult<()> {
    Output::section("Running Syro OS with serial logging");

    let qemu_args = Some(&format!("-serial file:{}", log_file));
    cmd_run(ctx, uefi, false, memory, cores, 0, qemu_args)
}

/// Run with VNC
pub fn cmd_run_vnc(
    ctx: &CommandContext,
    uefi: bool,
    memory: u32,
    cores: u32,
    vnc_port: u16,
) -> CmdResult<()> {
    Output::section("Running Syro OS with VNC");

    let qemu_args = Some(&format!("-vnc :{}", vnc_port));
    cmd_run(ctx, uefi, false, memory, cores, 0, qemu_args)
}