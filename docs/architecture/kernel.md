# Kernel architecture

The kernel is written in Rust and linked into the UEFI loader image. It is
`no_std` and uses a fixed set of statically allocated structures.

## Subsystems

| Module | File | Purpose |
|---|---|---|
| Boot/handoff | `lib.rs` | Parses `BootInfoV1`, initialises subsystems in order |
| CPU | `cpu.rs` | GDT, IDT, PIC, PIT, TSS, syscall entry |
| Memory | `mem.rs` | Bitmap frame allocator, `brk` heap, page-table helpers |
| Scheduler | `sched.rs` | Process table, round-robin scheduling, ELF loading context |
| Syscalls | `syscall.rs` | Dispatch of all 43 syscalls with user-pointer validation |
| Filesystem | `fs.rs` | SyroFS on virtio-blk plus initrd-backed ramfs |
| Network | `net.rs` | ARP, IPv4, ICMP, TCP state stubs, socket fd layer |
| Virtio | `virtio.rs` | Virtqueue plumbing for virtio-blk and virtio-net |
| IPC | `ipc.rs` | Named ports and message queues |
| Input | `input.rs` | PS/2 keyboard/mouse and serial input event queue |
| Console | `console.rs`, `font.rs` | Framebuffer text and glyph rendering helpers |
| ACPI | `acpi.rs` | FADT power management register discovery, power off and reboot |

## Memory model

Physical memory is tracked as 4 KiB frames in a bitmap built from the usable
UEFI memory regions. `mem::stats()` reports managed usable frames, not the raw
address-space bound, so `free` and `sysinfo` give meaningful percentages.
Each process gets its own PML4; the kernel maps are shared in the higher half.
User pointers are validated in `elf::user_range_ok` before any copy.

## Scheduling

A 100 Hz PIT tick drives preemption. Processes are round-robin; blocking calls
(sleep, wait, IPC receive, socket receive) park a process in a `BlockReason` and
yield the CPU. `spawn` maps a new ELF64 image, and `wait` reaps children.

## Devices

Virtio devices are discovered at fixed PCI I/O bases in the QEMU machine. The
same ring helper is used by both the block and network drivers; the used-ring
descriptor layout is `flags:u16`, `idx:u16`, then `{id:u32, len:u32}` entries.
