# 011 · Public camera picture lookup

[Original handlers](https://github.com/Heramb04/osiris-rs/commit/14d27b3) · [Measured Rust code](https://github.com/Heramb04/osiris-rs/commit/7b8b3af) · [TypeScript samples](original.json) · [Rust samples](rust.json) · [Expected responses](expected.json)

| 258 synthetic lookups | Median | p95 |
| --- | ---: | ---: |
| Original handler | 6.977 ms | 77.907 ms |
| Rust lookup function | 0.162 ms | 0.169 ms |

Five processes per implementation each took three warmups and 12 timed batches, six repetitions of 43 cases each. Median and nearest-rank p95 use all 60 measured samples. The original ran first. Both used 45% of one core, a 512 MiB service limit and zero swap. Wall time includes quota stalls.

All 43 results matched for status, redirect location and error text. Cases cover the Andorran five-minute loop key, timestamp cutoffs, the Singapore image host, Estonian path numbers, Chilean file names, Japanese road bureau IDs and malformed requests. The original harness constructs request URLs and Fetch responses with mocked upstream reads. The Rust benchmark calls the selection function directly on parsed inputs. These different boundaries prevent interpreting the ratio as an end-to-end speedup. No image transfer, network time, decoding, browser work or server startup is measured.

A later regression test checks that a stale first shot in a Japan road record cannot suppress a current second shot. This change postdates the recorded timings. To audit results, run `cargo build --locked --release --example pictures` and `python3 bench/pictures.py audit`. The [upstream license](../../../docs/UPSTREAM-LICENSE) covers the reference handlers.
