# Syro OS Boot Components

This directory contains bootloader-related code and configuration for Syro OS.

## Overview

Syro OS uses a UEFI-first boot strategy. The current source milestone is the
Rust `syro-uefi-loader`, which links the freestanding kernel into `BOOTX64.EFI`,
exits UEFI boot services, and enters the kernel through `BootInfoV1`. Limine
configuration is retained as historical/incomplete work and is not selected by
the current image command. The boot components handle:

1. **Hardware initialization** - CPU, memory, devices
2. **Kernel loading** - Load the kernel into memory
3. **Protocol handoff** - Pass boot information to the kernel
4. **Memory map** - Provide physical memory layout

## Directory Structure
boot/
├── README.md # This file
├── limine/ # Limine bootloader configuration
│ └── limine.cfg # Bootloader configuration
├── protocol/ # Boot protocol definitions
│ ├── Cargo.toml # Protocol crate manifest
│ └── src/
│ ├── lib.rs # Library exports
│ ├── boot_info.rs # Boot information structures
│ └── memory_map.rs # Memory map handling
└── loader/ # (future) Custom bootloader
├── Cargo.toml
└── src/
└── main.rs

text

## Boot Sequence

1. **UEFI Firmware** - Initializes hardware
2. **Bootloader** - Loaded from ESP (EFI System Partition)
3. **Protocol Handoff** - Bootloader passes information
4. **Kernel Entry** - Kernel takes control

## Bootloader Options

### UEFI loader (current)

The current UEFI loader is built with:

```text
cargo xtask build --component all
cargo xtask image --bootloader uefi
```

The image command requires `mkfs.fat` and `mcopy` (available from WSL
`dosfstools` and `mtools`). It stages `EFI/BOOT/BOOTX64.EFI`, core assets, and
translation catalogs into a FAT EFI system partition.

### Limine (retained, not current)

Limine is the primary bootloader for Syro OS:

- **Pros**: Modern, UEFI support, stable
- **Features**: Protocol-based handoff, memory map
- **Configuration**: `limine/limine.cfg`

The custom UEFI loader is no longer future work: its first handoff milestone is
implemented under `boot/uefi-loader/`. Memory-map, GOP, ACPI, initrd, and kernel
relocation fields are still separate loader milestones.

## Boot Protocol

The boot protocol defines the contract between the bootloader and the kernel:

### Information Passed

- **Memory map** - Physical memory layout
- **Framebuffer info** - Display parameters
- **Boot arguments** - Command line parameters
- **ACPI/RSDP** - ACPI tables location
- **SMBIOS** - System management info

### Kernel Entry Requirements

The kernel must:

1. Be located at the expected memory address
2. Accept boot information struct pointer
3. Handle the boot protocol version
4. Validate the boot information

## Configuration

### Limine Configuration

`limine/limine.cfg` defines:

- **Kernel path** - Location of the kernel image
- **Boot arguments** - Kernel command line
- **Memory settings** - Reserved memory ranges
- **Video mode** - Display resolution/format

### Example Configuration

```toml
# Basic Limine configuration
kernel = "kernel.elf"
kernel_args = "console=serial log_level=info"
video_mode = "1280x720x32"
Memory Map
The memory map from the bootloader includes:

Usable RAM - Available for the OS

Reserved - Hardware/memory manager reserved

ACPI Tables - ACPI data regions

Bootloader data - Temporary data

Framebuffer - Display memory

ROM - System ROM regions

Building
Build Boot Components
bash
# Build the protocol crate
cargo build --package syro-boot-protocol

# Build the UEFI loader and linked kernel
cargo build --package syro-uefi-loader --target x86_64-unknown-uefi
Create Bootable Image
bash
# With the current UEFI loader
cargo xtask image --bootloader uefi
Testing
QEMU Testing
bash
# Test boot in QEMU with UEFI
cargo xtask run --qemu --uefi

# Test with specific memory configuration
qemu-system-x86_64 -m 512M -drive format=raw,file=boot.img
Hardware Testing
Write boot image to USB drive

Boot from USB on target hardware

Monitor serial output for boot progress

Boot Protocol Crate
The protocol/ crate provides:

BootInfo struct - Complete boot information

MemoryMap struct - Memory region list

Serialization - For passing to kernel

Validation - Checks for valid data

Usage in Kernel
rust
use syro_boot_protocol::{BootInfo, MemoryMap};

#[no_mangle]
pub extern "C" fn kernel_main(boot_info: &BootInfo) -> ! {
    // Initialize memory manager with boot info
    memory::init(boot_info.memory_map());
    
    // Use framebuffer if available
    if let Some(fb) = boot_info.framebuffer() {
        framebuffer::init(fb);
    }
    
    // Continue boot...
}
References
Limine Bootloader Documentation

UEFI Specification

Multiboot2 Specification

Rust x86_64 OS Development

Future Work
□ Custom UEFI loader
□ Secure boot support
□ Measured boot/TPM
□ Boot selection UI
□ Network boot support
□ Boot recovery features
text

## `boot/limine/limine.cfg`

```cfg
# ============================================================
# Syro OS Limine Bootloader Configuration
# ============================================================

