# Migration record

Keep entries in merge order. Preserve raw measurements under `bench/results`. Record remaining limits alongside passing checks. Engineering milestones are separate from installed desktop releases.

| Date (UTC) | Change | Verified evidence | Remaining limit |
| --- | --- | --- | --- |
| 2026-12-23 | [Offline supervisor, #2](https://github.com/Heramb04/osiris-rs/pull/2) | 14 tests, including a Linux child cancellation test and synthetic thermal replay | No live driver or desktop integration |
| 2026-12-23 | [Camera operations, #5](https://github.com/Heramb04/osiris-rs/pull/5) | 16 tests and 80,000 matching synthetic rows. [Record 001](../bench/results/001/table.md) has the timings | Browser, map, camera decoding and inference excluded |
| 2026-12-23 | [Read-only AMD sensor adapter, issue #4](https://github.com/Heramb04/osiris-rs/issues/4) | Six additional fixture tests. One explicit local sample produced three readings with limits. No private readings published | No automatic acceleration, continuous device polling or cooling certification |
| 2026-12-23 | [Direct child guard, issue #7](https://github.com/Heramb04/osiris-rs/issues/7) | Ten Linux guard tests exercise admission, normal exit, fault cancellation, timeout and cleanup | One direct child only. No model or system configuration changes |
| 2026-12-23 | [Linux process containment, issue #9](https://github.com/Heramb04/osiris-rs/issues/9) | Two parser tests and [three successful local service probes](../bench/results/002/README.md). All children were reaped | Limits checked by reading cgroup configuration. No stress testing or desktop integration |
| 2026-12-23 | [Feed status, issue #11](https://github.com/Heramb04/osiris-rs/issues/11) | 37 tests overall and [58 matched feed responses](../bench/results/003/README.md) across all 17 types | Typed observations only. No remote provider timing or desktop integration |
| 2026-12-23 | [Health service, issue #13](https://github.com/Heramb04/osiris-rs/issues/13) | 40 Rust tests, seven adapter and routing tests and 13 matching lifecycle snapshots. [Initial timings](../bench/results/004/README.md) and [batched timings](../bench/results/005/README.md) | [Standalone evidence](../bench/results/006/README.md) confirms fallback. Refresh overhead remains |
| 2026-12-23 | [Camera tracking](../bench/results/007/README.md), [map selection](../bench/results/008/README.md) and [wall coordination](../bench/results/009/README.md) | Offline comparisons, Rust and WebAssembly adapters | Browser rendering, model accuracy and decode costs remain open |
| 2026-12-24 | [Rust console, issue #21](https://github.com/Heramb04/osiris-rs/issues/21) | [30 matched replies](../bench/results/010/README.md), 286 region selections and loopback tests | Snapshot only for camera data. Partial route coverage. Remote uptime and sustained use remain untested |
| 2026-12-24 | [Publisher image lookups, issue #23](https://github.com/Heramb04/osiris-rs/issues/23) | [43 matched picture responses](../bench/results/011/README.md) and one successful image signature check per publisher | No sustained availability claim or live video test |
| 2026-12-24 | [Native software map, issue #25](https://github.com/Heramb04/osiris-rs/issues/25) | [47 place and coordinate checks](../bench/results/012/README.md), interactive controls and offscreen renders | 2D outline map and saved positions. Desktop streaming and full layers remain open |
| 2026-12-24 | [Desktop HLS player, issue #27](https://github.com/Heramb04/osiris-rs/issues/27) | [144 matched media decisions](../bench/results/013/README.md), changing frames and decoder cleanup | Restricted public HLS subset, one software-decoded stream |
| 2026-12-24 | [Original dashboard host, issue #30](https://github.com/Heramb04/osiris-rs/issues/30) | [115 identical response bodies and one matching map style](../bench/results/015/README.md), 34 measured controls, 10 layer groups | Original browser runtime remains. Data routes are incomplete. Screenshots have small timing differences |
| 2026-12-24 | [Keyless dashboard data, issue #32](https://github.com/Heramb04/osiris-rs/issues/32) | [Five response checks](../bench/results/016/README.md), directory fields and snapshot expiry | Static ports and broadcaster directory only. Other counts remain unavailable. Radar token setup hint differs |
| 2026-12-24 | [Weather alerts, issue #34](https://github.com/Heramb04/osiris-rs/issues/34) | [12 responses matched](../bench/results/017/README.md), 3 live providers answered, outage and recovery checks | Weather uses the shared five-minute refresh loop. Availability varies |
| 2026-12-24 | [Public transport camera services, issue #36](https://github.com/Heramb04/osiris-rs/issues/36) | [55 comparisons](../bench/results/018/README.md), three playlist redirects and two JPEG responses | Spot checks only. Publisher availability and stream decoding vary |
| 2026-12-24 | [Camera frames, issue #38](https://github.com/Heramb04/osiris-rs/issues/38) | [62 decisions](../bench/results/019/README.md), four public image checks and cache replay | Exact catalogue matches on listed HTTPS publishers. Inference remains in the client |

## Next acceptance gates

1. Continue the [compatibility ledger](compatibility.md) with fixture tests for each delegated feature. Confirm recovery across process restarts.
2. Check a low-load launch prototype with fixed, allowlisted service entry points and rollback. Verify that worker scope extends to descendants.
3. Size application-specific CPU and memory budgets before considering model integration. Keep acceleration off pending a separate cooling review.
4. Use synthetic video before any playback comparison. Measure total resource use for the same desktop scene when both versions can display it safely.
