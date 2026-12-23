# Migration record

Keep entries in merge order. Preserve raw measurements under `bench/results`. Record remaining limits alongside passing checks. Engineering milestones are separate from installed desktop releases.

| Date (UTC) | Change | Verified evidence | Remaining limit |
| --- | --- | --- | --- |
| 2026-12-23 | [Offline supervisor, #2](https://github.com/Heramb04/osiris-rs/pull/2) | 14 tests, including a Linux child cancellation test and synthetic thermal replay | No live driver or desktop integration |
| 2026-12-23 | [Camera operations, #5](https://github.com/Heramb04/osiris-rs/pull/5) | 16 tests and 80,000 matching synthetic rows. [Record 001](../bench/results/001/table.md) has the timings | Browser, map, camera decoding and inference excluded |
| 2026-12-23 | [Read-only AMD sensor adapter, issue #4](https://github.com/Heramb04/osiris-rs/issues/4) | Six additional fixture tests. One explicit local sample produced three readings with limits. No private readings published | No automatic acceleration, continuous device polling or cooling certification |
| 2026-12-23 | [Direct child guard, issue #7](https://github.com/Heramb04/osiris-rs/issues/7) | Ten Linux guard tests exercise admission, normal exit, fault cancellation, timeout and cleanup | One direct child only. No model or system configuration changes |

## Next acceptance gates

1. Design an opt-in process group boundary that still cleans up if the supervising process dies.
2. Verify enforceable memory and CPU caps using synthetic workers before enabling any real models.
3. Compare existing feed status rules on frozen replies before porting them. Retain empty, missing, stale and partial results separately.
4. Keep the desktop unchanged until a low-load launcher and rollback drill have passed. Use synthetic media before any playback comparison.
