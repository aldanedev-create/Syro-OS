# Phase 6 — Accounts, Settings and Session Power

Status: **completed and verified**
Owner: Syro OS maintainers
Target: make the desktop behave like a real Linux/Windows system you sign into,
with settings that actually persist, rather than a demo that boots straight to
a desktop.

## Why

The current compositor calls `login → autologin` and starts the desktop as
`root`. `login-service` already implements real password authentication
(`auth:user:pass`) and `user-manager` knows `root` and `user`, but that path is
never used. `session-service` tracks one `CURRENT` user, so there is no logout
or switch-user. Settings such as the wallpaper are written to `/etc`, which is
rebuilt from the initrd on every boot, so nothing persists.

## Current baseline

| Capability | Present today | Gap |
|---|---|---|
| Password authentication | `login-service auth:user:pass` | compositor always uses `autologin` |
| User list | `user-manager list` (`root`, `user`) | not shown in UI |
| Session tracking | single `CURRENT` user in `session-service` | no logout/switch |
| Power | Reboot/Shutdown buttons | no confirmation, no lock/logout |
| Settings persistence | `/etc/wallpaper` in ramfs | lost on reboot |
| Settings UI | System / Wallpapers / Sounds / Themes | labels only; themes do not apply |
| Screenshot | QEMU monitor `screendump` externally | no in-guest command |

## Goals

- **G1 Sign-in.** Boot to a full-screen login with user cards, masked password,
  and a working Sign in button backed by `login-service`. Demo password `syro`.
- **G2 Session lifecycle.** Lock, unlock, log out, switch user, and remember the
  last user. Lock keeps the desktop alive; logout ends it.
- **G3 Power menu.** A confirmation menu for Shut down, Restart, Lock and Log out.
- **G4 Settings store.** `/disk/settings.cfg` with `key=value` lines and a shared
  get/set helper; all user preferences survive reboot.
- **G5 Personalization.** Wallpaper choice persists, active wallpaper is marked,
  theme/accent choice actually recolours the shell, and the wallpaper texture
  index cannot desync between compositor and Settings.
- **G6 Settings categories.** System, Personalization, Accounts, Time & language,
  Network and About, each showing live data from syscalls/services.
- **G7 Screenshot.** A `screenshot` shell command writes `/disk/shot-N.ppm`.

## Work packages

### WP1 — Sign-in screen and session lifecycle (G1, G2)
Files: `desktop/compositor/src/main.rs`, `services/session-service/src/main.rs`.

1. Add an `AuthState` to `Desktop`: `Locked`, `Login { users, selected, password, error }`,
   `Desktop`.
2. Replace the startup autologin block with a real login screen. On Enter:
   - `call("login", "auth:<user>:<password>")` → `ok:<user>` or `deny`,
   - on success `call("session", "start:<user>")`, save user to
     `/disk/lastuser`, transition to `Desktop`,
   - on failure show a red message and keep the entered user selected.
3. Keyboard: arrows/Tab select user, printable chars append to password,
   Backspace deletes, Enter submits, Esc clears. Password drawn as `*` glyphs.
4. Lock from the top-bar user button and `Win+L` (best effort). Unlock reuses
   the same widget and returns to the existing desktop and window list.
5. Logout closes all windows, clears the session and returns to sign-in.
6. Switch user returns to sign-in without destroying the current desktop;
   extend `session-service` from one slot to a small table keyed by user.

Acceptance: a recruiter can boot, pick a user, type `syro`, reach the desktop,
lock, unlock, switch user and log out without leaving the GUI.

### WP2 — Persistent settings store (G4, G5)
Files: `desktop/compositor/src/main.rs`, `desktop/compositor/src/apps.rs`.

1. Add `settings_get(key)` / `settings_set(key, value)` helpers reading and
   writing `/disk/settings.cfg` (`key=value\n`, bounded size).
2. Migrate `wallpaper` and `theme` to the store; keep a one-time read of the
   legacy `/etc/wallpaper` for compatibility.
3. Build wallpaper names and textures from the **same** manifest iteration so
   indices cannot desync; skip failed textures in both lists together.
4. Draw an "active" badge on the current wallpaper and a `n/16` scroll indicator.
5. Make the theme choice select a palette struct used by the shell chrome
   (top bar, taskbar, title bars, accents) instead of only changing a label.

Acceptance: change wallpaper and theme, reboot, and both are restored.

### WP3 — Settings app categories (G6)
Files: `desktop/compositor/src/apps.rs`.

1. Replace the four categories with: System, Personalization, Accounts,
   Time & language, Network, About.
2. System: live `sysinfo()` data, display resolution from `fb_info()`, sound
   test buttons, idle timeout setting.
3. Personalization: wallpaper grid, accent swatches, light/dark switch,
   lock-screen background.
4. Accounts: current user from `session who`, switch user and sign out actions.
5. Time & language: `rtc_now()` date/time and `/etc/locale`.
6. Network: `net_info()` address, mask, gateway and link state.
7. About: version, build target, component counts, honest third-party status.
8. Add `AppAction` variants for the new actions (Lock, Logout, SwitchUser,
   SetAccent, SetTheme, SetIdleTimeout).

Acceptance: panels show real values, not placeholders; Apply persists to the store.

### WP4 — Power menu and confirmation (G3)
Files: `desktop/compositor/src/main.rs`.

1. Top-bar power button and Start-menu power button open a small popup with
   Shut down, Restart, Lock and Log out.
2. Shut down and Restart require a confirmation click; Lock and Log out act at
   once.
3. Draw a modal overlay with Yes/Cancel for destructive actions.

### WP5 — Screenshot command (G7)
Files: `shell/syro-commands/src/lib.rs`, `runtime/crt/src/lib.rs` if needed.

1. `screenshot` reads `fb_info()` and `fb_map()`, writes a PPM to
   `/disk/shot-N.ppm` using an existing free index.
2. Print the saved path. Add to `help` and `man`.
3. Verify the PPM has a valid header and expected dimensions.

## Order and dependencies

WP1 → WP2 → WP3 → WP4 → WP5. WP1 first because it is the largest visible
change; WP2 next because it makes WP3 meaningful; WP5 last because it is
independent and also produces evidence for the rest.

## Verification plan

- `cargo xtask build --component all` — zero errors.
- `cargo xtask image` then `cargo xtask test --timeout 90` — both boots pass.
- Runtime self-tests in the compositor (added temporarily, then removed) to
  exercise auth success/failure, lock/unlock, settings get/set, and palette
  switching without relying on injected pointer/keyboard input.
- Framebuffer captures for the sign-in screen, unlocked desktop and power menu.
- A serial-shell session capturing `screenshot` output and checking the PPM
  header on `/disk`.

## Risks and honest limits

- The headless container cannot inject live mouse/keyboard events into the guest,
  so interactive flows are verified through internal self-tests and screenshots
  taken with temporary startup flags. This must be stated in the docs and final
  report rather than claimed as live input testing.
- Extending `session-service` to multiple sessions must not break the existing
  `who` response used by init; keep that response for the active session.
- `fb_map()` must only be read within the mapped framebuffer bounds to avoid a
  guest fault in the screenshot command.
