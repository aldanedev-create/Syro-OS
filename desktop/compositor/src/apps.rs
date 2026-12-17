//! Built-in desktop applications.
//!
//! Each app draws into its content rectangle with the shared [`Palette`],
//! consumes keyboard/mouse input while focused, and returns an [`AppAction`]
//! the compositor can perform. Every app has at least one real operation:
//! shell commands, file management, editing, live monitoring, arithmetic,
//! wallpaper browsing, settings, or launch shortcuts.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use syro_commands::Shell;
use syro_crt::*;
use syro_gui::texture::Texture;
use syro_gui::*;

use crate::store::{parse_hex, settings_get, Palette};

pub const CONTENT_PAD: i32 = 6;

/// An action an app asks the compositor to perform.
pub enum AppAction {
    None,
    Lock,
    Logout,
    SwitchUser,
    OpenPowerMenu,
    OpenApp(AppId),
    OpenFile(String),
    SetWallpaper(usize),
    SetTheme(String),
    SetAccent(u32),
    SetIdleTimeout(u64),
    PlaySound(String),
    Notify(String),
}

/// Every launcher, taskbar button and desktop icon uses this enum.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppId {
    Terminal,
    Files,
    Editor,
    Settings,
    Monitor,
    Calculator,
    Gallery,
    Welcome,
}

impl AppId {
    pub const ALL: [AppId; 8] = [
        AppId::Terminal,
        AppId::Files,
        AppId::Editor,
        AppId::Settings,
        AppId::Monitor,
        AppId::Calculator,
        AppId::Gallery,
        AppId::Welcome,
    ];

    pub fn title(self) -> &'static str {
        match self {
            AppId::Terminal => "Terminal",
            AppId::Files => "Files",
            AppId::Editor => "Text Editor",
            AppId::Settings => "Settings",
            AppId::Monitor => "System Monitor",
            AppId::Calculator => "Calculator",
            AppId::Gallery => "Gallery",
            AppId::Welcome => "Welcome",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            AppId::Terminal => "Terminal",
            AppId::Files => "Files",
            AppId::Editor => "Editor",
            AppId::Settings => "Settings",
            AppId::Monitor => "Monitor",
            AppId::Calculator => "Calculator",
            AppId::Gallery => "Gallery",
            AppId::Welcome => "Welcome",
        }
    }

    pub fn dims(self) -> (i32, i32) {
        match self {
            AppId::Terminal => (640, 380),
            AppId::Files => (500, 370),
            AppId::Editor => (580, 380),
            AppId::Settings => (500, 360),
            AppId::Monitor => (520, 360),
            AppId::Calculator => (340, 430),
            AppId::Gallery => (620, 420),
            AppId::Welcome => (500, 320),
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            AppId::Terminal => ">_",
            AppId::Files => "F",
            AppId::Editor => "E",
            AppId::Settings => "S",
            AppId::Monitor => "M",
            AppId::Calculator => "=",
            AppId::Gallery => "G",
            AppId::Welcome => "W",
        }
    }

    pub fn color(self, accent: u32) -> u32 {
        match self {
            AppId::Terminal => mix(accent, 0x0b0f17, 130),
            AppId::Files => 0xe0a94a,
            AppId::Editor => mix(accent, 0x2b6cff, 120),
            AppId::Settings => 0x8f9bb5,
            AppId::Monitor => 0x3fbf84,
            AppId::Calculator => mix(accent, 0xffffff, 70),
            AppId::Gallery => 0xc06bdd,
            AppId::Welcome => accent,
        }
    }

    pub fn make(self) -> App {
        match self {
            AppId::Terminal => App::Terminal(TerminalApp::new()),
            AppId::Files => App::Files(FilesApp::new()),
            AppId::Editor => App::Editor(EditorApp::new()),
            AppId::Settings => App::Settings(SettingsApp::new()),
            AppId::Monitor => App::Monitor(MonitorApp::new()),
            AppId::Calculator => App::Calculator(CalculatorApp::new()),
            AppId::Gallery => App::Gallery(GalleryApp::new()),
            AppId::Welcome => App::Welcome(WelcomeApp::new()),
        }
    }
}

// ---- Shared helpers -------------------------------------------------------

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

fn read_text_or(path: &str, default: &str) -> String {
    match read_file(path) {
        Ok(d) => {
            let v = String::from_utf8_lossy(&d).trim().to_string();
            if v.is_empty() { String::from(default) } else { v }
        }
        Err(_) => String::from(default),
    }
}

fn asset_path(rel: &str) -> String {
    if rel.is_empty() { String::new() } else { format!("/system/share/assets/{}", rel) }
}

fn join_path(dir: &str, name: &str) -> String {
    if dir == "/" { format!("/{}", name) } else { format!("{}/{}", dir, name) }
}

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Truncate to `max` bytes without ever splitting a multi-byte character.
fn short_name(s: &str, max: usize) -> String {
    if s.len() <= max {
        return String::from(s);
    }
    if max < 3 {
        return String::new();
    }
    let mut end = max - 2;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}..", &s[..end])
}

fn clip(s: &str, width: i32) -> String {
    short_name(s, (width.max(1) / 8) as usize)
}

fn hovered(mouse: (i32, i32), x: i32, y: i32, w: i32, h: i32) -> bool {
    mouse.0 >= x && mouse.0 < x + w && mouse.1 >= y && mouse.1 < y + h
}

fn button(s: &Screen, x: i32, y: i32, w: i32, h: i32, label: &str, p: &Palette, active: bool, mouse: (i32, i32)) {
    let bg = if active { p.accent } else { p.panel2 };
    let fg = if active { p.on_accent } else { p.text };
    button_themed(s, x, y, w, h, label, bg, fg, p.border, hovered(mouse, x, y, w, h));
}

fn title_bar(s: &Screen, x: i32, y: i32, w: i32, label: &str, p: &Palette) {
    s.fill_rect(x, y, w, 25, p.panel2);
    s.fill_rect(x, y, w, 1, p.border);
    s.fill_rect(x, y + 24, w, 1, p.accent);
    s.draw_text(x + 8, y + 8, label, p.accent2, 1);
}

fn status_bar(s: &Screen, x: i32, y: i32, w: i32, h: i32, text: &str, p: &Palette) {
    s.fill_rect(x, y + h - 20, w, 20, p.panel2);
    s.fill_rect(x, y + h - 20, w, 1, p.border);
    s.draw_text(x + 6, y + h - 14, text, p.dim, 1);
}

fn key_printable(ev: &InputEvent) -> Option<char> {
    if ev.ch >= 0x20 && ev.ch < 0x7f {
        char::from_u32(ev.ch)
    } else {
        None
    }
}

pub enum App {
    Terminal(TerminalApp),
    Files(FilesApp),
    Editor(EditorApp),
    Settings(SettingsApp),
    Monitor(MonitorApp),
    Calculator(CalculatorApp),
    Gallery(GalleryApp),
    Welcome(WelcomeApp),
}

