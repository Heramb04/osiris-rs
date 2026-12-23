# Migration gates

Each step needs a reproducible check and a rollback path. Keep the reference application in a separate directory. Do not modify an installed profile during development.

| Milestone | Evidence required to move on |
| --- | --- |
| Offline supervisor | Deterministic cold start, sensor faults, cancellation, idle expiry and latched recovery. No models or hardware in CI. |
| Device adapter | Stable device identity, units and thresholds. Treat absent sensors, sleep and resume as unknown. Never change driver limits. |
| Process integration | No model starts at launch. Own and reap child processes. Verify memory headroom, manual stop, watchdog failure and crash recovery. |
| Feed health | Compare empty, partial, stale, unconfigured, failed and recovered responses. Show last successful timestamps and source errors. |
| Map and media | Local fixtures for coordinates, time zones, stills and streaming. Validate frame advancement while overlays update, cancellation and bounded queues. |
| Assistant | Common commands run locally without a model. Require explicit remote processing choices. Execute validated app operations only. |
| Desktop | Compare accessibility, playback, resource use and packaging. Restore the previous version in an empty directory before cutover. |

A software policy is an extra precaution. Firmware and the operating system retain their protections. Physical cooling problems require separate diagnosis. Do not test these features by deliberately overheating hardware.

## Upstream changes

Review upstream changes in isolation. Record the original commit and preserve notices when adapting code. Use fixtures to check the affected behavior. Keep local settings and runtime data outside source control.
