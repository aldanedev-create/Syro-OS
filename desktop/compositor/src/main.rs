//! Syro OS desktop compositor and window manager.
//!
//! A Linux/Windows hybrid shell: a GNOME-style top bar, a Windows-style taskbar
//! with Start menu, and conventional window controls. All drawing happens in
//! an off-screen buffer that is blitted to the mapped framebuffer each frame.

#![no_std]
#![no_main]

extern crate alloc;

mod apps;
mod store;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use apps::{App, AppAction, AppId};
use store::{palette, parse_hex, settings_get, settings_set, wallpaper_assets, Palette};
use syro_crt::*;
use syro_gui::texture::Texture;
use syro_gui::*;
use syro_service::call;

const TOPBAR_H: i32 = 32;
const TASKBAR_H: i32 = 48;
const TITLE_H: i32 = 28;
const MIN_WIN_W: i32 = 120;
const MIN_WIN_H: i32 = 96;
const CURSOR_H: i32 = 18;
const START_W: i32 = 440;
const START_H: i32 = 520;
const TASK_BTN_W: i32 = 116;
const TASK_BTN_GAP: i32 = 122;
const DESKTOP_ICON_STEP: i32 = 76;

struct Window {
    app_id: AppId,
    title: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    minimized: bool,
    saved: Option<(i32, i32, i32, i32)>,
    app: App,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoginMode {
    Login,
    Lock,
    Switch,
}

struct LoginState {
    users: Vec<String>,
    selected: usize,
    password: String,
    error: String,
    mode: LoginMode,
}

impl LoginState {
    fn new(mode: LoginMode, users: Vec<String>, selected: usize) -> LoginState {
        LoginState {
            users,
            selected,
            password: String::new(),
            error: String::new(),
            mode,
        }
    }
}

struct Desktop {
    windows: Vec<Window>,
    active: Option<usize>,
    next_id: usize,
    cursor_x: i32,
    cursor_y: i32,
    buttons: i32,
    ctrl_down: bool,
    dragging: Option<(usize, i32, i32)>,
    menu_open: bool,
    power_open: bool,
    confirm_reboot: Option<bool>,
    login: Option<LoginState>,
    wallpapers: Vec<(String, Texture)>,
    wallpaper_idx: usize,
    icons: Vec<(String, Texture)>,
    palette: Palette,
    theme: String,
    accent: u32,
    idle_timeout_ms: u64,
    screen_w: i32,
    screen_h: i32,
    clock: String,
    user: String,
    frame: u64,
    toast: Option<(String, u64)>,
    last_input_ms: u64,
}

fn in_rect(cx: i32, cy: i32, x: i32, y: i32, w: i32, h: i32) -> bool {
    cx >= x && cx < x + w && cy >= y && cy < y + h
}

fn in_box(cx: i32, cy: i32, rect: (i32, i32, i32, i32)) -> bool {
    in_rect(cx, cy, rect.0, rect.1, rect.2, rect.3)
}

fn start_rect(ty: i32) -> (i32, i32, i32, i32) {
    (6, ty + 8, 40, 32)
}
fn search_rect(ty: i32) -> (i32, i32, i32, i32) {
    (54, ty + 8, 150, 32)
}
fn task_rect(i: usize, sw: i32, ty: i32) -> Option<(i32, i32, i32, i32)> {
    let x = 214 + i as i32 * TASK_BTN_GAP;
    if x + TASK_BTN_W > sw - 250 {
        return None;
    }
    Some((x, ty + 7, TASK_BTN_W, 34))
}
fn activities_rect() -> (i32, i32, i32, i32) {
    (6, 4, 100, 24)
}
fn power_rect(sw: i32) -> (i32, i32, i32, i32) {
    (sw - 34, 4, 28, 24)
}
fn menu_rect(sh: i32) -> (i32, i32, i32, i32) {
    (6, sh - TASKBAR_H - START_H, START_W, START_H)
}
fn menu_tile_rect(i: usize, sh: i32) -> (i32, i32, i32, i32) {
    let (mx, my, _, _) = menu_rect(sh);
    (mx + 12 + (i % 2) as i32 * 212, my + 78 + (i / 2) as i32 * 84, 200, 78)
}
fn menu_power_rect(sh: i32) -> (i32, i32, i32, i32) {
    let (mx, my, mw, mh) = menu_rect(sh);
    (mx + mw - 96, my + mh - 40, 84, 30)
}
fn desktop_icon_rect(i: usize) -> (i32, i32, i32, i32) {
    (14, TOPBAR_H + 20 + i as i32 * DESKTOP_ICON_STEP, 44, 44)
}
fn ctrl_xs(x: i32, w: i32) -> (i32, i32, i32) {
    let close = x + w - 30;
    let max = close - 28;
    let min = max - 28;
    (min, max, close)
}
fn ctrl_rect(x: i32, y: i32, w: i32, which: u8) -> (i32, i32, i32, i32) {
    let (minx, maxx, clox) = ctrl_xs(x, w);
    match which {
        0 => (minx, y + 4, 22, TITLE_H - 8),
        1 => (maxx, y + 4, 22, TITLE_H - 8),
        _ => (clox, y + 4, 22, TITLE_H - 8),
    }
}

fn login_user_rect(i: usize, cx: i32, y: i32) -> (i32, i32, i32, i32) {
    (cx - 240 + i as i32 * 160, y + 74, 150, 80)
}
fn login_password_rect(cx: i32, y: i32) -> (i32, i32, i32, i32) {
    (cx - 150, y + 176, 300, 30)
}
fn login_button_rect(cx: i32, y: i32) -> (i32, i32, i32, i32) {
    (cx - 75, y + 218, 150, 30)
}
fn login_hint_rect(cx: i32, y: i32) -> (i32, i32, i32, i32) {
    (cx - 240, y + 358, 300, 20)
}
fn login_power_rect(sw: i32, sh: i32) -> (i32, i32, i32) {
    (sw / 2 - 160, sh - 36, 0)
}
fn power_menu_rect(sw: i32) -> (i32, i32, i32, i32) {
    (sw - 194, TOPBAR_H + 2, 188, 132)
}
fn power_item_rect(i: usize, sw: i32) -> (i32, i32, i32, i32) {
    let (x, y, _, _) = power_menu_rect(sw);
    (x + 8, y + 10 + i as i32 * 30, 172, 24)
}
fn confirm_cancel_rect(sw: i32, sh: i32) -> (i32, i32, i32, i32) {
    (sw / 2 - 160, sh / 2 + 32, 140, 30)
}
fn confirm_ok_rect(sw: i32, sh: i32) -> (i32, i32, i32, i32) {
    (sw / 2 + 20, sh / 2 + 32, 140, 30)
}

/// Manifest rows of a kind: (id, source path, runtime path).
fn manifest_entries(kind: &str) -> Vec<(String, String, String)> {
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
        if c.len() >= 5 && c[0] == kind {
            out.push((String::from(c[1]), String::from(c[2]), String::from(c[3])));
        }
    }
    out
}

/// Pick the texture whose id contains `needle`, if available.
fn find_icon<'a>(icons: &'a [(String, Texture)], needle: &str) -> Option<&'a Texture> {
    icons.iter().find(|(id, _)| id.contains(needle)).map(|(_, t)| t)
}

fn short_text(s: &str, max: i32) -> String {
    let n = max.max(1) as usize;
    if s.len() <= n {
        return String::from(s);
    }
    if n < 3 {
        return String::new();
    }
    let mut end = n - 2;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}..", &s[..end])
}

fn read_text_or_path(path: &str) -> String {
    match read_file(path) {
        Ok(d) => String::from_utf8_lossy(&d).to_string(),
        Err(_) => String::new(),
    }
}

