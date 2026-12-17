# ADR 0002 — Monolithic kernel, microservice userland

- Status: Accepted
- Date: 2025

## Context

The project needed hardware access from many subsystems while keeping system
policy straightforward to experiment with in a small codebase.

## Decision

Drivers (virtio, block, network, input, framebuffer) and core mechanisms
(scheduling, paging, IPC transport, syscalls) live in the kernel. Policy —
logging, permissions, sessions, packages, notifications, localisation — lives
in separate userspace processes that communicate over named message ports.

## Consequences

Drivers avoid IPC round trips and stay simple. New system features can be
added as ordinary ELF processes without kernel changes. The kernel remains
larger than a true microkernel, but the userland is easy to inspect and extend.
