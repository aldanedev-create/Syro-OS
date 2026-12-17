# Boot path

Syro OS boots only on x86_64 UEFI. There is no legacy BIOS path.

## `BootInfoV1`

The loader passes a single `repr(C)` structure to the kernel containing:

- the UEFI memory map (base, length, region kind),
- the initrd physical address and length,
- the framebuffer address, width, height, pitch and pixel depth,
- the kernel command line,
- the ACPI RSDP address.

The kernel copies what it needs into statically allocated storage before UEFI
boot services memory is reclaimed.

## Sequence

1. `boot/uefi-loader` builds `BOOTX64.EFI` with the kernel linked in.
2. Firmware hands control to the EFI entry point.
3. The loader initialises the console, queries modes and builds `BootInfoV1`.
4. It calls `ExitBootServices`.
5. It transfers control to `kernel_main`, passing the structure.
6. The kernel prints its state to COM1 (`[boot]`, `[mem]`, `[acpi]`, `[virtio]`
   lines) and spawns userspace.

## Command line

The image carries `/syro.cmd`, a one-line command line. Important flags:

- `desktop=0` — start the serial console shell (used by the smoke test)
- `desktop=1` — start the graphical compositor (the default)
- `loglevel=info` — normal kernel logging

## Image layout

`cargo xtask image` creates a 64 MiB FAT32 EFI system partition containing
`EFI/BOOT/BOOTX64.EFI`, `/initrd.img` and `/syro.cmd`. A separate 32 MiB raw
disk image is attached as virtio-blk and persists between boots.
