# 004 · Initial feed health route comparison

[Reference commit](https://github.com/Heramb04/osiris-rs/commit/e6bdb60) · [13 response snapshots](responses.json) · [TypeScript samples](original.csv) · [Rust bridge samples](rust.csv)

The first bridge matched the installed route across 169 synthetic probes with three concurrent requests at most. The 12-request refresh burst did not start a second sweep. This version sent each probe result to a Rust process and waited for an acknowledgement before scheduling the next job.

| Loopback request metric | TypeScript median | Bridge median | TypeScript p95 | Bridge p95 |
| --- | ---: | ---: | ---: | ---: |
| Cached report | 0.549 ms | 0.669 ms | 1.088 ms | 1.339 ms |
| Complete synthetic refresh | 1.819 ms | 2.768 ms | 2.404 ms | 3.587 ms |

The first bridge was slower in both cases. Preserve this result when changing the transport. The time includes a shared HTTP harness and, for Rust, the Node adapter, JSON conversion and private pipes. It excludes Next.js, external providers, desktop rendering and startup. Each synthetic refresh includes a trigger, completion of all probes and a final read. Real network latency is unmeasured.

Both engines used the same Linux x86-64 host, Node 24.24.0, nice 15 and a fixed logical clock. The original ran first. The Rust worker was built with the release profile. Five launches per implementation each had five warm-ups and 60 timed cache hits followed by three warm-ups and 12 timed sweeps. Medians and nearest-rank p95 pool the 300 reads and 60 sweeps. The timestamps and hashes are in [original.json](original.json) and [rust.json](rust.json). Small changes are sensitive to scheduling. CI gates correctness only.

The reference modules are frozen copies of the customized installation. The harness maps their import aliases, substitutes synthetic providers and controls time. It tests missing credentials, configuration changes, empty feeds, bad JSON, a timeout, a failed connection, HTTP 500, stale data, partial coverage, last success, manual refresh, overdue checks, DNS retry delays and host expiry. No private feed addresses or tokens are used.
