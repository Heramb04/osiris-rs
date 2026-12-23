# 007 · Tracking and watch playback

[Original first](https://github.com/Heramb04/osiris-rs/commit/f0f4287) · [Timed port](https://github.com/Heramb04/osiris-rs/commit/1a802a3) · [TypeScript samples](original.json) · [Rust samples](rust.json) · [Playback traces](playback.json)

## Tracking

One batch contains 12 independent sequences of 121 frames. They include crossing lanes, stationary vehicles, brief disappearances, changing labels, gaps, one-frame hits and ignored classes. Every row matched on detection numbers, fresh indices, moving and standing totals, people, vehicles and per-class counts. Inputs are synthetic detections with known timestamps.

| Time per 1,452-frame batch | Median | p95 |
| --- | ---: | ---: |
| Installed TypeScript on Node | 11.574 ms | 13.998 ms |
| Rust release | 1.770 ms | 2.188 ms |

The median ratio is 6.54× for tracking and tallying these detections. Input generation, parsing, printing, decoding, inference, UI drawing and process startup are outside the timer. The benchmark makes no claim about desktop FPS, model latency or overall resource consumption. The runtimes and data structures differ. Rust folds departed tracks into cumulative counts. TypeScript revisits departed tracks when tallying.

Both ran on one Linux x86-64 host at nice 15 with five sequential processes each, three warm-up batches and twelve timed batches per process. Statistics pool the 60 observations and use nearest-rank p95. The raw files identify the exact source hashes, UTC starts, signatures and toolchains. CI compares output only. The continuous-session expiry helper was added after the timed commit. It is outside the timed watch path.

## Playback

The installed store ran with a virtual clock, a 96×48 moving rectangle, and deterministic stand-ins for React, frame capture, timers and the detector. Rust reproduced the sampling timestamps, selected frame indices, tiled-read flags, elapsed durations and final held frame on these traces. The harness supplies the virtual frame index and formats the simulation output in both cases.

| Scenario | Analyzed frames | Completion | Final held frame |
| --- | ---: | ---: | ---: |
| One frame, 40 ms detector | 1 | 40 ms | 0 |
| Three-second video watch | 13 | 3,040 ms | 75 |
| Same with 410 ms detector | 8 | 3,280 ms | 71 |
| Stalled video watch | 1 | 3,000 ms | 0 |
| Ten-second snapshot watch | 3 | 10,040 ms | 250 |

The separate continuous test uses a simulated 25 fps source with 400 ms jobs. All 299 transitions between 300 rendered CPU buffers changed. The first overlay appeared on frame 10. There were 29 completed updates and 290 frames with a cyan box. The pending result after stop was rejected. This is a deterministic test of the controller and a software compositor. No live camera, real codec, GPU, neural model or browser was used.

## Reproduction

Use Linux, Node 24 with TypeScript support, Python 3 and stable Rust. Use an empty directory for new measurements. Run the reference before any Rust trial.

```sh
mkdir bench/results/new
nice -n 15 python3 bench/video.py original bench/results/new
cargo build --release --locked --example video
nice -n 15 python3 bench/video.py rust bench/results/new
python3 bench/video.py audit bench/results/007
cargo test --locked --test video
```

The [frozen reference](../../reference/vision) contains the installed build's track.ts and source.ts, label declarations from detect.ts lines 31–45 and the look store from store.ts lines 19–220. The [reference harness](../../video-reference.mjs) supplies dependencies without changing the watch loop. See the [upstream MIT notice](../../../docs/UPSTREAM-LICENSE).
