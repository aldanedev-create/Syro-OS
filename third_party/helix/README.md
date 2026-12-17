# Helix (third-party port) — NOT STARTED

This directory is a placeholder for the upstream Helix terminal editor port.

Status: **not started**. The directory contains no upstream checkout, no pinned
commit, and no Helix source. The Syro built-in `Text Editor` app under
`desktop/compositor/` is a small framebuffer editor and is **not** a Helix port.

Required before this can be called an integration:

1. Choose and pin an upstream Helix revision (GitHub: `helix-editor/helix`,
   license MPL-2.0), or a Syro fork.
2. Add the matching `[submodule "third_party/helix"]` entry to `.gitmodules`
   and check out the pinned commit.
3. Copy the upstream license notice into `third_party/licenses/`.
4. Port/validate against `x86_64-unknown-none` and the Syro syscall ABI.
5. Verify in QEMU and record evidence.

See `third_party/INTEGRATION_STATUS.md` for the repository-wide status.
