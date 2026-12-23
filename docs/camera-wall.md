# Camera wall compatibility

A click on a full wall leaves the current eight cameras in place and reports the ninth as refused. Requests are deduplicated by exact string ID. Existing tiles keep their original object identity and position. An explicit assistant request with makeRoom enabled can retire the oldest unrequested tiles to make space. Neither the Rust module nor its JavaScript adapter opens a camera, closes a player or starts a model.

The summary reports current frame counts separately from the cumulative number of objects counted during watches. A camera can be working before its first result. The first camera wins ties for busiest. When no vehicles are visible, the busiest camera is absent.

## Optional integration

Build with `rustup target add wasm32-unknown-unknown` and `web/wall/build.sh`. Run `node web/wall/stage.mjs "$OSIRIS_SOURCE" target/wall-overlay` from the repository root. The staging script checks the source revision and requires a new output directory. It writes three files under src/lib. Use them only in a separate copy of the application. The original source tree stays intact.

The original implementation runs during server rendering and when WebAssembly is absent, incompatible or unavailable. Unsupported numeric inputs and wall sizes retain the existing totals path. No browser policy changes are needed. Revert by discarding the staged copy. The production launcher stays unchanged.

[Benchmark 009](../bench/results/009/README.md) includes the recorded behavior and timing boundaries.
