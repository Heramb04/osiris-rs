# 009 · Camera wall

[Baseline](https://github.com/Heramb04/osiris-rs/commit/7740ce8) · [Timed adapter](https://github.com/Heramb04/osiris-rs/commit/15cead9) · [Original samples](original.json) · [Rust WebAssembly samples](wasm.json) · [Expected behavior](expected.json)

| Work per timed batch | Original median | WebAssembly median | Original p95 | WebAssembly p95 |
| --- | ---: | ---: | ---: | ---: |
| 2,304 wall decisions | 2.180 ms | 1.507 ms | 2.900 ms | 2.760 ms |
| 1,152 summary calculations | 4.869 ms | 3.030 ms | 6.020 ms | 4.516 ms |

All wall decisions, summaries and nine grid configurations matched the installed implementation. The harness checks duplicate requests, exact ID strings, object identity, refusal on a full wall, assistant eviction, working cameras without results, first-place ties, missing colours and cumulative watch tallies. Wall changes never rewrite input arrays.

The median ratios were 1.45× and 1.61×. Each engine used five sequential Node processes at nice 15 on Linux x86-64. Each process used five warm-ups and twenty timed batches. Medians and nearest-rank p95 pool 100 observations. The original ran first. These figures include the JS adapter, object handling and calls into the 17,226-byte WebAssembly module. JS retains IDs, per-label counts and colours. Rust computes the eviction mask, layout sizes and aggregate counters. Changes to the JS loops contribute to the timing. No actual stream, player, browser rendering, networking or inference was timed.

The reference file is copied from the installed camera-wall.ts. The vehicle labels are from detect.ts lines 31–35. See the [upstream MIT notice](../../../docs/UPSTREAM-LICENSE).

## Repeat

Use Node 24, stable Rust and Python 3. Start with a new empty result directory and preserve the original run.

```sh
mkdir bench/results/new
nice -n 15 python3 bench/wall.py original bench/results/new
rustup target add wasm32-unknown-unknown
web/wall/build.sh
node --test --test-concurrency=1 web/wall/*.test.mjs
nice -n 15 python3 bench/wall.py wasm bench/results/new
python3 bench/wall.py audit bench/results/009
```
