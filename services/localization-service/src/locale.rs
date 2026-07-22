//! Syro locale-file loading helpers.

use std::path::Path;

use syro_locale::{LocaleError, LocaleSettings, LocaleSource};

/// Load locale settings from a TOML file.
pub fn load_locale_file(path: &Path) -> Result<LocaleSettings, LocaleError> {
    LocaleSettings::load(path)
}

/// Locale source backed by a concrete file path.
#[derive(Clone, Debug)]
pub struct FileLocaleSource {
    path: std::path::PathBuf,
}

impl FileLocaleSource {
    /// Create a source from a file path.
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl LocaleSource for FileLocaleSource {
    fn load_locale(&self) -> Option<LocaleSettings> {
        load_locale_file(&self.path).ok()
    }
}
