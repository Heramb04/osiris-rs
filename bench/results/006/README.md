# 006 · Standalone compatibility and recovery

[Original first](https://github.com/Heramb04/osiris-rs/commit/5930114) · [Raw original](original.json) · [Raw hybrid](rust.json) · [Test](../../standalone.py)

On Linux x86-64, Node 24.24.0 ran a disposable copy of the existing Next.js 16.4.6 production build. Each version started three times at nice 15 on the same machine, one process group at a time. The child environment contained only loopback configuration, production mode and the telemetry opt-out. A test preload replaced fetch with fixtures and blocked outgoing Node socket connections. No browser, model, GPU or live provider was used.

| Metric | Existing server | Server with Rust health |
| --- | ---: | ---: |
| Median start to process health | 518.4 ms | 528.9 ms |
| Median combined resident sample | 141.1 MiB | 145.8 MiB |
| Median cached feed report | 1.268 ms | 1.262 ms |
| p95 cached feed report | 1.826 ms | 1.747 ms |

Startup includes a readiness poll every 25 ms. Each launch made five warm-up reads and 30 timed reads with fresh loopback HTTP connections. The 90 reads were pooled for each median and nearest-rank p95. The timing difference is small relative to run variation. After the reads, the runner sampled Linux VmRSS for the Node process and its direct child. Shared pages can be counted twice. This is a point sample, with no measurement of peak or desktop memory. The median worker sample was 2.31 MiB. The combined sample increased by 4.68 MiB.

All six launches matched on process health after removing uptime and timestamp, the HTML and four asset hashes, all 17 synthetic feed status and detail pairs, and HEAD, OPTIONS and POST behavior. Each hybrid trial killed only its own verified worker, then confirmed that the original handler answered with matching checks and no worker respawn. The original starts a fresh sweep after fallback. Its in-memory history is independent. Record 005 checks history on the normal worker path.

To repeat, use a fresh output directory, an idle port 3000 and a disposable copy of this trusted build including its bundled Node executable. Omit environment files and private caches. Run the commands from the repository root on Linux. The test preload is a fixture for this application and is unsuitable for sandboxing untrusted code.

```sh
mkdir bench/results/new
nice -n 15 python3 bench/standalone.py original "$BUILD_COPY" bench/results/new
cargo build --locked --release --bin osiris-health
nice -n 15 python3 bench/standalone.py rust "$BUILD_COPY" bench/results/new
python3 bench/verify_standalone.py
```

The final command checks saved record 006 in CI. The standalone desktop distribution stays out of this repository.
