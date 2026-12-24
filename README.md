# osiris-rs

[![Rust checks](https://github.com/Heramb04/osiris-rs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Heramb04/osiris-rs/actions/workflows/ci.yml)

An independent Rust migration of [Osiris](https://github.com/simplifaisoul/osiris), starting with local resource supervision. The aim is to keep the map useful when video, feeds or model workers have to stop.

**Early development.** The standalone Rust console covers a subset of the dashboard. The full desktop migration is in progress. Keep an existing installation separate. No hardware protection is installed by checking out this project.

The [camera wall prototype](docs/camera-wall.md) preserves manual and assistant admission, spotlight layout and live summary behavior. [Record 009](bench/results/009/README.md) covers synthetic wall operations.

## Original Osiris dashboard

The main interface target is the existing Osiris dashboard, including the MapLibre globe, original controls, typefaces and menus. Serve a trusted local production build with the [Rust interface host](docs/interface.md). This mode reuses the original browser components. The server implements a subset of the data routes. [Record 015](bench/results/015/README.md) describes the comparison.

```sh
cargo run --locked --release --features native --bin osiris-local -- --ui /path/to/build --port 0
```

The default network policy blocks external tiles and media. Add `--online-ui` for the original map tiles and external media. This lets the browser contact providers directly.

## Run locally

Build the [Rust console](docs/local.md) and open the loopback address printed on startup. It starts offline and needs no Node runtime. A saved camera catalogue is optional. [Record 010](bench/results/010/README.md) compares five route handlers with their original implementation.

```sh
cargo run --locked --release --features native --bin osiris-local -- --port 0
```

## Replay the supervisor

With stable Rust installed, replay a simulated overheat, cooldown and sensor loss. No GPU, API key or model download is needed. Run `cargo fetch --locked` once to cache dependencies before the offline checks.

```sh
cargo run --locked --offline --quiet < fixtures/recovery.txt
cargo test --locked --offline --all-targets
```

At second 13 the worker stops. At second 24 acknowledgement returns the supervisor to a disarmed state. A new start is denied until it is armed again. See [the trace format, policy and limitations](docs/supervisor.md).

## Browser map controls

[Optional map integration](docs/map.md) stages a local WebAssembly selector and movement controls in a separate source copy. [Record 008](bench/results/008/README.md) compares it with the existing TypeScript on identical map fixtures.

## Migration order

1. Exercise worker admission, shutdown and recovery with simulated sensor readings.
2. Add read-only device telemetry and a low-load startup path. Verify device identity across suspend and resume.
3. Reproduce feed health and caching behavior using sanitized fixtures.
4. Move map data and video coordination in small steps. Check playback independently of overlay updates.
5. Add typed app commands and optional voice and reasoning workers. Keep the microphone and model loading opt-in.
6. Compare desktop shells and native rendering against the existing application before switching.

See the [migration record](docs/progress.md), [migration gates](docs/migration.md) and [contribution guide](CONTRIBUTING.md).

## Origins and license

This independent project follows [simplifaisoul/osiris at 2197d83](https://github.com/simplifaisoul/osiris/commit/2197d83afcc6b02115cd44f2d49ae62066592d68). It is unaffiliated with the original maintainers. New code is offered under the [MIT license](LICENSE). The [original copyright and MIT notice](docs/UPSTREAM-LICENSE) are preserved for upstream material.

## Performance records

[Camera catalogue benchmark](bench/README.md) · [First comparison](bench/results/001/table.md)

Each port starts with the previous implementation on fixed synthetic inputs. Keep raw measurements and compare the outputs before interpreting the timings. The initial results measure catalogue operations only.

## Video analysis

[Camera playback and tracking](docs/video.md) covers snapshots, timed watches and an experimental continuous overlay controller. [Record 007](bench/results/007/README.md) compares per-frame counts and timing with the original TypeScript. The desktop still runs its existing player.

## Optional Linux diagnostics

[Read-only AMD telemetry](docs/telemetry.md) can sample an explicitly selected, active device once. The default command still reads synthetic traces. This diagnostic never starts a GPU job.

## Worker lifecycle

The [Linux direct child guard](docs/worker-guard.md) checks RAM headroom before launch and can reap an owned child if the caller stops sending valid policy ticks. Model and desktop integration remain disabled.

## Feed health

The [feed classifier comparison](bench/results/003/README.md) checks status and detail strings across 17 feed types. The Rust library also tracks last-success timestamps and distinguishes repeated failures at one host from a broader outage. This is offline logic. The installed app still uses its existing network services.

The [experimental health adapter](compat/health.mjs) keeps provider I/O in Node and sends bounded observations to a Rust subprocess. [HTTP comparisons](bench/results/005/README.md) cover cache expiry, partial progress, retry and recovery. The installed desktop remains unchanged.

The [compatibility ledger](docs/compatibility.md) records the installed route inventory, opt-in standalone test and rollback. [Record 006](bench/results/006/README.md) includes memory samples and worker loss tests.

## Separate native rendering experiment

The [offline desktop](docs/desktop.md) draws a software-rendered world map with local search, camera locations and format filters. [Record 012](bench/results/012/README.md) covers place lookups and memory. Run on Linux with X11 or XWayland.

```sh
cargo run --locked --release --features desktop --bin osiris-desktop -- --search "zoom into Tokyo"
```
