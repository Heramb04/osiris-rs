# 015 · Original dashboard delivery

[Original samples](original.json) · [Rust samples](rust.json) · [Test](../../interface.py)

A disposable local production build supplied the reference. The original Next.js server ran first with outbound sockets disabled. The Rust server then served the same build from disk. Both used a 512 MiB memory cap, zero swap and 45% of one CPU core. The harness made fresh loopback connections, warmed up five times and timed 30 requests for the dashboard HTML.

| Server | Median HTML request |
| --- | ---: |
| Original | 2.685 ms |
| Rust | 0.412 ms |

All 115 tested page, navigation and asset bodies matched byte for byte. The additional basemap style matched as parsed JSON. The aggregate digest covers all 116 comparisons. These figures exclude startup, browser rendering, tiles, video, inference and remote feed latency.

To repeat, build the release binary per [the interface guide](../../../docs/interface.md). Use a disposable copy without secrets, containing Node, server.js, its runtime dependencies, the production assets and original style. Keep the output folder outside the repository. Per-resource hashes stay local.

```sh
python3 bench/interface.py original /path/to/copy /path/to/results
python3 bench/interface.py rust /path/to/copy /path/to/results
python3 bench/interface_http.py
```

## Separate browser comparison

An isolated local browser at 1280 × 800 used software WebGL and a synthetic camera. Public OpenFreeMap tiles were the only external page requests allowed. Unrelated API calls were isolated. The first comparison found a six-pixel width difference in the health button. One backend reported three issues and the other reported one. Replaying the same health response on the reference removed the difference. After that, all 34 measured controls matched on title, pressed state, width, height, font family and text color. The ten visible layer groups matched on their menu labels. The check exercised both projections, five camera checkboxes, Live only, All cameras, the feed dialog, Search, Directions, Draw, Markets, Live Alerts, OI, ArcGIS and Terrain. Opening a panel only verifies its entry control.

The comparison counted every RGB difference, with no masking. In the globe view, 199 of 1,024,000 pixels differed in the header and online indicator. The open surveillance view differed at 420 pixels, including 218 inside the Live only control. Time and animation state were not frozen. No pixel differences were found in the globe itself. These results describe two views at one resolution. They do not establish complete visual parity across every state, provider availability or sustainable hardware performance.
