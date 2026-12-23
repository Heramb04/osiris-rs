# Opt-in map integration

The Rust module performs placement, collision checks, selection and movement arithmetic. JavaScript owns MapLibre events, animation intent, feature metadata, URL selection, React updates and the original player lifetimes. No extra server, process, permissions or camera requests are needed by the module. The browser receives the WebAssembly bytes embedded in the staged source.

At zoom 13 or above, the selector keeps up to eight previews, including at most four HLS or MP4 players. It sorts by squared distance from the viewport centre with render order breaking ties. Edge clamping is applied before collision checks. Continuous HLS and MJPEG streams retain their original sources. JPEG previews keep a 15-second interval and MP4 clips a 60-second interval.

## Staging

Use a trusted source tree matching the recorded customized Osiris build. From this repository run the commands below. The output folder must be new. The staging script checks five source hashes and writes only the two component copies, an adapter and the embedded runtime into that folder.

```sh
rustup target add wasm32-unknown-unknown
web/build.sh
node web/stage.mjs "$OSIRIS_SOURCE" target/map-overlay
```

For local integration testing, apply this overlay only to a disposable copy of the same source with its TypeScript dependencies. Run the normal no-emit type check and `node bench/map-components.cjs "$OSIRIS_SOURCE" "$DISPOSABLE_COPY"`. This harness executes local component code. Use only trusted copies. The installed desktop and live settings stay separate. No compiled application is replaced.

When WebAssembly is unavailable, blocked by browser policy or incompatible, the original controls and selector remain available. Reentrant selection, more than 100,000 rendered features, or invalid projected coordinates use the existing selection path. No relaxation of browser security settings is required. For rollback discard the staged copy and use the installed application.

See [the measurements and test boundaries](../bench/results/008/README.md). GPU, browser and live provider tests remain separate gates.
