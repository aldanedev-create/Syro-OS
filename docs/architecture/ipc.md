# Inter-process communication

Services and applications communicate through **named message ports**.

## Model

- `port_create(name)` creates a port and returns an integer handle.
- `port_lookup(name)` resolves an existing port by name.
- `msg_send(port, bytes)` enqueues a bounded message.
- `msg_recv(port, bytes, block)` dequeues, optionally blocking the caller.

Ports live in kernel space. The kernel copies message bytes between validated
user buffers, so no process can read another's memory directly through IPC.

## Bootstrap conventions

`init-service` starts first. Each subsequent service registers a well-known
port name: `log`, `storage`, `perm`, `users`, `session`, `login`, `net`,
`notify`, `pkg`, `audio`, `update`, `i18n`. The shell's `services` command and
the `smoketest` command use `syro_service::ping()` to probe each port; all
twelve must answer for a boot to be considered healthy.

## Requests

Messages are small byte buffers. Services define their own request encoding.
For example the logging service accepts newline-delimited lines, and the
notification service accepts short text payloads for display. Keeping the
transport untyped makes it cheap to add a service without regenerating an ABI.