impl App {
    pub fn title(&self) -> String {
        match self {
            App::Editor(a) => format!("Editor - {}", name_of(&a.path)),
            other => String::from(match other {
                App::Terminal(_) => "Terminal",
                App::Files(_) => "Files",
                App::Settings(_) => "Settings",
                App::Monitor(_) => "System Monitor",
                App::Calculator(_) => "Calculator",
                App::Gallery(_) => "Gallery",
                App::Welcome(_) => "Welcome",
                App::Editor(_) => unreachable!(),
            }),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, focused: bool, p: &Palette, mouse: (i32, i32)) {
        match self {
            App::Terminal(a) => a.draw(s, x, y, w, h, focused, p, mouse),
            App::Files(a) => a.draw(s, x, y, w, h, p, mouse),
            App::Editor(a) => a.draw(s, x, y, w, h, p, mouse),
            App::Settings(a) => a.draw(s, x, y, w, h, p, mouse),
            App::Monitor(a) => a.draw(s, x, y, w, h, p, mouse),
            App::Calculator(a) => a.draw(s, x, y, w, h, p, mouse),
            App::Gallery(a) => a.draw(s, x, y, w, h, p, mouse),
            App::Welcome(a) => a.draw(s, x, y, w, h, p, mouse),
        }
    }

    pub fn key(&mut self, ev: &InputEvent) -> AppAction {
        match self {
            App::Terminal(a) => a.key(ev),
            App::Files(a) => a.key(ev),
            App::Editor(a) => a.key(ev),
            App::Settings(a) => a.key(ev),
            App::Monitor(a) => a.key(ev),
            App::Calculator(a) => a.key(ev),
            App::Gallery(a) => a.key(ev),
            App::Welcome(a) => a.key(ev),
        }
    }

    pub fn click(&mut self, lx: i32, ly: i32, w: i32, h: i32, p: &Palette) -> AppAction {
        match self {
            App::Terminal(a) => a.click(lx, ly, w, h),
            App::Files(a) => a.click(lx, ly, w, h, p),
            App::Editor(a) => a.click(lx, ly, w, h, p),
            App::Settings(a) => a.click(lx, ly, w, h, p),
            App::Monitor(a) => a.click(lx, ly, w, h, p),
            App::Calculator(a) => a.click(lx, ly, w, h, p),
            App::Gallery(a) => a.click(lx, ly, w, h, p),
            App::Welcome(a) => a.click(lx, ly, w, h, p),
        }
    }

    pub fn tick(&mut self) {
        match self {
            App::Monitor(a) => a.tick(),
            App::Settings(a) => a.tick(),
            _ => {}
        }
    }

    /// Load a text file into the editor. Returns false for non-text paths.
    pub fn open_file(&mut self, path: &str) -> bool {
        match self {
            App::Editor(a) => {
                a.open(path);
                true
            }
            _ => false,
        }
    }
}

// ---- Terminal -------------------------------------------------------------

const SHELL_COMMANDS: [&str; 34] = [
    "help", "ls", "cd", "pwd", "cat", "echo", "sysinfo", "neofetch", "screenshot", "grep",
    "wc", "head", "tail", "date", "env", "history", "which", "man", "mkdir", "rm", "cp",
    "mv", "touch", "edit", "ps", "free", "uname", "time", "ifconfig", "services", "ping",
    "clear", "shutdown", "reboot",
];

pub struct TerminalApp {
    shell: Shell,
    lines: Vec<String>,
    input: String,
    scroll: usize,
    history_idx: usize,
    ctrl: bool,
}

impl TerminalApp {
    fn new() -> TerminalApp {
        let mut t = TerminalApp {
            shell: Shell::new(),
            lines: Vec::new(),
            input: String::new(),
            scroll: 0,
            history_idx: 0,
            ctrl: false,
        };
        t.lines.push(String::from("Syro OS 0.1.0 - terminal ready"));
        t.lines.push(String::from("Type 'help' for commands, Tab to complete."));
        t
    }

    fn complete(&mut self) {
        let (before, word) = match self.input.rfind(' ') {
            Some(i) => (String::from(&self.input[..i + 1]), String::from(&self.input[i + 1..])),
            None => (String::new(), self.input.clone()),
        };
        let mut candidates: Vec<String> = Vec::new();
        if before.is_empty() {
            for cmd in SHELL_COMMANDS.iter() {
                if cmd.starts_with(&word) {
                    candidates.push(String::from(*cmd));
                }
            }
        }
        if let Ok(fd) = open(&self.shell.cwd, O_RDONLY | O_DIRECTORY) {
            let mut i = 0;
            while let Some(d) = readdir(fd, i) {
                let name = String::from(cstr_from_buf(&d.name));
                if name.starts_with(&word) {
                    candidates.push(name);
                }
                i += 1;
            }
            close(fd);
        }
        candidates.sort();
        candidates.dedup();
        if candidates.len() == 1 {
            self.input = format!("{}{}", before, candidates[0]);
        } else if candidates.len() > 1 {
            self.lines.push(format!("{}candidates: {}", before, candidates.join("  ")));
        }
    }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, focused: bool, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        title_bar(s, x, y, w, "bash - Syro terminal", p);
        button(s, x + w - 44, y + 3, 18, 18, "^", p, false, mouse);
        button(s, x + w - 23, y + 3, 18, 18, "v", p, false, mouse);

        let cy = y + 29;
        let line_h = 16;
        let rows = ((h - 34) / line_h).max(1) as usize;
        let cols = ((w - 16) / 8).max(1) as usize;
        let prompt = format!("{} $ ", self.shell.cwd);
        let mut display: Vec<(String, bool)> = Vec::new();
        for l in &self.lines {
            if l.is_empty() {
                display.push((String::new(), false));
            }
            let mut start = 0usize;
            while start < l.len() {
                let mut end = start.saturating_add(cols).min(l.len());
                while end > start && !l.is_char_boundary(end) {
                    end -= 1;
                }
                // A single glyph wider than the column budget still advances.
                if end == start {
                    end = start + 1;
                    while end < l.len() && !l.is_char_boundary(end) {
                        end += 1;
                    }
                }
                display.push((String::from(&l[start..end]), false));
                start = end;
            }
        }
        display.push((format!("{}{}", prompt, self.input), true));
        let total = display.len();
        let max_scroll = total.saturating_sub(rows);
        let start = total.saturating_sub(rows).saturating_sub(self.scroll.min(max_scroll));
        let mut yy = cy + 2;
        for (n, (line, is_prompt)) in display.iter().skip(start).take(rows).enumerate() {
            let color = if *is_prompt { p.accent2 } else if n + start + 1 == total { p.text } else { p.dim };
            s.draw_text(x + CONTENT_PAD, yy, line, color, 1);
            yy += line_h;
        }
        if focused {
            let cur = format!("{}{}", prompt, self.input);
            let cx = x + CONTENT_PAD + ((cur.len() % cols) as i32) * 8;
            s.fill_rect(cx, yy - line_h, 8, 14, p.accent);
        }
        if max_scroll > 0 {
            let track_x = x + w - 5;
            let track_y = cy + 2;
            let track_h = rows as i32 * line_h - 4;
            s.fill_rect(track_x, track_y, 3, track_h, p.panel2);
            let thumb_h = (track_h * rows as i32 / total as i32).max(8);
            let ty = track_y + (track_h - thumb_h) * self.scroll.min(max_scroll) as i32 / max_scroll as i32;
            s.fill_rect(track_x, ty, 3, thumb_h, p.accent);
        }
        status_bar(s, x, y, w, h, "Enter: run   Tab: complete   Up/Down: history   PgUp/PgDn: scroll", p);
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind != EV_KEY {
            return AppAction::None;
        }
        if ev.code == key::LCTRL {
            self.ctrl = ev.value != 0;
            return AppAction::None;
        }
        if ev.value == 0 {
            return AppAction::None;
        }
        if self.ctrl {
            if ev.ch == b'u' as u32 || ev.ch == b'U' as u32 {
                self.input.clear();
            }
            self.ctrl = false;
            return AppAction::None;
        }
        match ev.code {
            key::ENTER => {
                let cmd = self.input.clone();
                self.lines.push(format!("{} $ {}", self.shell.cwd, cmd));
                self.input.clear();
                self.scroll = 0;
                self.history_idx = self.shell.history.len();
                let lines = &mut self.lines;
                let mut out = |l: &str| {
                    if l == "\x1b[2J" { lines.clear(); } else { lines.push(String::from(l)); }
                };
                self.shell.exec(&cmd, &mut out);
                self.history_idx = self.shell.history.len();
            }
            key::BACKSPACE => { self.input.pop(); }
            key::LEFT => {
                // The terminal is line-oriented; left/right move through history
                // so both arrow pairs remain useful without a cursor API.
                self.history_idx = self.history_idx.saturating_sub(1);
                self.recall_history();
            }
            key::RIGHT => {
                if self.history_idx < self.shell.history.len() {
                    self.history_idx += 1;
                    self.recall_history();
                }
            }
            key::UP => {
                self.history_idx = self.shell.history.len().saturating_sub(1).min(self.history_idx + 1);
                self.recall_history();
            }
            key::DOWN => {
                self.history_idx = self.history_idx.saturating_sub(1);
                if self.history_idx == 0 {
                    self.input.clear();
                } else {
                    self.recall_history();
                }
            }
            key::PAGEUP => self.scroll += 1,
            key::PAGEDOWN => self.scroll = self.scroll.saturating_sub(1),
            key::TAB => self.complete(),
            _ => {
                if let Some(ch) = key_printable(ev) {
                    self.input.push(ch);
                }
            }
        }
        AppAction::None
    }

    fn recall_history(&mut self) {
        self.input = self.shell.history.get(self.history_idx).cloned().unwrap_or_default();
    }

    fn click(&mut self, lx: i32, ly: i32, w: i32, h: i32) -> AppAction {
        if ly < 24 {
            if lx >= w - 44 && lx < w - 26 { self.scroll += 1; }
            if lx >= w - 23 { self.scroll = self.scroll.saturating_sub(1); }
        } else if ly >= h - 20 {
            self.scroll = 0;
        }
        AppAction::None
    }
}

// ---- File manager ---------------------------------------------------------

pub struct FilesApp {
    path: String,
    entries: Vec<(String, bool, u64)>,
    sel: usize,
    status: String,
    mode: usize, // 0 browse, 1 new folder, 2 rename
    input: String,
}