# ------------------------------------------------------------------
# General settings
# ------------------------------------------------------------------

# Timeout in seconds before automatic boot
# Set to 0 for immediate boot
TIMEOUT = 3

# Default entry to boot after timeout
DEFAULT_ENTRY = syro-os

# Enable verbose output for debugging
# VERBOSE = yes

# ------------------------------------------------------------------
# Video settings
# ------------------------------------------------------------------

# Video mode: width x height x bpp (bits per pixel)
# Use "auto" for automatic detection
VIDEO_MODE = 1280x720x32

# Background color for boot menu (RGB hexadecimal)
# BACKGROUND = 0x0c1830

# Boot menu text color
# FOREGROUND = 0xffffff

# ------------------------------------------------------------------
# Boot entries
# ------------------------------------------------------------------

# Syro OS entry
:syro-os
    PROTOCOL = limine
    KERNEL_PATH = boot:///kernel.elf
    KERNEL_CMDLINE = console=serial log_level=info
    MODULE_PATH = boot:///initrd.img
    MODULE_STRING = initrd

# Recovery entry
:recovery
    PROTOCOL = limine
    KERNEL_PATH = boot:///kernel-recovery.elf
    KERNEL_CMDLINE = console=serial log_level=debug recovery=true
    MODULE_PATH = boot:///initrd-recovery.img
    MODULE_STRING = initrd

# Memory test entry
:memtest
    PROTOCOL = limine
    KERNEL_PATH = boot:///memtest.elf
    KERNEL_CMDLINE = console=serial

# ------------------------------------------------------------------
# Advanced settings
# ------------------------------------------------------------------

# Enable BIOS boot support (for legacy)
# BIOS_BOOT = yes

# Enable UEFI boot support (default)
# UEFI_BOOT = yes

# Memory map settings
# MEMORY_MAP = yes

# ACPI support
# ACPI = yes

# SMBIOS support
# SMBIOS = yes

# RSDP (Root System Description Pointer) support
# RSDP = yes

# EFI system table support
# EFI_SYSTEM_TABLE = yes

# ------------------------------------------------------------------
# Boot entries (commented examples)
# ------------------------------------------------------------------

# Multi-kernel boot (alternative kernels)
#:kernel-dev
#    PROTOCOL = limine
#    KERNEL_PATH = boot:///kernel-dev.elf
#    KERNEL_CMDLINE = console=serial log_level=debug

#:kernel-test
#    PROTOCOL = limine
#    KERNEL_PATH = boot:///kernel-test.elf
#    KERNEL_CMDLINE = console=serial log_level=debug test=true

# ------------------------------------------------------------------
# Terminal settings
# ------------------------------------------------------------------

# Terminal font (default: "default")
# TERMINAL_FONT = default

# Terminal resolution (default: follow VIDEO_MODE)
# TERMINAL_RESOLUTION = 640x480

# Terminal background color
# TERMINAL_BACKGROUND = 0x0c1830

# Terminal foreground color
# TERMINAL_FOREGROUND = 0xffffff

# Terminal cursor color
# TERMINAL_CURSOR = 0x00ff00

# ------------------------------------------------------------------
# Debugging
# ------------------------------------------------------------------

# Enable logging to serial port
# SERIAL = yes

# Serial port settings
# SERIAL_BAUD = 115200
# SERIAL_PORT = 0x3f8

# Enable crash dump
# CRASH_DUMP = yes

# Enable GDB stub for remote debugging
# GDB_STUB = yes
# GDB_PORT = 1234

# ------------------------------------------------------------------
# Security
# ------------------------------------------------------------------

# Enable Secure Boot support
# SECURE_BOOT = yes

# Kernel signature verification
# KERNEL_SIGNATURE = boot:///kernel.sig

# Module signature verification
# MODULE_SIGNATURES = boot:///modules.sig

# Verification key
# VERIFICATION_KEY = boot:///key.pem

# ------------------------------------------------------------------
# Boot menu settings
# ------------------------------------------------------------------

# Show boot menu (default: yes)
# SHOW_MENU = yes

# Menu timeout (override global TIMEOUT)
# MENU_TIMEOUT = 5

# Menu resolution (default: VIDEO_MODE)
# MENU_RESOLUTION = 1280x720

# Menu background image
# MENU_BACKGROUND = boot:///background.png

# Menu font
# MENU_FONT = boot:///font.psf
