# 012 · Local places and coordinates

[Baseline](https://github.com/Heramb04/osiris-rs/commit/f9c3d47) · [Original samples](original.json) · [Rust samples](rust.json) · [Expected results](expected.json)

| Operation | Original median | Rust median | Original p95 | Rust p95 |
| --- | ---: | ---: | ---: | ---: |
| Read and index 68,631 locations | 501.29 ms | 266.74 ms | — | — |
| 47 queries including result serialization | 213.11 ms | 199.10 ms | 274.39 ms | 256.35 ms |

The reference ran first using the original place list and TypeScript functions. Three processes per implementation each measured startup once, warmed up twice, then measured eight batches. Median and nearest-rank p95 use 24 batches with a quota of 45% of one CPU core, 512 MiB RAM and no swap. The original reads JSON from disk. Rust reads the same bytes embedded in the executable. Process creation and the window system are excluded. These wall times include scheduler delays.

All 47 queries matched for names, labels, ranks, populations, coordinates, capital flags and place kinds. The comparison covers prefix, word and exact search, diacritics, apostrophes, country restrictions, population-weighted nearest town, the date line and open water. The reference comparator applies kind precedence only for identical names. To preserve a total order, Rust resolves kind ties within consecutive same-name results after rank and population sorting. Additional ambiguous prefix queries may differ.

Run `cargo build --release --locked --example places` and `python3 bench/places.py audit` with Node 24. Dataset attribution is in [assets](../../../assets/README.md).

## Separate render observations

The release desktop executable was 8,647,200 bytes. One CPU-only headless overview including PNG output took 0.388 seconds. A second run with a local saved catalogue of 78,469 positions, a Tokyo search and the detailed outline layer took 0.810 seconds. Peak resident memory across both isolated children was 74,296 KiB. This is a spot check on one machine, excluding a display server, video, network and models. No equivalent original desktop workload was run.