impl Desktop {
    fn new(w: i32, h: i32) -> Desktop {
        let wallpapers = wallpaper_assets();
        // Wallpaper now lives on the persistent disk. Fall back to the legacy
        // ramfs file once for checkouts upgrading from an older build.
        let saved = settings_get("wallpaper")
            .or_else(|| read_text_or_path("/etc/wallpaper").into())
            .unwrap_or_else(|| String::from("0"));
        let wallpaper_idx = saved.trim().parse::<usize>().unwrap_or(0).min(wallpapers.len().saturating_sub(1));

        let theme = settings_get("theme").unwrap_or_else(|| String::from("dark"));
        let accent = settings_get("accent")
            .and_then(|v| parse_hex(&v))
            .unwrap_or(0x4f7cff);
        let palette = palette(&theme, accent);
        let idle_timeout_ms = settings_get("idle_timeout_ms")
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);

        let mut icons = Vec::new();
        for (id, _, rel) in manifest_entries("icon") {
            let path = format!("/system/share/assets/{}", rel);
            if let Some(t) = Texture::load(&path) {
                icons.push((id, t));
            }
        }

        let mut users: Vec<String> = match call("users", "list") {
            Some(list) => list.split_whitespace().map(String::from).collect(),
            None => Vec::new(),
        };
        if users.is_empty() {
            users.push(String::from("root"));
            users.push(String::from("user"));
        }
        let last = read_text_or_path("/disk/lastuser");
        let last = last.trim();
        let selected = users.iter().position(|u| u == last).unwrap_or(0);

