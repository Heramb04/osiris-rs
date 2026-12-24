# 017 · Weather alerts

The [runner](../../weather.py) first executes the original weather route and cache from the [reference directory](../../reference/weather). It replaces network access with synthetic replies and supplies a fixed clock. The Rust replay receives the same provider records and times. All 12 responses matched, including the HTTP status, cache policy, marker coordinates, display fields, severity, ordering, timestamps and fallback after empty or failed refreshes.

| Cold process with 12 requests | Median wall time |
| --- | ---: |
| [Original](original.json) | 291.336 ms |
| [Rust](rust.json) | 1.5425 ms |

Each row covers 12 fresh processes capped at 45% of one CPU core, 512 MiB RAM and zero swap. This includes runtime startup, TypeScript loading in the reference, input parsing and output serialization. It is not a warm handler or network benchmark. The browser and providers were excluded.

Build with `cargo build --locked --release --example native` and run `python3 bench/weather.py audit` to compare with the [expected responses](expected.json). For a new record, run the script first in `original` mode with Node 24, then in `rust` mode. The original sources retain the [upstream license](../../../docs/UPSTREAM-LICENSE).

A separate live sweep returned 95 events across NASA EONET (11), NOAA/NWS (61) and GDACS (23). The header count agreed. This was a single observation. Additional offline tests cover partial and total provider failure, stale warnings, recovery and invalid coordinates.
