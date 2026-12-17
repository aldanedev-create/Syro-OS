# Phase 7 — App Completeness and Visual Design

Status: **completed and verified**
Owner: Syro OS maintainers
Target: make every built-in app do real work, and give the desktop a coherent,
polished visual identity instead of a collection of flat grey rectangles.

## Why

Phase 6 made sign-in, sessions, settings persistence and the power menu real.
The desktop still has three visible weaknesses:

1. **Several apps are displays, not tools.** Files can only browse; Editor can
   only edit one fixed note; Settings exposes some read-only rows; the Welcome
   button increments a counter; the Start menu launches only six apps.
2. **Themes are only half-applied.** `Palette` exists and recolours the login,
   power menu and confirmation dialog, but the shell and every app still draw
   with hard-coded `COLOR_*` constants. Choosing "light" leaves a dark desktop.
3. **There is no headless way to prove a GUI flow.** Live mouse/keyboard
   injection is unavailable in this container, so visual and interaction work
   can only be trusted through internal self-tests and framebuffer captures.

## Current baseline

| Area | Today | Gap |
|---|---|---|
| Apps | Terminal, Files, Editor, Settings, Monitor, Hello | 6 launchers; shallow operations |
| Theme | `/disk/settings.cfg` + `Palette` | palette not passed to shell/apps |
| Shell chrome | hard-coded colours | top bar/taskbar/windows ignore theme |
| Files | browse, back, double-click | no create/rename/delete/open-in-editor |
| Editor | one fixed path, Save | no open/reload/new |
| Welcome | click counter | no useful entry point |
| Verification | smoke test + ad-hoc captures | no repeatable UI self-test |

## Goals

- **G1 Real app operations.** Every built-in app must expose at least one
  meaningful, verifiable operation: Terminal line editing/history/completion,
  Files create/rename/delete/open, Editor open/reload/new/save, Settings
  interactive preferences, Monitor refresh/live data, Welcome shortcuts.
- **G2 New useful apps.** Add a working Calculator (expression evaluation,
  keyboard and mouse) and a Gallery that browses the 16 packaged wallpapers and
  applies one as wallpaper.
- **G3 Global design system.** One `Palette` is passed to the shell and every
  app. Dark, light and high-contrast themes recolour all chrome, controls,
  selection states and status colours. A small set of shared drawing helpers
  (rounded panels, gradient bars, themed buttons, tint overlay) gives the OS a
  consistent look.
- **G4 Visual polish.** Layered wallpaper scrim, accent gradient on the top bar
  and active window, rounded taskbar tiles with hover feedback, icon-driven
  Start menu, process/status pills, and toast feedback for app actions.
- **G5 Repeatable verification.** A `selftest=1` command-line flag exercises
  every app's draw/click/key path and prints `UI_SELFTEST_OK`. A `demo=apps`
  flag signs in and arranges a showcase desktop for framebuffer captures. Both
  are driven from the command line, so no injected input is needed.

## Work packages

### WP1 — Design system and palette plumbing (G3)

Files: `desktop/compositor/src/store.rs`, `desktop/gui-toolkit/src/lib.rs`,
`desktop/compositor/src/main.rs`, `desktop/compositor/src/apps.rs`.

1. Extend `Palette` with `window`, `title`, `accent2`, `selection`, `success`,
   `warning`, `danger`, `on_accent` and `scrim`; keep `palette(theme, accent)`
   as the single source of truth.
2. Add toolkit helpers: `fill_round_rect`, `round_rect`, `gradient_rect`,
   `tint_rect` and `button_themed`. All are clipping-safe and usable on the
   off-screen compositor buffer.
3. Pass `&Palette` and the pointer position into `App::draw`; replace the
   hard-coded `COLOR_*` usages in the shell and apps with palette colours.
4. Acceptance: switching theme in Settings changes top bar, taskbar, Start
   menu, window frames, every app and all buttons in the same frame.

### WP2 — App interaction model (G1, G2)

Files: `desktop/compositor/src/apps.rs`, `desktop/compositor/src/main.rs`.

1. Move `AppId` into `apps.rs` so apps can request launches. Add `AppAction`
   variants `OpenApp(AppId)`, `OpenFile(String)`, `SetIdleTimeout(u64)`.
2. Terminal: history with Up/Down, left/right/Home/End editing, Ctrl+L clear,
   Tab completion from built-in commands and current directory, clickable
   text area, scroll controls that keep the prompt visible.