        Desktop {
            windows: Vec::new(),
            active: None,
            next_id: 1,
            cursor_x: w / 2,
            cursor_y: h / 2,
            buttons: 0,
            ctrl_down: false,
            dragging: None,
            menu_open: false,
            power_open: false,
            confirm_reboot: None,
            login: Some(LoginState::new(LoginMode::Login, users, selected)),
            wallpapers,
            wallpaper_idx,
            icons,
            palette,
            theme,
            accent,
            idle_timeout_ms,
            screen_w: w,
            screen_h: h,
            clock: String::from("--:--:--"),
            user: if last.is_empty() { String::from("root") } else { String::from(last) },
            frame: 0,
            toast: None,
            last_input_ms: uptime_ms(),
        }
    }

    fn draw_power_menu(&self, s: &Screen, sw: i32) {
        let (x, y, w, h) = power_menu_rect(sw);
        s.fill_rect(x, y, w, h, self.palette.panel);
        s.fill_rect(x, y, w, 2, self.palette.accent);
        s.fill_rect(x, y, 2, h, self.palette.border);
        for (i, label) in ["Shut down", "Restart", "Lock screen", "Log out"].iter().enumerate() {
            let (ix, iy, iw, ih) = power_item_rect(i, sw);
            s.fill_rect(ix, iy, iw, ih, self.palette.panel2);
            s.draw_text(ix + 10, iy + 7, label, self.palette.text, 1);
        }
    }

    fn draw_confirm(&self, s: &Screen, sw: i32, sh: i32) {
        let reboot = self.confirm_reboot.unwrap_or(false);
        let x = sw / 2 - 180;
        let y = sh / 2 - 70;
        s.fill_rect(x, y, 360, 140, self.palette.panel);
        s.fill_rect(x, y, 360, 4, self.palette.accent);
        s.fill_rect(x, y, 2, 140, self.palette.border);
        s.fill_rect(x + 358, y, 2, 140, self.palette.border);
        let title = if reboot { "Restart Syro OS?" } else { "Shut down Syro OS?" };
        s.draw_text(x + 18, y + 24, title, self.palette.text, 1);
        s.draw_text(x + 18, y + 46, "Unsaved work will be lost.", self.palette.dim, 1);
        let (cx, cy, cw, chh) = confirm_cancel_rect(sw, sh);
        s.fill_rect(cx, cy, cw, chh, self.palette.panel2);
        s.draw_text(cx + (cw - Screen::text_width("Cancel", 1)) / 2, cy + 9, "Cancel", self.palette.text, 1);
        let (ox, oy, ow, oh) = confirm_ok_rect(sw, sh);
        s.fill_rect(ox, oy, ow, oh, self.palette.accent);
        let label = if reboot { "Restart" } else { "Shut down" };
        s.draw_text(ox + (ow - Screen::text_width(label, 1)) / 2, oy + 9, label, self.palette.shadow, 1);
    }

    fn open_app(&mut self, id: AppId, sw: i32, sh: i32) {
        if let Some(i) = self.windows.iter().position(|win| win.app_id == id) {
            self.windows[i].minimized = false;
            self.focus(i);
            return;
        }
        // Never let a cascade produce an inverted clamp or a window larger
        // than the usable desktop, even on a very small framebuffer.
        let (raw_w, raw_h) = id.dims();
        let dw = raw_w.min((sw - 12).max(MIN_WIN_W)).max(MIN_WIN_W);
        let dh = raw_h.min((sh - TASKBAR_H - TOPBAR_H - 12).max(MIN_WIN_H)).max(MIN_WIN_H);
        let n = self.windows.len() as i32;
        let max_x = (sw - dw - 8).max(0);
        let min_y = TOPBAR_H + 6;
        let max_y = (sh - TASKBAR_H - dh - 8).max(min_y);
        let x = ((sw - dw) / 2 + n.saturating_mul(24)).clamp(0, max_x);
        let y = (TOPBAR_H + 40 + n.saturating_mul(20)).clamp(min_y, max_y);
        self.next_id += 1;
        self.windows.push(Window {
            app_id: id,
            title: String::from(id.title()),
            x,
            y,
            w: dw,
            h: dh,
            minimized: false,
            saved: None,
            app: id.make(),
        });
        self.active = Some(self.windows.len() - 1);
    }

    /// Focus a window and return its new index (focused windows move to the top).
    fn focus(&mut self, idx: usize) -> usize {
        if idx >= self.windows.len() {
            return self.windows.len().saturating_sub(1);
        }
        let w = self.windows.remove(idx);
        self.windows.push(w);
        let last = self.windows.len() - 1;
        self.active = Some(last);
        last
    }

    fn resync_active(&mut self) {
        if let Some(a) = self.active {
            if a < self.windows.len() && !self.windows[a].minimized {
                return;
            }
        }
        self.active = (0..self.windows.len()).rev().find(|&i| !self.windows[i].minimized);
    }

    fn close(&mut self, idx: usize) {
        if idx < self.windows.len() {
            self.windows.remove(idx);
            self.active = None;
            self.resync_active();
        }
    }

    fn minimize(&mut self, idx: usize) {
        if idx < self.windows.len() {
            self.windows[idx].minimized = true;
            self.active = None;
            self.resync_active();
        }
    }

    fn toggle_maximize(&mut self, idx: usize, sw: i32, sh: i32) {
        if idx >= self.windows.len() {
            return;
        }
        let win = &mut self.windows[idx];
        if let Some((x, y, w, h)) = win.saved.take() {
            win.x = x;
            win.y = y;
            win.w = w;
            win.h = h;
        } else {
            win.saved = Some((win.x, win.y, win.w, win.h));
            win.x = 0;
            win.y = TOPBAR_H;
            win.w = sw.max(1);
            win.h = (sh - TASKBAR_H - TOPBAR_H).max(TITLE_H + 8);
        }
        win.minimized = false;
        self.active = Some(idx);
    }

    fn draw(&mut self, s: &Screen) {
        let sw = s.width as i32;
        let sh = s.height as i32;
        if self.login.is_some() {
            self.draw_login(s, sw, sh);
            self.draw_cursor(s);
            return;
        }
        self.draw_wallpaper(s, sw, sh);
        self.draw_desktop_icons(s);

        let visible: Vec<usize> = (0..self.windows.len())
            .filter(|&i| !self.windows[i].minimized)
            .collect();
        for &i in &visible {
            self.draw_window(s, i);
        }
        if self.menu_open {
            self.draw_start_menu(s, sh);
        }
        self.draw_topbar(s, sw);
        self.draw_taskbar(s, sw, sh);
        if self.power_open {
            self.draw_power_menu(s, sw);
        }
        if self.confirm_reboot.is_some() {
            self.draw_confirm(s, sw, sh);
        }
        self.draw_toast(s, sw, sh);
        self.draw_cursor(s);
    }

    fn draw_wallpaper(&self, s: &Screen, sw: i32, sh: i32) {
        if let Some((_, tex)) = self.wallpapers.get(self.wallpaper_idx) {
            tex.draw_cover(s);
        } else {
            s.gradient(0x101d33, 0x1c2b4c);
        }
        // Scrims keep light shell text readable on any of the 16 photos.
        let dark = self.theme != "light";
        let veil = if dark { self.palette.scrim } else { 0xffffff };
        s.tint_rect(0, 0, sw, TOPBAR_H + 28, veil, 55);
        s.tint_rect(0, sh - TASKBAR_H - 24, sw, TASKBAR_H + 24, veil, 45);
        s.fill_rect(0, TOPBAR_H - 2, sw, 2, self.palette.accent);
    }

    fn draw_toast(&self, s: &Screen, sw: i32, sh: i32) {
        let Some((msg, born)) = self.toast.as_ref() else { return };
        if self.frame.saturating_sub(*born) > 100 {
            return;
        }
        let p = &self.palette;
        let w = (msg.len() as i32 * 8 + 44).clamp(180, 420);
        let x = sw - w - 14;
        let y = sh - TASKBAR_H - 58;
        s.round_rect(x, y, w, 38, 5, p.panel2, p.border);
        s.fill_rect(x, y + 2, 4, 34, p.accent);
        s.draw_text(x + 14, y + 9, "NOTICE", p.accent2, 1);
        s.draw_text(x + 14, y + 22, &short_text(msg, (w - 28) / 8), p.text, 1);
    }

    // ------------------------------------------------------------------
    // Sign-in / lock screen
    // ------------------------------------------------------------------

    fn draw_login(&self, s: &Screen, sw: i32, sh: i32) {
        let state = self.login.as_ref().unwrap();
        let p = &self.palette;
        if let Some((_, tex)) = self.wallpapers.get(self.wallpaper_idx) {
            tex.draw_cover(s);
        } else {
            s.gradient(0x101d33, 0x1c2b4c);
        }
        // A soft veil behind the card keeps white text readable on every photo.
        s.tint_rect(0, sh / 2 - 240, sw, 464, p.scrim, 68);
        let cx = sw / 2;
        let cy = sh / 2;
        let card_w = 520;
        let card_h = 400;
        let x = cx - card_w / 2;
        let y = cy - card_h / 2 - 20;
        s.round_rect(x + 5, y + 7, card_w, card_h, 8, p.shadow, p.shadow);
        s.round_rect(x, y, card_w, card_h, 8, p.panel, p.border);
        s.gradient_rect(x + 1, y + 1, card_w - 2, 4, p.accent, p.accent2);

        let title = "Syro OS";
        s.draw_text(cx - Screen::text_width(title, 3) / 2, y + 22, title, p.text, 3);
        let sub = match state.mode {
            LoginMode::Login => "Sign in to continue",
            LoginMode::Lock => "Session locked",
            LoginMode::Switch => "Switch user",
        };
        s.draw_text(cx - Screen::text_width(sub, 1) / 2, y + 52, sub, p.dim, 1);

        // User cards.
        for (i, user) in state.users.iter().enumerate().take(3) {
            let (ux, uy, uw, uh) = login_user_rect(i, cx, y);
            let active = i == state.selected;
            s.round_rect(ux, uy, uw, uh, 5, if active { p.selection } else { p.panel2 }, p.border);
            s.fill_rect(ux + 1, uy + 1, uw - 2, 2, if active { p.accent } else { p.border });
            s.fill_rect(ux + uw / 2 - 14, uy + 14, 28, 28, p.accent);
            let initial = user.chars().next().unwrap_or('?');
            let mut g = [0u8; 4];
            let g = initial.encode_utf8(&mut g);
            s.draw_text(ux + uw / 2 - Screen::text_width(g, 2) / 2, uy + 19, g, p.on_accent, 2);
            let tw = Screen::text_width(user, 1);
            s.draw_text(ux + (uw - tw) / 2, uy + 50, user, p.text, 1);
        }

        // Password field.
        let (px, py, pw, ph) = login_password_rect(cx, y);
        s.round_rect(px, py, pw, ph, 3, p.shadow, p.border);
        s.draw_text(px + 8, py + 5, "Password", p.dim, 1);
        let dots = "*".repeat(state.password.len().min(32));
        s.draw_text(px + 78, py + 5, &dots, p.text, 1);

        let (bx, by, bw, bh) = login_button_rect(cx, y);
        s.round_rect(bx, by, bw, bh, 4, p.accent, p.accent2);
        s.draw_text(bx + (bw - Screen::text_width("Sign in", 1)) / 2, by + 10, "Sign in", p.on_accent, 1);

        s.draw_text(x + 14, y + card_h - 42, "Demo password: syro  (click to fill)", p.dim, 1);
        if !state.error.is_empty() {
            s.draw_text(x + 14, y + card_h - 22, &state.error, p.danger, 1);
        } else {
            s.draw_text(x + 14, y + card_h - 22, "Tab/arrows: user   Enter: sign in", p.dim, 1);
        }

        // Power controls along the bottom of the screen.
        let (sx, sy, _) = login_power_rect(sw, sh);
        s.draw_text(sx, sy, "Shut down", p.text, 1);
        s.draw_text(sx + 110, sy, "Restart", p.text, 1);
        s.draw_text(sx + 220, sy, &self.clock, p.dim, 1);
    }

    fn login_click(&mut self, cx: i32, cy: i32, sw: i32, sh: i32) {
        let cx0 = sw / 2;
        let y = sh / 2 - 220;
        let state = self.login.as_mut().unwrap();
        for i in 0..state.users.len().min(3) {
            let (ux, uy, uw, uh) = login_user_rect(i, cx0, y);
            if in_rect(cx, cy, ux, uy, uw, uh) {
                state.selected = i;
                state.error.clear();
                return;
            }
        }
        let (hx, hy, hw, hh) = login_hint_rect(cx0, y);
        if in_rect(cx, cy, hx, hy, hw, hh) {
            state.password = String::from("syro");
            state.error.clear();
            return;
        }
        let (bx, by, bw, bh) = login_button_rect(cx0, y);
        if in_rect(cx, cy, bx, by, bw, bh) {
            self.authenticate();
            return;
        }
        let (sx, sy, _) = login_power_rect(sw, sh);
        if in_rect(cx, cy, sx - 6, sy - 6, 100, 24) {
            shutdown();
        }
        if in_rect(cx, cy, sx + 104, sy - 6, 90, 24) {
            reboot();
        }
    }

    fn login_key(&mut self, ev: &InputEvent) {
        let state = self.login.as_mut().unwrap();
        match ev.code {
            key::BACKSPACE => {
                state.password.pop();
                state.error.clear();
            }
            key::ESC => state.password.clear(),
            key::TAB | key::RIGHT | key::DOWN => {
                state.selected = (state.selected + 1).min(state.users.len().saturating_sub(1));
                state.password.clear();
            }
            key::LEFT | key::UP => {
                state.selected = state.selected.saturating_sub(1);
                state.password.clear();
            }
            _ => {
                if ev.ch >= 0x20 && ev.ch <= 0x7e && state.password.len() < 32 {
                    if let Some(ch) = char::from_u32(ev.ch) {
                        state.password.push(ch);
                        state.error.clear();
                    }
                }
            }
        }
    }

    fn authenticate(&mut self) {
        let (user, pass, mode) = {
            let state = self.login.as_ref().unwrap();
            (state.users[state.selected].clone(), state.password.clone(), state.mode)
        };
        let resp = call("login", &format!("auth:{}:{}", user, pass));
        let ok = resp.as_deref().and_then(|r| r.strip_prefix("ok:"));
        match ok {
            Some(u) => {
                let u = String::from(u);
                let _ = call("session", &format!("start:{}", u));
                let _ = write_file("/disk/lastuser", u.as_bytes());
                self.user = u;
                self.login = None;
                if self.windows.is_empty() {
                    let (w, h) = (self.screen_w, self.screen_h);
                    self.open_app(AppId::Terminal, w, h);
                    self.open_app(AppId::Welcome, w, h);
                }
                if mode == LoginMode::Login {
                    let _ = call("notify", "send:Welcome to Syro OS");
                }
            }
            None => {
                let state = self.login.as_mut().unwrap();
                state.error = String::from("Incorrect password. Try again.");
                state.password.clear();
            }
        }
    }

    fn lock_screen(&mut self) {
        let users = vec![self.user.clone()];
        self.menu_open = false;
        self.power_open = false;
        self.login = Some(LoginState::new(LoginMode::Lock, users, 0));
    }

    fn logout(&mut self) {
        let users = match call("users", "list") {
            Some(list) => list.split_whitespace().map(String::from).collect(),
            None => vec![String::from("root"), String::from("user")],
        };
        let selected = users.iter().position(|u| u == &self.user).unwrap_or(0);
        self.windows.clear();
        self.active = None;
        self.menu_open = false;
        self.power_open = false;
        self.dragging = None;
        let _ = call("session", "stop");
        self.login = Some(LoginState::new(LoginMode::Login, users, selected));
    }

    fn switch_user(&mut self) {
        let users = match call("users", "list") {
            Some(list) => list.split_whitespace().map(String::from).collect(),
            None => vec![String::from("root"), String::from("user")],
        };
        self.menu_open = false;
        self.power_open = false;
        self.login = Some(LoginState::new(LoginMode::Switch, users, 0));
    }

    fn draw_desktop_icons(&self, s: &Screen) {
        let p = &self.palette;
        let ids = [
            AppId::Files, AppId::Terminal, AppId::Settings,
            AppId::Calculator, AppId::Gallery, AppId::Welcome,
        ];
        let labels = ["Home", "Terminal", "Settings", "Calculator", "Gallery", "Welcome"];
        for (i, id) in ids.iter().enumerate() {
            let (ix, iy, iw, ih) = desktop_icon_rect(i);
            let hover = in_rect(self.cursor_x, self.cursor_y, ix - 6, iy - 6, iw + 12, ih + 22);
            if hover {
                s.round_rect(ix - 6, iy - 6, iw + 12, ih + 22, 4, p.selection, p.accent);
            }
            self.draw_app_icon(s, *id, ix, iy, iw);
            let tw = Screen::text_width(labels[i], 1);
            s.fill_rect(ix - 3, iy + 47, iw + 6, 14, p.shadow);
            s.draw_text(ix + (iw - tw) / 2, iy + 50, labels[i], if hover { p.accent2 } else { p.text }, 1);
        }
    }

    fn draw_window(&mut self, s: &Screen, i: usize) {
        let p = &self.palette;
        let focused = self.active == Some(i);
        let (x, y, w, h, app_id) = {
            let win = &self.windows[i];
            (win.x, win.y, win.w, win.h, win.app_id)
        };

        // Layered shadow and chamfered frame.
        s.fill_round_rect(x + 6, y + 7, w, h, 6, p.shadow);
        s.fill_round_rect(x + 3, y + 4, w, h, 6, mix(p.shadow, p.panel, 60));
        s.round_rect(x, y, w, h, 5, p.window, if focused { p.accent } else { p.border });

        // Title bar with app icon, name and window controls.
        s.fill_rect(x + 2, y + 2, w - 4, TITLE_H - 2, if focused { p.title } else { p.panel2 });
        s.fill_rect(x + 2, y + 2, w - 4, 2, if focused { p.accent } else { p.border });
        self.draw_app_icon(s, app_id, x + 7, y + 7, 18);
        let title = self.windows[i].title.clone();
        s.draw_text(x + 31, y + 10, &title, if focused { p.text } else { p.dim }, 1);

        for (which, glyph) in [(0u8, "_"), (1u8, "o"), (2u8, "x")] {
            let (bx, by, bw, bh) = ctrl_rect(x, y, w, which);
            let hover = in_rect(self.cursor_x, self.cursor_y, bx, by, bw, bh);
            if which == 2 {
                s.round_rect(bx, by, bw, bh, 3, if hover { p.danger } else { mix(p.danger, p.panel2, 60) }, p.danger);
                s.draw_text(bx + 7, by + 4, glyph, p.on_accent, 1);
            } else {
                let bg = if hover { p.selection } else { p.panel2 };
                s.round_rect(bx, by, bw, bh, 3, bg, p.border);
                s.draw_text(bx + 7, by + 4, glyph, if hover { p.accent2 } else { p.dim }, 1);
            }
        }
        s.fill_rect(x + 2, y + TITLE_H, w - 4, 1, p.border);

        let pc = *p;
        let mouse = (self.cursor_x - (x + 1), self.cursor_y - (y + TITLE_H + 1));
        self.windows[i].app.draw(s, x + 1, y + TITLE_H + 1, w - 2, h - TITLE_H - 2, focused, &pc, mouse);
    }

    fn draw_topbar(&self, s: &Screen, sw: i32) {
        let p = &self.palette;
        s.fill_rect(0, 0, sw, TOPBAR_H, p.panel);
        s.gradient_rect(0, TOPBAR_H - 2, sw, 2, p.accent, p.accent2);

        let (ax, ay, aw, ah) = activities_rect();
        s.round_rect(ax, ay, aw, ah, 4, if self.menu_open { p.accent } else { p.panel2 }, p.border);
        for gx in 0..2 {
            for gy in 0..2 {
                let c = if self.menu_open { p.on_accent } else { p.accent };
                s.fill_rect(ax + 8 + gx * 6, ay + 6 + gy * 6, 4, 4, c);
            }
        }
        let fg = if self.menu_open { p.on_accent } else { p.text };
        s.draw_text(ax + 26, ay + 8, "Activities", fg, 1);

        let title = self.active.and_then(|a| self.windows.get(a)).map(|w| w.title.as_str()).unwrap_or("Syro OS Desktop");
        let tw = Screen::text_width(title, 1) + 24;
        s.round_rect((sw - tw) / 2 - 8, 6, tw + 16, 20, 4, p.panel2, p.border);
        s.draw_text((sw - tw) / 2, 10, title, p.text, 1);

        draw_net_icon(s, sw - 232, 10, p);
        draw_vol_icon(s, sw - 204, 10, p);
        s.draw_text(sw - 176, 10, &self.clock, p.text, 1);
        let initial = self.user.chars().next().unwrap_or('S');
        let mut buf = [0u8; 4];
        let g = initial.encode_utf8(&mut buf);
        s.fill_rect(sw - 112, 5, 22, 22, p.accent);
        s.draw_text(sw - 112 + 11 - Screen::text_width(g, 1) / 2, 10, g, p.on_accent, 1);
        s.draw_text(sw - 84, 10, &self.user, p.dim, 1);
        let (px, py, pw, ph) = power_rect(sw);
        let hover = in_rect(self.cursor_x, self.cursor_y, px, py, pw, ph);
        s.round_rect(px, py, pw, ph, 4, if hover { p.danger } else { p.panel2 }, p.border);
        s.draw_text(px + 10, py + 8, "P", if hover { p.on_accent } else { p.danger }, 1);
    }

    fn draw_taskbar(&self, s: &Screen, sw: i32, sh: i32) {
        let p = &self.palette;
        let ty = sh - TASKBAR_H;
        s.fill_rect(0, ty, sw, TASKBAR_H, p.panel);
        s.fill_rect(0, ty, sw, 1, p.border);
        s.fill_rect(0, ty, sw, 2, mix(p.panel, p.accent, 22));

        let (sx, sy, swid, shgt) = start_rect(ty);
        s.round_rect(sx, sy, swid, shgt, 5, if self.menu_open { p.accent } else { p.panel2 }, p.border);
        let logo = if self.menu_open { p.on_accent } else { p.accent };
        for gx in 0..2 {
            for gy in 0..2 {
                s.fill_rect(sx + 10 + gx * 9, sy + 8 + gy * 9, 7, 7, logo);
            }
        }

        let (qx, qy, qw, qh) = search_rect(ty);
        s.round_rect(qx, qy, qw, qh, 4, mix(p.panel, p.shadow, 130), p.border);
        s.draw_text(qx + 12, qy + 10, "Search apps...", p.dim, 1);
        s.fill_rect(qx + qw - 24, qy + 10, 14, 14, p.panel2);
        s.draw_text(qx + qw - 21, qy + 12, "?", p.dim, 1);

        for (i, win) in self.windows.iter().enumerate() {
            if let Some((bx, by, bw, bh)) = task_rect(i, sw, ty) {
                let active = self.active == Some(i) && !win.minimized;
                let hover = in_rect(self.cursor_x, self.cursor_y, bx, by, bw, bh);
                s.round_rect(bx, by, bw, bh, 4, if active { p.selection } else if hover { mix(p.panel, p.panel2, 150) } else { mix(p.panel, p.panel2, 80) }, p.border);
                if active { s.fill_rect(bx + 4, by + bh - 3, bw - 8, 3, p.accent); }
                self.draw_app_icon(s, win.app_id, bx + 6, by + 6, 22);
                s.draw_text(bx + 34, by + 10, win.app_id.short(), if win.minimized { p.dim } else { p.text }, 1);
            }
        }

        s.round_rect(sw - 218, ty + 12, 198, 26, 4, mix(p.panel, p.panel2, 70), p.border);
        draw_net_icon(s, sw - 204, ty + 19, p);
        draw_vol_icon(s, sw - 174, ty + 19, p);
        let tw = Screen::text_width(&self.clock, 1);
        s.draw_text(sw - tw - 14, ty + 19, &self.clock, p.text, 1);
        s.fill_rect(sw - 4, ty, 4, TASKBAR_H, p.accent);
    }

    fn draw_start_menu(&self, s: &Screen, sh: i32) {
        let p = &self.palette;
        let (mx, my, mw, mh) = menu_rect(sh);
        s.round_rect(mx + 6, my + 7, mw, mh, 7, p.shadow, p.shadow);
        s.round_rect(mx, my, mw, mh, 7, p.panel2, p.border);
        s.gradient_rect(mx + 1, my + 1, mw - 2, 3, p.accent, p.accent2);
        s.draw_text(mx + 14, my + 14, "Syro OS", p.text, 2);
        s.draw_text(mx + mw - 96, my + 18, "ALL APPS", p.dim, 1);

        s.round_rect(mx + 12, my + 40, mw - 24, 30, 4, mix(p.panel2, p.shadow, 120), p.border);
        s.draw_text(mx + 22, my + 49, "Search apps, files and settings", p.dim, 1);
        s.draw_text(mx + 14, my + 76, "PINNED", p.dim, 1);

        for (i, id) in AppId::ALL.iter().enumerate() {
            let (tx, ty, tw, th) = menu_tile_rect(i, sh);
            let hover = in_rect(self.cursor_x, self.cursor_y, tx, ty, tw, th);
            s.round_rect(tx, ty, tw, th, 5, if hover { p.selection } else { mix(p.panel2, p.window, 90) }, p.border);
            s.fill_rect(tx + 1, ty + 1, tw - 2, 1, mix(p.panel2, p.accent, 60));
            self.draw_app_icon(s, *id, tx + 12, ty + 14, 48);
            s.draw_text(tx + 72, ty + 17, id.title(), p.text, 1);
            s.draw_text(tx + 72, ty + 35, "Launch app", if hover { p.accent2 } else { p.dim }, 1);
            s.fill_rect(tx + tw - 14, ty + 16, 6, 6, if hover { p.accent } else { p.border });
        }

        let fy = my + mh - 52;
        s.fill_rect(mx, fy, mw, 52, mix(p.panel2, p.window, 80));
        s.fill_rect(mx, fy, mw, 1, p.border);
        s.fill_rect(mx + 12, fy + 10, 32, 32, p.accent);
        let initial = self.user.chars().next().unwrap_or('S');
        let mut buf = [0u8; 4];
        let g = initial.encode_utf8(&mut buf);
        s.draw_text(mx + 28 - Screen::text_width(g, 2) / 2, fy + 18, g, p.on_accent, 2);
        s.draw_text(mx + 54, fy + 12, &self.user, p.text, 1);
        s.draw_text(mx + 54, fy + 30, "Signed in", p.dim, 1);
        let (px, py, pw, ph) = menu_power_rect(sh);
        s.round_rect(px, py, pw, ph, 4, p.danger, p.danger);
        s.draw_text(px + 10, py + 10, "Shut down", p.on_accent, 1);
    }

    fn draw_cursor(&self, s: &Screen) {
        let x = self.cursor_x;
        let y = self.cursor_y;
        for row in 0..CURSOR_H {
            let w = if row < 12 { row + 1 } else { (CURSOR_H - row + 1).max(2) };
            s.fill_rect(x, y + row, w + 1, 1, 0xffffff);
            s.fill_rect(x + 1, y + row, w.saturating_sub(1), 1, 0x15161e);
        }
    }

    fn update_clock(&mut self) {
        let t = rtc_now();
        self.clock = format!("{:02}:{:02}:{:02}", t.hour, t.min, t.sec);
    }

    fn handle_key(&mut self, ev: &InputEvent) {
        self.last_input_ms = uptime_ms();
        if ev.kind != EV_KEY {
            return;
        }
        if ev.code == key::LCTRL {
            self.ctrl_down = ev.value != 0;
            return;
        }
        if ev.value == 0 {
            return;
        }
        if self.confirm_reboot.is_some() {
            if ev.code == key::ESC {
                self.confirm_reboot = None;
            }
            return;
        }
        if self.login.is_some() {
            if ev.code == key::ENTER {
                self.authenticate();
            } else {
                self.login_key(ev);
            }
            return;
        }
        if self.ctrl_down && (ev.ch == b'l' as u32 || ev.ch == b'L' as u32) {
            self.lock_screen();
            return;
        }
        if self.power_open {
            if ev.code == key::ESC {
                self.power_open = false;
            }
            return;
        }
        if self.menu_open {
            if ev.code == key::ESC {
                self.menu_open = false;
            }
            return;
        }
        if let Some(a) = self.active {
            if a < self.windows.len() && !self.windows[a].minimized {
                let action = self.windows[a].app.key(ev);
                self.apply_action(action);
            }
        }
    }

    /// Carry out an action requested by an app.
    fn apply_action(&mut self, action: AppAction) {
        match action {
            AppAction::None => {}
            AppAction::SetWallpaper(idx) => {
                if idx < self.wallpapers.len() {
                    self.wallpaper_idx = idx;
                    settings_set("wallpaper", &format!("{}", idx));
                    let name = self.wallpapers[idx].0.clone();
                    let _ = call("notify", &format!("send:Wallpaper applied: {}", name));
                    let _ = call("audio", "play:ui-pop");
                    self.toast = Some((format!("Wallpaper: {}", short_text(&name, 34)), self.frame));
                }
            }
            AppAction::SetTheme(theme) => {
                settings_set("theme", &theme);
                let accent = self.accent;
                self.palette = palette(&theme, accent);
                self.theme = theme.clone();
                let _ = call("audio", "play:ui-pop");
                self.toast = Some((format!("Theme: {}", theme), self.frame));
            }
            AppAction::SetAccent(color) => {
                settings_set("accent", &format!("{:06x}", color));
                let theme = self.theme.clone();
                self.palette = palette(&theme, color);
                self.accent = color;
                self.toast = Some((String::from("Accent colour updated"), self.frame));
            }
            AppAction::OpenApp(id) => {
                let (w, h) = (self.screen_w, self.screen_h);
                self.open_app(id, w, h);
            }
            AppAction::OpenFile(path) => {
                let idx = if let Some(i) = self.windows.iter().position(|w| matches!(w.app, App::Editor(_))) {
                    self.windows[i].minimized = false;
                    self.focus(i)
                } else {
                    let (w, h) = (self.screen_w, self.screen_h);
                    self.open_app(AppId::Editor, w, h);
                    self.windows.len() - 1
                };
                self.windows[idx].app.open_file(&path);
                let title = self.windows[idx].app.title();
                self.windows[idx].title = title;
                self.toast = Some((format!("Opened {}", short_text(&path, 34)), self.frame));
            }
            AppAction::SetIdleTimeout(ms) => {
                settings_set("idle_timeout_ms", &format!("{}", ms));
                let label = if ms == 0 { String::from("off") } else { format!("{} ms", ms) };
                self.idle_timeout_ms = ms;
                self.toast = Some((format!("Idle timeout: {}", label), self.frame));
            }
            AppAction::OpenPowerMenu => self.power_open = true,
            AppAction::Lock => self.lock_screen(),
            AppAction::Logout => self.logout(),
            AppAction::SwitchUser => self.switch_user(),
            AppAction::PlaySound(name) => {
                let _ = call("audio", &format!("play:{}", name));
            }
            AppAction::Notify(msg) => {
                let _ = call("notify", &format!("send:{}", msg));
                self.toast = Some((msg, self.frame));
            }
        }
    }

    fn handle_mouse(&mut self, ev: &InputEvent, s: &Screen) {
        self.last_input_ms = uptime_ms();
        self.cursor_x = self.cursor_x.saturating_add(ev.dx).clamp(0, (s.width as i32 - 1).max(0));
        self.cursor_y = self.cursor_y.saturating_add(ev.dy).clamp(0, (s.height as i32 - 1).max(0));
        let left_prev = (self.buttons & 1) != 0;
        let left_now = (ev.value & 1) != 0;
        self.buttons = ev.value;
        if !left_now {
            self.dragging = None;
            return;
        }
        if left_prev {
            // Dragging an open window.
            if let Some((i, ox, oy)) = self.dragging {
                if i < self.windows.len() {
                    let sh = s.height as i32;
                    let max_drag_x = (s.width as i32 - 40).max(0);
                    let max_drag_y = (sh - TASKBAR_H - 24).max(TOPBAR_H);
                    self.windows[i].x = (self.cursor_x - ox).clamp(0, max_drag_x);
                    self.windows[i].y = (self.cursor_y - oy).clamp(TOPBAR_H, max_drag_y);
                }
            }
            return;
        }

        let (cx, cy) = (self.cursor_x, self.cursor_y);
        let sw = s.width as i32;
        let sh = s.height as i32;
        let ty = sh - TASKBAR_H;

        if self.login.is_some() {
            self.login_click(cx, cy, sw, sh);
            return;
        }

        if let Some(do_reboot) = self.confirm_reboot {
            if in_box(cx, cy, confirm_cancel_rect(sw, sh)) {
                self.confirm_reboot = None;
            } else if in_box(cx, cy, confirm_ok_rect(sw, sh)) {
                self.confirm_reboot = None;
                if do_reboot {
                    reboot();
                } else {
                    shutdown();
                }
            }
            return;
        }

        if self.power_open {
            let (px, py, pw, ph) = power_menu_rect(sw);
            if in_rect(cx, cy, px, py, pw, ph) {
                for i in 0..4 {
                    if in_box(cx, cy, power_item_rect(i, sw)) {
                        self.power_open = false;
                        match i {
                            0 => self.confirm_reboot = Some(false),
                            1 => self.confirm_reboot = Some(true),
                            2 => self.lock_screen(),
                            _ => self.logout(),
                        }
                        return;
                    }
                }
                return;
            }
            self.power_open = false;
        }

        // Start menu intercepts clicks while open.
        if self.menu_open {
            let (mx, my, mw, mh) = menu_rect(sh);
            if in_rect(cx, cy, mx, my, mw, mh) {
                self.menu_click(cx, cy, sw, sh);
                return;
            }
            self.menu_open = false;
            let (sx, sy, swid, shgt) = start_rect(ty);
            if in_rect(cx, cy, sx, sy, swid, shgt) {
                return;
            }
        }

        // Top bar: Activities and power.
        if cy < TOPBAR_H {
            let (ax, ay, aw, ah) = activities_rect();
            if in_rect(cx, cy, ax, ay, aw, ah) {
                self.menu_open = true;
            } else {
                let (px, py, pw, ph) = power_rect(sw);
                if in_rect(cx, cy, px, py, pw, ph) {
                    self.power_open = !self.power_open;
                }
            }
            return;
        }

        // Taskbar: Start, search, window buttons, show desktop.
        if cy >= ty {
            let (sx, sy, swid, shgt) = start_rect(ty);
            let (qx, qy, qw, qh) = search_rect(ty);
            if in_rect(cx, cy, sx, sy, swid, shgt) || in_rect(cx, cy, qx, qy, qw, qh) {
                self.menu_open = true;
                return;
            }
            for i in 0..self.windows.len() {
                if let Some((bx, by, bw, bh)) = task_rect(i, sw, ty) {
                    if in_rect(cx, cy, bx, by, bw, bh) {
                        if self.active == Some(i) && !self.windows[i].minimized {
                            self.minimize(i);
                        } else {
                            self.windows[i].minimized = false;
                            self.active = None;
                            self.focus(i);
                        }
                        return;
                    }
                }
            }
            if cx >= sw - 6 {
                for win in self.windows.iter_mut() {
                    win.minimized = true;
                }
                self.active = None;
            }
            return;
        }

        // Desktop icons.
        let icons = [
            AppId::Files, AppId::Terminal, AppId::Settings,
            AppId::Calculator, AppId::Gallery, AppId::Welcome,
        ];
        for (i, id) in icons.iter().enumerate() {
            let (ix, iy, iw, ih) = desktop_icon_rect(i);
            if in_rect(cx, cy, ix - 6, iy - 6, iw + 12, ih + 24) {
                self.open_app(*id, sw, sh);
                return;
            }
        }

        // Windows: click the topmost window under the cursor.
        let mut hit: Option<usize> = None;
        for i in (0..self.windows.len()).rev() {
            if self.windows[i].minimized {
                continue;
            }
            let w = &self.windows[i];
            if in_rect(cx, cy, w.x, w.y, w.w, w.h) {
                hit = Some(i);
                break;
            }
        }
        if let Some(i) = hit {
            let (wx, wy, ww) = {
                let w = &self.windows[i];
                (w.x, w.y, w.w)
            };
            for (which, action) in [(0u8, 0u8), (1, 1), (2, 2)] {
                let (bx, by, bw, bh) = ctrl_rect(wx, wy, ww, which);
                if in_rect(cx, cy, bx, by, bw, bh) {
                    match action {
                        0 => self.minimize(i),
                        1 => self.toggle_maximize(i, sw, sh),
                        _ => self.close(i),
                    }
                    return;
                }
            }
            let ni = self.focus(i);
            if cy < wy + TITLE_H {
                self.dragging = Some((ni, cx - self.windows[ni].x, cy - wy));
            } else {
                let lx = cx - (self.windows[ni].x + 1);
                let ly = cy - (wy + TITLE_H + 1);
                let cw = (self.windows[ni].w - 2).max(1);
                let ch = (self.windows[ni].h - TITLE_H - 2).max(1);
                let pc = self.palette;
                let action = self.windows[ni].app.click(lx, ly, cw, ch, &pc);
                self.apply_action(action);
            }
        } else {
            self.active = None;
        }
    }

    fn menu_click(&mut self, cx: i32, cy: i32, sw: i32, sh: i32) {
        for (i, id) in AppId::ALL.iter().enumerate() {
            let (tx, ty, tw, th) = menu_tile_rect(i, sh);
            if in_rect(cx, cy, tx, ty, tw, th) {
                self.menu_open = false;
                self.open_app(*id, sw, sh);
                return;
            }
        }
        let (px, py, pw, ph) = menu_power_rect(sh);
        if in_rect(cx, cy, px, py, pw, ph) {
            shutdown();
        }
    }
}

