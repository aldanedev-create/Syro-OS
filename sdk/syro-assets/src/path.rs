//! Safe asset-root path handling.

use std::path::{Component, Path, PathBuf};

use crate::AssetError;

/// Join a manifest path to an asset root without permitting path traversal.
pub fn checked_asset_path(root: &Path, manifest_path: &str) -> Result<PathBuf, AssetError> {
    let relative = Path::new(manifest_path);
    if !relative.is_relative() || manifest_path.is_empty() {
        return Err(AssetError::InvalidPath(manifest_path.to_owned()));
    }

    for component in relative.components() {
        if !matches!(component, Component::Normal(_)) {
            return Err(AssetError::InvalidPath(manifest_path.to_owned()));
        }
    }

    Ok(root.join(relative))
}
