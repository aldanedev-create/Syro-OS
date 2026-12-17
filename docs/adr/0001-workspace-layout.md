# ADR 0001 — Cargo workspace layout

- Status: Accepted
- Date: 2025

## Context

The repository contains code at very different maturity levels: a verified
freestanding kernel and userland, SDK crates that still assume `std`, browser
and port scaffolding, and host-side test crates.

## Decision

The root `Cargo.toml` lists only crates that participate in the verified
`x86_64-unknown-none` / `x86_64-unknown-uefi` build as `workspace.members`.
Everything else is explicitly listed under `workspace.exclude`.

## Consequences

`cargo xtask build --component all` is reproducible and does not fail because
an unported crate cannot compile for the bare-metal target. The trade-off is
that excluded crates are not type-checked by the normal build; they are tracked
in `PROGRESS.md` and must be tested separately when ported.
