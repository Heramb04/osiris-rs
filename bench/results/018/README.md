# 018 · Public camera stream addresses and snapshots

[Original samples](original.json) · [Rust samples](rust.json) · [Expected responses](expected.json) · [Runner](../../sources.py)

The original handlers ran first. The replay covers 55 synthetic requests for public camera services in Mississippi, West Virginia, Seoul, Texas and Budapest. It compares the HTTP status, location header and decoded test bytes. These are fixture tests. The reference uses the [original route modules](../../reference/camera-sources) with test doubles for network, Next response helpers, two Texas district names and Budapest’s image loader. The original material retains its [MIT notice](../../../docs/UPSTREAM-LICENSE).

| 55 cases in a fresh process | Median time |
| --- | ---: |
| Original | 310.656 ms |
| Rust | 1.342 ms |

Twelve processes per implementation with 45% of one core, 512 MiB RAM and no swap. Startup, TypeScript loading, fixture adapters and serialization are included. Network and media decode are excluded. These timings do not predict time to first video frame.

For the offline check, build with `cargo build --release --locked --features native --example sources` and run `python3 bench/sources.py audit`. Collect fresh reference and candidate measurements with `original` and `rust` in that order.

## Separate live check

One public camera per provider was requested, one at a time. Mississippi, West Virginia and Seoul produced HTTPS playlist redirects. Texas and Budapest produced JPEG signatures and bodies of 30,673 and 32,980 bytes. First replies took 0.965–2.335 seconds, and immediate cached repeats took about a millisecond or less. No images were saved. A redirect alone cannot establish that a playlist is playable. Availability of the remaining catalogue entries is unknown.

A separate sandboxed Chromium check opened the original viewer with one public Fairfax HLS camera through the Rust dashboard. The 320 × 240 video advanced from 13 to 66 frames and 0.465 to 3.998 seconds. This verifies short software playback for one direct video source. It does not exercise analysis, sustained playback or the three redirect targets above.
