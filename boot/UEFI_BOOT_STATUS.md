# Syro UEFI Boot Status

The first UEFI milestone now links the freestanding kernel into `BOOTX64.EFI`, exits
UEFI boot services, and calls the kernel through `BootInfoV1`.

Current status:

- EFI application and linked-kernel handoff are implemented in source.
- Boot info construction is wired with the stable protocol header; memory map,
  GOP framebuffer, ACPI, command line, and initrd fields remain zero until their
  loader adapters are added.
- ExitBootServices handoff is wired through the pinned `uefi` 0.28 API.
- `xtask image --bootloader uefi` now stages `EFI/BOOT/BOOTX64.EFI`, assets, and
  translations, then formats/populates a FAT image when `mkfs.fat` and `mcopy`
  are available.

This milestone is intentionally not marked "verified" because the requested workflow
does not run builds or QEMU. It is the source-level boot path, not a claim that a
bootable image has already been produced in this working tree.
