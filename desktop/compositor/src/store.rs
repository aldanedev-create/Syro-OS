//! Shared settings store and asset helpers for the compositor and its apps.
//!
//! User preferences live in `/disk/settings.cfg`, which is on the persistent
//! virtio-blk disk. `/etc` is rebuilt from the initrd on every boot and must
//! not be used for settings that should survive a reboot.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use syro_crt::{read_file, write_file};
use syro_gui::mix;
use syro_gui::texture::Texture;

const SETTINGS_PATH: &str = "/disk/settings.cfg";

/// Read a `key=value` setting from the persistent store.
pub fn settings_get(key: &str) -> Option<String> {
    let data = read_file(SETTINGS_PATH).ok()?;
    let text = String::from_utf8_lossy(&data);
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            // A corrupted or hand-edited store must not feed an unbounded
            // string into layout or parsing code.
            if k == key && v.len() <= 1024 && !v.contains(['\n', '\r']) {
                return Some(String::from(v));
            }
        }
    }
    None
}

/// Write a `key=value` setting, keeping all other keys intact.
pub fn settings_set(key: &str, value: &str) {
    // Keys are internal constants; reject anything that could forge a line.
    if key.is_empty() || key.len() > 64 || key.contains('=') || key.contains('\n') || value.contains('\n') {
        return;
    }
    let mut lines: Vec<String> = Vec::new();
    let mut found = false;
    if let Ok(data) = read_file(SETTINGS_PATH) {
        let text = String::from_utf8_lossy(&data);
        for line in text.lines() {
            let same = line.split_once('=').map(|(k, _)| k == key).unwrap_or(false);
            if same {
                if !found {
                    lines.push(format!("{}={}", key, value));
                    found = true;
                }
                continue;
            }
            if line.len() < 256 {
                lines.push(String::from(line));
            }
        }
    }
    if !found {
        lines.push(format!("{}={}", key, value));
    }
    let mut out = String::new();
    for line in lines {
        out.push_str(&line);
        out.push('\n');
    }
    let _ = write_file(SETTINGS_PATH, out.as_bytes());
}

/// Load wallpapers as (name, texture) pairs from the manifest.
///
/// Names and textures are pushed together so a failed texture cannot shift the
/// indices between this list and the one used by Settings.
pub fn wallpaper_assets() -> Vec<(String, Texture)> {
    let data = match read_file("/system/share/assets/assets.idx") {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&data);
    let mut out = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        let c: Vec<&str> = line.split('|').collect();
        if c.len() < 5 || c[0] != "wallpaper" {
            continue;
        }
        let path = format!("/system/share/assets/{}", c[3]);
        if let Some(tex) = Texture::load(&path) {
            out.push((String::from(c[1]), tex));
        }
    }
    out
}

/// One palette drives the shell, every window and every control.
#[derive(Clone, Copy)]
pub struct Palette {
    pub accent: u32,
    pub accent2: u32,
    pub panel: u32,
    pub panel2: u32,
    pub window: u32,
    pub title: u32,
    pub selection: u32,
    pub text: u32,
    pub dim: u32,
    pub border: u32,
    pub shadow: u32,
    pub scrim: u32,
    pub success: u32,
    pub warning: u32,
    pub danger: u32,
    pub on_accent: u32,
}

/// Parse an `RRGGBB` hex string.
pub fn parse_hex(s: &str) -> Option<u32> {
    if s.len() != 6 {
        return None;
    }
    u32::from_str_radix(s, 16).ok().map(|v| v & 0x00ff_ffff)
}

/// Build a palette for a theme name and accent colour.
///
/// The accent is the only user-controlled value; everything else is derived so
/// a theme switch recolours the shell, windows and apps in the same frame.
pub fn palette(theme: &str, accent: u32) -> Palette {
    match theme {
        "light" => Palette {
            accent,
            accent2: mix(accent, 0x10192b, 55),
            panel: 0xf2f4f8,
            panel2: 0xdde3ee,
            window: 0xfbfcfe,
            title: 0xe9eef6,
            selection: mix(accent, 0xffffff, 190),
            text: 0x1a2233,
            dim: 0x5a6478,
            border: 0xb4bfd2,
            shadow: 0x96a3b8,
            scrim: 0xffffff,
            success: 0x16855a,
            warning: 0x9a6400,
            danger: 0xb83245,
            on_accent: 0xffffff,
        },
        "high-contrast" => Palette {
            accent: 0xffff00,
            accent2: 0xffffff,
            panel: 0x000000,
            panel2: 0x101010,
            window: 0x000000,
            title: 0x000000,
            selection: 0x0044cc,
            text: 0xffffff,
            dim: 0xd8d8d8,
            border: 0xffffff,
            shadow: 0x000000,
            scrim: 0x000000,
            success: 0x00ff88,
            warning: 0xffaa00,
            danger: 0xff4444,
            on_accent: 0x000000,
        },
        _ => Palette {
            accent,
            accent2: mix(accent, 0xffffff, 70),
            panel: 0x10192b,
            panel2: 0x1b2942,
            window: 0x111827,
            title: 0x1d2b45,
            selection: mix(accent, 0x0a1020, 200),
            text: 0xe8eefc,
            dim: 0x9aa8c4,
            border: 0x2f3f61,
            shadow: 0x050912,
            scrim: 0x050912,
            success: 0x5ad19a,
            warning: 0xf4c95d,
            danger: 0xff6b7d,
            on_accent: 0x071023,
        },
    }
}
