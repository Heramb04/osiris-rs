# Rust console

Build with `cargo build --locked --release --features native --bin osiris-local`. The binary is independent of the desktop, browser adapters, Node, model files and device drivers.

```sh
target/release/osiris-local --port 0
target/release/osiris-local --port 0 --catalog /path/to/cctv-catalog.json
target/release/osiris-local --port 0 --live
```

Run one command and open the printed loopback URL. Stop with Ctrl+C. The default port is 4317. Port zero requests a free local port. The console has no autostart, telemetry upload, microphone, inference or GPU code.

## Network and data

* Offline mode needs no upstream connection. Missing feeds are labelled off, and requesting a disabled provider returns HTTP 503. No camera URL is fetched.
* `--live` requests earthquake data from USGS, Kp, flares and alerts from NOAA, rain radar metadata from RainViewer and country outages from Georgia Tech IODA. Providers can see the network address. Refreshes start every five minutes on a single worker. Each request has a 12-second deadline, a 4 MiB body limit, HTTPS only and no redirect following. Connection errors, timeouts and HTTP 502–504 get one retry after 750 ms. A failed refresh can leave earlier rain frames available with a stale status.
* `--catalog` reads a trusted version 1 or 2 snapshot once, up to 32 MiB and 200,000 items. Version 1 omits the five invalidated legacy regions. Catalogue time always reflects the saved snapshot. It says nothing about current stream availability. Format filters classify recorded metadata. HLS and MJPEG indicate possible moving video. No frame is displayed in this console yet.
* Requests are restricted to loopback with host and origin checks. No CORS permission is granted. The server has no local authentication. Other processes on this computer can read responses including camera URLs. Use a public-feed catalogue without credentials. Do not expose this port beyond loopback.

## Routes

| GET or HEAD | Purpose |
| --- | --- |
| / | Server-rendered status, last successful checks, provider errors and camera search with 50 results per page |
| /api/health | Process uptime and capabilities |
| /api/health/feeds | 17 status rows, including disabled features and recent provider errors |
| /api/earthquakes, /api/space-weather, /api/rain, /api/radar | Latest refresh of the corresponding public data |
| /api/cctv?summary=1 | Saved camera count, region keys, missing regions and timestamp |
| /api/cctv?region=uk,france | Original rows for the selected regions. Omit the region to read all rows |
| /api/cctv?lat=45.73&lng=4.89 | Original geographic region rules. The reference ignores radius |
| /api/cctv?bbox=4,45,5,46 | Inclusive west, south, east and north edges with duplicate camera IDs removed |

Local responses use no-store. Repeated region names are deduplicated to bound output. The original shared-cache headers are checked in the isolated handler tests. Conditional requests, background catalogue refresh, and synchronous manual feed refresh have not been ported. The page updates when reloaded. Full integration with the map, camera player, assistant and supervisor remains open.
