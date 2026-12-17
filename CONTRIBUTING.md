# Contributing to Syro OS

Thanks for your interest in Syro OS. This document describes the local
development loop and the conventions that keep the freestanding build working.

## Before you start

Read [the architecture overview](docs/architecture/overview.md) and the
[building guide](docs/developer/building.md). The most important constraint is
that kernel and userland crates are `no_std`: there is no `std`, no allocator in
the kernel beyond the fixed-size heap, and no libc in userland beyond the tiny
runtime in `runtime/crt`.

## Development loop

```bash
cargo xtask build --component all   # build kernel, userland and initrd
cargo xtask image                   # create target/syro/syro.img
cargo xtask test --timeout 90       # two-boot smoke test
```

Always run the smoke test before opening a pull request. A change is not
"builds fine" unless `SMOKE_OK` and the boot-2 persistence check both pass.

If you add or rename an asset, regenerate the texture manifest:

```bash
python3 tools/gen_assets.py
```

The build invokes this automatically when `assets/generated/assets.idx` is
missing, but committing the regenerated files keeps builds reproducible.

## Conventions

- Rust code is formatted with `cargo fmt` and uses the repository `rustfmt.toml`.
- Keep the syscall ABI in `abi/syro-abi` stable; add new syscall numbers rather
  than changing existing ones.
- Services should be small, single-purpose ELF processes that register a named
  message port. See [adding a service](docs/developer/adding-a-service.md).
- Do not claim a third-party component is integrated unless its upstream
  revision is pinned under `third_party/` and verified in QEMU. Update
  `third_party/INTEGRATION_STATUS.md` honestly.
- Document new user-visible shell commands in `help` and in
  `docs/user/desktop.md`.

## Pull requests

Describe what changed, why, and the exact commands you ran to verify it. Include
relevant log excerpts or screenshots under `evidence/` when the change affects
boot, the shell or the desktop. Keep unrelated changes out of the same commit.