impl FilesApp {
    fn new() -> FilesApp {
        let mut f = FilesApp {
            path: String::from("/"),
            entries: Vec::new(),
            sel: 0,
            status: String::from("Ready"),
            mode: 0,
            input: String::new(),
        };
        f.refresh();
        f
    }

    fn refresh(&mut self) {
        self.entries.clear();
        if let Ok(fd) = open(&self.path, O_RDONLY | O_DIRECTORY) {
            let mut map: BTreeMap<String, (bool, u64)> = BTreeMap::new();
            let mut i = 0;
            while let Some(d) = readdir(fd, i) {
                let name = String::from(cstr_from_buf(&d.name));
                let size = stat(&join_path(&self.path, &name)).map(|s| s.size).unwrap_or(0);
                map.insert(name, (d.mode == FT_DIR, size));
                i += 1;
            }
            close(fd);
            for (name, (is_dir, size)) in map {
                self.entries.push((name, is_dir, size));
            }
        }
        if self.sel >= self.entries.len() {
            self.sel = self.entries.len().saturating_sub(1);
        }
    }

    fn parent(&mut self) {
        if self.path == "/" { return; }
        let trimmed = self.path.trim_end_matches('/');
        self.path = match trimmed.rfind('/') {
            Some(0) => String::from("/"),
            Some(i) => String::from(&trimmed[..i]),
            None => String::from("/"),
        };
        self.sel = 0;
        self.mode = 0;
        self.refresh();
    }

    fn enter(&mut self) -> AppAction {
        let Some((name, is_dir, _)) = self.entries.get(self.sel).cloned() else {
            self.status = String::from("Nothing selected");
            return AppAction::None;
        };
        if is_dir {
            self.path = join_path(&self.path, &name);
            self.sel = 0;
            self.refresh();
            self.status = format!("Opened {}", self.path);
            AppAction::None
        } else {
            let path = join_path(&self.path, &name);
            self.status = format!("Opening {}", name);
            AppAction::OpenFile(path)
        }
    }

    fn commit_input(&mut self) {
        let name = self.input.trim().to_string();
        if name.is_empty() || name.contains('/') {
            self.status = String::from("Invalid name");
            self.mode = 0;
            return;
        }
        match self.mode {
            1 => {
                let path = join_path(&self.path, &name);
                match mkdir(&path) {
                    Ok(()) => self.status = format!("Created {}", name),
                    Err(e) => self.status = format!("Create failed ({})", e),
                }
            }
            2 => {
                if let Some((old, _, _)) = self.entries.get(self.sel).cloned() {
                    let from = join_path(&self.path, &old);
                    let to = join_path(&self.path, &name);
                    match rename(&from, &to) {
                        Ok(()) => self.status = format!("Renamed to {}", name),
                        Err(e) => self.status = format!("Rename failed ({})", e),
                    }
                }
            }
            _ => {}
        }
        self.mode = 0;
        self.input.clear();
        self.refresh();
    }

    fn delete_selected(&mut self) {
        let Some((name, _, _)) = self.entries.get(self.sel).cloned() else { return };
        let path = join_path(&self.path, &name);
        match unlink(&path) {
            Ok(()) => self.status = format!("Deleted {}", name),
            Err(e) => self.status = format!("Delete failed ({})", e),
        }
        self.refresh();
    }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        let sidebar = 112;
        s.fill_rect(x, y, sidebar, h, p.panel);
        s.fill_rect(x + sidebar - 1, y, 1, h, p.border);
        s.draw_text(x + 8, y + 8, "LOCATIONS", p.dim, 1);
        let places = ["Home", "Root", "Disk", "Welcome"];
        for (i, place) in places.iter().enumerate() {
            let py = y + 30 + i as i32 * 28;
            let active = (i == 0 && self.path == "/home/root")
                || (i == 1 && self.path == "/")
                || (i == 2 && self.path == "/disk");
            if active {
                s.fill_round_rect(x + 4, py - 3, sidebar - 8, 24, 3, p.selection);
                s.fill_rect(x + 4, py - 3, 2, 24, p.accent);
            }
            s.draw_text(x + 12, py + 2, place, if active { p.accent2 } else { p.dim }, 1);
        }

        let mx = x + sidebar;
        s.fill_rect(mx, y, w - sidebar, 30, p.panel2);
        s.fill_rect(mx, y + 29, w - sidebar, 1, p.border);
        button(s, mx + 4, y + 4, 28, 22, "<", p, false, mouse);
        button(s, mx + 36, y + 4, 28, 22, "^", p, false, mouse);
        button(s, mx + 68, y + 4, 46, 22, "New", p, self.mode == 1, mouse);
        button(s, mx + 118, y + 4, 54, 22, "Rename", p, self.mode == 2, mouse);
        button(s, mx + 176, y + 4, 52, 22, "Delete", p, false, mouse);
        button(s, mx + 232, y + 4, 46, 22, "Open", p, false, mouse);
        s.draw_text(mx + 6, y + 34, &self.path, p.accent2, 1);

        let mut yy = y + 54;
        if self.mode != 0 {
            let label = if self.mode == 1 { "New folder" } else { "Rename" };
            s.fill_round_rect(mx + 4, yy - 2, w - sidebar - 8, 22, 3, p.selection);
            s.draw_text(mx + 10, yy + 4, label, p.dim, 1);
            s.draw_text(mx + 84, yy + 4, &self.input, p.text, 1);
            s.fill_rect(mx + 84 + self.input.len() as i32 * 8, yy + 3, 2, 14, p.accent);
            yy += 28;
        }

        let list_top = yy;
        let row_h = 20;
        let max_rows = ((y + h - 24 - list_top) / row_h).max(0) as usize;
        for (i, (name, is_dir, size)) in self.entries.iter().enumerate().take(max_rows) {
            let ry = list_top + i as i32 * row_h;
            if i == self.sel {
                s.fill_rect(mx + 2, ry, w - sidebar - 4, row_h, p.selection);
                s.fill_rect(mx + 2, ry, 2, row_h, p.accent);
            } else if i % 2 == 0 {
                s.fill_rect(mx + 2, ry, w - sidebar - 4, row_h, mix(p.window, p.panel2, 40));
            }
            let icon = if *is_dir { p.warning } else { p.accent2 };
            s.fill_rect(mx + 8, ry + 4, 12, 12, icon);
            s.draw_text(mx + 10, ry + 5, if *is_dir { "F" } else { "f" }, p.on_accent, 1);
            s.draw_text(mx + 26, ry + 4, &short_name(name, 24), if *is_dir { p.accent2 } else { p.text }, 1);
            if !*is_dir {
                let size_text = format!("{}B", size);
                s.draw_text(x + w - 12 - size_text.len() as i32 * 8, ry + 4, &size_text, p.dim, 1);
            }
        }
        if self.entries.is_empty() {
            s.draw_text(mx + 10, list_top, "(empty directory)", p.dim, 1);
        }
        status_bar(s, x, y, w, h, &format!("{} items   {}", self.entries.len(), self.status), p);
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind != EV_KEY || ev.value == 0 { return AppAction::None; }
        if self.mode != 0 {
            match ev.code {
                key::ENTER => self.commit_input(),
                key::ESC => { self.mode = 0; self.input.clear(); self.status = String::from("Cancelled"); }
                key::BACKSPACE => { self.input.pop(); }
                _ => { if let Some(ch) = key_printable(ev) { self.input.push(ch); } }
            }
            return AppAction::None;
        }
        match ev.code {
            key::UP => self.sel = self.sel.saturating_sub(1),
            key::DOWN => {
                if self.sel + 1 < self.entries.len() { self.sel += 1; }
            }
            key::ENTER => return self.enter(),
            key::BACKSPACE => self.parent(),
            key::DELETE => self.delete_selected(),
            key::F2 => {
                if let Some((name, _, _)) = self.entries.get(self.sel) {
                    self.input = name.clone();
                    self.mode = 2;
                }
            }
            key::HOME => self.sel = 0,
            key::END => self.sel = self.entries.len().saturating_sub(1),
            _ => {
                if ev.ch == b'n' as u32 || ev.ch == b'N' as u32 {
                    self.input.clear();
                    self.mode = 1;
                }
            }
        }
        AppAction::None
    }

    fn click(&mut self, lx: i32, ly: i32, _w: i32, h: i32, p: &Palette) -> AppAction {
        let sidebar = 112;
        let _ = p;
        if lx < sidebar {
            match (ly - 30) / 28 {
                0 => { self.path = String::from("/home/root"); self.sel = 0; self.refresh(); }
                1 => { self.path = String::from("/"); self.sel = 0; self.refresh(); }
                2 => { self.path = String::from("/disk"); self.sel = 0; self.refresh(); }
                3 => return AppAction::OpenApp(AppId::Welcome),
                _ => {}
            }
            return AppAction::None;
        }
        let mx = lx - sidebar;
        if ly < 30 {
            if mx >= 4 && mx < 32 { self.parent(); }
            else if mx >= 36 && mx < 64 { self.parent(); }
            else if mx >= 68 && mx < 114 { self.input.clear(); self.mode = 1; }
            else if mx >= 118 && mx < 172 {
                if let Some((name, _, _)) = self.entries.get(self.sel) {
                    self.input = name.clone();
                    self.mode = 2;
                }
            } else if mx >= 176 && mx < 228 { self.delete_selected(); }
            else if mx >= 232 { return self.enter(); }
            return AppAction::None;
        }
        let mut list_top = 54;
        if self.mode != 0 { list_top += 28; }
        if ly >= list_top && ly < h - 24 {
            let idx = ((ly - list_top) / 20) as usize;
            if idx < self.entries.len() {
                if idx == self.sel { return self.enter(); }
                self.sel = idx;
            }
        }
        AppAction::None
    }
}

