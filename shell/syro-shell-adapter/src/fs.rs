//! Filesystem operations for the Syro OS shell adapter
//!
//! This module implements filesystem operations for Ion on Syro OS,
//! mapping Ion's filesystem expectations to Syro OS VFS calls.

use crate::{ShellResult, ShellError, env};
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use syro_abi::{OpenFlags, FileType, FilePermissions};

/// Filesystem adapter
pub struct SyroFs;

impl SyroFs {
    /// Create a new filesystem adapter
    pub const fn new() -> Self {
        Self
    }

    /// Initialize the filesystem adapter
    pub fn init(&self) -> ShellResult<()> {
        log::debug!("Filesystem adapter initialized");
        Ok(())
    }

    /// Shutdown the filesystem adapter
    pub fn shutdown(&self) {
        log::debug!("Filesystem adapter shutdown");
    }

    /// Open a file
    pub fn open(&self, path: &str, flags: OpenFlags) -> ShellResult<i32> {
        syro_std::fs::open(path, flags)
            .map_err(|_| ShellError::FsError)
    }

    /// Close a file
    pub fn close(&self, fd: i32) -> ShellResult<()> {
        syro_std::fs::close(fd)
            .map_err(|_| ShellError::FsError)
    }

    /// Read from a file
    pub fn read(&self, fd: i32, buffer: &mut [u8]) -> ShellResult<usize> {
        syro_std::fs::read(fd, buffer)
            .map_err(|_| ShellError::FsError)
    }

    /// Write to a file
    pub fn write(&self, fd: i32, buffer: &[u8]) -> ShellResult<usize> {
        syro_std::fs::write(fd, buffer)
            .map_err(|_| ShellError::FsError)
    }

    /// Seek in a file
    pub fn seek(&self, fd: i32, offset: i64, whence: u32) -> ShellResult<u64> {
        syro_std::fs::seek(fd, offset, whence)
            .map_err(|_| ShellError::FsError)
    }

    /// Get file metadata
    pub fn stat(&self, path: &str) -> ShellResult<FileMetadata> {
        let fd = self.open(path, OpenFlags::READ)?;
        let stat = syro_std::fs::stat(fd)
            .map_err(|_| ShellError::FsError)?;
        self.close(fd)?;

        Ok(FileMetadata {
            size: stat.size,
            file_type: FileType::from_abi(stat.file_type),
            permissions: stat.permissions,
            uid: stat.uid,
            gid: stat.gid,
            nlink: stat.nlink,
            mtime: stat.mtime,
            atime: stat.atime,
            ctime: stat.ctime,
        })
    }

    /// Get file metadata by file descriptor
    pub fn fstat(&self, fd: i32) -> ShellResult<FileMetadata> {
        let stat = syro_std::fs::stat(fd)
            .map_err(|_| ShellError::FsError)?;

        Ok(FileMetadata {
            size: stat.size,
            file_type: FileType::from_abi(stat.file_type),
            permissions: stat.permissions,
            uid: stat.uid,
            gid: stat.gid,
            nlink: stat.nlink,
            mtime: stat.mtime,
            atime: stat.atime,
            ctime: stat.ctime,
        })
    }

    /// Create a directory
    pub fn mkdir(&self, path: &str, mode: u32) -> ShellResult<()> {
        syro_std::fs::mkdir(path, mode)
            .map_err(|_| ShellError::FsError)
    }

    /// Remove a directory
    pub fn rmdir(&self, path: &str) -> ShellResult<()> {
        syro_std::fs::rmdir(path)
            .map_err(|_| ShellError::FsError)
    }

    /// Unlink (delete) a file
    pub fn unlink(&self, path: &str) -> ShellResult<()> {
        syro_std::fs::unlink(path)
            .map_err(|_| ShellError::FsError)
    }

    /// Rename a file
    pub fn rename(&self, old_path: &str, new_path: &str) -> ShellResult<()> {
        syro_std::fs::rename(old_path, new_path)
            .map_err(|_| ShellError::FsError)
    }

    /// Change file permissions
    pub fn chmod(&self, path: &str, mode: u32) -> ShellResult<()> {
        syro_std::fs::chmod(path, mode)
            .map_err(|_| ShellError::FsError)
    }

    /// Change file ownership
    pub fn chown(&self, path: &str, uid: u32, gid: u32) -> ShellResult<()> {
        syro_std::fs::chown(path, uid, gid)
            .map_err(|_| ShellError::FsError)
    }

    /// Read directory entries
    pub fn read_dir(&self, path: &str) -> ShellResult<Vec<DirEntry>> {
        let entries = syro_std::fs::read_dir(path)
            .map_err(|_| ShellError::FsError)?;

        let mut dir_entries = Vec::new();
        for name in entries {
            let full_path = if path == "/" {
                format!("/{}", name)
            } else {
                format!("{}/{}", path, name)
            };

            let metadata = self.stat(&full_path).ok();
            dir_entries.push(DirEntry {
                name,
                file_type: metadata.map(|m| m.file_type),
                size: metadata.map(|m| m.size),
            });
        }

        Ok(dir_entries)
    }

