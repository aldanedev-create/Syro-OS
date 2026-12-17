# Syro OS Progress

Branch: `agent/make-functional`

This file records what is verified working (with evidence), what is stubbed, and how
to reproduce each result.

## Environment (Phase 0) - verified

| Tool | Version / path |
|---|---|
| rustup toolchain | `nightly-2026-07-21-x86_64-unknown-linux-gnu` (pinned in `rust-toolchain.toml`) |
| rust targets | `x86_64-unknown-uefi`, `x86_64-unknown-none` (userland) |
| QEMU | `qemu-system-x86_64` (TCG, no KVM in this container) |
| OVMF | `/usr/share/OVMF/OVMF_CODE_4M.fd`, `OVMF_VARS_4M.fd` |
| mkfs.fat / mmd / mcopy | dosfstools + mtools |
| python3 | 3.11 (tools only) |

Note: the pinned nightly `nightly-2026-07-21` resolves and works in this environment.

`xerj` (token-saving tool requested in the brief): not found on crates.io / PyPI /
GitHub as an authoritative package; no look-alike installed. Asked user for the
authoritative link (see conversation). Work proceeds without it.

## Build / run commands

```
cargo xtask build --component all     # loader+kernel, userland ELFs, initrd
cargo xtask image                     # FAT32 ESP image target/syro/syro.img
cargo xtask run [--headless] [--trace] [--debug]
cargo xtask test                      # headless serial smoke test
```

## Phase 1 - Compiles - verified

- Root `Cargo.toml` fixed (`workspace]` -> `[workspace]`), bogus member removed,
  stray file `write!(f, Service dependency unhealthy),` deleted, committed
  `esp/EFI/BOOT/BOOTX64.EFI` removed.
- Kernel + UEFI loader build for `x86_64-unknown-uefi` into one PE
  (`BOOTX64.efi`); kernel is linked into the loader and entered after
  `ExitBootServices`.
- Userland builds for `x86_64-unknown-none` with static ELF layout at 4 TiB
  (`runtime/crt/user.ld`).

## Kernel bugs fixed during first boot (verified by serial logs)

1. Kernel heap allocator split logic corrupted adjacent allocations; replaced
   with a coalescing first-fit allocator (`kernel/src/mem.rs`).
2. PTE physical addresses kept the NX bit (bit 63); added `PTE_PHYS_MASK`.
3. Kernel is compiled for `x86_64-unknown-uefi`, which uses the Windows x64 ABI.
   Interrupt/syscall stubs passed args in RDI/RSI; fixed to RCX/RDX plus 32-byte
   shadow space (`kernel/src/isr.inc`).
4. TSS layout: RSP0 must be at offset 4; struct is now packed with the reserved
   field between RSP2 and IST1, size 104.
5. GS base handling: `swapgs` convention fixed (kernel GS = per-CPU, user GS = 0),
   syscall return and ISR return use `iretq` with conditional `swapgs`.
6. Virtio-blk capacity read through memory instead of I/O ports; fixed
   (`inl` low/high).

Evidence: `evidence/` logs; serial output shows:

```
[loader] handoff to kernel
Syro OS kernel 0.1.0 (x86_64)
...
[mem] kernel heap: 8192 KiB
[virtio] virtio-blk io=0x6000 capacity=65536 sectors (32 MiB)
[fs] formatting SyroFS on /dev/vblk0 (8192 blocks)
[fs] ramfs root populated from initrd
[init] spawned /bin/init-service as PID 1
hello from userland, pid=1
```

## Phase 4 status (in progress)

- [x] Frame allocator, paging, kernel heap on real memory map
- [x] GDT/IDT, PIC/PIT timer, PS/2 keyboard + mouse, serial IRQ
- [x] Ring-3 user mode, `syscall` entry, process spawn/wait/exit
- [x] Ramfs root from initrd + SyroFS on virtio-blk (`/disk`)
- [x] ELF loader for static userland executables
- [ ] init-service + system services (being implemented)
- [ ] framebuffer console + terminal + shell (being implemented)

## Phase 5 - first-party assets + interactive apps (verified)

- `tools/gen_assets.py` converts all 16 wallpapers, 16 icons and 7 theme
  previews into SYRTEX01 textures (1.08 MiB total) and registers all 51 assets
  in `assets/generated/assets.idx`.
- `cargo xtask build` packs the textures, manifest, theme definition and
  translations into `/system/share/assets/` in the initrd (initrd now ~1.7 MiB).
- Compositor renders a real repository wallpaper and uses real packaged icons;
  proof: `evidence/06-assets-desktop.png`.
- Built-in apps are interactive (mouse click + keyboard): terminal scroll,
  files sidebar/back/double-click, editor click-to-cursor + Save, settings
  panel navigation/Reboot/Shutdown, monitor tabs/refresh, Hello button. App
  actions drive wallpaper changes, sound playback and notifications.
- Runtime self-test confirmed 16 wallpapers + 16 icons load and app click/key
  code paths execute without fault (headless QEMU has no keyboard injection,
  so live pointer/key input cannot be driven from this container).
- Two-boot smoke test still passes: SMOKE_OK + disk persistence.

## Phase 6 - accounts, settings and power (completed and verified)

Plan: `docs/plan/phase6-accounts-and-settings.md`.

Implemented:
- Real full-screen sign-in with user cards, masked password, demo password
  hint, keyboard and mouse input, backed by `login-service auth:user:pass`.
  Wrong credentials are rejected; successful auth starts a session and
  remembers the user in `/disk/lastuser`.
