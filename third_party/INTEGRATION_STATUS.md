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
| Ion | `third_party/ion` | Directory exists but is empty; no pinned checkout. `.gitmodules` points at a GitLab URL, while the porting task requires the GitHub upstream unless a Syro fork is selected. | Blocked |
| Helix | `third_party/helix` | Directory is absent. Existing Syro editor scaffolding is not a Helix terminal port. | Not started |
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