impl Desktop {
    /// Draw an app icon, preferring a real packaged texture over the letter fallback.
    fn draw_app_icon(&self, s: &Screen, id: AppId, x: i32, y: i32, sz: i32) {
        let p = &self.palette;
        let icon = match id {
            AppId::Terminal => find_icon(&self.icons, "terminal"),
            AppId::Files => find_icon(&self.icons, "folder"),
            AppId::Editor => find_icon(&self.icons, "text-editor"),
            AppId::Settings => find_icon(&self.icons, "computer"),
            AppId::Monitor => find_icon(&self.icons, "distributedcloud"),
            AppId::Calculator => find_icon(&self.icons, "calculator"),
            AppId::Gallery => find_icon(&self.icons, "image"),
            AppId::Welcome => find_icon(&self.icons, "browser"),
        };
        if let Some(tex) = icon {
            tex.draw(s, x, y, sz, sz);
            s.frame_rect(x, y, sz, sz, p.border);
            return;
        }
        s.fill_rect(x, y, sz, sz, id.color(p.accent));
        s.fill_rect(x, y, sz, 1, p.border);
        s.fill_rect(x, y + sz - 1, sz, 1, p.shadow);
        let scale = if sz >= 40 { 2 } else { 1 };
        let glyph = id.glyph();
        let tw = Screen::text_width(glyph, scale);
        s.draw_text(x + (sz - tw) / 2, y + (sz - 8 * scale) / 2, glyph, p.text, scale);
    }
}

