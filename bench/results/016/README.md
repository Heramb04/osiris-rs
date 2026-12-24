# 016 · Dashboard with no external keys

[Original](original.json) · [Rust](rust.json) · [Reference responses](expected.json) · [Runner](../../dashboard.py)

The original standalone server ran first, without credentials or outgoing connections. Its internal requests saw two synthetic cameras and unavailable responses for the other count sources. The Rust server read the same two cameras from a temporary catalogue. Each batch requested the broadcast directory, maritime map data, Radar capability, unconfigured Radar response and header counts over five new loopback connections. Each server ran with 45% of one core, 512 MiB RAM and zero swap. The first five batches warmed up the servers. All 30 subsequent samples are included.

| Five requests | Median | Nearest-rank p95 | Maximum |
| --- | ---: | ---: | ---: |
| Original | 10.643 ms | 79.749 ms | 79.979 ms |
| Rust | 1.312 ms | 1.756 ms | 58.377 ms |

The check compared status codes and parsed bodies, validating timestamps separately. One setup hint intentionally differs because the Rust host does not load Radar credentials. Output includes 15 broadcaster entries, 52 ports and 10 chokepoints. The legacy volume field preserves the upstream string for missing values. Throughput remains null for those records.

No vessel positions, third-party streams or active Radar API calls were tested. The summary counts a local catalogue and reports zero for unavailable inputs, matching an original cold start with those services down. This comparison does not measure rendering or a live deployment.

After building the release server, run `python3 bench/dashboard.py audit` for the offline check. To repeat the timing, use `python3 bench/dashboard.py original /path/to/disposable-build /path/to/results` and then replace `original` with `rust`. Never supply a build containing secrets.