// ---- Text editor ----------------------------------------------------------

pub struct EditorApp {
    path: String,
    lines: Vec<String>,
    cx: usize,
    cy: usize,
    modified: bool,
    status: String,
    ctrl: bool,
    scroll: usize,
}

impl EditorApp {
    fn new() -> EditorApp {
        let mut e = EditorApp {
            path: String::from("/home/root/notes.txt"),
            lines: Vec::new(),
            cx: 0,
            cy: 0,
            modified: false,
            status: String::new(),
            ctrl: false,
            scroll: 0,
        };
        e.open(&e.path.clone());
        e
    }

    fn open(&mut self, path: &str) {
        let _ = mkdir("/home");
        let _ = mkdir("/home/root");
        self.path = String::from(path);
        match read_file(path) {
            Ok(data) => {
                let text = String::from_utf8_lossy(&data);
                self.lines = text.lines().map(String::from).collect();
                if self.lines.is_empty() { self.lines.push(String::new()); }
                self.status = format!("loaded {} lines", self.lines.len());
            }
            Err(_) => {
                self.lines = vec![String::from("# Syro OS notes"), String::from("Type here and press Ctrl+S to save.")];
                self.status = String::from("new file");
                self.modified = true;
            }
        }
        self.cx = 0;
        self.cy = 0;
        self.scroll = 0;
        self.modified = false;
    }

    fn new_file(&mut self) {
        let _ = mkdir("/home");
        let _ = mkdir("/home/root");
        for n in 1..100 {
            let path = format!("/home/root/note-{}.txt", n);
            if read_file(&path).is_err() {
                let _ = write_file(&path, b"");
                self.open(&path);
                self.status = String::from("new file created");
                return;
            }
        }
        self.status = String::from("no free note name");
    }

    fn save(&mut self) {
        let mut text = String::new();
        for (i, l) in self.lines.iter().enumerate() {
            text.push_str(l);
            if i + 1 < self.lines.len() { text.push('\n'); }
        }
        match write_file(&self.path, text.as_bytes()) {
            Ok(()) => {
                self.modified = false;
                self.status = format!("saved {} bytes", text.len());
            }
            Err(e) => self.status = format!("save failed ({})", e),
        }
    }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        title_bar(s, x, y, w, "", p);
        let name = short_name(name_of(&self.path), 22);
        s.draw_text(x + 10, y + 7, &name, p.text, 1);
        if self.modified { s.draw_text(x + 12 + name.len() as i32 * 8, y + 7, "*", p.warning, 1); }
        button(s, x + w - 220, y + 2, 48, 20, "Open", p, false, mouse);
        button(s, x + w - 168, y + 2, 48, 20, "New", p, false, mouse);
        button(s, x + w - 116, y + 2, 52, 20, "Reload", p, false, mouse);
        button(s, x + w - 60, y + 2, 54, 20, "Save", p, self.modified, mouse);

        let top = y + 27;
        let bottom = y + h - 20;
        s.fill_rect(x, top, 42, bottom - top, p.panel);
        s.fill_rect(x + 41, top, 1, bottom - top, p.border);
        let line_h = 16;
        let rows = ((bottom - top - 4) / line_h).max(1) as usize;
        if self.cy >= self.scroll + rows { self.scroll = self.cy - rows + 1; }
        if self.cy < self.scroll { self.scroll = self.cy; }
        let mut yy = top + 3;
        for row in 0..rows {
            let idx = self.scroll + row;
            if idx == self.cy {
                s.fill_rect(x + 42, yy - 1, w - 42, line_h, p.selection);
            }
            s.draw_text(x + 5, yy, &format!("{:>3}", idx + 1), p.dim, 1);
            if let Some(line) = self.lines.get(idx) {
                s.draw_text(x + 48, yy, line, p.text, 1);
                if idx == self.cy {
                    s.fill_rect(x + 48 + self.cx as i32 * 8, yy, 2, 14, p.accent);
                }
            }
            yy += line_h;
        }
        status_bar(
            s, x, y, w, h,
            &format!(" {}  Ln {}, Col {}  {}", short_name(&self.path, 28), self.cy + 1, self.cx + 1, self.status),
            p,
        );
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind != EV_KEY { return AppAction::None; }
        if ev.code == key::LCTRL {
            self.ctrl = ev.value != 0;
            return AppAction::None;
        }
        if ev.value == 0 { return AppAction::None; }
        if self.ctrl {
            match ev.ch {
                c if c == b's' as u32 || c == b'S' as u32 => {
                    self.save();
                    self.ctrl = false;
                    return AppAction::Notify(String::from("File saved"));
                }
                c if c == b'o' as u32 || c == b'O' as u32 => {
                    self.status = String::from("Open a text file from Files");
                    self.ctrl = false;
                    return AppAction::OpenApp(AppId::Files);
                }
                c if c == b'n' as u32 || c == b'N' as u32 => {
                    self.new_file();
                    self.ctrl = false;
                    return AppAction::None;
                }
                _ => { self.ctrl = false; }
            }
        }
        let line = self.lines.get(self.cy).cloned().unwrap_or_default();
        match ev.code {
            key::ENTER => {
                let cx = self.cx.min(line.len());
                let rest = String::from(&line[cx..]);
                self.lines[self.cy] = String::from(&line[..cx]);
                self.lines.insert(self.cy + 1, rest);
                self.cy += 1;
                self.cx = 0;
                self.modified = true;
            }
            key::BACKSPACE => {
                if self.cx > 0 {
                    let cx = self.cx.min(line.len());
                    self.lines[self.cy] = format!("{}{}", &line[..cx - 1], &line[cx..]);
                    self.cx -= 1;
                    self.modified = true;
                } else if self.cy > 0 {
                    let prev_len = self.lines[self.cy - 1].len();
                    let cur = self.lines.remove(self.cy);
                    self.cy -= 1;
                    self.lines[self.cy].push_str(&cur);
                    self.cx = prev_len;
                    self.modified = true;
                }
            }
            key::DELETE => {
                let cx = self.cx.min(line.len());
                if cx < line.len() {
                    self.lines[self.cy] = format!("{}{}", &line[..cx], &line[cx + 1..]);
                    self.modified = true;
                }
            }
            key::LEFT => self.cx = self.cx.saturating_sub(1),
            key::RIGHT => self.cx = (self.cx + 1).min(line.len()),
            key::HOME => self.cx = 0,
            key::END => self.cx = line.len(),
            key::UP => {
                if self.cy > 0 {
                    self.cy -= 1;
                    let len = self.lines.get(self.cy).map(|l| l.len()).unwrap_or(0);
                    self.cx = self.cx.min(len);
                }
            }
            key::DOWN => {
                if self.cy + 1 < self.lines.len() {
                    self.cy += 1;
                    let len = self.lines.get(self.cy).map(|l| l.len()).unwrap_or(0);
                    self.cx = self.cx.min(len);
                }
            }
            key::TAB => {
                let cx = self.cx.min(line.len());
                self.lines[self.cy] = format!("{}    {}", &line[..cx], &line[cx..]);
                self.cx += 4;
                self.modified = true;
            }
            _ => {
                if let Some(ch) = key_printable(ev) {
                    let cx = self.cx.min(line.len());
                    self.lines[self.cy] = format!("{}{}{}", &line[..cx], ch, &line[cx..]);
                    self.cx += 1;
                    self.modified = true;
                }
            }
        }
        AppAction::None
    }

    fn click(&mut self, lx: i32, ly: i32, w: i32, h: i32, p: &Palette) -> AppAction {
        let _ = p;
        if ly < 24 {
            if lx >= w - 220 && lx < w - 172 {
                self.status = String::from("Open a text file from Files");
                return AppAction::OpenApp(AppId::Files);
            }
            if lx >= w - 168 && lx < w - 116 { self.new_file(); return AppAction::None; }
            if lx >= w - 116 && lx < w - 60 {
                let path = self.path.clone();
                self.open(&path);
                return AppAction::None;
            }
            if lx >= w - 60 { self.save(); return AppAction::Notify(String::from("File saved")); }
            return AppAction::None;
        }
        if lx >= 42 && ly >= 27 && ly < h - 20 {
            let row = ((ly - 30) / 16).max(0) as usize + self.scroll;
            if row < self.lines.len() {
                self.cy = row;
                self.cx = ((lx - 48) / 8).max(0) as usize;
                self.cx = self.cx.min(self.lines[row].len());
            }
        }
        AppAction::None
    }
}

