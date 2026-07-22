//! Translation catalog and formatting errors.

use std::fmt;

/// An error raised while loading or formatting a translation.
#[derive(Debug)]
pub enum I18nError {
    /// Catalog data is malformed, oversized, or not UTF-8.
    InvalidCatalog(String),
    /// A translation parameter required by the source string is absent.
    MissingPlaceholder(String),
    /// A translation supplied a parameter not present in the source string.
    UnknownPlaceholder(String),
    /// A source or translation contains an invalid placeholder expression.
    MalformedPlaceholder(String),
    /// A catalog file operation failed.
    Io(std::io::Error),
}

impl fmt::Display for I18nError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCatalog(message) => write!(formatter, "invalid translation catalog: {message}"),
            Self::MissingPlaceholder(name) => write!(formatter, "missing translation placeholder: {name}"),
            Self::UnknownPlaceholder(name) => write!(formatter, "unknown translation placeholder: {name}"),
            Self::MalformedPlaceholder(value) => write!(formatter, "malformed translation placeholder: {value}"),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for I18nError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { Self::Io(error) => Some(error), _ => None }
    }
}

impl From<std::io::Error> for I18nError {
    fn from(error: std::io::Error) -> Self { Self::Io(error) }
}
