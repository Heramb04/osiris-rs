# 019 · Frames for the original camera viewer

The [offline replay](../../frames.py) ran the original still selector and image signature check before the Rust port. All 62 decisions matched across JPEG, PNG, GIF, WebP, invalid data, stream formats, clips with poster images, rotating publishers and catalogue links. The [reference excerpts](../../reference/frames/original.ts) replace the network module imports with their public route names and retain the [upstream license](../../../docs/UPSTREAM-LICENSE).

| 62 decisions in a cold process | Median |
| --- | ---: |
| [Original](original.json) | 197.832 ms |
| [Rust](rust.json) | 1.193 ms |

Twelve process launches per version, limited to 45% of one core, 512 MiB RAM and no swap. Measurements include runtime startup, TypeScript loading, fixture I/O and output serialization. They exclude network access, image decode and inference. Run `cargo build --locked --release --features native --example frames` and `python3 bench/frames.py audit` to check the [results](expected.json).

A separate check requested one public image each from Métropole de Lyon, Hong Kong Transport Department, LTA Singapore and Spain’s DGT. All four returned image responses and immediate repeats retained the frame timestamp and identical bytes. No images were retained on disk. The DGT check also compared the saved catalogue link with the ID-based response. This test does not establish continuous availability or object detection accuracy.

The network boundary is deliberately narrower than the selector. A snapshot must be in the selected catalogue and resolve to a supported HTTPS publisher without redirects. Unsupported sources may appear on the map without frame analysis. See [the supported names](../../../fixtures/frame-hosts.txt).
