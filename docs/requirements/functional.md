# Functional requirements

These are the behaviours the project treats as required for a "healthy" boot.

## Boot

- FR-1: The UEFI loader shall build `BOOTX64.EFI` and hand a `BootInfoV1` to the kernel.
- FR-2: The kernel shall report subsystem status on COM1.
- FR-3: The kernel shall spawn ELF64 ring-3 processes and enter the scheduler.

## Processes and syscalls

- FR-4: The ABI shall expose 43 stable syscall numbers.
- FR-5: All user pointers crossing the syscall boundary shall be validated.
- FR-6: `spawn`/`wait`/`kill` shall manage process lifecycle.

## Storage

- FR-7: The initrd shall populate a readable ramfs.
- FR-8: SyroFS on virtio-blk shall support read, write and directory operations.
- FR-9: Files written to `/disk` shall survive a full reboot.

## Networking

- FR-10: The network stack shall answer ARP requests.
- FR-11: A raw socket shall send an ICMP echo request and deliver the reply.
- FR-12: The default guest configuration shall be `10.0.2.15/24` via `10.0.2.2`.

## Services

- FR-13: Twelve named services shall register IPC ports at boot.
- FR-14: `smoketest` shall verify all twelve ports and emit `SMOKE_OK`.

## Desktop

- FR-15: The compositor shall map the framebuffer and draw a wallpaper, top bar,
  taskbar, windows and a Start menu.
- FR-16: Built-in apps shall respond to keyboard and pointer input and emit actions.
- FR-17: All packaged assets shall be enumerable from `/system/share/assets`.
