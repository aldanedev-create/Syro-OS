//! Syro-owned system and user locale configuration locations.

use std::path::{Path, PathBuf};

use crate::{LocaleError, LocaleSettings, LocaleSource};

/// Canonical system-wide locale configuration path in a Syro installation.
pub const SYSTEM_LOCALE_PATH: &str = "/etc/syro/locale.toml";

/// Returns the canonical user locale configuration path beneath a supplied home directory.
pub fn user_locale_path(home_directory: &Path) -> PathBuf {
    home_directory.join(".config").join("syro").join("locale.toml")
}

/// A filesystem source that does not use environment variables or host locale APIs.
#[derive(Clone, Debug)]
pub struct FileLocaleSource {
    path: PathBuf,
}

impl FileLocaleSource {
    /// Creates a source for an explicitly selected configuration path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the path represented by this source.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl LocaleSource for FileLocaleSource {
    fn load(&self) -> Result<Option<LocaleSettings>, LocaleError> {
        if !self.path.is_file() {
            return Ok(None);
        }
        LocaleSettings::load(&self.path).map(Some)
    }
}
