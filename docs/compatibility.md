# Compatibility ledger

[101 route definitions and their declared methods](../fixtures/routes.json) matched the customized installation's source and compiled path manifest. The route selection test uses simulated handlers to ensure a single GET is eligible for replacement. An unchanged handler still needs functional testing. Only the two health endpoints have been exercised through the copied production server in this phase.

| Area | Routes | Evidence and outstanding work |
| --- | ---: | --- |
| Health | 2 | The [Rust console](local.md) implements process health and feed checks. The compatibility adapter keeps process health in Next. Feed reports, synthetic failures and worker loss passed [standalone checks](../bench/results/006/README.md). Verify real source behavior separately. |
| Data | 30 | Rust handlers for earthquakes, Kp, rain metadata and IODA. Check schema, timestamps, degraded results and cache recovery per source. |
| Maps | 12 | Original handlers. Compare coordinates, projection, tiles, zoom limits and cancellation. |
| Video | 14 | Rust can read and filter a saved camera catalogue. [Five current-picture lookups](../bench/results/011/README.md) are available on request. Full refresh and live video remain separate. Test moving frames, snapshots, filters, wall playback, analysis overlays, failure and recovery with local media. |
| Assistant | 15 | Original handlers. Exercise model selection, typed actions, watch lifecycle, stop phrases and cancellation with offline doubles. |
| Separate integrations | 28 | Inventory only. Leave optional services disabled and review their dependencies individually. |

The desktop still needs independent scene, keyboard, memory, playback and packaging tests. The existing application remains the reference until those checks pass. No GPU workload belongs in this test.

## Optional standalone server

Build the worker with `cargo build --release --locked --bin osiris-health`. Use a disposable copy of a trusted Osiris standalone build with Next.js 16.4.6. Leave port 3000 free. From this repository, run `"$BUILD_COPY/node" compat/launch.mjs "$BUILD_COPY"`. The server binds to 127.0.0.1. It runs the existing backend and starts a single local Rust worker on the first feed report. The optional entity service on port 4000 is separate. This command does not start it, the desktop, voice or a model. The normal backend can contact providers on use. Use the [fixture runner](../bench/results/006/README.md) for isolated testing.

Only `GET /api/health/feeds` is adapted. The version-specific runtime hook delegates to the normal Next method resolver. Unsupported versions retain their original handlers. A worker error switches the request and subsequent reads back to the original handler, logs a warning once and stops retries until restart. Inspect the response header `X-Osiris-Health` for `rust` or `original`. An untouched server has no marker. During fallback the original monitor may first return waiting states while it repopulates its own history.

Stop the foreground server with Ctrl+C and use the existing launcher for rollback. The hook changes only the running server. Keep the normal installation separate. This is a compatibility test entry point with no desktop cooling guarantee.
