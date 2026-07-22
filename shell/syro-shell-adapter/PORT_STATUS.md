# Syro shell adapter status

This directory contains the Syro-owned adapter boundary. It is not Ion itself:
the canonical Ion checkout must be pinned at `third_party/ion` before an Ion
binary can be built or installed as `/bin/ion`.

The filesystem and terminal types define the interfaces Ion will consume. Process
operations that are not backed by a Syro syscall return `NotImplemented`; they do
not fabricate PIDs, successful waits, or successful signals.

Current label: **Audited / blocked on the pinned Ion checkout and process/PTY
syscalls**.