// ---- Settings -------------------------------------------------------------

const SETTINGS_CATS: [&str; 6] = ["System", "Personalization", "Accounts", "Time & language", "Network", "About"];
const ACCENTS: [u32; 5] = [0x4f7cff, 0x00b894, 0xe17055, 0xa55eea, 0xf1c40f];
const TIMEOUTS: [u64; 3] = [0, 60_000, 300_000];
const TIMEOUT_LABELS: [&str; 3] = ["Off", "1 min", "5 min"];

pub struct SettingsApp {
    category: usize,
    selection: usize,
    wall_names: Vec<String>,
    wall_textures: Vec<Option<Texture>>,
    wall_sel: usize,
    theme_names: Vec<String>,
    theme_textures: Vec<Option<Texture>>,
    sound_names: Vec<String>,
    theme: String,
    accent: u32,
    idle_timeout_ms: u64,
    hostname: String,
    locale: String,
    user: String,
    ip: String,
    mask: String,
    gw: String,
    fb: String,
    total_kib: u64,
    free_kib: u64,
    up_s: u64,
    nproc: u32,
}

impl SettingsApp {
    fn new() -> SettingsApp {
        let walls = crate::store::wallpaper_assets();
        let wall_names: Vec<String> = walls.iter().map(|(n, _)| n.clone()).collect();
        let wall_textures: Vec<Option<Texture>> = walls.into_iter().map(|(_, t)| Some(t)).collect();
        let wall_sel = settings_get("wallpaper")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(wall_names.len().saturating_sub(1));
        let mut theme_names = Vec::new();
        let mut theme_textures = Vec::new();
        for (id, _, rel) in manifest_entries("theme-preview") {
            theme_textures.push(Texture::load(&asset_path(&rel)));
            theme_names.push(id);
        }
        let sound_names: Vec<String> = ["sound", "login-sound", "notification-sound", "system-info-sound", "ambient-sound", "error-sound"]
            .iter()
            .flat_map(|k| manifest_entries(k).into_iter().map(|(id, _, _)| id))
            .collect();
        let theme = settings_get("theme").unwrap_or_else(|| String::from("dark"));
        let accent = settings_get("accent").and_then(|v| parse_hex(&v)).unwrap_or(0x4f7cff);
        let idle_timeout_ms = settings_get("idle_timeout_ms").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        let hostname = read_text_or("/etc/hostname", "syro");
        let locale = read_text_or("/etc/locale", "en_US.UTF-8");
        let user = syro_service::call("session", "who").unwrap_or_else(|| String::from("root"));
        let net = net_info();
        let fb = fb_info();
        let info = sysinfo();
        SettingsApp {
            category: 0, selection: 0, wall_names, wall_textures, wall_sel,
            theme_names, theme_textures, sound_names, theme, accent, idle_timeout_ms,
            hostname, locale, user,
            ip: format_ip(net.ip), mask: format_ip(net.mask), gw: format_ip(net.gw),
            fb: format!("{}x{}x{}", fb.width, fb.height, fb.bpp),
            total_kib: info.total_pages * 4, free_kib: info.free_pages * 4,
            up_s: info.uptime_ms / 1000, nproc: info.nproc,
        }
    }

