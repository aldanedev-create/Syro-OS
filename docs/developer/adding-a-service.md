# Adding a system service

A Syro service is a small `no_std` ELF64 process that registers a named message
port and responds to requests.

## Steps

1. Create `services/<name>-service/` with a `Cargo.toml` depending on
   `syro-abi`, `syro-crt` and `syro-service`.
2. In `main.rs`, create the port:

   ```rust
   let port = port_create("<name>");
   ```

3. Loop on `msg_recv(port, &mut buf, true)`, decode the request, act, and reply
   on the requester's reply port if the protocol requires it.
4. Print a one-line readiness message (for example `[name] ready (port N)`) so
   the boot log shows the service came up.
5. Add the crate to `workspace.members` in the root `Cargo.toml`.
6. Add the built binary to the initrd list in `tools/xtask/src/main.rs`.
7. Spawn it from `services/init-service/src/main.rs` and wait for it to become
   healthy.
8. If the service should participate in `smoketest`, add its port name to the
   service arrays in `shell/syro-commands/src/lib.rs` and bump the expected
   count.
9. Update `docs/architecture/ipc.md` and `PROGRESS.md`.

## Conventions

- One service, one responsibility.
- No direct hardware access; use syscalls.
- Keep request buffers small and validate every field.
- Do not report a service as healthy until its port is registered.
