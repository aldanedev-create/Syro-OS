//! Catalog loading helpers for the localization service.

use std::fs;
use std::path::Path;

use syro_i18n::{Catalog, I18nError};

/// Load a gettext catalog from a `.po` or `.mo` file.
pub fn load_catalog(path: &Path) -> Result<Catalog, I18nError> {
    let bytes = fs::read(path).map_err(I18nError::Io)?;
    match path.extension().and_then(|value| value.to_str()) {
        Some("po") => {
            let text = std::str::from_utf8(&bytes).map_err(|err| I18nError::Catalog(err.to_string()))?;
            Catalog::from_po(text)
        }
        Some("mo") => Catalog::from_mo(&bytes),
        Some(ext) => Err(I18nError::Catalog(format!("unsupported catalog extension: {ext}"))),
        None => Err(I18nError::Catalog("catalog path has no extension".to_string())),
    }
}
