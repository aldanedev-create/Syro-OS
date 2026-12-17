# Architecture overview

Syro OS is a monolithic-by-libraries, microservice-by-process design. The kernel
owns all hardware and exposes a narrow syscall ABI. Policy lives in userspace
services and applications.

## Layers

| Layer | Location | Responsibility |
|---|---|---|
| Firmware interface | `boot/uefi-loader` | Initialise UEFI, build `BootInfoV1`, exit boot services |
| Kernel | `kernel/src` | Paging, scheduling, syscalls, drivers, filesystems, IPC transport |
| ABI | `abi/syro-abi` | Syscall numbers, errno values, shared `repr(C)` structures |
| Runtime | `runtime/crt` | `no_std` process startup and typed syscall wrappers |
| Services | `services/` | Twelve single-purpose system services |
| User interface | `shell/`, `desktop/compositor` | Serial shell and graphical compositor |

## Control flow

1. The UEFI loader builds a `BootInfoV1` containing the memory map, initrd
   address, framebuffer description and command line, then exits boot services.
2. The kernel sets up higher-half paging, the physical frame allocator, the
   interrupt descriptors, the 100 Hz PIT and the serial console.
3. It loads `/bin/init-service` as an ELF64 ring-3 process and enters the
   scheduler.
4. `init-service` spawns the other services, each of which registers a named
   message port.
5. Depending on the `desktop=` command-line flag, init starts either the serial
   shell or the graphical compositor.

## Design rules

- Userspace may not touch hardware. Everything goes through a syscall.
- All pointers crossing the syscall boundary are validated against the calling
  process's page tables before being dereferenced.
- Services communicate only through message ports, never by sharing raw kernel
  objects.
- Anything not pinned under `third_party/` is not an integrated dependency.
