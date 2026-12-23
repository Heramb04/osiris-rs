# 008 · Map controls and camera previews

[Initial reference](https://github.com/Heramb04/osiris-rs/commit/f1f696b) · [Timed adapter](https://github.com/Heramb04/osiris-rs/commit/69a0779) · [Original samples](original.json) · [WebAssembly samples](wasm.json) · [Recorded behavior](expected.json)

| Selection over 20 synthetic views | Median | p95 |
| --- | ---: | ---: |
| Installed TypeScript | 11.328 ms | 13.379 ms |
| Rust WebAssembly and JS adapter | 3.915 ms | 5.353 ms |

The median ratio was 2.89× for this selector. Each timed batch processed 20 viewport fixtures with 1,000 features apiece, including duplicates, URL omissions, mixed formats and markers near edges. Both versions called the same synthetic projection and map query. Both produced the same selection signature. The optimized path builds full camera objects only for the selected tiles and sorts projected coordinates in Rust. The savings include both changes.

On one x86-64 Linux host with Node 24.24.0 at nice 15, five sequential processes per implementation each ran four warm-ups and 15 timed batches. The pooled median and nearest-rank p95 use 75 samples per implementation. The original ran first. Setup, module compilation, rendering, decoding and external services were excluded. The WebAssembly artifact was 26,527 bytes before embedding. Timing does not predict GPU frame rate or whole-app memory.

Fourteen control traces matched on zoom intent, interruptions, pan and hold timing, limits, external navigation, disposal and reduced motion. The same runs checked 672 placements with overlap thresholds, 90 media combinations and 100 synthetic views with up to eight tiles and four video players. Media selection and refresh intervals still use the original JavaScript. The reference includes the installed map helpers and the component selection body from CctvPreviews.tsx lines 28–44, 51–65 and 334–411. [Original MIT notice](../../../docs/UPSTREAM-LICENSE)

The staged integration subsequently gained a null sentinel for unavailable map layers. The recorded timing belongs to the linked commit. The same behavioral audit passed on the staged version. Local component tests also verified that a missing layer retains previews and an empty layer clears them, both with WebAssembly enabled and disabled. Strict TypeScript checks passed on the staged components. The component harness uses hook and event doubles. Actual desktop rendering remains untested.

## Repeat

Use Node 24, Python 3, Rust stable and the wasm32-unknown-unknown standard library. The build needs no extra crate or service.

```sh
mkdir bench/results/new
nice -n 15 python3 bench/map.py original bench/results/new
rustup target add wasm32-unknown-unknown
web/build.sh
node --test --test-isolation=none web/map.test.mjs
nice -n 15 python3 bench/map.py wasm bench/results/new
python3 bench/map.py audit bench/results/008
```
