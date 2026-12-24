# Original dashboard on the Rust server

The primary visual reference is the production Osiris dashboard. The software map in `osiris-desktop` is a separate rendering experiment. It does not define the interface.

## Start a separate instance

Choose a trusted, read-only build. The runner expects its original `.next/server/app`, `.next/static`, `public` and `src/lib/basemap/dark-matter-backup.json`. A minimal standalone deployment may need the matching map style copied from its source tree. Keep the build stable while serving it. It contains executable browser code.

```sh
cargo build --release --locked --features native --bin osiris-local
target/release/osiris-local --ui /path/to/build --port 0
```

Use the loopback address printed at startup. The same address can be opened in an app window with a separate browser profile. An independent origin starts with fresh settings. The Rust process leaves browser profiles, installed launchers and build files untouched. Stop with Ctrl+C.

- `--online-ui` allows HTTPS map, image, frame, media and data requests from the browser. Providers can see the client IP and requests. Without it, online map tiles will be missing. Ordinary links still navigate when clicked.
- `--catalog FILE` reads a saved catalogue. Camera availability depends on the provider and whether the original player needs a server endpoint.
- `--live` opts into the four server-side providers described in [local.md](local.md). `--pictures` enables the supported publisher lookups. These options are independent of the browser network policy.

The Rust host streams the original HTML, React navigation responses, scripts, stylesheets, fonts, workers, icons and model files without injecting a toolbar or rewriting components. The basemap style follows the original deployment without a custom tile server. The dashboard starts with its original globe view and handles the 2D switch itself. Startup, rendering, layer controls and panels still execute the original client JavaScript. An available menu does not imply its service is implemented. Missing API routes return explicit errors. There is no catch-all forwarding to another service.

The public build folders are intended for public assets only. The host denies dot paths, symlinks, encoded traversal, source maps, foreign origins and unsupported methods. It only serves named prerendered pages and their known navigation variants from the server directory. Run `python3 bench/interface_http.py` after building to check these boundaries without opening a browser.
