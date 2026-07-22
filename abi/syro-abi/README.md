# Syro OS ABI

**Stable Application Binary Interface for Syro OS**

## Overview

The Syro OS ABI (Application Binary Interface) defines the stable interface between user-space applications and the kernel. This includes:

- **System Call Interface**: All syscall numbers, arguments, and return values
- **IPC Protocol**: Message formats, channels, ports, and capabilities
- **Data Structures**: Core types used across the system
- **Error Codes**: Standardized error handling

## ABI Version

**Current ABI Version: 1.0.0**

The ABI follows Semantic Versioning:
- **Major**: Breaking changes
- **Minor**: New features (backward compatible)
- **Patch**: Bug fixes (backward compatible)

## Stability Guarantee

- **System Calls**: Stable across minor versions
- **IPC Protocols**: Backward compatible
- **Data Structures**: Fixed layout with version fields
- **Error Codes**: Never removed, only added

See [API-STABILITY.md](API-STABILITY.md) for detailed stability policy.

## ABI Components

### System Calls

```rust
// Syscall numbers
pub enum SyscallNumber {
    ProcessSpawn = 0,
    ProcessExit = 1,
    ProcessWait = 2,
    ProcessKill = 3,
    // ... 120+ syscalls
}

// Syscall arguments
pub struct SyscallArgs {
    pub arg0: usize,
    pub arg1: usize,
    pub arg2: usize,
    pub arg3: usize,
    pub arg4: usize,
    pub arg5: usize,
}

// Syscall result
pub struct SyscallResult {
    pub ret: usize,
    pub errno: i32,
}
IPC Protocol
rust
// Message header
pub struct MessageHeader {
    pub version: u16,
    pub type_id: u16,
    pub flags: u32,
    pub sender: u32,
    pub receiver: u32,
    pub size: u32,
    pub sequence: u64,
    pub timestamp: u64,
}

// Channel
pub struct Channel {
    pub id: u64,
    pub flags: u32,
    pub owner: u32,
    pub state: u32,
}
Data Structures
rust
// Process information
pub struct ProcessInfo {
    pub pid: u32,
    pub ppid: u32,
    pub uid: u32,
    pub gid: u32,
    pub priority: u32,
    pub state: u32,
    pub cpu_time: u64,
    pub memory_used: u64,
}

// File information
pub struct FileStat {
    pub size: u64,
    pub blocks: u64,
    pub blksize: u64,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub nlink: u32,
    pub mtime: u64,
    pub ctime: u64,
    pub atime: u64,
}
Versioning
ABI Version Check
Applications should check the ABI version:

rust
let version = get_abi_version();
assert!(version.major == 1, "Unsupported ABI version");
Backward Compatibility
Minor updates: Applications continue to work

Major updates: Applications may need to be recompiled or updated

Building
Build the ABI crate
bash
cargo build --package syro-abi --target x86_64-unknown-syro
Build with serialization
bash
cargo build --package syro-abi --features serde
Build with std support
bash
cargo build --package syro-abi --features std
Testing
Run ABI tests
bash
cargo test --package syro-abi
Validate ABI stability
bash
cargo test --package syro-abi --test abi_stability
Usage
In the Kernel
rust
use syro_abi::syscall::{SyscallNumber, SyscallContext};
use syro_abi::ipc::{Message, Channel};
use syro_abi::fs::{FileStat, OpenFlags};
In User Applications
rust
use syro_abi::syscall::syscall;
use syro_abi::error::Errno;
use syro_abi::types::{Pid, Uid};

// System call wrapper
fn getpid() -> Pid {
    syscall(SyscallNumber::ProcessGetPid, &[])
}

// IPC communication
fn send_message(channel_id: u64, message: &Message) -> Result<(), Errno> {
    let args = [channel_id, message.as_ptr(), message.len()];
    syscall(SyscallNumber::IpcChannelSend, &args)
}
Documentation
API-STABILITY.md - Stability policy

OWNERS - Maintainers

CHANGELOG.md - Version history

License
Apache-2.0 OR MIT

text

## `abi/syro-abi/OWNERS`

```markdown
# Syro OS ABI Maintainers

## Core Maintainers

| Name | GitHub | Role | Contact |
|------|--------|------|---------|
| Aldane Hutchinson | @aldane | Project Owner | aldane@syro-os.org |
| Syro OS Team | @syro-os | Team | team@syro-os.org |

## Subsystem Maintainers

### System Calls
- @aldane - Primary
- @kernel-dev - Secondary

### IPC Protocol
- @ipc-dev - Primary
- @system-dev - Secondary

### Data Structures
- @core-dev - Primary
- @syscall-dev - Secondary

### ABI Stability
- @stability-dev - Primary
- @test-dev - Secondary

## Responsibilities

### Core Maintainers
- Define ABI version and stability policy
- Review all ABI changes
- Maintain backward compatibility
- Approve major version releases

### Subsystem Maintainers
- Maintain their subsystem's ABI
- Review changes within their area
- Ensure API stability
- Write tests for changes

### Review Requirements

- **Patch changes**: One subsystem maintainer approval
- **Minor changes**: Two subsystem maintainer approvals
- **Major changes**: Core maintainer approval + team consensus
- **Breaking changes**: Project owner approval

## Contact

- **Security Issues**: security@syro-os.org
- **Technical Questions**: abi@syro-os.org
- **General Questions**: discuss@syro-os.org

## Meeting Schedule

- **Weekly**: ABI review - Tuesday 14:00 UTC
- **Monthly**: ABI planning - First Thursday 14:00 UTC

## Decision Process

1. Create an issue with the proposed change
2. Tag relevant maintainers
3. Wait 24 hours for initial feedback
4. After discussion, create a PR
5. PR requires approval as per review requirements
6. Merge after CI passes

## Emergency Changes

For critical security fixes:
1. Create a PR with the fix
2. Tag all core maintainers
3. After 2 approvals, expedited review
4. Immediate release