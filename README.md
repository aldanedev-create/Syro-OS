# Syro OS

> A from-scratch 64-bit operating system in Rust — UEFI boot, a hybrid kernel,
> ring-3 ELF processes, 43 syscalls, twelve userspace services, networking, a
> persistent filesystem, and a graphical desktop with a Linux + Windows hybrid
> shell. Everything below runs in QEMU and is verified by an automated two-boot
> smoke test.

![Syro OS sign-in screen](evidence/10-sign-in.png)

![Syro OS desktop with repository wallpaper and packaged icons](evidence/13-phase7-showcase.png)

![Syro OS Start menu with eight built-in apps](evidence/14-phase7-start-menu.png)

| | | |
|---|---|---|
| [![CI](https://github.com/aldanedev-create/Syro-OS/actions/workflows/ci.yml/badge.svg)](https://github.com/aldanedev-create/Syro-OS/actions/workflows/ci.yml) | ![Smoke test](https://img.shields.io/badge/smoke%20test-2%20boots%20passing-brightgreen) | ![Rust](https://img.shields.io/badge/Rust-nightly-orange) |
| ![Architecture](https://img.shields.io/badge/arch-x86__64-blue) | ![Firmware](https://img.shields.io/badge/firmware-UEFI-blue) | ![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue) |

## Why this project

Most toy kernels stop at "prints to serial". Syro OS is built end-to-end: the
kernel hands off to real userspace processes, services talk over a message-port
IPC bus, the network stack answers ARP and sends ICMP through virtio, the disk
survives a reboot, and the desktop is a real framebuffer compositor with
windows, a taskbar, a Start menu and themed apps. It is a systems-programming
portfolio piece, not a bootloader demo.

## Features

**Kernel** (`kernel/src/`, ~6k lines)
- x86_64 UEFI loader that exits boot services and builds a `BootInfoV1` handoff
- Higher-half paging, physical frame allocator with a bitmap, 32 MiB kernel heap
- Preemptive scheduler (100 Hz PIT), ELF64 ring-3 process loading, per-process address spaces
- 43 syscalls covering files, processes, IPC, networking, framebuffer, input, RTC, power and shared memory
- ACPI power off / reboot, PS/2 keyboard + mouse, serial console
- Virtio-blk (32 MiB persistent disk) and virtio-net (ARP + IPv4 + ICMP)

**Userspace**
- A small `no_std` C runtime (`runtime/crt`) exposing the syscall ABI to Rust programs
- 12 healthy services: logging, storage, permissions, users, sessions, login, network, notifications, packages, audio, updates, localization
- A shell with ~37 commands including `sysinfo`, `screenshot`, `grep`, `wc`, `head`/`tail`, `ping`, `services`, and an automated `smoketest`
- A framebuffer compositor with GUI toolkit: top bar, taskbar, Start menu, window controls, desktop icons, eight built-in apps
- A **real sign-in screen** backed by the login service, with lock, unlock, log out and switch user (demo password: `syro`)
- A six-category Settings app (System, Personalization, Accounts, Time & language, Network, About) with preferences persisted on `/disk`
- Eight real apps: Terminal (history, completion, editing), Files (create/rename/delete/open), Editor, Settings, System Monitor, Calculator, Gallery and Welcome

**Assets & theming**
- All 51 repository assets (16 wallpapers, 16 icons, 7 theme previews, themes, sounds, translations) are converted at build time into a compact texture format and packaged into the initrd
- The desktop renders real wallpapers and icons; a single theme palette recolours the shell, windows, controls and all apps in dark, light and high-contrast modes

## Quick start

Requirements: Rust nightly, `qemu-system-x86_64`, OVMF, `mtools`, `dosfstools`,
Python 3 with Pillow.

```bash
# Build every component, package the initrd and create the boot image.
cargo xtask build --component all
cargo xtask image

# Run the automated two-boot smoke test (services, disk, ping, persistence).
cargo xtask test --timeout 90

# Verify the GUI headlessly: self-test plus five framebuffer captures.
cargo xtask test --ui --timeout 90

# Boot the graphical desktop interactively.
cargo xtask run
```

The GUI now boots to a **sign-in screen**. Pick a user and enter the demo
password `syro` (or click the hint). Ctrl+L locks the session; the top-bar
power button opens a menu with Shut down, Restart, Lock screen and Log out.

The smoke test is the source of truth for a healthy checkout:

```text
[xtask] smoke test boot 1: services + disk + ping
[xtask] boot 1 PASSED (SMOKE_OK)
[xtask] smoke test boot 2: disk persistence across reboot
[xtask] boot 2 PASSED (persistence verified)
[xtask] smoke test PASSED
```

See [docs/developer/building.md](docs/developer/building.md) for toolchain
setup and [docs/developer/testing.md](docs/developer/testing.md) for what the
test actually exercises.

## System overview

```mermaid
flowchart TB
    FW[UEFI firmware] -->|BOOTX64.EFI| L[UEFI loader]
    L -->|BootInfoV1| K[Hybrid kernel]
    K --> S[Scheduler: ELF ring-3 processes]
    K --> MM[Paging + frame allocator]
    K --> FS[SyroFS on virtio-blk]
    K --> NET[virtio-net: ARP / IPv4 / ICMP]
    K --> IPC[Message-port IPC]
    K --> FB[Framebuffer + input]
    S --> SV[12 user services]
    S --> SH[Serial shell / desktop compositor]
    SV --> IPC
    SH --> IPC
    SH --> FB
```

The kernel owns the hardware; userspace reaches it only through the syscall ABI
in [`abi/syro-abi`](abi/syro-abi). Each service is a separate ELF process that
registers a named message port. The compositor maps the framebuffer, reads
input events from the kernel and composites windows entirely in userspace.

## Repository layout

| Path | Contents |
|---|---|
| `abi/` | Stable syscall numbers, errno values and shared structures |
| `boot/` | UEFI loader and boot protocol |
| `kernel/` | Paging, scheduler, syscalls, filesystems, network, virtio |
| `runtime/crt/` | `no_std` userland runtime and syscall wrappers |
| `services/` | The twelve userspace services |
| `shell/` | Serial shell and command set |
| `desktop/` | GUI toolkit, compositor, window manager and themes |
| `tools/xtask/` | Build, image, run and smoke-test automation |
| `evidence/` | Real boot logs and framebuffer screenshots |
| `docs/` | Architecture, developer, user and requirements documentation |

## Verification and evidence

The repository commits real evidence, not claims:

- [`evidence/08-shell-commands.log`](evidence/08-shell-commands.log) — live serial output of `sysinfo`, `grep`, `wc`, `head`/`tail`, `date`, `env`, `history`, `which` and more
- [`evidence/02-smoke-boot1.log`](evidence/02-smoke-boot1.log) — services, disk I/O, ICMP ping and `SMOKE_OK`
- [`evidence/02-smoke-boot2.log`](evidence/02-smoke-boot2.log) — file persistence across a full reboot
- [`evidence/06-assets-desktop.png`](evidence/06-assets-desktop.png) — the graphical desktop with a real repository wallpaper and packaged icons
- [`evidence/05-start-menu-open.png`](evidence/05-start-menu-open.png) — the Start menu
- [`evidence/10-sign-in.png`](evidence/10-sign-in.png) — the new sign-in screen
- [`evidence/11-settings-personalization.png`](evidence/11-settings-personalization.png) — the six-category Settings app
- [`evidence/09-screenshot-session.log`](evidence/09-screenshot-session.log) — the `screenshot` command and persisted `/disk/settings.cfg`

## Honest status

Syro OS is a working hobby OS, not a production kernel. The following are
intentionally **not** claimed as complete:

- Servo, Ion, Helix and `rust-translation` upstream ports are blocked until canonical
  checkouts are pinned under `third_party/`. See
  [`third_party/INTEGRATION_STATUS.md`](third_party/INTEGRATION_STATUS.md).
- The audio service uses a null sink; there is no in-guest audio decoder.
- Asset license provenance is marked unknown; assets are used for development,
  not redistribution. See [`assets/INVENTORY.md`](assets/INVENTORY.md).
- Live pointer/keyboard injection into the headless QEMU guest is not available in
  every container; the desktop was verified by framebuffer capture and the app
  code paths by runtime self-tests (auth success/failure, settings round-trip,
  lock/unlock, power menu). See `docs/plan/phase6-accounts-and-settings.md`.
- `screenshot` saves a 320×200 PPM because SyroFS files are limited to 8 extents
  of 8 blocks (256 KiB); full-resolution capture needs a filesystem change.

Known areas for future work are documented in [PROGRESS.md](PROGRESS.md) and
the [requirements](docs/requirements/functional.md).

## Contributing

Contributions are welcome. Start with
[CONTRIBUTING.md](CONTRIBUTING.md), the [developer docs](docs/developer/),
and the [code of conduct](CODE_OF_CONDUCT.md). Security issues should follow
[SECURITY.md](SECURITY.md).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Third-party assets keep their own license status as recorded in
`assets/INVENTORY.md`.
