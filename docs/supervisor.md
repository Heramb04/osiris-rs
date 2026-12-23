# Offline supervisor

The executable reads synthetic traces from standard input. It never starts a real model, reads a device, opens a socket or modifies system settings. The library includes a single-child cancellation adapter tested on Linux with two short-lived sleepers.

## Trace format

Each non-comment line contains five whitespace-separated fields.

| Field | Meaning |
| --- | --- |
| Second | A strictly increasing whole second from a monotonic clock |
| Edge, junction, memory | Three whole temperatures in °C. A dash means missing telemetry |
| Command | One of `-`, `arm`, `start`, `activity`, `unload`, `stop`, `suspend` or `ack` |

The sample is processed before the command. A refused command is a replay result. Empty input, invalid syntax or an unknown command returns a nonzero exit code.

## Example policy

The fixture uses synthetic critical limits of 100, 100 and 105 °C. These are test constants. They must never be used as a substitute for reading actual hardware limits.

- The supervisor starts disarmed. Ten seconds at least 25 °C below every critical limit allow manual arming. Starting a worker is a separate action.
- Up to two seconds may separate samples. Missing data, invalid values, duplicate or regressing time, a longer gap, changed limits, suspension and manual stop latch a lockout.
- At 20 °C or less of remaining headroom, unload the worker and require cooling and rearming. At 15 °C or less, or a rise of at least 8 °C per second on any channel, latch a lockout.
- A lockout requires ten uninterrupted cool seconds, acknowledgement, arming and a fresh start. Acknowledgement cannot restore a previous job.
- A second worker is refused before its factory runs. Idle workers unload at 45 seconds. Only an activity event renews the lease. A failed cancellation retains ownership and blocks admission until cleanup succeeds.

## Boundaries

Time advances only when the caller supplies a tick. A frozen caller cannot detect its own failure. The optional [direct child guard](worker-guard.md) can cancel a worker when ticks stall. Production integration still needs source freshness checks, sleep notifications, hard memory limits, process-tree containment and a responsive manual stop. The direct child adapter expects a process with no descendants. A replay cannot establish safe operating limits for any machine.
