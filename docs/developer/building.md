# Building Syro OS

## Toolchain

Install the Rust nightly toolchain pinned in `rust-toolchain.toml` with the
`rust-src` component and the bare-metal targets:

```bash
rustup toolchain install nightly --component rust-src
rustup target add x86_64-unknown-none x86_64-unknown-uefi
```

Host tools:

```bash
# Debian / Ubuntu
sudo apt install qemu-system-x86 ovmf mtools dosfstools python3-pil
```

## Build

```bash
cargo xtask build --component all
```

This compiles the kernel, UEFI loader, all workspace userland crates, packs the
initrd (including generated asset textures) and places the results under
`target/syro/`. If `assets/generated/assets.idx` is missing, the build runs
`python3 tools/gen_assets.py` automatically.

## Image

```bash
cargo xtask image
```

Creates a 64 MiB FAT32 image at `target/syro/syro.img` with
`EFI/BOOT/BOOTX64.EFI`, `/initrd.img` and `/syro.cmd`. It also prepares a
32 MiB persistent data disk at `target/syro/disk.img`.

## Running

```bash
cargo xtask run                 # graphical desktop
cargo xtask run --trace         # also dump QEMU guest errors
```

By default the desktop starts. To start the serial shell instead, put
`syro desktop=0 loglevel=info` in `target/syro/syro.img::/syro.cmd`.

## Troubleshooting

- **`OVMF_CODE not found`** — install the `ovmf` package.
- **Nothing on COM1** — check that the loader was copied to `EFI/BOOT/BOOTX64.EFI`.
- **Asset files missing at runtime** — run `python3 tools/gen_assets.py` and rebuild.
- **`SMOKE_FAIL` ping** — confirm QEMU user networking is enabled (`-netdev user,id=n0`).
