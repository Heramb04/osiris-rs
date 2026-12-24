# 013 · Preview source and refresh decisions

[Reference first](https://github.com/Heramb04/osiris-rs/commit/405ae70) · [Measured port](https://github.com/Heramb04/osiris-rs/commit/45de0c0) · [Original](original.json) · [Rust](rust.json) · [Responses](expected.json)

| 14,400 decisions per batch | Median | p95 |
| --- | ---: | ---: |
| Original | 1.127 ms | 1.863 ms |
| Rust | 0.313 ms | 0.548 ms |

Four fresh processes per implementation. Each warmed up five times and measured 20 batches with 45% of one core, 512 MiB of memory and zero swap. Both serialize outputs. Timings use the median and nearest-rank p95 of all 80 wall-clock samples. All 144 combinations matched on kind, link precedence, refresh delay, video eligibility and missing sources.

Run `cargo build --locked --release --example media` and `python3 bench/media.py audit`. These measurements cover the preview decision only. They exclude the HTTP client, HLS, video decoding, the map, model work and GPU activity. No corresponding end-to-end speed claim follows from this comparison.

## Separate playback evidence

A generated five-second, 96 × 64 test pattern went through the CPU decoder. The test checked changing output frames and confirmed the process was reaped. The test requires FFmpeg when `OSIRIS_REQUIRE_DECODER=1` is set. Two public HLS spot checks with 45% of one CPU core, 512 MiB RAM and zero swap each received 12 frames with 11 consecutive changes. Elapsed times were 3.79 seconds for VDOT and 4.91 seconds for Caltrans. The tests ran one at a time without a display and without saving footage. Continuous playback, detector accuracy and every catalogue link remain unverified.
