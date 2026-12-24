# 010 · Native route handlers

[Original implementation and inputs](https://github.com/Heramb04/osiris-rs/commit/c617ce3) · [Original samples under the cap](capped/original.json) · [Rust samples under the cap](capped/rust.json) · [Expected values](expected.json)

| 600 synthetic replies per batch | Median | p95 |
| --- | ---: | ---: |
| Original TypeScript, capped | 7.117 ms | 79.890 ms |
| Rust release, capped | 2.760 ms | 57.668 ms |

Both ran in the same Linux service with a CPU quota of 45% of one core, 512 MiB of memory, no swap and one build job. Five fresh processes each ran four warmups and 15 timed batches. Each batch replays the same 30 cases 20 times, with a persistent rain cache within each process. The median and nearest-rank p95 pool all 75 wall-clock timings. CPU quota stalls are included. The initial [original](original.json) and [Rust](rust.json) recordings had different scheduling conditions and are excluded from this comparison.

An independent fresh replay matched all 30 parsed status, cache and JSON outputs across process health, USGS, NOAA solar weather, IODA and rain radar. Cases include missing readings, legitimate Kp zero, HTTP failures, absent responses, coordinate transforms and expired rain cache. The test replaces external fetch and the Next response wrapper. It includes serialization, excludes HTTP transport, network latency, browser work, startup and GPU activity, and does not measure the whole app. JSON number formatting can differ.

Recheck with Node 24, Python 3 and Rust.

```sh
cargo build --release --locked --features native --bin osiris-local --example native
python3 bench/native.py audit bench/results/010/capped
python3 bench/native_http.py
```

The separate HTTP check starts isolated Rust processes with networking limited to loopback. It covers 286 geographic selections, versioned snapshot parsing, disabled sources, bbox boundaries, duplicate IDs, escaping, format filters and cross-origin denial. The original region rules and route sources are covered by the [upstream license](../../../docs/UPSTREAM-LICENSE).
