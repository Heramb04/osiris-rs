# Offline Rust map

Build with `cargo build --release --locked --features desktop --bin osiris-desktop`. The window uses X11 or XWayland, a system TrueType font and a CPU pixel buffer. The operating system may use hardware compositing. No browser, external tile server, model, microphone, GPU compute API or network connection is required by the map.

```sh
target/release/osiris-desktop
target/release/osiris-desktop --catalog /path/to/cctv-catalog.json --search "zoom into Tokyo"
target/release/osiris-desktop --search Lyon --render lyon.png
```

Use `--font FILE.ttf` if the default Noto Sans or DejaVu Sans paths are unavailable. Headless render mode writes a new file and refuses to overwrite an existing one. The separate `--window-test` option closes after three window updates for virtual-display tests.

* Type to search the built-in [GeoNames index](../assets/README.md). Choose a result or press Enter. Local commands include “go to Lyon”, “zoom into Tokyo” and “show only HLS cameras”.
* Drag or use arrow keys to pan. Scroll to zoom around the pointer. Use the home button or Home key to reset. Escape clears a query, then exits.
* Click the map to identify the nearest town within 50 km. A selected camera shows its name and recorded format. Nearby positions share a marker at wider zooms. Zoom in to separate them.
* Toggle city labels or saved camera positions. The LIVE filter selects HLS and MJPEG metadata. Playback status is unknown until a player receives frames.

The current fixed-size 2D window provides a separate offline map. At zoom 3 it loads more detailed country geometry. Outlines are generalized and lack local roads and buildings. The [Rust service](local.md) has a separate status console and five current-picture sources. Streaming, a rotating globe, the remaining layers and integrated model controls are still in development. Close this window to stop it. No launcher or installed profile is changed.
