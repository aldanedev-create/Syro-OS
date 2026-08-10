//! Syro OS System Call Interface
//!
//! This crate provides safe Rust bindings for the Syro OS system call interface.
//! It allows user-space applications to interact with the kernel.
//!
//! # Overview
//!
//! The system call interface allows user-space applications to request
//! services from the kernel. This crate provides both low-level and
//! high-level bindings.
//!
//! # Examples
//!
//! ## Getting the Process ID
//!
//! ```rust
//! use syro_syscall::user;
//!
//! let pid = user::getpid().unwrap();
//! println!("Current PID: {}", pid);
//! ```
//!
//! ## Opening and Reading a File
//!
//! ```rust
//! use syro_syscall::user::{self, OpenFlags};
//!
//! let fd = user::open("/tmp/test.txt", OpenFlags::READ).unwrap();
//! let mut buffer = [0u8; 1024];
//! let bytes = user::read(fd, &mut buffer).unwrap();
//! user::close(fd).unwrap();
//! ```

#![no_std]
#![feature(never_type)]
#![deny(missing_docs)]
#![allow(unsafe_code)]
#![allow(clippy::module_name_repetitions)]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[cfg(not(feature = "std"))]
extern crate core as std;

// Re-export ABI types
pub use syro_abi::{
    Errno, Result,
    Handle, HandleType, HandlePermissions,
    IpcFlags, IpcPriority,
    Pid, Tid, Uid, Gid,
    ProcessState, ProcessPriority,
    FileType, FilePermissions, OpenFlags,
    SocketAddress, AddressFamily, SocketType,
    SecurityLevel, SecurityContext,
    AbiVersion, AbiFeatures,
};

/// System call numbers
pub mod numbers;

/// User-space system call bindings
pub mod user;

/// System call argument type
pub type SyscallArg = usize;

/// System call result type
pub type SyscallRet = usize;

/// Perform a system call
///
/// # Safety
///
/// This function is unsafe because it makes a raw system call.
/// The caller must ensure that the arguments are valid and that
/// the system call number is correct.
#[inline(always)]
pub unsafe fn syscall_internal(
    num: numbers::SyscallNumber,
    arg0: SyscallArg,
    arg1: SyscallArg,
    arg2: SyscallArg,
    arg3: SyscallArg,
    arg4: SyscallArg,
    arg5: SyscallArg,
) -> SyscallRet {
    // Architecture-specific system call implementation
    #[cfg(target_arch = "x86_64")]
    {
        let ret: SyscallRet;
        core::arch::asm!(
            "syscall",
            inlateout("rax") num.as_usize() => ret,
            in("rdi") arg0,
            in("rsi") arg1,
            in("rdx") arg2,
            in("r10") arg3,
            in("r8") arg4,
            in("r9") arg5,
            options(nostack)
        );
        ret
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        // Unsupported architecture - return error
        0
    }
}

/// Make a system call with up to 6 arguments
#[inline(always)]
pub fn syscall(num: numbers::SyscallNumber, args: &[SyscallArg]) -> SyscallRet {
    let a0 = args.get(0).copied().unwrap_or(0);
    let a1 = args.get(1).copied().unwrap_or(0);
    let a2 = args.get(2).copied().unwrap_or(0);
    let a3 = args.get(3).copied().unwrap_or(0);
    let a4 = args.get(4).copied().unwrap_or(0);
    let a5 = args.get(5).copied().unwrap_or(0);

    unsafe {
        syscall_internal(num, a0, a1, a2, a3, a4, a5)
    }
}

/// Check if a syscall result is an error
#[inline(always)]
pub fn is_error(ret: SyscallRet) -> bool {
    // On Syro OS, negative return values indicate errors
    (ret as i64) < 0
}

/// Convert a syscall result to a Result<usize>.
#[inline(always)]
pub fn to_result(ret: SyscallRet) -> Result<usize> {
    if is_error(ret) {
        Err(Errno::from_i32(-(ret as i32)))
    } else {
        Ok(ret)
    }
}

/// Convert a syscall result to a Result with a custom conversion.
#[inline(always)]
pub fn to_result_with<T, F>(ret: SyscallRet, f: F) -> Result<T>
where
    F: FnOnce(SyscallRet) -> T,
{
    if is_error(ret) {
        Err(Errno::from_i32(-(ret as i32)))
    } else {
        Ok(f(ret))
    }
}

/// Convert a syscall result to a Result<()>.
#[inline(always)]
pub fn to_result_unit(ret: SyscallRet) -> Result<()> {
    to_result_with(ret, |_| ())
}

/// Convert a syscall result to a Result<usize>.
#[inline(always)]
pub fn to_result_usize(ret: SyscallRet) -> Result<usize> {
    to_result_with(ret, |value| value)
}

/// Convert a syscall result to a Result<i32>.
#[inline(always)]
pub fn to_result_i32(ret: SyscallRet) -> Result<i32> {
    to_result_with(ret, |value| value as i32)
}

/// Convert a syscall result to a Result<u64>.
#[inline(always)]
pub fn to_result_u64(ret: SyscallRet) -> Result<u64> {
    to_result_with(ret, |value| value as u64)
}

/// Convert a syscall result to a Result<Pid>.
#[inline(always)]
pub fn to_result_pid(ret: SyscallRet) -> Result<Pid> {
    to_result_with(ret, |value| value as Pid)
}

/// Convert a syscall result to a Result<Tid>.
#[inline(always)]
pub fn to_result_tid(ret: SyscallRet) -> Result<Tid> {
    to_result_with(ret, |value| value as Tid)
}

