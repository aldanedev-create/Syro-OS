# Syro OS agent instructions

Syro OS is a Rust operating-system project. Preserve the existing project
identity, assets, licenses, and directory layout.

## Current boot path

- The supported loader milestone is the UEFI loader in `boot/uefi-loader`.
- The target is `x86_64-unknown-uefi`.
- The loader links the kernel library and hands a validated `BootInfoV1` to
  `kernel::kernel_main`.
- `cargo xtask image --bootloader uefi` is the image-staging entry point.

## Change boundaries

- Do not claim an integration is complete when it is only a submodule, mock, or
  placeholder. Keep status documents accurate.
- Do not replace user-provided assets. Add or convert an asset only when its
  license and runtime purpose are recorded.
- Keep Syro adapters outside upstream projects. Pin upstream revisions before
  changing them and preserve upstream license notices.
- Use `syro-assets`, `syro-locale`, and `syro-i18n` for application resources
  and user-visible strings. Do not use translated strings as identifiers,
  paths, commands, or security values.
- Never add host-only locale detection or fake kernel/process behavior to make
  a build appear successful.

## Codespaces and storage

Do not initialize every large third-party checkout by default. Prefer the
smallest milestone-specific checkout and keep Cargo output under
`/workspaces/.cargo-target`. Inspect `git diff` before staging and leave build
artifacts out of commits.

## Verification policy

When a task explicitly requests implementation without testing, make the code
and status documentation honest about that limitation. Do not invent test
results. When verification is requested, use the repository's documented
commands and report failures with their actual cause.
