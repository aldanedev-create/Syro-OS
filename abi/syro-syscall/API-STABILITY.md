# ABI stability policy

The Syro syscall ABI is versioned implicitly by the integer constants in
`abi/syro-abi::sys`.

## Rules

1. **Never renumber or remove a syscall.** Once a number is published it is
   permanent. Obsolete calls become no-ops that return `-ENOSYS`.
2. **Never change the meaning of an argument or the layout of a shared
   `repr(C)` structure.** Add a new structure and a new syscall if the shape
   must change.
3. **Extend by addition.** New features get new syscall numbers appended to the
   existing range.
4. **Errors are values.** New error conditions use existing errno codes where
   possible; new errno values are appended.
5. **Userspace wrappers may improve** without an ABI change as long as the
   generated syscall sequence remains equivalent.

The current range is `0..=42` (43 syscalls). Kernel dispatch is in
`kernel/src/syscall.rs`.
