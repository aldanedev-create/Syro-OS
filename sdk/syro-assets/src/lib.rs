//! Stable logical access to Syro OS artwork, themes, fonts, and sound data.
//!
//! The provider deliberately returns encoded bytes. Rendering and audio decoder
//! selection remain responsibilities of the compositor and audio service.

#![forbid(unsafe_code)]

use std::sync::Arc;

mod asset;
mod cache;
mod error;
mod icon;
mod image;
mod path;
mod sound;
mod theme;
pub mod runtime;

pub use asset::{AssetEntry, AssetId, AssetKind, AssetManifest, FilesystemAssetProvider, ThemeId};
pub use error::AssetError;
pub use icon::{Icon, IconSize};
pub use image::ImageAsset;
pub use sound::SoundAsset;
pub use theme::{Color, SpacingScale, SyroTheme};
pub use syro_assets_core::{ASSET_BROWSER_ICON, ASSET_EDITOR_ICON, ASSET_FILE_ICON, ASSET_FOLDER_ICON, ASSET_HOME_ICON, ASSET_TERMINAL_ICON, ASSET_WALLPAPER_DEFAULT, THEME_HIGH_CONTRAST, AssetId as CoreAssetId, ThemeData};

/// Raw encoded data returned by an asset provider.
#[derive(Clone, Debug)]
pub struct AssetBytes {
    /// IANA-style media type inferred from a validated filename extension.
    pub media_type: &'static str,
    /// Immutable source bytes.
    pub bytes: Arc<[u8]>,
}

/// A validated logical asset source.
pub trait AssetProvider {
    /// Loads source bytes for any declared asset.
    fn load_bytes(&self, id: &AssetId) -> Result<AssetBytes, AssetError>;
    /// Loads an icon declaration and its source bytes.
    fn load_icon(&self, id: &AssetId, size: IconSize) -> Result<Icon, AssetError>;
    /// Loads and parses a declared theme definition.
    fn load_theme(&self, id: &ThemeId) -> Result<SyroTheme, AssetError>;
    /// Loads encoded sound data for the audio service.
    fn load_sound(&self, id: &AssetId) -> Result<SoundAsset, AssetError>;
}
