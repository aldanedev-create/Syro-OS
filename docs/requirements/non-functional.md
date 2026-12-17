# Non-functional requirements

- **NFR-1 (Reproducibility):** `cargo xtask build --component all` followed by
  `cargo xtask image` shall produce a bootable image from a clean checkout.
- **NFR-2 (Verifiability):** Boot, smoke test and desktop results shall be
  committed as real logs and framebuffer captures under `evidence/`.
- **NFR-3 (Honesty):** Components that are not integrated shall be documented as
  blocked/not-started. No placeholder shall be presented as a completed port.
- **NFR-4 (no_std):** Kernel and workspace userland crates shall compile without
  `std` for the bare-metal targets.
- **NFR-5 (Bounded memory):** The frame allocator and kernel heap shall use
  statically sized structures; no unbounded allocation from firmware input.
- **NFR-6 (Documentation):** Every architecture area and every contributor
  workflow shall have a non-empty document.
- **NFR-7 (Licensing):** License files shall contain actual license text and
  asset provenance shall be recorded in `assets/INVENTORY.md`.
