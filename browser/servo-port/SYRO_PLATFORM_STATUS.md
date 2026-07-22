# Syro Platform Status for Servo

This is a narrow engineering status file for the Servo port. It should be updated as
real Syro runtime capabilities land.

| Required capability | Status | Verification |
| --- | --- | --- |
| Stable userspace Rust runtime | Partial | Untested in Syro |
| Threads | Stub | Untested |
| Mutexes | Partial | Untested |
| Condition variables | Stub | Untested |
| Thread-local storage | Stub | Untested |
| File operations | Partial | Untested |
| Directory operations | Partial | Untested |
| Memory mapping | Stub | Untested |
| Environment access | Stub | Untested |
| Clocks | Partial | Untested |
| Timers | Stub | Untested |
| TCP | Blocked | Untested |
| UDP | Blocked | Untested |
| DNS | Blocked | Untested |
| TLS | Blocked | Untested |
| Certificate storage | Blocked | Untested |
| Window surfaces | Partial | Untested |
| Frame submission | Stub | Untested |
| Keyboard events | Partial | Untested |
| Mouse events | Partial | Untested |
| Text input | Stub | Untested |
| Clipboard | Stub | Untested |
| Fonts | Partial | Untested |
| Shared memory or alternative | Stub | Untested |
| Resource loading | Partial | Untested |
| Dynamic allocation | Partial | Untested |
| Required atomic operations | Partial | Untested |

## Current Browser Status

The Syro browser interface can be developed through the mock engine adapter. That mock
engine must not be described as a functioning Servo browser.

The Servo repository is not currently checked out under `third_party/servo`, so the
Servo engine cannot be built, audited, or ported from this working tree yet.