    fn tick(&mut self) {
        let info = sysinfo();
        self.free_kib = info.free_pages * 4;
        self.total_kib = info.total_pages * 4;
        self.up_s = info.uptime_ms / 1000;
        self.nproc = info.nproc;
    }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        let sidebar = 120;
        s.fill_rect(x, y, sidebar, h, p.panel);
        s.fill_rect(x + sidebar - 1, y, 1, h, p.border);
        s.draw_text(x + 8, y + 8, "SETTINGS", p.dim, 1);
        for (i, cat) in SETTINGS_CATS.iter().enumerate() {
            let cy = y + 28 + i as i32 * 28;
            if i == self.category {
                s.fill_round_rect(x + 4, cy - 3, sidebar - 8, 23, 3, p.accent);
                s.draw_text(x + 10, cy + 3, cat, p.on_accent, 1);
            } else {
                s.draw_text(x + 10, cy + 3, cat, p.text, 1);
            }
        }
        let mx = x + sidebar + 12;
        let my = y + 6;
        let cw = w - sidebar - 24;
        match self.category {
            0 => self.draw_system(s, mx, my, cw, p, mouse),
            1 => self.draw_personalization(s, mx, my, cw, h, p, mouse),
            2 => self.draw_accounts(s, mx, my, p, mouse),
            3 => self.draw_time(s, mx, my, p),
            4 => self.draw_network(s, mx, my, p),
            _ => self.draw_about(s, mx, my, p),
        }
    }

    fn row(&self, s: &Screen, x: i32, y: i32, key: &str, value: &str, p: &Palette) {
        s.draw_text(x, y, key, p.dim, 1);
        s.draw_text(x + 116, y, &short_name(value, 30), p.text, 1);
    }

    fn draw_system(&self, s: &Screen, x: i32, y: i32, w: i32, p: &Palette, mouse: (i32, i32)) {
        s.draw_text(x, y + 6, "System", p.accent2, 2);
        let used = self.total_kib.saturating_sub(self.free_kib);
        let rows = [
            ("Hostname", self.hostname.clone()),
            ("OS", String::from("Syro OS 0.1.0 x86_64")),
            ("Uptime", format!("{}m {}s", self.up_s / 60, self.up_s % 60)),
            ("Memory", format!("{} / {} KiB", used, self.total_kib)),
            ("Processes", format!("{}", self.nproc)),
            ("Display", self.fb.clone()),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            self.row(s, x, y + 32 + i as i32 * 20, k, v, p);
        }
        let by = y + 32 + rows.len() as i32 * 20 + 8;
        button(s, x, by, 150, 26, "Power menu", p, false, mouse);
        button(s, x + 158, by, 120, 26, "Lock", p, false, mouse);
        button(s, x + 286, by, 70, 26, "Sound", p, false, mouse);
        s.draw_text(x, by + 38, "Idle timeout", p.dim, 1);
        for (i, label) in TIMEOUT_LABELS.iter().enumerate() {
            button(s, x + 100 + i as i32 * 72, by + 33, 66, 24, label, p, TIMEOUTS[i] == self.idle_timeout_ms, mouse);
        }
        let _ = w;
    }

    fn draw_personalization(&self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.draw_text(x, y + 6, "Personalization", p.accent2, 2);
        let visible = 5usize.min(self.wall_names.len());
        let start = self.wall_sel.saturating_sub(1).min(self.wall_names.len().saturating_sub(visible));
        for i in 0..visible {
            let idx = start + i;
            let yy = y + 30 + i as i32 * 30;
            if yy + 28 > y + h - 4 { break; }
            if idx == self.wall_sel {
                s.fill_round_rect(x - 4, yy - 2, 236, 28, 3, p.selection);
                s.fill_rect(x - 4, yy - 2, 2, 28, p.accent);
            }
            if let Some(Some(tex)) = self.wall_textures.get(idx) {
                tex.draw(s, x, yy, 42, 24);
            } else {
                s.fill_rect(x, yy, 42, 24, p.panel2);
            }
            s.draw_text(x + 48, yy + 3, &short_name(&self.wall_names[idx], 20), p.text, 1);
            if idx == self.wall_sel { s.draw_text(x + 48, yy + 15, "active", p.success, 1); }
        }
        let indicator = format!("{}/{}", self.wall_sel + 1, self.wall_names.len());
        s.draw_text(x + w - indicator.len() as i32 * 8 - 4, y + 8, &indicator, p.dim, 1);
        let ay = y + 30 + visible as i32 * 30 + 6;
        s.draw_text(x, ay, "Accent", p.dim, 1);
        for (i, color) in ACCENTS.iter().enumerate() {
            let ax = x + 62 + i as i32 * 34;
            s.round_rect(ax, ay - 2, 28, 18, 3, *color, p.border);
            if *color == self.accent { s.frame_rect(ax - 2, ay - 4, 32, 22, p.text); }
            if hovered(mouse, ax, ay - 2, 28, 18) { s.frame_rect(ax - 1, ay - 3, 30, 20, p.text); }
        }
        let ty = ay + 28;
        s.draw_text(x, ty, "Theme", p.dim, 1);
        for (i, name) in ["dark", "light", "high-contrast"].iter().enumerate() {
            button(s, x + 62 + i as i32 * 74, ty - 3, 70, 22, name, p, *name == self.theme, mouse);
        }
    }

    fn draw_accounts(&self, s: &Screen, x: i32, y: i32, p: &Palette, mouse: (i32, i32)) {
        s.draw_text(x, y + 6, "Accounts", p.accent2, 2);
        self.row(s, x, y + 34, "Signed in as", &self.user, p);
        s.fill_rect(x, y + 62, 40, 40, p.accent);
        let initial = self.user.chars().next().unwrap_or('?');
        let mut buf = [0u8; 4];
        let g = initial.encode_utf8(&mut buf);
        s.draw_text(x + 20 - Screen::text_width(g, 2) / 2, y + 68, g, p.on_accent, 2);
        button(s, x, y + 116, 150, 26, "Switch user", p, false, mouse);
        button(s, x + 158, y + 116, 120, 26, "Sign out", p, false, mouse);
        button(s, x, y + 150, 150, 26, "Lock screen", p, false, mouse);
        s.draw_text(x, y + 194, "Demo password: syro", p.dim, 1);
    }

    fn draw_time(&self, s: &Screen, x: i32, y: i32, p: &Palette) {
        s.draw_text(x, y + 6, "Time & language", p.accent2, 2);
        let t = rtc_now();
        let days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        let wday = days.get((t.wday as usize) % 7).copied().unwrap_or("???");
        let rows = [
            ("Date", format!("{:04}-{:02}-{:02}", t.year, t.month, t.day)),
            ("Time", format!("{:02}:{:02}:{:02}", t.hour, t.min, t.sec)),
            ("Weekday", String::from(wday)),
            ("Locale", self.locale.clone()),
            ("Timezone", String::from("UTC")),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            self.row(s, x, y + 34 + i as i32 * 22, k, v, p);
        }
    }

    fn draw_network(&self, s: &Screen, x: i32, y: i32, p: &Palette) {
        s.draw_text(x, y + 6, "Network", p.accent2, 2);
        let net = net_info();
        let rows = [
            ("Interface", String::from("virtio-net0")),
            ("IP address", self.ip.clone()),
            ("Netmask", self.mask.clone()),
            ("Gateway", self.gw.clone()),
            ("Link", if net.link != 0 { String::from("up") } else { String::from("down") }),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            self.row(s, x, y + 34 + i as i32 * 22, k, v, p);
        }
        s.draw_text(x, y + 158, "Test: ping the gateway from the shell.", p.dim, 1);
    }

    fn draw_about(&self, s: &Screen, x: i32, y: i32, p: &Palette) {
        s.draw_text(x, y + 6, "About", p.accent2, 2);
        let rows = [
            ("Edition", String::from("Syro OS 0.1.0")),
            ("Architecture", String::from("x86_64 UEFI")),
            ("Kernel", String::from("Syro hybrid kernel")),
            ("Syscalls", String::from("43")),
            ("Services", String::from("12 healthy")),
            ("Wallpapers", format!("{}", self.wall_names.len())),
            ("Themes", format!("{}", self.theme_names.len())),
            ("Sounds", format!("{}", self.sound_names.len())),
            ("License", String::from("MIT OR Apache-2.0")),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            self.row(s, x, y + 30 + i as i32 * 18, k, v, p);
        }
        s.draw_text(x, y + 202, "Third-party ports: not integrated", p.dim, 1);
        if let Some(Some(tex)) = self.theme_textures.first() {
            tex.draw(s, x, y + 224, 64, 36);
            s.draw_text(x + 72, y + 232, "Shipped theme preview", p.dim, 1);
        }
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind != EV_KEY || ev.value == 0 { return AppAction::None; }
        match ev.code {
            key::UP => {
                if self.category == 1 { self.wall_sel = self.wall_sel.saturating_sub(1); }
                else { self.selection = self.selection.saturating_sub(1); }
            }
            key::DOWN => {
                if self.category == 1 {
                    if self.wall_sel + 1 < self.wall_names.len() { self.wall_sel += 1; }
                } else {
                    self.selection = (self.selection + 1).min(5);
                }
            }
            key::TAB => {
                self.category = (self.category + 1) % SETTINGS_CATS.len();
                self.selection = 0;
            }
            key::ENTER if self.category == 1 => return AppAction::SetWallpaper(self.wall_sel),
            _ => {}
        }
        AppAction::None
    }

    fn click(&mut self, lx: i32, ly: i32, w: i32, h: i32, p: &Palette) -> AppAction {
        let sidebar = 120;
        let _ = (w, h, p);
        if lx < sidebar {
            let idx = (ly - 28) / 28;
            if idx >= 0 && (idx as usize) < SETTINGS_CATS.len() {
                self.category = idx as usize;
                self.selection = 0;
            }
            return AppAction::None;
        }
        let mx = lx - sidebar - 12;
        let my = ly - 6;
        match self.category {
            0 => {
                let by = 32 + 6 * 20 + 8;
                if my >= by && my < by + 26 {
                    if mx >= 0 && mx < 150 { return AppAction::OpenPowerMenu; }
                    if mx >= 158 && mx < 278 { return AppAction::Lock; }
                    if mx >= 286 && mx < 356 { return AppAction::PlaySound(String::from("ui-pop")); }
                }
                if my >= by + 33 && my < by + 57 {
                    for (i, t) in TIMEOUTS.iter().enumerate() {
                        let bx = 100 + i as i32 * 72;
                        if mx >= bx && mx < bx + 66 {
                            self.idle_timeout_ms = *t;
                            return AppAction::SetIdleTimeout(*t);
                        }
                    }
                }
            }
            1 => {
                let visible = 5usize.min(self.wall_names.len());
                let start = self.wall_sel.saturating_sub(1).min(self.wall_names.len().saturating_sub(visible));
                for i in 0..visible {
                    let idx = start + i;
                    let yy = 30 + i as i32 * 30;
                    if my >= yy && my < yy + 28 {
                        self.wall_sel = idx;
                        return AppAction::SetWallpaper(idx);
                    }
                }
                let ay = 30 + visible as i32 * 30 + 6;
                if my >= ay - 2 && my < ay + 16 {
                    for (i, color) in ACCENTS.iter().enumerate() {
                        let ax = 62 + i as i32 * 34;
                        if mx >= ax && mx < ax + 28 {
                            self.accent = *color;
                            return AppAction::SetAccent(*color);
                        }
                    }
                }
                let ty = ay + 28;
                if my >= ty - 3 && my < ty + 19 {
                    for (i, name) in ["dark", "light", "high-contrast"].iter().enumerate() {
                        let bx = 62 + i as i32 * 74;
                        if mx >= bx && mx < bx + 70 {
                            self.theme = String::from(*name);
                            return AppAction::SetTheme(self.theme.clone());
                        }
                    }
                }
            }
            2 => {
                if my >= 116 && my < 142 {
                    if mx >= 0 && mx < 150 { return AppAction::SwitchUser; }
                    if mx >= 158 && mx < 278 { return AppAction::Logout; }
                }
                if my >= 150 && my < 176 && mx >= 0 && mx < 150 { return AppAction::Lock; }
            }
            _ => {}
        }
        AppAction::None
    }
}

// ---- System monitor -------------------------------------------------------

pub struct MonitorApp {
    total_pages: u64,
    free_pages: u64,
    uptime_ms: u64,
    procs: Vec<(i32, u32, String)>,
    hist: [u32; 40],
    tab: usize,
    sel: usize,
}

impl MonitorApp {
    fn new() -> MonitorApp {
        let mut m = MonitorApp {
            total_pages: 0, free_pages: 0, uptime_ms: 0,
            procs: Vec::new(), hist: [0u32; 40], tab: 0, sel: 0,
        };
        m.tick();
        m
    }

    fn tick(&mut self) {
        let info = sysinfo();
        self.total_pages = info.total_pages;
        self.free_pages = info.free_pages;
        self.uptime_ms = info.uptime_ms;
        let used = self.total_pages.saturating_sub(self.free_pages);
        let pct = if self.total_pages > 0 { (used * 100 / self.total_pages) as u32 } else { 0 };
        for i in 0..39 { self.hist[i] = self.hist[i + 1]; }
        self.hist[39] = pct;
        self.procs.clear();
        let n = info.nproc as usize;
        for i in 0..n.min(info.procs.len()) {
            let p = &info.procs[i];
            if p.pid == 0 { continue; }
            self.procs.push((p.pid, p.mem_pages, String::from(cstr_from_buf(&p.name))));
        }
    }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        s.draw_text(x + 10, y + 8, "System Monitor", p.accent2, 2);
        s.fill_rect(x + w - 76, y + 14, 6, 6, p.success);
        s.draw_text(x + w - 64, y + 12, "LIVE", p.success, 1);
        for (i, t) in ["Overview", "Processes"].iter().enumerate() {
            let tx = x + 10 + i as i32 * 92;
            button(s, tx, y + 30, 88, 20, t, p, self.tab == i, mouse);
        }
        button(s, x + w - 78, y + 30, 68, 20, "Refresh", p, false, mouse);

