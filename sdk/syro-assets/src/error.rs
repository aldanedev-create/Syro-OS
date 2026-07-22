//! Errors emitted while resolving Syro assets.

use std::fmt;
use std::io;

/// An error raised by the asset manifest or provider.
#[derive(Debug)]
pub enum AssetError {
    /// An identifier does not use the Syro logical-ID format.
    InvalidId(String),
    /// A manifest line is invalid.
    InvalidManifest { line: usize, message: String },
    /// Two manifest entries use the same logical identifier.
    DuplicateId(String),
    /// Two manifest sections use the same name.
    DuplicateSection(String),
    /// A manifest path is absolute or leaves the asset root.
    InvalidPath(String),
    /// An asset does not exist in the manifest.
    MissingAsset(String),
    /// An asset has a different kind than the caller requested.
    WrongKind { id: String, expected: &'static str },
    /// The provider cannot decode or package this file format.
    UnsupportedFormat(String),
    /// A theme definition is incomplete or invalid.
    Theme(String),
    /// An I/O operation failed.
    Io(io::Error),
}

impl fmt::Display for AssetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId(id) => write!(formatter, "invalid Syro asset identifier: {id}"),
            Self::InvalidManifest { line, message } => {
                write!(formatter, "invalid asset manifest at line {line}: {message}")
            }
            Self::DuplicateId(id) => write!(formatter, "duplicate asset identifier: {id}"),
            Self::DuplicateSection(section) => write!(formatter, "duplicate asset section: {section}"),
            Self::InvalidPath(path) => write!(formatter, "asset path escapes the asset root: {path}"),
            Self::MissingAsset(id) => write!(formatter, "asset is not declared: {id}"),
            Self::WrongKind { id, expected } => {
                write!(formatter, "asset {id} is not a {expected}")
            }
            Self::UnsupportedFormat(format) => write!(formatter, "unsupported asset format: {format}"),
            Self::Theme(message) => write!(formatter, "invalid theme: {message}"),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for AssetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for AssetError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
