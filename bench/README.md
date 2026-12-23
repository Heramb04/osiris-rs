# Offline performance records

Measure the reference before implementing a replacement. A result applies only to the workload, versions and conditions that produced it. Keep old records intact and use a fresh numbered directory for a new run.

[Video tracking record 007](results/007/README.md) compares the installed TypeScript tracker and five watch scenarios against Rust. It also describes the separate continuous playback test.

## Reference provenance

- `reference/geo.ts` contains the first 34 lines of [the original Osiris geodesic module](https://github.com/simplifaisoul/osiris/blob/2197d83afcc6b02115cd44f2d49ae62066592d68/src/lib/geo.ts). The [upstream MIT license](../docs/UPSTREAM-LICENSE) applies.
- `reference/camera-formats.ts` is the exact TypeScript helper from the customized pre-migration desktop build. The upstream checkout does not include this local feature.
- `reference.mjs` calls those functions unchanged under Node. The installed dashboard normally uses a browser. Neither UI, map rendering, network requests, camera decoding nor inference is part of this experiment.

## Reproduce

Use Linux, Python 3.10+, Node 24 with built-in TypeScript support, and stable Rust. Set NODE if the executable is outside PATH. From the repository root, record the baseline first.

```sh
nice -n 15 python3 bench/measure.py original --output bench/results/004
```

Each trial is a new, sequential, low-priority process. Each gets the same generated file and five warm-up passes before twenty measured passes. The default is seven trials. The generator uses integer arithmetic, a fixed seed and a mix of twelve format and URL-presence combinations. No camera addresses or real observations are used. Distances are computed from a fixed point in Tokyo. This mix tests edge cases, not the frequency of formats in any real catalogue.

The timed work is one count by format, one ordered selection of HLS and MJPEG cameras, and all great-circle distances in kilometres. Input parsing, reporting and result checks are outside the timed loop. Each trial also records wall time from process start through exit, CPU time and Linux peak resident set size from wait4. Those process figures include startup, input, runtime overhead, warm-ups and all measured passes. They cannot predict the whole desktop's resource use.

Each record includes UTC start times, versions, SHA-256 hashes of inputs, harness and source files, individual timings, process measurements and a signature. Signature fields in order are HLS, MJPEG, MP4, JPG and iframe counts, live count, sum of selected row IDs, and rounded total kilometres. Never upload private settings, paths, device identifiers or actual recordings.

Build the optimized example after the reference, then verify every row before accepting any timing result.

```sh
cargo build --offline --locked --release --example catalogue
nice -n 15 python3 bench/measure.py audit
nice -n 15 python3 bench/measure.py rust --output bench/results/004
python3 bench/report.py bench/results/004 > bench/results/004/table.md
```

For the recorded Linux run, use the same host, priority and inputs for both processes. Run little else concurrently. Record unusual conditions. Keep timing comparisons out of CI pass/fail criteria. Use CI to enforce compatibility and reproducible summaries.

## 001 · Local camera catalogue · 23 December 2026

[Raw measurements and versions](results/001/) · [Results table](results/001/table.md) · [Original baseline commit](https://github.com/Heramb04/osiris-rs/commit/f297e60)

**Combined median went from 15.68 ms to 7.42 ms per 80,000 rows.** The distance pass took most of the Rust time. Across all rows, the format and live membership matched in order. Both selected 26,681 rows. Maximum measured absolute distance difference was 2.15 × 10⁻¹⁰ km, within the one millimetre tolerance. Never use elapsed time as evidence of correctness.

Measured sequentially on one Linux x86-64 system, with Node 24.24.0 and release-mode Rust 1.100.1. No processor affinity or fixed clock. The baseline was collected before the Rust port. The two series can be affected by scheduling, temperature and frequency changes. Rust borrows strings from one input buffer, whereas the reference allocates JavaScript objects. The process memory difference includes those representations and both runtimes. A desktop memory or frame-rate improvement remains unmeasured.

The table uses medians across the 140 post-warm-up samples, except p95, which uses nearest rank. Process metrics are medians across seven launches. The combined metric is calculated per iteration. Separately computed medians need not sum to the combined median.

## Next records

Use the same approach for feed classification, catalogue loading, and later an identical recorded video clip. For components with no predecessor, including the thermal adapter, record functional checks and overhead without inventing a speedup. Keep actual traces, camera URLs and device details private. The final desktop comparison must include startup, idle and active CPU, total process-tree memory, frame delivery and dropped frames. It requires a separate hardware safety review before running.

## 002 · Process isolation

[Disposable Linux service](results/002/README.md) verifies actual cgroup settings and cleanup on parent exit. This is a capability check with no corresponding TypeScript baseline. The reported time belongs only to the probe.

## 003 · Feed classification

[Feed status record](results/003/README.md) compares 58 synthetic responses covering 17 sources and records the cost of the two classifier interfaces. The pre-migration TypeScript receives reply objects. Rust receives normalized fields. No provider was polled.

For either benchmark, replace the example output directory with the next unused number. Do not rewrite a previous result. Record the reference commit separately before implementing changes. Keep raw measurements, test results, missing measurements and any differences in input representation together.

## 004 and 005 · HTTP health reports

[Initial bridge](results/004/README.md) and [batching](results/005/README.md) measure the complete local request and response using fixed, synthetic feed replies. Use Node 24 and Python 3. Create an empty result directory, run the original first and commit that record before editing the candidate.

```sh
mkdir bench/results/new
python3 bench/route.py original bench/results/new
cargo build --locked --release --bin osiris-health
python3 bench/route.py rust bench/results/new
python3 bench/route.py audit bench/results/005
node --test compat/health.test.mjs
```

[Record 006](results/006/README.md) measures three launches per implementation on the standalone server and checks fallback after worker loss.