        if self.tab == 1 {
            let mut yy = y + 60;
            s.fill_rect(x + 10, yy, w - 20, 18, p.panel2);
            s.draw_text(x + 12, yy + 4, "PID   PAGES  NAME", p.dim, 1);
            yy += 20;
            for (n, (pid, pages, name)) in self.procs.iter().enumerate() {
                if yy + 14 > y + h - 4 { break; }
                if n == self.sel {
                    s.fill_rect(x + 10, yy - 1, w - 20, 15, p.selection);
                } else if n % 2 == 0 {
                    s.fill_rect(x + 10, yy - 1, w - 20, 15, mix(p.window, p.panel2, 40));
                }
                s.draw_text(x + 12, yy, &format!("{:<5} {:<6} {}", pid, pages, short_name(name, 28)), p.text, 1);
                yy += 15;
            }
            status_bar(s, x, y, w, h, "Tab: switch view   Refresh: resample", p);
            return;
        }

        let used = self.total_pages.saturating_sub(self.free_pages);
        let pct = if self.total_pages > 0 { (used * 100 / self.total_pages) as i32 } else { 0 };
        let mut yy = y + 60;
        s.round_rect(x + 10, yy, w - 20, 58, 4, p.panel2, p.border);
        s.draw_text(x + 18, yy + 8, "Memory", p.dim, 1);
        s.draw_text(x + w - 68, yy + 6, &format!("{}%", pct), p.accent2, 2);
        let bar_w = w - 36;
        s.fill_rect(x + 18, yy + 30, bar_w, 8, mix(p.panel2, p.text, 14));
        s.fill_rect(x + 18, yy + 30, (bar_w * pct / 100).max(0), 8, if pct > 85 { p.danger } else { p.success });
        s.draw_text(x + 18, yy + 42, &format!("{} / {} KiB", used * 4, self.total_pages * 4), p.dim, 1);
        yy += 68;
        s.round_rect(x + 10, yy, w - 20, 44, 4, p.panel2, p.border);
        let bw = (w - 28) / 40;
        for (i, v) in self.hist.iter().enumerate() {
            let bh = (36 * *v / 100).max(1) as i32;
            s.fill_rect(x + 14 + i as i32 * bw, yy + 40 - bh, bw.saturating_sub(1), bh, p.accent);
        }
        yy += 54;
        s.draw_text(x + 10, yy, &format!("Uptime {}.{} s   Processes {}   Selection {}", self.uptime_ms / 1000, (self.uptime_ms % 1000) / 100, self.procs.len(), self.sel + 1), p.text, 1);
        status_bar(s, x, y, w, h, "Live data from sysinfo()", p);
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind != EV_KEY || ev.value == 0 { return AppAction::None; }
        match ev.code {
            key::TAB => self.tab = (self.tab + 1) % 2,
            key::DOWN => self.sel = (self.sel + 1).min(self.procs.len().saturating_sub(1)),
            key::UP => self.sel = self.sel.saturating_sub(1),
            key::ENTER => { self.tick(); return AppAction::Notify(String::from("Statistics refreshed")); }
            _ => {}
        }
        AppAction::None
    }

    fn click(&mut self, lx: i32, ly: i32, w: i32, h: i32, p: &Palette) -> AppAction {
        let _ = p;
        if ly >= 30 && ly < 50 {
            if lx < 102 { self.tab = if lx < 98 { 0 } else { 1 }; }
            else if lx >= w - 78 {
                self.tick();
                return AppAction::Notify(String::from("Statistics refreshed"));
            }
        }
        if self.tab == 1 && ly >= 80 && ly < h - 20 {
            let idx = ((ly - 79) / 15) as usize;
            if idx < self.procs.len() { self.sel = idx; }
        }
        AppAction::None
    }
}

// ---- Calculator -----------------------------------------------------------

/// Recursive-descent expression evaluator: + - * / % parentheses and unary -.
pub fn eval_expr(expr: &str) -> Result<f64, &'static str> {
    if expr.len() > 256 {
        return Err("expression too long");
    }
    struct Parser<'a> { bytes: &'a [u8], pos: usize, depth: usize }
    impl Parser<'_> {
        fn skip(&mut self) { while self.pos < self.bytes.len() && self.bytes[self.pos] == b' ' { self.pos += 1; } }
        fn expr(&mut self) -> Result<f64, &'static str> {
            let mut v = self.term()?;
            loop {
                self.skip();
                let op = match self.bytes.get(self.pos).copied() { Some(b'+') => b'+', Some(b'-') => b'-', _ => break };
                self.pos += 1;
                let rhs = self.term()?;
                v = if op == b'+' { v + rhs } else { v - rhs };
            }
            Ok(v)
        }
        fn term(&mut self) -> Result<f64, &'static str> {
            let mut v = self.factor()?;
            loop {
                self.skip();
                let op = match self.bytes.get(self.pos).copied() { Some(b'*') => b'*', Some(b'/') => b'/', Some(b'%') => b'%', _ => break };
                self.pos += 1;
                let rhs = self.factor()?;
                v = match op {
                    b'*' => v * rhs,
                    b'/' => if rhs == 0.0 { return Err("divide by zero"); } else { v / rhs },
                    _ => if rhs == 0.0 { return Err("modulo by zero"); } else { v % rhs },
                };
            }
            Ok(v)
        }
        fn factor(&mut self) -> Result<f64, &'static str> {
            if self.depth >= 32 {
                return Err("expression too deep");
            }
            self.depth += 1;
            let result = self.factor_inner();
            self.depth -= 1;
            result
        }
        fn factor_inner(&mut self) -> Result<f64, &'static str> {
            self.skip();
            if self.pos >= self.bytes.len() { return Err("incomplete expression"); }
            if self.bytes[self.pos] == b'-' {
                self.pos += 1;
                return Ok(-self.factor()?);
            }
            if self.bytes[self.pos] == b'(' {
                self.pos += 1;
                let v = self.expr()?;
                self.skip();
                if self.bytes.get(self.pos) != Some(&b')') { return Err("missing )"); }
                self.pos += 1;
                return Ok(v);
            }
            let start = self.pos;
            while self.pos < self.bytes.len() && (self.bytes[self.pos].is_ascii_digit() || self.bytes[self.pos] == b'.') {
                self.pos += 1;
            }
            if start == self.pos { return Err("invalid character"); }
            let s = core::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "invalid number")?;
            s.parse::<f64>().map_err(|_| "invalid number")
        }
    }
    let mut p = Parser { bytes: expr.as_bytes(), pos: 0, depth: 0 };
    let v = p.expr()?;
    p.skip();
    if p.pos != p.bytes.len() { return Err("trailing input"); }
    Ok(v)
}

fn format_result(v: f64) -> String {
    if v.is_nan() { return String::from("NaN"); }
    if v.is_infinite() { return String::from(if v < 0.0 { "-Inf" } else { "Inf" }); }
    let whole = v as i64;
    let diff = v - whole as f64;
    let diff = if diff < 0.0 { -diff } else { diff };
    if diff < 0.00001 && v.abs() < 1e12 {
        return format!("{}", whole);
    }
    format!("{:.4}", v)
}

pub struct CalculatorApp {
    expr: String,
    result: String,
    history: Vec<String>,
    error: String,
}

impl CalculatorApp {
    fn new() -> CalculatorApp {
        CalculatorApp { expr: String::new(), result: String::from("0"), history: Vec::new(), error: String::new() }
    }

    fn evaluate(&mut self) {
        match eval_expr(&self.expr) {
            Ok(v) => {
                self.result = format_result(v);
                self.error.clear();
                if self.history.len() < 8 {
                    self.history.insert(0, format!("{} = {}", self.expr, self.result));
                }
                self.expr.clear();
            }
            Err(e) => { self.error = String::from(e); }
        }
    }

