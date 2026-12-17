# Third-party components

This directory is reserved for verified, pinned upstream checkouts.

**No upstream project is currently integrated.** See
[INTEGRATION_STATUS.md](INTEGRATION_STATUS.md) for the authoritative status of
Servo, Ion, Helix and `rust-translation`.

## Rules

1. An upstream project counts as integrated only when its commit is pinned here
   as a submodule or vendored checkout.
2. Its license notice must be copied into `licenses/`.
3. It must be validated against `x86_64-unknown-none` and the Syro syscall ABI.
4. It must be verified in QEMU with evidence committed under `evidence/`.
5. `INTEGRATION_STATUS.md` must be updated in the same change.

Placeholders under `ion/` and `helix/` are documentation only. They are not
source code and must never be described as a port.
