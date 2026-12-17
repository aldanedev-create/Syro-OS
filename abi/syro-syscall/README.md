# syro-syscall ABI reference

This crate documents the numbers and conventions of the Syro system-call
interface. The canonical definitions live in
[`abi/syro-abi/src/lib.rs`](../syro-abi/src/lib.rs) in the `sys` module and are
consumed by the kernel dispatcher and the userland runtime.

## Conventions

- Syscalls return a signed 64-bit value. Errors are negative errno values.
- Pointer arguments are validated against the caller's page tables by the
  kernel before any copy.
- The ABI is stable: add new numbers rather than changing existing ones.

See [API-STABILITY.md](API-STABILITY.md) for the compatibility policy.
