# Direct child guard

The Linux guard is a library component. There is no general command endpoint, no model loader and no installed background service. Only a trusted caller can supply the foreground child constructor. Use it only for commands that create no descendants.

## Admission

The supervisor must be ready, unoccupied and on its latest valid sample tick. Reject samples at least one second old when checking the budget. Read Linux MemAvailable in KiB and require enough memory for both a nonzero worker estimate and an explicit, nonzero system reserve. Refuse invalid, duplicate, missing, stale or overflowing measurements. Construct the child only after those checks succeed. Startup errors leave the slot free.

A snapshot of available RAM does not reserve memory or limit subsequent allocations. Hardware workloads still need process-tree containment, enforceable limits, GPU memory checks and thermal validation. A stalled constructor before it returns a child handle is outside the watchdog's control.

## Runtime

A dedicated thread waits on a monotonic three-second deadline. Only successful supervisor ticks renew it. Each tick also checks for a child that has already finished. At timeout, the thread cancels and waits for the owned child without needing the application loop to resume. A late heartbeat cannot undo expiry. The next supervisor update or unload latches the fault. A valid sample renews the watchdog but never the separate 45-second activity timer.

Manual stop, idle unload and dropping the owner wake and join the watchdog. Cleanup errors remain visible. A healthy worker that exits on its own releases the slot on the next tick. This thread cannot run while the entire process is frozen, killed or suspended. An external service manager still needs to contain production workloads.

## Repeatable checks

Run `cargo test --offline --locked guard::tests -- --test-threads=1` on Linux. Tests launch short-lived sleeping or immediately exiting children only. They cover startup failures, low and malformed memory readings, timeouts, stale admission, explicit shutdown, completion, late restarts and lease expiry. The accelerated timeout fixture is for testing only.

For an independent demonstration of descendant cleanup, see the [disposable Linux service probe](../bench/results/002/README.md). The guard itself still controls one direct child.
