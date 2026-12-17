# Security Policy

## Supported status

Syro OS is an experimental hobby operating system. It is not hardened for
production use and should not be used to handle sensitive data. There are no
supported release branches; security work happens on the default branch.

## Reporting a vulnerability

Please **do not** open a public issue for a security problem. Instead, contact
the maintainers privately through the repository's security advisory feature
or by email. Include:

- a description of the issue and its impact,
- the commit or version affected,
- steps to reproduce (a QEMU command line is ideal),
- any suggested mitigation.

You should receive an acknowledgement within a reasonable timeframe. Please
allow maintainers time to investigate and prepare a fix before public
disclosure.

## Hardening status (Phase 8)

Phase 8 removed several panic and undefined-behaviour paths reachable from
malformed input: unsafe framebuffer rectangle clipping, unchecked texture
dimensions, UTF-8 byte-boundary slicing, unbounded calculator/parser input,
inverted window geometry, an empty-password login path and unchecked UTF-8 in
session-name storage. These are defensive fixes only.

The following are **still not provided** and must not be assumed:

- cryptographic authentication (the login service uses a hard-coded demo
  password, `syro`);
- privilege separation, sandboxing or syscall argument auditing;
- resistance to malicious code already running in ring 0.

## Scope

The following are in scope:

- Kernel syscall boundary validation (user pointer checks, bounds, integer overflow)
- Memory management and page-table correctness
- Filesystem parsing of initrd and on-disk structures
- Network packet parsing (ARP, IPv4, ICMP, TCP stubs)

Out of scope:

- Third-party code that is not pinned under `third_party/` (see
  `third_party/INTEGRATION_STATUS.md`)
- Assets with unresolved license provenance (see `assets/INVENTORY.md`)
- Vulnerabilities that require running untrusted code with already-compromised ring 0
