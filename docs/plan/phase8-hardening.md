# Phase 8 — Hardening and patch delivery

Status: **completed and verified**

## Goal

Make Syro OS tolerant of malformed input, hostile settings and awkward screen
geometry without panicking or corrupting memory, then deliver a single patch
that can bring a fresh clone of `origin/main` up to the hardened state.

## Why this phase

Phases 1–7 made the OS demonstrably functional and good-looking, but several
code paths still assume ideal input:

- the drawing toolkit casts negative rectangle edges to `usize`, so a rectangle
  that ends left of the screen can fill the whole row;
- the framebuffer stride is trusted to be at least the pixel width;
- text helpers slice strings at arbitrary byte offsets, which panics on
  multi-byte UTF-8;
- a narrow window makes the calculator grid divide by zero;
- the expression parser has no depth or length limit;
- the login service accepts an empty password for any known account;
- the session service stores bytes with `from_utf8_unchecked`, so a multi-byte
  username truncated at the buffer edge becomes an invalid `&str` (undefined
  behaviour).

## Work packages

- [x] **WP1 — Memory-safe drawing.** Guard framebuffer stride, use overflow-safe
      rectangle clipping, bound text scale, validate SYRTEX01 dimensions with
      checked arithmetic.
- [x] **WP2 — Robust app input.** UTF-8-safe truncation and terminal wrapping,
      guarded calculator geometry, capped expression parser, safe window
      geometry and cursor clamping, hardened settings parsing.
- [x] **WP3 — Service hardening.** Reject empty/invalid credentials, compare
      passwords without early exit, sanitise and UTF-8-validate session names,
      cap the authentication log.
- [x] **WP4 — Verification.** Extend the deterministic GUI self-test with
      hardening assertions; keep build, image, two-boot smoke test and all
      framebuffer captures green.
- [x] **WP5 — Patch delivery.** Produce a binary-capable patch from
      `origin/main` (currently `e7f2c04`) to the hardened HEAD, plus application
      notes.

## Definition of done

`cargo xtask build --component all`, `cargo xtask image`,
`cargo xtask test --timeout 90` and `cargo xtask test --ui --timeout 90` all
pass; the self-test log contains `UI_SELFTEST_OK` and explicit hardening checks;
the generated patch applies cleanly to `origin/main`.

## Honest scope

This is defensive hardening of a hobby OS, not a security audit. The login
service still uses a hard-coded demo password and there is no cryptographic
authentication or privilege separation. Those limits are documented rather
than hidden.

## Verification record

- `cargo xtask build --component all` and `cargo xtask image`: clean.
- `cargo xtask test --timeout 90`: both smoke boots pass.
- `cargo xtask test --ui --timeout 90`: passed; 16 `[ui-test] ok` lines and
  `UI_SELFTEST_OK` in `evidence/13-phase7-ui-selftest.log`.
- New assertions cover parser depth/length, corrupt texture headers, UTF-8
  truncation, malformed settings keys, off-screen drawing, empty/oversized
  credentials, sanitised session names and tiny-window app rendering.
- Framebuffer captures were rechecked; no visual regression.

## Patch

`git diff --binary --full-index origin/main..HEAD` is exported as
`syro-os-hardening.patch` in the workspace root, with application notes in
`SYRO_PATCH_NOTES.md`.
