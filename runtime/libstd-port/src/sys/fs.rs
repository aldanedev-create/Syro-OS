//! Filesystem implementation for the Syro OS standard library

use crate::{StdResult, StdError};
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr;

use syro_abi::OpenFlags;
use syro_syscall::user;

/// File system initialization
pub fn init() {
    log::debug!("Filesystem initialized");
}

/// File system finalization
pub fn fini() {
    log::debug!("Filesystem finalized");
}

/// File metadata
#[derive(Debug, Clone)]
pub struct FileMetadata {
    /// File size in bytes
    pub size: u64,
    /// Number of blocks
    pub blocks: u64,
    /// Block size
    pub block_size: u64,
    /// File type
    pub file_type: FileType,
    /// Permissions
    pub permissions: u32,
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

/// File type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    /// Regular file
    Regular,
    /// Directory
    Directory,
    /// Character device
    CharDevice,
    /// Block device
    BlockDevice,
    /// FIFO (named pipe)
    Fifo,
    /// Socket
    Socket,
    /// Symlink
    Symlink,
    /// Unknown
    Unknown,
}

impl FileType {
    /// Convert from syro_abi::FileType
    pub fn from_abi(file_type: syro_abi::FileType) -> Self {
        match file_type {
            syro_abi::FileType::Regular => Self::Regular,
            syro_abi::FileType::Directory => Self::Directory,
            syro_abi::FileType::CharDevice => Self::CharDevice,
            syro_abi::FileType::BlockDevice => Self::BlockDevice,
            syro_abi::FileType::Fifo => Self::Fifo,
            syro_abi::FileType::Socket => Self::Socket,
            syro_abi::FileType::Symlink => Self::Symlink,
            syro_abi::FileType::Special => Self::Unknown,
        }
    }
}

/// Open a file
pub fn open(path: &str, flags: OpenFlags) -> StdResult<i32> {
    user::open(path, flags)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Close a file
pub fn close(fd: i32) -> StdResult<()> {
    user::close(fd)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Read from a file
pub fn read(fd: i32, buffer: &mut [u8]) -> StdResult<usize> {
    user::read(fd, buffer)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Write to a file
pub fn write(fd: i32, buffer: &[u8]) -> StdResult<usize> {
    user::write(fd, buffer)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Seek in a file
pub fn seek(fd: i32, offset: i64, whence: u32) -> StdResult<u64> {
    user::seek(fd, offset, whence)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Get file metadata
pub fn stat(fd: i32) -> StdResult<FileMetadata> {
    let stat = user::stat(fd)
        .map_err(|e| StdError::from(e.as_i32()))?;

    Ok(FileMetadata {
        size: stat.size,
        blocks: stat.blocks,
        block_size: stat.block_size,
        file_type: FileType::Regular, // TODO: Get file type from stat
        permissions: stat.mode,
        uid: stat.uid,
        gid: stat.gid,
        nlink: stat.nlink,
        mtime: stat.mtime,
        ctime: stat.ctime,
        atime: stat.atime,
    })
}

/// Truncate a file
pub fn truncate(fd: i32, size: u64) -> StdResult<()> {
    user::truncate(fd, size)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Sync a file
pub fn sync(fd: i32) -> StdResult<()> {
    user::sync(fd)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Create a directory
pub fn mkdir(path: &str, mode: u32) -> StdResult<()> {
    user::mkdir(path, mode)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Remove a directory
pub fn rmdir(path: &str) -> StdResult<()> {
    user::rmdir(path)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Unlink a file
pub fn unlink(path: &str) -> StdResult<()> {
    user::unlink(path)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Rename a file
pub fn rename(old_path: &str, new_path: &str) -> StdResult<()> {
    user::rename(old_path, new_path)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Read directory entries
pub fn read_dir(path: &str) -> StdResult<Vec<String>> {
    user::read_dir(path)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Change file permissions
pub fn chmod(path: &str, mode: u32) -> StdResult<()> {
    user::chmod(path, mode)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Change file ownership
pub fn chown(path: &str, owner: u32, group: u32) -> StdResult<()> {
    user::chown(path, owner, group)
        .map_err(|e| StdError::from(e.as_i32()))
}

/// Check if a file exists
pub fn exists(path: &str) -> bool {
    // Try to open the file
    match open(path, OpenFlags::READ) {
        Ok(fd) => {
            close(fd).ok();
            true
        }
        Err(_) => false,
    }
}

/// Read the entire contents of a file
pub fn read_to_string(path: &str) -> StdResult<String> {
    let fd = open(path, OpenFlags::READ)?;
    let metadata = stat(fd)?;
    let size = metadata.size as usize;

    let mut buffer = vec![0u8; size];

    let bytes_read = read(fd, &mut buffer)?;
    close(fd)?;

    if bytes_read < size {
        buffer.truncate(bytes_read);
    }

    Ok(String::from_utf8_lossy(&buffer).into_owned())
}

/// Write a string to a file
pub fn write_string(path: &str, contents: &str) -> StdResult<()> {
    let fd = open(path, OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::TRUNCATE)?;
    write(fd, contents.as_bytes())?;
    close(fd)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_type_conversion() {
        assert!(matches!(
            FileType::from_abi(syro_abi::FileType::Regular),
            FileType::Regular
        ));
        assert!(matches!(
            FileType::from_abi(syro_abi::FileType::Directory),
            FileType::Directory
        ));
    }
}