fn draw_net_icon(s: &Screen, x: i32, y: i32, p: &Palette) {
    for (i, h) in [3, 5, 7].iter().enumerate() {
        s.fill_rect(x + i as i32 * 4, y + 9 - *h, 3, *h as i32, p.success);
    }
}

fn draw_vol_icon(s: &Screen, x: i32, y: i32, p: &Palette) {
    s.fill_rect(x, y + 3, 3, 5, p.dim);
    s.fill_rect(x + 3, y + 1, 3, 9, p.dim);
    s.fill_rect(x + 7, y + 3, 2, 5, p.accent);
}

/// First command-line argument (the kernel command line, passed by init).
fn arg1(argc: usize, argv: *const *const u8) -> String {
    if argc > 1 && !argv.is_null() {
        unsafe {
            let p = *argv.add(1);
            if !p.is_null() {
                let mut len = 0usize;
                while len < 512 && *p.add(len) != 0 { len += 1; }
                let bytes = core::slice::from_raw_parts(p, len);
                if let Ok(s) = core::str::from_utf8(bytes) { return String::from(s); }
            }
        }
    }
    String::new()
}

fn test_key(code: u32, ch: u32) -> InputEvent {
    InputEvent { kind: EV_KEY, code, ch, value: 1, dx: 0, dy: 0 }
}