- Lock (Ctrl+L or power menu), unlock, log out and switch user.
  `session-service` now tracks up to four sessions and supports `stop`/`list`.
- Confirmation-based power menu (Shut down, Restart, Lock screen, Log out).
- Persistent `/disk/settings.cfg` store; wallpaper and theme survive reboot.
  Wallpaper names and textures are loaded together so indices cannot desync;
  the active wallpaper is marked and a `n/16` indicator is shown.
- Settings now has six real categories (System, Personalization, Accounts,
  Time & language, Network, About) backed by live syscall data. Accent colours
  and light/dark/high-contrast themes actually recolour the shell chrome.
- `screenshot` shell command saves a 320x200 PPM to `/disk/shot-N.ppm` (SyroFS
  limits files to 256 KiB, so full-resolution capture is not possible).

Verification:
- `cargo xtask build --component all` clean; two-boot smoke test still passes.
- Runtime self-test: settings get/set, bad auth rejected, good auth accepted,
  lock/unlock and power menu all executed without fault.
- Evidence: `evidence/10-sign-in.png`, `evidence/11-settings-personalization.png`,
  `evidence/09-screenshot-session.log` (PPM size 192015 bytes = 320x200x3+15).
- Live pointer/keyboard injection remains unavailable in the headless container;
  interactive paths were verified by internal self-tests and framebuffer
  captures, not by scripted clicks.

## Phase 7 - app completeness and visual design (completed and verified)

Plan: `docs/plan/phase7-app-completeness-and-visual-design.md`.

- [x] WP1 design system: extended `Palette` (accent, window, title, selection,
      status colours, scrim), toolkit helpers for rounded panels, gradients,
      tint overlays and themed buttons; the same palette now drives the shell,
      every window and every app.
- [x] WP2 app operations: Terminal history/completion/editing, Files New/Rename/
      Delete/Open with real syscalls, Editor open/new/reload/save, Settings idle
      timeout (now locks an idle session), sound test, Welcome launch shortcuts,
      and two new apps:
      Calculator (expression parser + keypad) and Gallery (16 wallpapers +
      Apply). Eight launchers replace the previous six.
- [x] WP3 shell visuals: wallpaper scrim, accent top-bar underline, active-app
      pill, rounded taskbar tiles with hover states, 8-tile Start menu, layered
      window shadows and controls, and toast feedback for app actions. Frame
      blits are now a single contiguous copy so captures have no seams.
- [x] WP4 verification: kernel command line is passed to the compositor;
      `selftest=1` exercises all apps, settings, arithmetic, file operations
      and authentication, printing `UI_SELFTEST_OK`; `demo=apps` tiles a
      showcase desktop. `cargo xtask test --ui` performs five headless boots
      and writes evidence.

Verification:
- `cargo xtask build --component all`, `cargo xtask image` clean.
- `cargo xtask test --timeout 90`: both smoke boots pass (SMOKE_OK + persistence).
- `cargo xtask test --ui --timeout 90`: UI verification passed; self-test log
  ends in `UI_SELFTEST_OK`.
- Evidence: `evidence/12-phase7-sign-in.png`, `13-phase7-showcase.png`,
  `14-phase7-start-menu.png`, `15-phase7-light-theme.png`,
  `16-phase7-contrast-theme.png` and matching `.log` files.
- Light/dark/high-contrast captures confirm the palette changes shell chrome,
  windows and controls together. Live pointer/keyboard injection is still
  unavailable, so interaction is verified by the internal self-test.

## Phase 8 - hardening and patch delivery (completed and verified)

Plan: `docs/plan/phase8-hardening.md`.

- [x] WP1 memory-safe drawing: the compositor rejects framebuffers whose
      stride is smaller than one packed row; rectangle fills and tints use
      saturating edges so an off-screen-left rectangle can no longer fill the
      whole row; text scale is bounded; SYRTEX01 parsing uses checked size
      arithmetic and rejects dimensions above 4096.
- [x] WP2 robust app input: `short_text` and terminal wrapping stay on UTF-8
      character boundaries; the calculator grid and expression parser are
      bounded (128-byte expression, 256-byte input, 32-level nesting); window
      creation, maximising, dragging and cursor updates use safe clamps;
      settings keys/values are validated and accents masked to 24 bits.
- [x] WP3 service hardening: login rejects empty, over-long and malformed
      credentials and compares the demo secret without an early byte exit;
      session names are sanitised to ASCII and decoded with `from_utf8` instead
      of `from_utf8_unchecked`; the auth log is line-length limited and rotated.
- [x] WP4 verification: 16 self-test assertions pass, including the new
      hardening checks. Build, image, two-boot smoke test and all five
      framebuffer captures remain green with no visual regression.
- [x] WP5 patch delivery: a binary-capable patch from `origin/main` (`e7f2c04`)
      to the hardened HEAD, with notes, is written to the workspace root.

Verification:
- `cargo xtask build --component all`, `cargo xtask image`: clean.
- `cargo xtask test --timeout 90`: boot 1 `SMOKE_OK`, boot 2 persistence.
- `cargo xtask test --ui --timeout 90`: passed; `UI_SELFTEST_OK` and 16
  `[ui-test] ok` lines in `evidence/13-phase7-ui-selftest.log`.
- Regenerated evidence: `evidence/12-*` through `16-*`.

Hardening is defensive, not a security audit: the demo password is still
hard-coded and there is no cryptographic authentication or privilege
separation. `SECURITY.md` states this explicitly.
