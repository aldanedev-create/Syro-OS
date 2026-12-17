# Syro Third-Party Integration Status

This file records the current truth of the third-party porting work. It is not a
replacement for real submodules, host builds, Syro target builds, or QEMU validation.

## Current Submodule State

`git submodule status --recursive` currently reports no initialized gitlink
submodules in this working tree.

`.gitmodules` contains configuration entries for many intended dependencies, but the
working tree does not yet contain pinned checkout commits for the required upstream
projects.

## Required Upstream Projects

| Project | Required path | Current state | Status |
| --- | --- | --- | --- |
| Servo | `third_party/servo` | Directory exists but is empty; no pinned checkout. | Blocked |
| Ion | `third_party/ion` | Placeholder README only; no pinned checkout. `.gitmodules` now points at the required GitHub upstream (`https://github.com/redox-os/ion.git`) instead of the previous GitLab URL. No Ion source is present. | Blocked |
| Helix | `third_party/helix` | Placeholder README only; no pinned checkout. The Syro built-in `Text Editor` is a framebuffer editor, not a Helix terminal port. | Not started |
| rust-translation | `third_party/rust-translation` | Directory is absent. `syro-i18n` currently provides the Syro API/fallback layer, but it is not wired to the upstream crate yet. | Not started |

## License State

`third_party/licenses` has no copied upstream notices yet. License files must be copied
from the pinned upstream revisions before any release package is marked redistributable.

Known required notices:

- Servo: MPL-2.0
- Helix: MPL-2.0
- Ion: MIT
- rust-translation: verify upstream license at the pinned revision before packaging

## First Actionable Blocker

The repository needs actual pinned upstream checkouts before the port work can be called
an integration. Adding source folders or status names alone is not enough.

Because Servo and Helix are large and the user has limited disk space, the checkout step
should be explicit and should happen before any host build attempt.

## First-party asset integration (not third-party ports)

The repository assets under `assets/` are first-party/user-provided resources,
not third-party code ports. They are now consumed by the running OS:

- `tools/gen_assets.py` converts all 16 wallpapers, 16 icons and 7 theme
  previews into compact SYRTEX01 textures under `assets/generated/` and writes
  `assets/assets.idx` registering **all 51 assets** (including sounds and
  translation catalogs).
- `cargo xtask build` packs the generated textures, the manifest, the theme
  definition and both translation catalogs into `/system/share/assets/` in the
  initrd. MP3 source files stay in the repository and are triggered by id via
  the audio service (null sink) because there is no in-guest decoder.
- The compositor renders a real repository wallpaper on the desktop and uses
  real packaged icons in the taskbar, Start menu and desktop icons. The
  Settings app has Wallpapers, Sounds and Themes panels backed by these assets.

This does not change the blocked/not-started status of the third-party ports
above.