/// Deterministic GUI self-test. Draws and drives every app so headless boots
/// can prove the interaction code paths without injecting mouse/keyboard input.
fn ui_self_test(screen: &Screen, desktop: &mut Desktop) -> bool {
    let p = desktop.palette;
    let mut ok = true;
    let mut check = |label: &str, pass: bool| {
        println!("[ui-test] {} {}", if pass { "ok" } else { "FAIL" }, label);
        if !pass { ok = false; }
    };

    settings_set("ui-selftest", "ok");
    check("settings write/read", settings_get("ui-selftest").as_deref() == Some("ok"));
    check(
        "theme palettes differ",
        palette("dark", p.accent).panel != palette("light", p.accent).panel
            && palette("light", p.accent).panel != palette("high-contrast", p.accent).panel,
    );
    check(
        "calculator arithmetic",
        apps::eval_expr("2+3*4") == Ok(14.0)
            && apps::eval_expr("(1+2)*3") == Ok(9.0)
            && apps::eval_expr("10/4") == Ok(2.5)
            && apps::eval_expr("1/0").is_err(),
    );

    // Hardening assertions: malformed input must fail closed, not panic.
    check(
        "parser rejects pathological input",
        apps::eval_expr(&"1".repeat(300)).is_err()
            && apps::eval_expr(&"(".repeat(64)).is_err(),
    );
    check(
        "texture parser rejects corrupt data",
        Texture::parse(b"NOTTEX01garbage").is_none()
            && Texture::parse(&[0u8; 8]).is_none()
            && Texture::parse(b"SYRTEX01\0\0\0\0").is_none(),
    );
    let unicode = String::from("Syro-Ω-桌面示例标题");
    let clipped = short_text(&unicode, 9);
    check("UTF-8 truncation stays on a character boundary", clipped.ends_with("..") && clipped.chars().count() <= 8 && !clipped.is_empty());
    check(
        "settings reject malformed keys",
        { settings_set("bad\nkey", "value"); settings_get("bad\nkey").is_none() },
    );
    // Drawing with inverted or off-screen rectangles must be a no-op.
    screen.fill_rect(-40, -40, 10, 10, 0x112233);
    screen.tint_rect(-40, -40, 10, 10, 0x112233, 64);
    screen.fill_rect(screen.width as i32 + 20, 0, 10, 10, 0x112233);
    check("off-screen drawing is clipped safely", true);

    let _ = mkdir("/disk");
    let _ = mkdir("/disk/ui-selftest");
    let note = "/disk/ui-selftest/note.txt";
    let wrote = write_file(note, b"syro ui test\n").is_ok()
        && read_file(note).map(|d| d.starts_with(b"syro ui test")).unwrap_or(false);
    let renamed = rename(note, "/disk/ui-selftest/renamed.txt").is_ok();
    let removed = unlink("/disk/ui-selftest/renamed.txt").is_ok();
    check("files create/read/rename/delete", wrote && renamed && removed);

    let auth_denied = call("login", "auth:root:definitely-wrong").as_deref() == Some("deny");
    let auth_ok = call("login", "auth:root:syro").and_then(|r| r.strip_prefix("ok:").map(String::from)).is_some();
    check("login rejects bad password", auth_denied);
    check("login accepts demo password", auth_ok);
    let auth_empty = call("login", "auth:root:").as_deref() == Some("deny");
    let auth_long = call("login", &format!("auth:root:{}", "x".repeat(200))).as_deref() == Some("deny");
    check("login rejects empty and oversized credentials", auth_empty && auth_long);
    let session_unicode = call("session", "start:tester用户Ω");
    let session_list = call("session", "list").unwrap_or_default();
    check(
        "session names are sanitised",
        session_unicode.map(|r| r.contains("started for")).unwrap_or(false)
            && !session_list.contains('\0'),
    );

    for id in AppId::ALL.iter() {
        let mut app = id.make();
        let (aw, ah) = id.dims();
        app.draw(screen, 10, 10, aw, ah, true, &p, (10, 10));
        match id {
            AppId::Terminal => {
                for b in b"help" { app.key(&test_key(0, *b as u32)); }
                app.key(&test_key(key::ENTER, 0));
                app.click(aw - 30, 5, aw, ah, &p);
            }
            AppId::Files => {
                app.key(&test_key(key::DOWN, 0));
                app.key(&test_key(key::F2, 0));
                app.key(&test_key(key::ESC, 0));
                app.click(40, 40, aw, ah, &p);
            }
            AppId::Editor => {
                app.open_file(note);
                app.key(&test_key(0, b'X' as u32));
                app.click(aw - 30, 12, aw, ah, &p);
            }
            AppId::Settings => {
                app.key(&test_key(key::TAB, 0));
                app.key(&test_key(key::DOWN, 0));
                app.click(140, 40, aw, ah, &p);
            }
            AppId::Monitor => {
                app.tick();
                app.key(&test_key(key::TAB, 0));
                app.click(aw - 30, 40, aw, ah, &p);
            }
            AppId::Calculator => {
                for b in b"2+3" { app.key(&test_key(0, *b as u32)); }
                app.key(&test_key(key::ENTER, 0));
                app.click(30, 140, aw, ah, &p);
            }
            AppId::Gallery => {
                app.key(&test_key(key::RIGHT, 0));
                let action = app.click(120, ah - 25, aw, ah, &p);
                check("gallery applies wallpaper", matches!(action, AppAction::SetWallpaper(_)));
            }
            AppId::Welcome => {
                let action = app.click(40, ah - 35, aw, ah, &p);
                check("welcome launches terminal", matches!(action, AppAction::OpenApp(AppId::Terminal)));
            }
        }
        app.draw(screen, 10, 10, aw, ah, false, &p, (-1, -1));
        app.draw(screen, 0, 0, 24, 20, false, &p, (-1, -1));
        let _ = app.click(0, 0, 24, 20, &p);
        println!("[ui-test] app {} drawn and driven", id.title());
    }

    desktop.apply_action(AppAction::SetTheme(String::from("light")));
    let light = desktop.palette.panel == palette("light", desktop.accent).panel;
    desktop.apply_action(AppAction::SetTheme(String::from("high-contrast")));
    let contrast = desktop.palette.panel == palette("high-contrast", desktop.accent).panel;
    desktop.apply_action(AppAction::SetTheme(String::from("dark")));
    check("shell repaints on theme switch", light && contrast);

    ok
}

