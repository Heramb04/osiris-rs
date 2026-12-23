# 003 · Feed health classification · 23 December 2026

The [58 synthetic cases](../../../fixtures/feeds.txt) cover all 17 feed types in the installed pre-migration build. Rust matched every [reference state and detail string](expected.txt), including the zero Kp reading, a missing Kp value, valid empty weather, offline IODA, stale air quality, partial CCTV coverage and unconfigured credentials.

| One batch of 5,800 checks | Installed TypeScript | Rust |
| --- | ---: | ---: |
| Median | 2.480 ms | 0.302 ms |
| p95 | 3.471 ms | 0.463 ms |

[Reference samples](original.csv) · [Rust samples](rust.csv) · [Reference metadata](original.json) · [Rust metadata](rust.json) · [Baseline commit](https://github.com/Heramb04/osiris-rs/commit/d108c24)

Five sequential launches per implementation, three warm-up batches per launch and ten recorded batches each. A batch repeats the 58 observations 100 times. Statistics pool 50 observations per implementation with nearest-rank p95. The local Linux run used low scheduling priority, Node 24.24.0 and release-mode Rust 1.100.1. The TypeScript reference was recorded before writing the Rust port.

## Interpretation

Timing starts after fixture loading. Both paths produce a state and display text and accumulate their UTF-16 lengths. The existing TypeScript function receives JavaScript reply objects, checks their arrays and parses timestamps. The Rust classifier receives typed metadata with age in milliseconds and counts already extracted. This deliberately measures the two classifier interfaces. Additional Rust normalization and transport costs remain unmeasured. Do not attribute the entire difference to the language, expect the network to respond faster, or extrapolate this result to the whole app.

The Rust history tracker also rejects older updates for the same source. Its tests check source-specific recovery, retention of the last successful timestamp, duplicate host failures and three distinct recent DNS or network failures. A group of HTTP denials alone does not trigger the network warning. Invalid non-finite Kp values and impossible region counts are rejected separately. The fixtures do not cover every possible malformed provider response.

## Reproduce

Use Linux, Python 3.10+, Node 24 and stable Rust. Run from the project root. To compare only outputs against this frozen record, build the example and run the audit with `bench/results/003`. To time a new pair, choose an empty directory.

```sh
mkdir bench/results/004
nice -n 15 python3 bench/feeds.py original bench/results/004
cargo build --locked --offline --release --example feeds
nice -n 15 python3 bench/feeds.py audit bench/results/004
nice -n 15 python3 bench/feeds.py rust bench/results/004
```
