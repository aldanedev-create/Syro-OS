//! Asset identifiers, manifest parsing, and filesystem provider implementation.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::cache::{shared, AssetCache};
use crate::path::checked_asset_path;
use crate::{AssetBytes, AssetError, AssetProvider, Icon, IconSize, SoundAsset, SyroTheme, ThemeId};

/// A stable logical identifier, such as `syro.icon.terminal`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AssetId(String);

impl AssetId {
    /// Validates and creates a Syro logical asset identifier.
    pub fn new(id: impl Into<String>) -> Result<Self, AssetError> {
        let id = id.into();
        let valid_character = |character: char| character.is_ascii_lowercase() || character.is_ascii_digit() || matches!(character, '.' | '-' | '_');
        if !id.starts_with("syro.") || id.len() <= "syro.".len() || !id.chars().all(valid_character) {
            return Err(AssetError::InvalidId(id));
        }
        Ok(Self(id))
    }

    /// Returns the identifier text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for AssetId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

/// A validated theme identifier.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ThemeId(AssetId);

impl ThemeId {
    /// Creates an identifier reserved for a Syro theme.
    pub fn new(id: impl Into<String>) -> Result<Self, AssetError> {
        let id = AssetId::new(id)?;
        if !id.as_str().starts_with("syro.theme.") {
            return Err(AssetError::InvalidId(id.to_string()));
        }
        Ok(Self(id))
    }

    /// Returns the underlying logical asset identifier.
    pub fn as_asset_id(&self) -> &AssetId {
        &self.0
    }
}

/// A supported packaged asset class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssetKind {
    /// Application or system icon.
    Icon,
    /// Desktop or system wallpaper.
    Wallpaper,
    /// Theme definition.
    Theme,
    /// Encoded sound.
    Sound,
    /// Font file.
    Font,
}

impl AssetKind {
    fn from_section(section: &str) -> Option<Self> {
        match section {
            "icons" => Some(Self::Icon),
            "wallpapers" => Some(Self::Wallpaper),
            "themes" => Some(Self::Theme),
            "sounds" => Some(Self::Sound),
            "fonts" => Some(Self::Font),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Icon => "icon",
            Self::Wallpaper => "wallpaper",
            Self::Theme => "theme",
            Self::Sound => "sound",
            Self::Font => "font",
        }
    }
}

/// A resolved manifest entry.
#[derive(Clone, Debug)]
pub struct AssetEntry {
    /// Stable logical identifier.
    pub id: AssetId,
    /// Asset category.
    pub kind: AssetKind,
    /// Path relative to the asset root.
    pub path: PathBuf,
    /// License or `unknown; verification required` when provenance is incomplete.
    pub license: String,
}

/// Parsed asset manifest.
#[derive(Clone, Debug)]
pub struct AssetManifest {
    root: PathBuf,
    entries: BTreeMap<AssetId, AssetEntry>,
}

impl AssetManifest {
    /// Reads and validates a manifest located under an asset root.
    pub fn load(root: impl Into<PathBuf>, manifest_path: impl AsRef<Path>) -> Result<Self, AssetError> {
        let root = root.into();
        let text = fs::read_to_string(manifest_path)?;
        Self::parse(root, &text)
    }

    /// Parses a deliberately small, strict TOML subset used by `assets/assets.toml`.
    pub fn parse(root: impl Into<PathBuf>, text: &str) -> Result<Self, AssetError> {
        let root = root.into();
        let mut entries = BTreeMap::new();
        let mut sections = BTreeSet::new();
        let mut pending: Option<PendingEntry> = None;

        let commit = |pending: Option<PendingEntry>, entries: &mut BTreeMap<AssetId, AssetEntry>, sections: &mut BTreeSet<String>| -> Result<(), AssetError> {
            let Some(entry) = pending else { return Ok(()); };
            if !sections.insert(entry.section.clone()) {
                return Err(AssetError::DuplicateSection(entry.section));
            }
            let id = AssetId::new(entry.id.ok_or_else(|| AssetError::InvalidManifest { line: entry.line, message: "missing id".to_owned() })?)?;
            let path = entry.path.ok_or_else(|| AssetError::InvalidManifest { line: entry.line, message: "missing path".to_owned() })?;
            let license = entry.license.ok_or_else(|| AssetError::InvalidManifest { line: entry.line, message: "missing license".to_owned() })?;
            let checked = checked_asset_path(&root, &path)?;
            if !checked.is_file() {
                return Err(AssetError::MissingAsset(path));
            }
            let manifest_entry = AssetEntry { id: id.clone(), kind: entry.kind, path: PathBuf::from(path), license };
            if entries.insert(id.clone(), manifest_entry).is_some() {
                return Err(AssetError::DuplicateId(id.to_string()));
            }
            Ok(())
        };

        for (index, raw_line) in text.lines().enumerate() {
            let line_number = index + 1;
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                commit(pending.take(), &mut entries, &mut sections)?;
                let table = &line[1..line.len() - 1];
                let Some((kind, name)) = table.split_once('.') else {
                    return Err(AssetError::InvalidManifest { line: line_number, message: "expected a kind.name section".to_owned() });
                };
                let kind = AssetKind::from_section(kind).ok_or_else(|| AssetError::InvalidManifest { line: line_number, message: format!("unknown asset kind {kind}") })?;
                if name.is_empty() || name.contains('.') {
                    return Err(AssetError::InvalidManifest { line: line_number, message: "invalid asset table name".to_owned() });
                }
                pending = Some(PendingEntry { section: table.to_owned(), line: line_number, kind, id: None, path: None, license: None });
                continue;
            }
            let Some(entry) = pending.as_mut() else {
                return Err(AssetError::InvalidManifest { line: line_number, message: "asset fields must be inside an asset table".to_owned() });
            };
            let Some((raw_key, raw_value)) = line.split_once('=') else {
                return Err(AssetError::InvalidManifest { line: line_number, message: "expected key = value".to_owned() });
            };
            let value = quoted_value(raw_value.trim(), line_number)?;
            match raw_key.trim() {
                "id" => entry.id = Some(value),
                "path" => entry.path = Some(value),
                "license" => entry.license = Some(value),
                key => return Err(AssetError::InvalidManifest { line: line_number, message: format!("unsupported field {key}") }),
            }
        }
        commit(pending, &mut entries, &mut sections)?;
        Ok(Self { root, entries })
    }

    /// Returns an entry for a logical identifier.
    pub fn get(&self, id: &AssetId) -> Option<&AssetEntry> {
        self.entries.get(id)
    }

    /// Returns every manifest entry in stable identifier order.
    pub fn entries(&self) -> impl Iterator<Item = &AssetEntry> {
        self.entries.values()
    }

    /// Returns the root used for safe path resolution.
    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[derive(Debug)]