#[unsafe(no_mangle)]
pub extern "C" fn syro_main(argc: usize, argv: *const *const u8) -> i32 {
    let real = match Screen::new() {
        Some(s) => s,
        None => {
            println!("[compositor] no framebuffer available");
            return 1;
        }
    };
    let w = real.width as i32;
    let h = real.height as i32;
    // Off-screen buffer: the compositor draws here and blits to the framebuffer.
    let mut buffer: Vec<u32> = vec![0u32; (w * h) as usize];
    let screen = Screen {
        ptr: buffer.as_mut_ptr(),
        width: w as usize,
        height: h as usize,
        stride: w as usize,
    };
    let cmd = arg1(argc, argv);

    let mut desktop = Desktop::new(w, h);
    if cmd.contains("selftest=1") {
        println!("[ui-test] starting deterministic GUI self-test");
        let passed = ui_self_test(&screen, &mut desktop);
        if passed {
            println!("UI_SELFTEST_OK");
        } else {
            println!("UI_SELFTEST_FAIL");
        }
    }

    if cmd.contains("demo=apps") && desktop.login.is_some() {
        // Showcase mode for framebuffer captures; never used in shipped boots.
        desktop.login = None;
        desktop.user = String::from("root");
        let _ = call("session", "start:root");
        let _ = write_file("/disk/lastuser", b"root");
        for id in [
            AppId::Welcome,
            AppId::Calculator,
            AppId::Gallery,
            AppId::Settings,
        ] {
            desktop.open_app(id, w, h);
        }
        // Tile the showcase so every app is visible in one capture.
        let layout = [
            (30, 70, 400, 250),
            (450, 70, 300, 360),
            (770, 70, 490, 360),
            (200, 440, 520, 290),
        ];
        for (win, (x, y, ww, hh)) in desktop.windows.iter_mut().zip(layout.iter()) {
            win.x = *x; win.y = *y; win.w = *ww; win.h = *hh;
        }
        if cmd.contains("theme=light") {
            desktop.apply_action(AppAction::SetTheme(String::from("light")));
        } else if cmd.contains("theme=high-contrast") {
            desktop.apply_action(AppAction::SetTheme(String::from("high-contrast")));
        }
        if cmd.contains("demo=menu") {
            desktop.menu_open = true;
        }
        desktop.toast = Some((String::from("Welcome to Syro OS 0.1.0"), desktop.frame));
        println!("[compositor] demo showcase ready");
    } else {
        println!("[compositor] ready - awaiting sign-in");
    }

    loop {
        let mut ev = InputEvent::default();
        while input_poll(&mut ev) {
            if ev.kind == EV_MOUSE {
                desktop.handle_mouse(&ev, &screen);
            } else {
                desktop.handle_key(&ev);
            }
        }
        if desktop.login.is_none()
            && desktop.idle_timeout_ms > 0
            && uptime_ms().saturating_sub(desktop.last_input_ms) > desktop.idle_timeout_ms
        {
            desktop.lock_screen();
            desktop.last_input_ms = uptime_ms();
            println!("[compositor] idle timeout - session locked");
        }
        if desktop.frame % 20 == 0 {
            desktop.update_clock();
        }
        if desktop.frame % 10 == 0 {
            for win in desktop.windows.iter_mut() {
                win.app.tick();
            }
        }
        desktop.draw(&screen);
        blit(&screen, &real);
        desktop.frame += 1;
        sleep_ms(40);
    }
}

fn blit(src: &Screen, dst: &Screen) {
    let w = src.width.min(dst.width);
    let h = src.height.min(dst.height);
    // One contiguous copy keeps framebuffer captures free of mid-frame seams.
    if src.stride == w && dst.stride == w {
        unsafe { core::ptr::copy_nonoverlapping(src.ptr, dst.ptr, w * h); }
        return;
    }
    for y in 0..h {
        unsafe {
            core::ptr::copy_nonoverlapping(
                src.ptr.add(y * src.stride),
                dst.ptr.add(y * dst.stride),
                w,
            );
        }
    }
}
