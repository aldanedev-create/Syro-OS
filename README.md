# Syro OS

Syro OS is a Rust operating-system project for x86_64 UEFI systems.

## Current boot milestone

The active boot path is `boot/uefi-loader/`. It builds `BOOTX64.EFI` with the
freestanding kernel linked into the same UEFI image. The loader initializes
firmware, creates a `BootInfoV1`, exits UEFI boot services, and transfers control
to the kernel, which reports its state on COM1 and halts safely.

The repository has not been build- or QEMU-verified in this checkout. The
source-level status is recorded in [boot/UEFI_BOOT_STATUS.md](boot/UEFI_BOOT_STATUS.md).

## Building a UEFI image

Run these commands from a Rust nightly shell with the `x86_64-unknown-uefi`
target available:

```text
cargo xtask build --component all
cargo xtask image --bootloader uefi
```

The image command uses `mkfs.fat` and `mcopy`, which are available in WSL from
the `dosfstools` and `mtools` packages. It places the loader at
`EFI/BOOT/BOOTX64.EFI` and packages Syro assets and translation catalogs.

## Repository status

- Asset and theme foundations: `sdk/syro-assets/`
- Locale and translation foundations: `sdk/syro-locale/`, `sdk/syro-i18n/`
- Localization service shell: `services/localization-service/`
- Third-party audit and pinning status: `third_party/INTEGRATION_STATUS.md`
- Servo platform matrix: `browser/servo-port/SYRO_PLATFORM_STATUS.md`
- Asset inventory: `assets/INVENTORY.md`

Servo, Ion, Helix, and `rust-translation` remain blocked until their canonical
upstream checkouts are pinned under `third_party/`. No placeholder or mock is
reported as a completed upstream integration.
