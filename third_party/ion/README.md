# Ion (third-party port) — BLOCKED

This directory is a placeholder for the upstream Ion shell port.

Status: **blocked**. No pinned checkout is present. `.gitmodules` now points at
the GitHub upstream (`https://github.com/redox-os/ion.git`) as required by the
porting task; previously it pointed at the GitLab URL.

Required before this can be called an integration:

1. Pin an upstream Ion revision and check it out here.
2. Copy the MIT license notice into `third_party/licenses/`.
3. Port/validate against `x86_64-unknown-none` and the Syro syscall ABI.
4. Verify in QEMU and record evidence.

The Syro shell under `shell/` is the built-in shell and is not an Ion port.
