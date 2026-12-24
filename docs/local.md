# Rust console

Build with `cargo build --locked --release --features native --bin osiris-local`. The binary is independent of the desktop, browser adapters, Node, model files and device drivers.

```sh
target/release/osiris-local --port 0
target/release/osiris-local --port 0 --catalog /path/to/cctv-catalog.json
target/release/osiris-local --port 0 --live
```

Run one command and open the printed loopback URL. Stop with Ctrl+C. The default port is 4317. Port zero requests a free local port. The console has no autostart, telemetry upload, microphone, inference or GPU code.

## Network and data

* Offline mode needs no upstream connection. Missing feeds are labelled off, and requesting a disabled provider returns HTTP 503. Camera requests require the separate picture switch.
* `--live` requests earthquake data from USGS, Kp, flares and alerts from NOAA, rain radar metadata from RainViewer country outages from Georgia Tech IODA and weather alerts from NASA EONET, NOAA/NWS and GDACS. Providers can see the network address. Refreshes start every five minutes on a single worker. Each request has a 12-second deadline, a 4 MiB body limit, HTTPS only and no redirect following. Connection errors, timeouts and HTTP 502–504 get one retry after 750 ms. A failed refresh can leave earlier rain frames available with a stale status.
* `--catalog` reads a trusted version 1 or 2 snapshot once, up to 32 MiB and 200,000 items. Version 1 omits the five invalidated legacy regions. Catalogue time always reflects the saved snapshot. It says nothing about current stream availability. Format filters classify recorded metadata. HLS and MJPEG indicate possible moving video. Supported publishers can be opened with the picture switch below.
* Requests are restricted to loopback with host and origin checks. No CORS permission is granted. The server has no local authentication. Other processes on this computer can read responses including camera URLs. Use a public-feed catalogue without credentials. Do not expose this port beyond loopback.

## Routes

| GET or HEAD | Purpose |
| --- | --- |
| / | Server-rendered status, last successful checks, provider errors and camera search with 50 results per page |
| /api/live-news | Original 15 broadcaster records and embedding flags. No stream verification |
| /api/maritime | Ports and chokepoints without AIS data. Zero ship counts mean no observations |
| /api/cloudflare-radar?probe=1 | Reports the absence of a token integration |
| /api/stats | Counts saved cameras and weather alerts. Other counts are zero while those inputs are unavailable |
| /api/health | Process uptime and capabilities |
| /api/health/feeds | 17 status rows, including disabled features and recent provider errors |
| /api/weather | Weather events with severity, source and map geometry. Check Feeds for stale or incomplete data |
| /api/earthquakes, /api/space-weather, /api/rain, /api/radar | Latest refresh of the corresponding public data |
| /api/cctv?summary=1 | Saved camera count, region keys, missing regions and timestamp |
| /api/cctv?region=uk,france | Original rows for the selected regions. Omit the region to read all rows |
| /api/cctv?lat=45.73&lng=4.89 | Original geographic region rules. The reference ignores radius |
| /api/cctv?bbox=4,45,5,46 | Inclusive west, south, east and north edges with duplicate camera IDs removed |

Local responses use no-store. Repeated region names are deduplicated to bound output. The original shared-cache headers are checked in the isolated handler tests. Conditional requests, background catalogue refresh, and synchronous manual feed refresh have not been ported. The page updates when reloaded. Full integration with the map, camera player, assistant and supervisor remains open.

## Current camera pictures

Use `--pictures --catalog /path/to/cctv-catalog.json` to enable **View picture** on supported entries. This switch is independent of `--live`. No picture provider is contacted until a picture is requested. The publisher sees the request. The console embeds the publisher's image, with a link to check the response when no image loads. A static JPEG may update only every few minutes. The Andorran GIF is a recorded loop.

| Route under /api/cctv/ | Parameter | Lookup interval |
| --- | --- | --- |
| andorra | img | Five-minute loop key |
| singapore | id | One minute |
| estonia | id | One minute |
| chile | id | Two minutes |
| japan-roads | id | Five minutes per bureau |
| providers | None | Last link resolution for each publisher |

The first five routes issue a 302 to a fixed publisher when a link is available. The lookups reject unrecognized IDs and paths. Only HTTPS is used, with a 15-second deadline, a 6 MiB catalogue/page limit and no upstream redirects. The cache holds at most 128 entries and budgets 12 MiB of estimated link data. One network lookup can run at once. An overlapping lookup can receive HTTP 503 while a second request thread remains available for health and search. An unavailable publisher returns HTTP 502 unless an unexpired fallback exists. That redirect is marked with `X-Osiris-Picture: last-known`. An expired or missing frame has no redirect. The console reports the last link lookup separately from camera counts. A resolved link does not guarantee a successful image download or moving video.


## Weather refresh

The live worker queries three fixed weather sources in order, sharing the five-minute feed sweep. The original handler uses a three-minute cache when polled more often. The Rust route keeps the last nonempty event set after a failed or empty update. The monitor distinguishes partial coverage, a failed cold start and reuse of an older response. A 200 from the data route alone does not establish freshness. Coordinates outside the geographic range are discarded. Input is bounded to 4 MiB per source, 10,000 rows per JSON source and 5,000 RSS items.

## Public agency streams and snapshots

With `--pictures`, the original dashboard can request stream locations for Mississippi, West Virginia and Seoul via `/api/cctv/stream`. The Texas and Budapest snapshot routes decode JPEGs from each publisher’s response. Hostnames and request forms are fixed. The client supplies camera identifiers only. The service never accepts an arbitrary URL. The browser needs `--online-ui` to follow a public media redirect.

One worker handles these five sources with eight queue slots, a ten-second upstream timeout and a 12 MiB cache limit for response data. Successful stream locations expire after 30 minutes. The lookup cache retains Texas snapshots for 20 seconds and Budapest snapshots for one minute. A rejected ID, an unavailable response and a busy queue are distinct. Check `/api/cctv/sources` for the latest result by agency. A resolved URL means a link was found. It does not verify subsequent media delivery.

## Still frames for analysis

With `--catalog FILE --pictures`, `/api/cctv/frame?id=...` reads the saved entry and returns JPEG, PNG, WebP or GIF bytes with the original `X-Frame-At` timestamp. Streaming-only entries return 422. Four rotating publishers can resolve current image links. The legacy `/api/cctv/proxy` path accepts only exact image addresses already stored as proxy entries in the selected catalogue. Both paths require [listed HTTPS publishers](../fixtures/frame-hosts.txt), reject redirects and never request user-selected private hosts.

The server admits 90 requests per minute across these two paths, uses one worker and eight queue slots, limits images to 4 MB and caches up to 12 MB for four seconds. A full queue returns 503. A missing ID returns 404. Unsupported providers return an error. The browser still performs inference. A successful frame response alone does not verify the detector.