/// Convert a syscall result to a Result<Uid>.
#[inline(always)]
pub fn to_result_uid(ret: SyscallRet) -> Result<Uid> {
    to_result_with(ret, |value| value as Uid)
}

/// Convert a syscall result to a Result<Gid>.
#[inline(always)]
pub fn to_result_gid(ret: SyscallRet) -> Result<Gid> {
    to_result_with(ret, |value| value as Gid)
}

/// Raw syscall result
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SyscallResult {
    /// Return value
    pub ret: SyscallRet,
    /// Error code
    pub errno: i32,
}

impl SyscallResult {
    /// Create a successful result
    pub const fn success(ret: SyscallRet) -> Self {
        Self { ret, errno: 0 }
    }

    /// Create an error result
    pub const fn error(errno: i32) -> Self {
        Self { ret: 0, errno }
    }

    /// Convert to a Result
    pub fn into_result<T>(self) -> Result<T>
    where
        T: From<SyscallRet>,
    {
        if self.errno == 0 {
            Ok(T::from(self.ret))
        } else {
            Err(Errno::from_i32(self.errno))
        }
    }

    /// Convert to a Result with a custom conversion
    pub fn into_result_with<T, F>(self, f: F) -> Result<T>
    where
        F: FnOnce(SyscallRet) -> T,
    {
        if self.errno == 0 {
            Ok(f(self.ret))
        } else {
            Err(Errno::from_i32(self.errno))
        }
    }
}

/// System call interface module
pub mod syscall {
    //! Low-level system call interface

    use super::*;
    use crate::numbers::SyscallNumber;

    /// Make a system call with no arguments
    #[inline(always)]
    pub fn syscall0(num: SyscallNumber) -> SyscallRet {
        syscall(num, &[])
    }

    /// Make a system call with 1 argument
    #[inline(always)]
    pub fn syscall1(num: SyscallNumber, arg0: SyscallArg) -> SyscallRet {
        syscall(num, &[arg0])
    }

    /// Make a system call with 2 arguments
    #[inline(always)]
    pub fn syscall2(num: SyscallNumber, arg0: SyscallArg, arg1: SyscallArg) -> SyscallRet {
        syscall(num, &[arg0, arg1])
    }

    /// Make a system call with 3 arguments
    #[inline(always)]
    pub fn syscall3(num: SyscallNumber, arg0: SyscallArg, arg1: SyscallArg, arg2: SyscallArg) -> SyscallRet {
        syscall(num, &[arg0, arg1, arg2])
    }

    /// Make a system call with 4 arguments
    #[inline(always)]
    pub fn syscall4(
        num: SyscallNumber,
        arg0: SyscallArg,
        arg1: SyscallArg,
        arg2: SyscallArg,
        arg3: SyscallArg,
    ) -> SyscallRet {
        syscall(num, &[arg0, arg1, arg2, arg3])
    }

    /// Make a system call with 5 arguments
    #[inline(always)]
    pub fn syscall5(
        num: SyscallNumber,
        arg0: SyscallArg,
        arg1: SyscallArg,
        arg2: SyscallArg,
        arg3: SyscallArg,
        arg4: SyscallArg,
    ) -> SyscallRet {
        syscall(num, &[arg0, arg1, arg2, arg3, arg4])
    }

    /// Make a system call with 6 arguments
    #[inline(always)]
    pub fn syscall6(
        num: SyscallNumber,
        arg0: SyscallArg,
        arg1: SyscallArg,
        arg2: SyscallArg,
        arg3: SyscallArg,
        arg4: SyscallArg,
        arg5: SyscallArg,
    ) -> SyscallRet {
        syscall(num, &[arg0, arg1, arg2, arg3, arg4, arg5])
    }
}

/// Process information
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    /// Process ID
    pub pid: Pid,
    /// Parent process ID
    pub ppid: Pid,
    /// Process name
    pub name: alloc::string::String,
    /// Process state
    pub state: ProcessState,
    /// Process priority
    pub priority: ProcessPriority,
    /// CPU time used
    pub cpu_time: u64,
    /// Memory used
    pub memory_used: usize,
}

impl Default for ProcessInfo {
    fn default() -> Self {
        Self {
            pid: 0,
            ppid: 0,
            name: alloc::string::String::new(),
            state: ProcessState::Ready,
            priority: ProcessPriority::Normal,
            cpu_time: 0,
            memory_used: 0,
        }
    }
}

/// File statistics
#[derive(Debug, Clone, Default)]
pub struct FileStat {
    /// File size
    pub size: u64,
    /// Number of blocks
    pub blocks: u64,
    /// Block size
    pub block_size: u64,
    /// File mode
    pub mode: u32,
    /// Owner ID
    pub uid: u32,
    /// Group ID
    pub gid: u32,
    /// Number of hard links
    pub nlink: u32,
    /// Modification time
    pub mtime: u64,
    /// Creation time
    pub ctime: u64,
    /// Access time
    pub atime: u64,
}

/// System information
#[derive(Debug, Clone, Default)]
pub struct SystemInfo {
    /// System name
    pub sysname: alloc::string::String,
    /// Node name
    pub nodename: alloc::string::String,
    /// Release version
    pub release: alloc::string::String,
    /// Version
    pub version: alloc::string::String,
    /// Machine architecture
    pub machine: alloc::string::String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syscall_result() {
        let result = SyscallResult::success(42);
        assert_eq!(result.errno, 0);
        assert_eq!(result.ret, 42);

        let result = SyscallResult::error(12);
        assert_eq!(result.errno, 12);
        assert_eq!(result.ret, 0);
    }

    #[test]
    fn test_is_error() {
        assert!(!is_error(0));
        assert!(!is_error(42));
        assert!(is_error(-1));
        assert!(is_error(-12));
    }
}