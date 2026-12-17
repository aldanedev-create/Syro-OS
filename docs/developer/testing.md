# Testing Syro OS

## The two-boot smoke test

```bash
cargo xtask test --timeout 90
```

This is the primary acceptance test. It boots QEMU twice with `desktop=0`.

### Boot 1

The harness waits for `[init] all services healthy`, then sends `smoketest` to
the serial shell. That command checks:

1. All twelve services answer an IPC ping.
2. A file is written to and read back from `/disk` (virtio-blk).
3. An ICMP echo request to the QEMU gateway `10.0.2.2` receives a reply.

Success is the marker `SMOKE_OK`, captured in `evidence/02-smoke-boot1.log`.

### Boot 2

The machine is rebooted and `cat /disk/smoke.txt` must return
`syro-smoke-ok`. This proves the virtio-blk write actually persisted rather
than being served from the initrd ramfs. Captured in
`evidence/02-smoke-boot2.log`.

## Shell command evidence

`evidence/08-shell-commands.log` is a real serial session exercising `sysinfo`,
`grep`, `wc`, `head`, `tail`, `date`, `env`, `history`, `which` and `man`.

## Desktop evidence

Desktop screenshots are captured by booting with `desktop=1`, mapping the
virtio framebuffer, and using the QEMU monitor `screendump` command. The
screenshots in `evidence/` are actual framebuffer dumps.

## Headless GUI verification (Phase 7)

```bash
cargo xtask test --ui --timeout 90
```

The compositor receives the kernel command line as its first argument, so the
harness can drive the GUI without injected input:

- `selftest=1` runs a deterministic self-test that draws and drives every app,
  checks calculator arithmetic, settings round-trips, file create/rename/delete
  and login accept/reject, and prints `UI_SELFTEST_OK`.
- `demo=apps` signs in and opens a tiled showcase of Welcome, Calculator,
  Gallery and Settings. `demo=menu` additionally opens the Start menu, and
  `theme=light` / `theme=high-contrast` switch the palette before capture.

The command performs five headless boots and writes `evidence/12-*` through
`evidence/16-*`: sign-in, showcase, Start menu, light theme and high-contrast
theme. `evidence/13-phase7-ui-selftest.log` contains the self-test transcript.

This verifies code paths and visual design; it does **not** simulate physical
mouse/keyboard devices, which remain unavailable in the headless container.

## Host-side test crates

`tests/` contains host-side crates for SDK validation, service contracts,
kernel memory assumptions, package manifests, capabilities and browser
scaffolding. They are excluded from the freestanding workspace and are run
separately during porting work.
