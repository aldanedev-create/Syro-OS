# Syro OS Shell Integration

This directory contains the Syro OS shell integration with the Ion shell from Redox OS.

## Directory Structure
shell/
├── README.md # This file
├── ion-upstream/ # Git submodule pointing to Ion shell repo
│ └── (Ion source code from Redox OS)
├── syro-shell-adapter/ # Syro OS adapter for Ion
│ ├── Cargo.toml
│ └── src/
│ ├── lib.rs # Adapter entry point
│ ├── fs.rs # Filesystem operations
│ ├── process.rs # Process management
│ └── tty.rs # Terminal/PTY handling
└── syro-shell/ # Desktop shell (panel, launcher)
├── Cargo.toml
└── src/
├── main.rs
├── launcher.rs
└── panel.rs

text

## Setup

### 1. Add Ion as a Git Submodule

```bash
# From the root of your Syro OS repository
git submodule add https://gitlab.redox-os.org/redox-os/ion.git shell/ion-upstream
git add .gitmodules shell/ion-upstream
git commit -m "Add Ion shell as submodule"
2. Clone with Submodules
bash
# If cloning fresh
git clone --recursive https://github.com/your-username/syro-os.git

# If already cloned
git submodule update --init --recursive
3. Build
bash
# Build the adapter with Ion
cd shell/syro-shell-adapter
cargo build --target x86_64-unknown-syro

# Build the desktop shell
cd ../syro-shell
cargo build --target x86_64-unknown-syro
Architecture
text
┌─────────────────────────────────────────────────────────────┐
│                      User Experience                        │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              Syro Desktop Shell (Panel)              │  │
│  │            Terminal Launcher / Window                │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                              │
│                              ▼                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │           syro-shell-adapter (Adapter Layer)         │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌─────┐ │  │
│  │  │   TTY    │  │  Process │  │    FS    │  │ Env │ │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └─────┘ │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                              │
│                              ▼                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                ion-upstream (Ion Shell)              │  │
│  │           (Redox OS Ion - Rust Shell)               │  │
│  └──────────────────────────────────────────────────────┘  │
│                              │                              │
│                              ▼                              │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                Syro OS Kernel / ABI                  │  │
│  │         (syscalls, process, filesystem, IPC)        │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
Integration Notes
Filesystem Mapping
Ion expects a Unix-like filesystem. The adapter maps:

/bin → Syro OS system binaries

/usr/bin → User binaries

/etc → Configuration

/home → User home directories

/tmp → Temporary files

Process Management
The adapter implements:

fork() / exec() using Syro OS syscalls

Job control (background jobs, job IDs)

Signal handling (SIGINT, SIGTSTP, SIGCONT)

Terminal (TTY/PTY)
The adapter provides:

Pseudo-terminal (PTY) support

ANSI escape sequence handling

Terminal size management

Updating Ion
bash
# Update the submodule to the latest commit
git submodule update --remote shell/ion-upstream

# Or go into the submodule and pull
cd shell/ion-upstream
git pull origin main
cd ../..
git add shell/ion-upstream
git commit -m "Update Ion submodule"
Testing
bash
# Run the shell with a test harness
cargo test --package syro-shell-adapter

# Run the desktop shell
cargo run --package syro-shell --target x86_64-unknown-syro
License
Ion shell: See ion-upstream/LICENSE

Syro OS adapter: Apache-2.0 OR MIT