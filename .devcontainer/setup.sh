#!/usr/bin/env bash
set -euo pipefail

workspace="${CODESPACEVOLUME:-/workspaces}"
mkdir -p "${workspace}/.cargo" "${workspace}/.cargo-target"

# The repository's rust-toolchain.toml remains the source of truth. Installing
# its channel here makes a newly-created Codespace deterministic while allowing
# rustup to honor the repository override for every command.
toolchain="$(awk -F'"' '/^channel[[:space:]]*=/{print $2; exit}' rust-toolchain.toml 2>/dev/null || true)"
if [[ -n "${toolchain}" ]]; then
  rustup toolchain install "${toolchain}" --profile minimal --component rust-src --component rustfmt --component clippy --component llvm-tools-preview
  rustup target add x86_64-unknown-uefi --toolchain "${toolchain}"
fi

git config --global --add safe.directory "$(pwd)"

echo "Syro OS Codespace is ready."
echo "Cargo registry: ${CARGO_HOME:-${workspace}/.cargo}"
echo "Cargo build output: ${CARGO_TARGET_DIR:-${workspace}/.cargo-target}"
echo "Use 'df -h /workspaces' and 'du -sh /workspaces/.cargo*' to monitor storage."
