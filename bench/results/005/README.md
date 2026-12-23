# 005 · Batched health observations

[Reference commit](https://github.com/Heramb04/osiris-rs/commit/3a0d6af) · [Original timings](original.csv) · [Bridge timings](rust.csv) · [Expected replies](responses.json)

The same [loopback protocol and sample counts as 004](../004/README.md) were repeated with the original implementation first. The new adapter sends completed observations at each poll and at sweep completion. It reuses a settled report until the next deadline only while no failures are present in the host observer. Manual refresh always reaches Rust. The 13 response snapshots are byte-identical to 004. All 169 synthetic probes and the concurrency limit of three matched.

| Loopback request metric | TypeScript median | Bridge median | TypeScript p95 | Bridge p95 |
| --- | ---: | ---: | ---: | ---: |
| Cached report | 0.542 ms | 0.561 ms | 1.097 ms | 1.091 ms |
| Complete synthetic refresh | 1.907 ms | 2.387 ms | 2.781 ms | 2.782 ms |

The median gap fell to about 0.02 ms for reads and 0.48 ms for refreshes. Both medians still favored TypeScript. The measurements include the Node adapter, serialization and worker transport. They exclude Next.js, startup, remote data, video and GPU time. There is no basis here for a whole-app speed or memory claim.

[Original environment and hashes](original.json) · [Rust environment and hashes](rust.json)
