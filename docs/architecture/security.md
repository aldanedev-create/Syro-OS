# Security architecture

Syro OS is a prototype. This document describes the intended boundary and the
checks that currently exist; it is not a claim of hardening.

## Privilege separation

The kernel runs in ring 0. All applications and the twelve services run as
separate ELF64 ring-3 processes with their own PML4 page tables. A fault in one
process cannot directly write another process's address space.

## Syscall boundary

Every syscall that accepts a pointer calls `elf::user_range_ok(pml4, addr, len,
write)` and then copies through `elf::read_user` / `elf::write_user`. Invalid
ranges return `-EFAULT`. Path strings are bounded (512 bytes). Syscalls return
negative errno values rather than panicking on bad input.

## Filesystem and network parsing

The initrd image is parsed with explicit length checks. SyroFS metadata is
read with bounds-checked helpers. Network receive paths validate Ethernet,
ARP and IPv4 header lengths before reading fields.

## Current limitations

- No permission enforcement beyond the `perm` service's advisory checks.
- No address-space layout randomisation or stack canaries.
- No cryptographic verification of the initrd or disk image.
- Third-party code is not integrated; see `third_party/INTEGRATION_STATUS.md`.

Report suspected vulnerabilities as described in `SECURITY.md`.