struct PendingEntry {
    section: String,
    line: usize,
    kind: AssetKind,
    id: Option<String>,
    path: Option<String>,
    license: Option<String>,
}

fn quoted_value(value: &str, line: usize) -> Result<String, AssetError> {
    if value.len() < 2 || !value.starts_with('"') || !value.ends_with('"') {
        return Err(AssetError::InvalidManifest { line, message: "values must be quoted strings".to_owned() });
    }
    let value = &value[1..value.len() - 1];
    if value.contains('"') || value.contains('\\') {
        return Err(AssetError::InvalidManifest { line, message: "escaped values are not supported".to_owned() });
    }
    Ok(value.to_owned())
}

/// Filesystem-backed provider for a validated immutable asset manifest.
pub struct FilesystemAssetProvider {
    manifest: AssetManifest,
    cache: AssetCache,
}

impl FilesystemAssetProvider {
    /// Creates a provider from an already validated manifest.
    pub fn new(manifest: AssetManifest) -> Self {
        Self { manifest, cache: AssetCache::default() }
    }

    /// Reads `assets.toml` from an asset root and creates a provider.
    pub fn from_asset_root(root: impl Into<PathBuf>) -> Result<Self, AssetError> {
        let root = root.into();
        let manifest = AssetManifest::load(&root, root.join("assets.toml"))?;
        Ok(Self::new(manifest))
    }

    /// Exposes the validated manifest to packagers and diagnostics.
    pub fn manifest(&self) -> &AssetManifest {
        &self.manifest
    }

    fn entry(&self, id: &AssetId, expected: AssetKind) -> Result<&AssetEntry, AssetError> {
        let entry = self.manifest.get(id).ok_or_else(|| AssetError::MissingAsset(id.to_string()))?;
        if entry.kind != expected {
            return Err(AssetError::WrongKind { id: id.to_string(), expected: expected.label() });
        }
        Ok(entry)
    }
}

impl AssetProvider for FilesystemAssetProvider {
    fn load_bytes(&self, id: &AssetId) -> Result<AssetBytes, AssetError> {
        if let Some(bytes) = self.cache.get(id) {
            return Ok(bytes);
        }
        let entry = self.manifest.get(id).ok_or_else(|| AssetError::MissingAsset(id.to_string()))?;
        let path = checked_asset_path(self.manifest.root(), entry.path.to_string_lossy().as_ref())?;
        let media_type = media_type(&path)?;
        let bytes = AssetBytes { media_type, bytes: shared(fs::read(path)?) };
        self.cache.insert(id.clone(), bytes.clone());
        Ok(bytes)
    }

    fn load_icon(&self, id: &AssetId, size: IconSize) -> Result<Icon, AssetError> {
        self.entry(id, AssetKind::Icon)?;
        let bytes = self.load_bytes(id)?;
        Ok(Icon { id: id.clone(), requested_size: size, media_type: bytes.media_type, bytes: bytes.bytes })
    }

    fn load_theme(&self, id: &ThemeId) -> Result<SyroTheme, AssetError> {
        let id = id.as_asset_id();
        self.entry(id, AssetKind::Theme)?;
        let bytes = self.load_bytes(id)?;
        if bytes.media_type != "text/x-toml" {
            return Err(AssetError::UnsupportedFormat(bytes.media_type.to_owned()));
        }
        let text = std::str::from_utf8(&bytes.bytes).map_err(|_| AssetError::Theme("theme is not UTF-8".to_owned()))?;
        SyroTheme::from_toml(text)
    }

    fn load_sound(&self, id: &AssetId) -> Result<SoundAsset, AssetError> {
        self.entry(id, AssetKind::Sound)?;
        let bytes = self.load_bytes(id)?;
        Ok(SoundAsset { id: id.clone(), media_type: bytes.media_type, bytes: bytes.bytes })
    }
}

fn media_type(path: &Path) -> Result<&'static str, AssetError> {
    match path.extension().and_then(|extension| extension.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("png") => Ok("image/png"),
        Some("jpg" | "jpeg") => Ok("image/jpeg"),
        Some("svg") => Ok("image/svg+xml"),
        Some("toml") => Ok("text/x-toml"),
        Some("mp3") => Ok("audio/mpeg"),
        Some("ogg") => Ok("audio/ogg"),
        Some("wav") => Ok("audio/wav"),
        Some("ttf") => Ok("font/ttf"),
        Some("otf") => Ok("font/otf"),
        _ => Err(AssetError::UnsupportedFormat(path.display().to_string())),
    }
}
