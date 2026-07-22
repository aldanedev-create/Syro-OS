# GitHub Codespaces workflow

Syro OS is configured for development in GitHub Codespaces. The dev container
installs the UEFI image-tooling used by the repository (`qemu-system-x86`,
OVMF, `mtools`, `dosfstools`, LLVM/LLD, NASM, and Python) and installs the
Rust channel declared in `rust-toolchain.toml`.

## Storage

Cargo registries and build output are deliberately stored in the Codespaces
workspace:

```text
/workspaces/.cargo
/workspaces/.cargo-target
```

This keeps large generated files visible and removable. Check usage with:

```bash
df -h /workspaces
du -sh /workspaces/.cargo /workspaces/.cargo-target
```

If space is low, remove generated output with `cargo clean` and clear unused
Cargo cache entries. Do not delete source, assets, or pinned third-party
checkouts. Servo, Ion, and Helix should be initialized only when their current
milestone is being worked on because those repositories are large.

Codespaces storage limits and machine sizes depend on the GitHub account and
organization plan. The repository does not assume a particular quota.

## AI agents

The devcontainer enables GitHub Copilot and Copilot Chat extensions. In a
Codespace, use Copilot Chat/agent mode for scoped changes and review the diff
before committing. GitHub Copilot coding agent can work from issues when it is
enabled for the repository. Other agents, including Codex where enabled by the
account, can use the same checkout; keep one agent per focused task and avoid
parallel edits to the same files.

Repository rules for agents are in `.github/copilot-instructions.md`.