    fn press(&mut self, key: &str) {
        match key {
            "C" => { self.expr.clear(); self.result = String::from("0"); self.error.clear(); }
            "=" => self.evaluate(),
            "Back" => { self.expr.pop(); }
            _ => {
                if self.expr.len() + key.len() <= 128 {
                    self.expr.push_str(key);
                    self.error.clear();
                }
            }
        }
    }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        title_bar(s, x, y, w, "Calculator", p);
        s.round_rect(x + 10, y + 32, w - 20, 58, 4, p.panel2, p.border);
        s.draw_text(x + w - 22 - self.error.len() as i32 * 8, y + 38, &self.error, p.danger, 1);
        s.draw_text(x + 18, y + 42, &short_name(&self.expr, 32), p.dim, 1);
        let result = format!("= {}", self.result);
        s.draw_text(x + w - 18 - Screen::text_width(&result, 2), y + 62, &result, p.accent2, 2);
        if let Some(last) = self.history.first() {
            s.draw_text(x + 12, y + 96, &short_name(last, 38), p.dim, 1);
        }
        const KEYS: [&str; 20] = [
            "C", "(", ")", "/", "7", "8", "9", "*", "4", "5", "6", "-",
            "1", "2", "3", "+", "0", ".", "%", "=",
        ];
        let gw = ((w - 28) / 4).max(1);
        let gh = ((h - 140) / 5).clamp(1, 44);
        for (i, key) in KEYS.iter().enumerate() {
            let bx = x + 10 + (i % 4) as i32 * gw;
            let by = y + 116 + (i / 4) as i32 * gh;
            let active = *key == "=";
            button(s, bx + 2, by + 2, gw - 6, gh - 6, key, p, active, mouse);
        }
        status_bar(s, x, y, w, h, "Keyboard: digits, operators, Enter =, Esc clear", p);
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind != EV_KEY || ev.value == 0 { return AppAction::None; }
        match ev.code {
            key::ENTER => self.evaluate(),
            key::BACKSPACE | key::DELETE => self.press("Back"),
            key::ESC => self.press("C"),
            _ => {
                if let Some(ch) = key_printable(ev) {
                    let mut buf = [0u8; 4];
                    self.press(ch.encode_utf8(&mut buf));
                }
            }
        }
        AppAction::None
    }

    fn click(&mut self, lx: i32, ly: i32, w: i32, h: i32, p: &Palette) -> AppAction {
        let _ = p;
        const KEYS: [&str; 20] = [
            "C", "(", ")", "/", "7", "8", "9", "*", "4", "5", "6", "-",
            "1", "2", "3", "+", "0", ".", "%", "=",
        ];
        let gw = ((w - 28) / 4).max(1);
        let gh = ((h - 140) / 5).clamp(1, 44);
        if ly >= 116 {
            let col = ((lx - 10) / gw).max(0) as usize;
            let row = ((ly - 116) / gh).max(0) as usize;
            if col < 4 && row < 5 {
                self.press(KEYS[row * 4 + col]);
            }
        }
        AppAction::None
    }
}

// ---- Gallery --------------------------------------------------------------

pub struct GalleryApp {
    names: Vec<String>,
    textures: Vec<Texture>,
    sel: usize,
    status: String,
}

impl GalleryApp {
    fn new() -> GalleryApp {
        let walls = crate::store::wallpaper_assets();
        let sel = settings_get("wallpaper").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        let names: Vec<String> = walls.iter().map(|(n, _)| n.clone()).collect();
        let textures: Vec<Texture> = walls.into_iter().map(|(_, t)| t).collect();
        let sel = sel.min(textures.len().saturating_sub(1));
        GalleryApp { names, textures, sel, status: String::from("Select a wallpaper") }
    }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        title_bar(s, x, y, w, "Gallery", p);
        let count = format!("{}/{}", self.sel + 1, self.textures.len());
        s.draw_text(x + w - 12 - count.len() as i32 * 8, y + 8, &count, p.dim, 1);
        let preview_h = (h - 150).max(60);
        s.round_rect(x + 10, y + 32, w - 20, preview_h, 4, p.panel2, p.border);
        if let Some(tex) = self.textures.get(self.sel) {
            tex.draw(s, x + 14, y + 36, w - 28, preview_h - 8);
        }
        let name = self.names.get(self.sel).map(|s| short_name(s, 44)).unwrap_or_default();
        s.fill_rect(x + 14, y + preview_h + 26, w - 28, 18, p.shadow);
        s.draw_text(x + 20, y + preview_h + 28, &name, p.text, 1);
        let iy = y + preview_h + 50;
        let thumb_w = ((w - 24) / 6).min(80);
        for i in 0..6 {
            let idx = self.sel.saturating_sub(2) + i;
            if idx >= self.textures.len() { break; }
            let tx = x + 12 + i as i32 * (thumb_w + 2);
            if let Some(tex) = self.textures.get(idx) {
                tex.draw(s, tx, iy, thumb_w, 34);
            }
            if idx == self.sel { s.frame_rect(tx - 1, iy - 1, thumb_w + 2, 36, p.accent); }
        }
        let by = y + h - 30;
        button(s, x + 12, by, 70, 23, "< Prev", p, false, mouse);
        button(s, x + 88, by, 70, 23, "Apply", p, true, mouse);
        button(s, x + 164, by, 70, 23, "Next >", p, false, mouse);
        s.draw_text(x + 244, by + 7, &self.status, p.dim, 1);
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind != EV_KEY || ev.value == 0 { return AppAction::None; }
        match ev.code {
            key::LEFT => self.sel = self.sel.saturating_sub(1),
            key::RIGHT => {
                if self.sel + 1 < self.textures.len() { self.sel += 1; }
            }
            key::ENTER => {
                self.status = String::from("Wallpaper applied");
                return AppAction::SetWallpaper(self.sel);
            }
            _ => {}
        }
        AppAction::None
    }

    fn click(&mut self, lx: i32, ly: i32, _w: i32, h: i32, p: &Palette) -> AppAction {
        let _ = p;
        let by = h - 30;
        if ly >= by && ly < by + 23 {
            if lx >= 12 && lx < 82 { self.sel = self.sel.saturating_sub(1); }
            else if lx >= 88 && lx < 158 {
                self.status = String::from("Wallpaper applied");
                return AppAction::SetWallpaper(self.sel);
            } else if lx >= 164 && lx < 234 && self.sel + 1 < self.textures.len() {
                self.sel += 1;
            }
        }
        AppAction::None
    }
}

// ---- Welcome --------------------------------------------------------------

pub struct WelcomeApp;

impl WelcomeApp {
    fn new() -> WelcomeApp { WelcomeApp }

    fn draw(&mut self, s: &Screen, x: i32, y: i32, w: i32, h: i32, p: &Palette, mouse: (i32, i32)) {
        s.fill_rect(x, y, w, h, p.window);
        s.gradient_rect(x, y, w, 56, p.accent, p.accent2);
        s.draw_text(x + 14, y + 12, "Welcome to Syro OS", p.on_accent, 2);
        let max_chars = w - 32;
        s.draw_text(x + 16, y + 66, &clip("A desktop built from scratch: kernel, services, shell and GUI.", max_chars), p.text, 1);
        let tips = [
            "Start menu: launch all 8 built-in apps",
            "Files: create, rename, delete and open text files",
            "Terminal: history, completion and shell commands",
            "Settings: wallpaper, accent, theme and idle timeout",
            "Ctrl+L locks the screen; power menu restarts",
        ];
        for (i, tip) in tips.iter().enumerate() {
            s.fill_rect(x + 16, y + 92 + i as i32 * 22, 6, 6, p.accent);
            s.draw_text(x + 30, y + 89 + i as i32 * 22, &clip(tip, max_chars - 18), p.dim, 1);
        }
        let by = y + h - 48;
        let bw = (w - 44) / 3;
        button(s, x + 12, by, bw, 28, "Terminal", p, false, mouse);
        button(s, x + 22 + bw, by, bw, 28, "Files", p, false, mouse);
        button(s, x + 32 + bw * 2, by, bw, 28, "Settings", p, true, mouse);
    }

    fn key(&mut self, ev: &InputEvent) -> AppAction {
        if ev.kind == EV_KEY && ev.value != 0 && ev.code == key::ENTER {
            return AppAction::OpenApp(AppId::Settings);
        }
        AppAction::None
    }

    fn click(&mut self, lx: i32, ly: i32, w: i32, h: i32, p: &Palette) -> AppAction {
        let _ = (p, w);
        let by = h - 48;
        let bw = (w - 44) / 3;
        if ly >= by && ly < by + 28 {
            if lx >= 12 && lx < 12 + bw { return AppAction::OpenApp(AppId::Terminal); }
            if lx >= 22 + bw && lx < 22 + bw * 2 { return AppAction::OpenApp(AppId::Files); }
            if lx >= 32 + bw * 2 && lx < 32 + bw * 3 { return AppAction::OpenApp(AppId::Settings); }
        }
        AppAction::None
    }
}