    /// Check if a file exists
    pub fn exists(&self, path: &str) -> bool {
        syro_std::fs::exists(path)
    }

    /// Resolve a path (expand ~, resolve symlinks, etc.)
    pub fn resolve_path(&self, path: &str) -> ShellResult<String> {
        if path == "~" || path == "~/" {
            return Ok(env().home());
        }

        if path.starts_with("~/") {
            return Ok(format!("{}/{}", env().home(), &path[2..]));
        }

        if path.starts_with('/') {
            return Ok(path.to_string());
        }

        // Relative path - resolve from current directory
        let cwd = env().cwd();
        if cwd == "/" {
            Ok(format!("/{}", path))
        } else {
            Ok(format!("{}/{}", cwd, path))
        }
    }

    /// Get the absolute path
    pub fn absolute_path(&self, path: &str) -> ShellResult<String> {
        self.resolve_path(path)
    }

    /// Get the directory name of a path
    pub fn dirname(&self, path: &str) -> String {
        if let Some(last_slash) = path.rfind('/') {
            if last_slash == 0 {
                "/".to_string()
            } else {
                path[..last_slash].to_string()
            }
        } else {
            ".".to_string()
        }
    }

    /// Get the base name of a path
    pub fn basename(&self, path: &str) -> String {
        if let Some(last_slash) = path.rfind('/') {
            path[last_slash + 1..].to_string()
        } else {
            path.to_string()
        }
    }

    /// Check if a path is a directory
    pub fn is_dir(&self, path: &str) -> bool {
        self.stat(path)
            .map(|m| m.file_type == FileType::Directory)
            .unwrap_or(false)
    }

    /// Check if a path is a regular file
    pub fn is_file(&self, path: &str) -> bool {
        self.stat(path)
            .map(|m| m.file_type == FileType::Regular)
            .unwrap_or(false)
    }
}

/// File metadata
#[derive(Debug, Clone)]
pub struct FileMetadata {
    /// File size in bytes
    pub size: u64,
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
    /// Access time
    pub atime: u64,
    /// Creation time
    pub ctime: u64,
}

/// Directory entry
#[derive(Debug, Clone)]
pub struct DirEntry {
    /// Entry name
    pub name: String,
    /// File type (if available)
    pub file_type: Option<FileType>,
    /// File size (if available)
    pub size: Option<u64>,
}

/// File type conversion
pub mod file_type {
    use super::FileType;
    use syro_abi::FileType as AbiFileType;

    /// Convert from ABI file type
    pub fn from_abi(ft: AbiFileType) -> FileType {
        match ft {
            AbiFileType::Regular => FileType::Regular,
            AbiFileType::Directory => FileType::Directory,
            AbiFileType::CharDevice => FileType::CharDevice,
            AbiFileType::BlockDevice => FileType::BlockDevice,
            AbiFileType::Fifo => FileType::Fifo,
            AbiFileType::Socket => FileType::Socket,
            AbiFileType::Symlink => FileType::Symlink,
            AbiFileType::Special => FileType::Special,
        }
    }

    /// Convert to ABI file type
    pub fn to_abi(ft: FileType) -> AbiFileType {
        match ft {
            FileType::Regular => AbiFileType::Regular,
            FileType::Directory => AbiFileType::Directory,
            FileType::CharDevice => AbiFileType::CharDevice,
            FileType::BlockDevice => AbiFileType::BlockDevice,
            FileType::Fifo => AbiFileType::Fifo,
            FileType::Socket => AbiFileType::Socket,
            FileType::Symlink => AbiFileType::Symlink,
            FileType::Special => AbiFileType::Special,
        }
    }
}

/// File type (wrapper for ABI)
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
    /// Symbolic link
    Symlink,
    /// Special file
    Special,
}

/// Global filesystem adapter
static FS_ADAPTER: SyroFs = SyroFs::new();

/// Initialize the filesystem adapter
pub fn init() -> ShellResult<()> {
    FS_ADAPTER.init()
}

/// Shutdown the filesystem adapter
pub fn shutdown() {
    FS_ADAPTER.shutdown()
}

/// Get the global filesystem adapter
pub fn fs() -> &'static SyroFs {
    &FS_ADAPTER
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_resolution() {
        let fs = SyroFs::new();
        env().set_home("/home/user");

        assert_eq!(fs.resolve_path("~").unwrap(), "/home/user");
        assert_eq!(fs.resolve_path("~/test").unwrap(), "/home/user/test");
        assert_eq!(fs.resolve_path("/test").unwrap(), "/test");
    }

    #[test]
    fn test_dirname_basename() {
        let fs = SyroFs::new();

        assert_eq!(fs.dirname("/a/b/c"), "/a/b");
        assert_eq!(fs.dirname("/a/b"), "/a");
        assert_eq!(fs.dirname("/a"), "/");
        assert_eq!(fs.dirname("file.txt"), ".");

        assert_eq!(fs.basename("/a/b/c"), "c");
        assert_eq!(fs.basename("/a/b"), "b");
        assert_eq!(fs.basename("/a"), "a");
        assert_eq!(fs.basename("file.txt"), "file.txt");
    }
}