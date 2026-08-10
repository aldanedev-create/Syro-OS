use syro_assets_core::{ASSET_BROWSER_ICON, AssetId, ThemeData, THEME_HIGH_CONTRAST};
use syro_fs::file::File;
use syro_fs::file::FileMode;

/// Load an asset blob from the packaged filesystem image.
pub fn load_bytes(id: AssetId) -> Option<Vec<u8>> {
    let path = match id.as_str() {
        "syro.icon.browser" => "/system/share/assets/icons/browser.png",
        "syro.icon.terminal" => "/system/share/assets/icons/terminal.png",
        "syro.icon.editor" => "/system/share/assets/icons/text-editor.png",
        "syro.icon.home" => "/system/share/assets/icons/home folder.jpg",
        "syro.icon.folder" => "/system/share/assets/icons/folder.png",
        "syro.icon.file" => "/system/share/assets/icons/file.png",
        "syro.wallpaper.default" => "/system/share/assets/wallpapers/sam-ferrara-dKJXkKCF2D8-unsplash.jpg",
        "syro.theme.high-contrast" => "/system/share/assets/themes/high-contrast.toml",
        _ => return None,
    };

    let file = File::open(path, FileMode::READ).ok()?;
    let bytes = file.read_all().ok()?;
    Some(bytes)
}

/// Load a small fixed-size theme definition from the packaged theme file.
pub fn load_theme() -> ThemeData {
    if let Some(bytes) = load_bytes(THEME_HIGH_CONTRAST) {
        if let Some(theme) = ThemeData::from_toml_bytes(&bytes) {
            return theme;
        }
    }
    ThemeData::default()
}
