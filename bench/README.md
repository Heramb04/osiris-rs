# Offline performance records

Measure the reference before implementing a replacement. A result applies only to the workload, versions and conditions that produced it. Keep old records intact and use a fresh numbered directory for a new run.

## Reference provenance

- `reference/geo.ts` contains the first 34 lines of [the original Osiris geodesic module](https://github.com/simplifaisoul/osiris/blob/2197d83afcc6b02115cd44f2d49ae62066592d68/src/lib/geo.ts). The [upstream MIT license](../docs/UPSTREAM-LICENSE) applies.
- `reference/camera-formats.ts` is the exact TypeScript helper from the customized pre-migration desktop build. The upstream checkout does not include this local feature.
- `reference.mjs` calls those functions unchanged under Node. The installed dashboard normally uses a browser. Neither UI, map rendering, network requests, camera decoding nor inference is part of this experiment.

## Reproduce

Use Linux, Python 3.10+, Node 24 with built-in TypeScript support, and stable Rust. Set NODE if the executable is outside PATH. From the repository root, record the baseline first.

```sh
nice -n 15 python3 bench/measure.py original --output bench/results/002
```

Each trial is a new, sequential, low-priority process. Each gets the same generated file and five warm-up passes before twenty measured passes. The default is seven trials. The generator uses integer arithmetic, a fixed seed and a mix of twelve format and URL-presence combinations. No camera addresses or real observations are used. Distances are computed from a fixed point in Tokyo. This mix tests edge cases, not the frequency of formats in any real catalogue.

The timed work is one count by format, one ordered selection of HLS and MJPEG cameras, and all great-circle distances in kilometres. Input parsing, reporting and result checks are outside the timed loop. Each trial also records wall time from process start through exit, CPU time and Linux peak resident set size from wait4. Those process figures include startup, input, runtime overhead, warm-ups and all measured passes. They cannot predict the whole desktop's resource use.

Each record includes UTC start times, versions, SHA-256 hashes of inputs, harness and source files, individual timings, process measurements and a signature. Signature fields in order are HLS, MJPEG, MP4, JPG and iframe counts, live count, sum of selected row IDs, and rounded total kilometres. Never upload private settings, paths, device identifiers or actual recordings.
