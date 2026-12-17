# Third-party fonts

Reserved for upstream font assets that may be vendored into the OS.

No font is currently vendored here. The compositor and kernel use the built-in
bitmap glyph set in `desktop/gui-toolkit/src/font.rs` and `kernel/src/font.rs`.
If an upstream font is added, record its source, commit and license in
`../INTEGRATION_STATUS.md` and copy the notice into `../licenses/`.
