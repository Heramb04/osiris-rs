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

The current fixed-size 2D window provides a separate offline map. At zoom 3 it loads more detailed country geometry. Outlines are generalized and lack local roads and buildings. The [Rust service](local.md) has a separate status console and five current-picture sources. Additional streams, a rotating globe, the remaining layers and integrated model controls are still in development. Close this window to stop it. No launcher or installed profile is changed.

## Moving video

Start with `--catalog FILE --video`, select an HLS marker and click **Play HLS**. The extra flag allows network access, and the button starts the request. Click **Stop video**, press Escape, change the selection or close the window to stop. Frame numbers in the viewing panel come from the decoder. Camera metadata and the presence of a URL alone cannot verify motion.

The initial player accepts direct HTTPS playlists from supported Caltrans, VDOT, MnDOT, Iowa DOT, DelDOT and NYSDOT hosts. It accepts same-directory MPEG-TS segments with simple file names and declines redirects, encryption, external links, byte ranges and other unsupported HLS features. Provider requests reveal the network address. The player only supports one stream at a time. The HTTP worker can take up to the request deadline to finish after stopping.

Linux needs an existing `/usr/bin/ffmpeg` with an appropriate software decoder. It receives only a pipe of MPEG-TS bytes. Audio, subtitle and hardware decode paths are disabled. The display uses up to six frames per second at 416 × 234 with padding. This deliberately limited first player still needs full-resolution playback, additional formats, integrated inference and multi-camera controls. No footage is saved.

For an explicit short check, append `--check-camera "Exact name"` to the catalogue and video arguments. It only accepts one supported exact name and exits after observing 12 frames with a change or a timeout. The smoke check does not display or save frames.
