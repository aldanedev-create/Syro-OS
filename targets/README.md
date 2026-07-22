# Syro OS Target Specifications

This directory contains JSON target specifications for building Syro OS components.

## Target Files

### User-Space Targets

| Target | Description | Architecture |
|--------|-------------|--------------|
| `x86_64-unknown-syro.json` | Primary x86_64 user-space target | x86_64 |
| `aarch64-unknown-syro.json` | ARM64 user-space target (future) | ARM64 |
| `riscv64gc-unknown-syro.json` | RISC-V user-space target (future) | RISC-V |

### Kernel Targets

| Target | Description | Architecture |
|--------|-------------|--------------|
| `x86_64-syro-kernel.json` | Primary x86_64 kernel target | x86_64 |
| `aarch64-syro-kernel.json` | ARM64 kernel target (future) | ARM64 |
| `riscv64gc-syro-kernel.json` | RISC-V kernel target (future) | RISC-V |

## Target Features

### User-Space Targets
- Full Rust standard library support
- Dynamic linking support
- Thread-local storage
- Position-independent executables
- Unwind panic strategy
- Debug symbols enabled
- GNU-like environment

### Kernel Targets
- `no_std` environment
- Static linking only
- Abort panic strategy
- No dynamic linking
- Kernel code model
- Disabled red zone
- Minimal CPU features
- Custom linker script

## Usage

### Build with specific target

```bash
# User-space application
cargo build --target targets/x86_64-unknown-syro.json

# Kernel build
cargo build --target targets/x86_64-syro-kernel.json

# Release build
cargo build --target targets/x86_64-unknown-syro.json --release

Set as default target
In .cargo/config.toml:

toml
[build]
target = "x86_64-unknown-syro"
Use with cargo alias
In .cargo/config.toml:

toml
[alias]
kernel = "build --target targets/x86_64-syro-kernel.json"
Target Validation
Validate all target files:

bash
./targets/validate-targets.sh
Adding New Targets
Copy an existing target JSON file

Modify architecture-specific settings:

arch, cpu, features

data-layout, llvm-target

linker-flavor, pre-link-args

Update this README

Validate the target

Target Implementation Notes
x86_64 User-Space
Uses GNU-like ABI

Supports SSE/AVX features

Full TLS support

Position-independent code

x86_64 Kernel
Minimal CPU features

Static relocation model

Custom linker script

No standard library dependencies

ARM64 (AArch64)
NEON and FPU features

128-bit atomic support

Large code model

RISC-V
GC extension included

Medium code model

Standard extensions: M,A,F,D,C

Linker Scripts
Kernel builds require a linker script:

kernel/linker.ld for x86_64

kernel/linker-aarch64.ld for ARM64

kernel/linker-riscv64.ld for RISC-V

Debugging
Enable debug symbols
bash
# User-space
cargo build --target targets/x86_64-unknown-syro.json --profile dev

# Kernel (custom profile)
cargo build --target targets/x86_64-syro-kernel.json --profile kernel-dev
Inspect target
bash
rustc -Z unstable-options --print target-spec-json --target targets/x86_64-unknown-syro.json
Cross-Compilation
ARM64 on x86_64
bash
# Install target
rustup target add aarch64-unknown-none

# Build
cargo build --target targets/aarch64-unknown-syro.json
RISC-V on x86_64
bash
# Install target
rustup target add riscv64gc-unknown-none

# Build
cargo build --target targets/riscv64gc-unknown-syro.json
Troubleshooting
"target not found" error
Ensure the target path is correct:

bash
cargo build --target targets/x86_64-unknown-syro.json
Linker errors
Check that rust-lld is installed:

bash
rustup component add llvm-tools-preview
Invalid JSON
Validate JSON format:

bash
jq empty targets/x86_64-unknown-syro.json
Missing standard library
For kernel targets, ensure build-std is enabled:

toml
[unstable]
build-std = ["core", "alloc"]
Target Dependencies
User-space depends on:
libc (port needed)

compiler-builtins

rustc-std-workspace-*

Kernel depends on:
core from build-std

alloc from build-std

compiler-builtins (custom)

linked-list-allocator

Future Targets
Planned targets for future releases:

x86_64-unknown-syro-musl - MUSL libc variant

i686-unknown-syro - 32-bit x86 support

wasm32-unknown-syro - WebAssembly target

References
Rust Custom Targets

Target Specification JSON

no_std Targets

Build-std Guide

text

These target files provide:

1. **Complete x86_64 support**: Both user-space and kernel targets
2. **Future architecture support**: ARM64 and RISC-V targets
3. **Proper configuration**: All required fields for Rust target specification
4. **Kernel-specific settings**: `no_std`, custom linker, minimal features
5. **User-space settings**: Full std support, dynamic linking, TLS
6. **Validation tools**: Scripts to verify target files
7. **Documentation**: Usage examples and troubleshooting guide