# Syro OS UEFI Loader

A custom UEFI bootloader for Syro OS written in Rust.

## Overview

The UEFI loader is responsible for:

1. **UEFI Initialization** - Setting up the UEFI environment
2. **Hardware Detection** - Detecting available hardware
3. **Memory Management** - Building the memory map
4. **Kernel Loading** - Loading the kernel into memory
5. **Boot Information** - Preparing boot information for the kernel
6. **Transfer Control** - Handing control to the kernel

## Features

- **UEFI Support**: Full UEFI boot with protocol support
- **Memory Map**: Complete physical memory map
- **Framebuffer**: Graphics mode detection and setup
- **File System**: FAT32/ESP support
- **Secure Boot**: Signature verification (optional)
- **Debugging**: Serial and console output
- **Performance**: Fast boot times

## Directory Structure
uefi-loader/
├── Cargo.toml # Package manifest
├── README.md # This file
├── build.rs # Build script
└── src/
├── main.rs # Entry point
├── lib.rs # Library exports
├── boot_info.rs # Boot info preparation
├── memory.rs # Memory management
├── graphics.rs # Framebuffer handling
├── fs.rs # File system operations
├── kernel.rs # Kernel loading
├── secure_boot.rs # Secure boot support
└── debug.rs # Debug utilities

text

## Building

### Development Build

```bash
cargo build --target x86_64-unknown-uefi
Release Build
bash
cargo build --target x86_64-unknown-uefi --release
With Features
bash
cargo build --target x86_64-unknown-uefi --features "graphics,secure-boot"
Usage
Boot Process
UEFI firmware loads the loader

Loader initializes the UEFI environment

Loader scans for boot devices

Loader finds and loads the kernel

Loader prepares boot information

Loader transfers control to the kernel

Kernel Requirements
The kernel must:

Be in ELF format

Be located at /boot/kernel.elf on the ESP

Accept the boot information pointer

Use the Syro boot protocol

Configuration
Configuration is done through:

Build-time: Features and compiler flags

Runtime: Command line arguments

Boot-time: UEFI variables

Testing
QEMU Testing
bash
# Start with OVMF
qemu-system-x86_64 -bios OVMF.fd -drive format=raw,file=boot.img

# With serial output
qemu-system-x86_64 -bios OVMF.fd -drive format=raw,file=boot.img -serial stdio

# With memory settings
qemu-system-x86_64 -bios OVMF.fd -drive format=raw,file=boot.img -m 512M
Hardware Testing
Copy loader to EFI partition: /EFI/BOOT/BOOTX64.EFI

Copy kernel to /boot/kernel.elf

Configure UEFI boot entry

Boot the system

Debugging
Serial Output
Enable serial debugging:

bash
cargo build --target x86_64-unknown-uefi --features "debug"
GDB Debugging
bash
qemu-system-x86_64 -bios OVMF.fd -drive format=raw,file=boot.img -s -S
Logging
The loader supports different log levels:

Error

Warning

Info

Debug

Trace

Security
Secure Boot Support
Secure boot is optional and requires:

Signing the loader and kernel

Providing verification keys

Enabling secure boot in UEFI

Verification
bash
# Sign the loader
sbsign --key key.pem --cert cert.pem BOOTX64.EFI

# Sign the kernel
sbsign --key key.pem --cert cert.pem kernel.elf
Performance
Boot Time Optimization
Use release builds

Enable LTO

Strip debug symbols

Optimize for size

Memory Usage
The loader should use:

< 64MB of memory

Minimal stack usage

Efficient data structures

References
UEFI Specification

Rust UEFI Bindings

OVMF Firmware

Limine Boot Protocol

Future Improvements
□ Network boot (PXE)
□ Multiple kernel support
□ Boot menu UI
□ Secure boot with MOK
□ Measured boot (TPM)
□ UEFI variable support
□ Boot statistics
□ Recovery options