3. Files: Up/New folder/Rename/Delete/Open toolbar using `mkdir`, `unlink`,
   `rename`, `stat` and `read_file`; double-click opens directories or sends
   `OpenFile` for text files; selection highlight and item count.
4. Editor: `open(path)`, `new_file()`, reload, Save/Save status, click-to-cursor
   retained. Files' Open action loads the file into the Editor window.
5. Settings: idle-timeout choices persisted to `/disk/settings.cfg`; accent,
   theme, wallpaper and account actions keep working; System/Network/About keep
   live syscall data.
6. Monitor: keep live memory/process data; add explicit Refresh feedback and a
   process selection row.
7. Welcome: replace the counter with real shortcuts (open Settings, open Files,
   open Terminal) and a keyboard-shortcut reference.
8. Calculator: expression parser with `+ - * / % ( )`, decimals and keyboard
   input; clickable keypad, history line and error handling.
9. Gallery: 16 packaged wallpaper thumbnails, prev/next selection, Apply sends
   `SetWallpaper`, showing the same wallpaper as Settings.
10. Acceptance: each app's operation is exercised by the UI self-test and at
    least one visible state change is captured in a framebuffer image.

### WP3 — Shell visual design (G4)

Files: `desktop/compositor/src/main.rs`, `desktop/gui-toolkit/src/lib.rs`.

1. Wallpaper scrim behind the top bar, taskbar and login card so white text is
   readable on every wallpaper.
2. Top bar: accent underline, active-app pill, themed network/volume/status
   icons, avatar with the signed-in initial, power control.
3. Taskbar: rounded start tile, search field, task buttons with hover
   highlight and accent underline, tray cluster, show-desktop edge.
4. Start menu: 8 app tiles in two columns, real packaged icons, section labels,
   themed footer with user and power.
5. Windows: layered shadow, rounded corners, accent title strip for the focused
   window, themed min/max/close controls with hover state.
6. Toast: short-lived notification bubble for `Notify` actions so feedback is
   visible without opening a separate log.
7. Acceptance: captures of sign-in, desktop, Start menu and a multi-window
   showcase show a consistent theme and no overlapping/illegible controls.

### WP4 — Headless verification and evidence (G5)

Files: `services/init-service/src/main.rs`, `desktop/compositor/src/main.rs`,
`tools/` (small helper script if needed), `evidence/`, `PROGRESS.md`.

1. Pass the kernel command line to `/bin/compositor` as its first argument.
2. `selftest=1`: after creating the off-screen buffer, run a deterministic
   self-test that constructs every app, draws it into a dummy screen, sends
   representative key/click events, checks calculator math and settings
   round-trips, then prints `UI_SELFTEST_OK` (or a clear failure line).
3. `demo=apps`: auto-authenticate the demo user and open a showcase set of
   windows for capture. This flag is for evidence only and is never in the
   shipped boot command line.
4. Boot with `desktop=1 selftest=1 demo=apps`, collect serial output and
   framebuffer captures into `evidence/`.
5. Keep the existing two-boot smoke test green.

## Order and dependencies

WP1 → WP2 → WP3 → WP4. The palette must be plumbed before apps are restyled,
and app actions must exist before the demo/self-test can drive them.

## Verification plan

- `cargo xtask build --component all` — zero errors.
- `cargo xtask image` and `cargo xtask test --timeout 90` — both boots pass.
- Headless boot with `selftest=1`: `UI_SELFTEST_OK` present in serial log.
- Framebuffer captures: sign-in, unlocked showcase desktop, Start menu,
  Calculator/Gallery/Settings; converted to PNG in `evidence/`.
- Compare light/dark/high-contrast captures to confirm the palette changed.

## Risks and honest limits

- The GUI runs on a 1280x800 linear framebuffer with an 8x8 bitmap font; text
  density and anti-aliasing are limited. Visual work must favour layout,
  spacing, contrast and colour over typography tricks.
- Headless QEMU still cannot inject live pointer/keyboard input. Self-tests and
  demo flags verify code paths and visuals, not physical input devices.
- SyroFS still caps files at ~256 KiB; screenshots remain 320x200 PPM previews
  unless the filesystem is extended in a later phase.
- File operations must operate only under allowed paths and report errors in
  the app status line rather than panicking the compositor.
