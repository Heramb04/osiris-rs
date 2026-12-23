# 002 · Linux process containment · 23 December 2026

**3 of 3 probes passed.** The median elapsed time was 31 ms, with individual results of 35, 31 and 29 ms. [Raw output](probe.txt) · [Probe source](../../../examples/containment.rs)

## Scope

This is an opt-in validation for Linux with a user systemd manager and unified cgroup v2. The test ran on x86-64, systemd 262.2, release-mode Rust 1.100.1. The previous desktop launcher has no matching probe, so the record reports absolute costs only. These timings include starting the transient unit, checking limits, starting the sleeping child, exiting the parent and confirming that the child is gone. They do not estimate model performance.

## Reproduce from the repository root

```sh
cargo build --release --locked --offline --example containment
for i in 1 2 3; do target/release/examples/containment; done
systemctl --user list-units --all --no-legend 'osiris-probe-*.service'
```

Each invocation uses [systemd-run](https://www.freedesktop.org/software/systemd/man/latest/systemd-run.html) to start a disposable user service. No installation, enablement or system settings are required. The service gets a CPU quota of one quarter of one core, memory.max of 64 MiB, pids.max of eight tasks, an eight-second runtime limit and a one-second stop deadline. These tiny budgets are specific to a sleeper fixture.

The helper checks all three resource files, confirms that its 15-second sleeping child belongs to the same group, flushes its result and exits directly, bypassing Rust destructors. With [KillMode=control-group](https://www.freedesktop.org/software/systemd/man/latest/systemd.kill.html) the user manager stops remaining processes in the unit. The probe rejects a surviving child or elapsed time long enough to confuse natural exit with cleanup. The final unit listing was empty.

The test verifies configured limits and descendant cleanup. It never tries to exhaust RAM, saturate CPU, access the GPU or run inference. The probe uses no arbitrary command argument. Existing desktop processes are outside this unit. Production integration, application-specific budgets and an external stop path are still pending.
