# Installation

Syro OS is currently distributed as a source tree and a QEMU-ready disk
image. It is not intended to be installed on physical hardware.

## Prerequisites

- x86_64 host with hardware virtualisation (not required, but faster)
- QEMU with UEFI/OVMF support
- `mtools`, `dosfstools`, Python 3 with Pillow for building from source

## Build an image

```bash
git clone <this-repository>
cd syro-os
cargo xtask build --component all
cargo xtask image
```

The result is `target/syro/syro.img` (EFI system partition) and
`target/syro/disk.img` (persistent data disk).

## Boot in QEMU

```bash
cargo xtask run
```

Or build the QEMU command yourself: attach the image as a raw drive, use the
OVMF code and variable drives, add `virtio-vga`, `virtio-net-pci`, a
`virtio-blk-pci` backed by `disk.img`, and expose serial output on COM1.

## Verify the installation

```bash
cargo xtask test --timeout 90
```

Both boots must pass. If not, see `docs/developer/building.md#troubleshooting`.
