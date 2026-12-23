# Camera analysis modes

The installed viewer draws the captured image over the player during **AI Analyze**. The video beneath it can still be advancing. **Watch** analyzes successive samples and holds the last one for inspection. Keep both behaviors available. The additional continuous mode has a different display contract.

| Mode | Source | Display |
| --- | --- | --- |
| Frame analysis | HLS video or an available still | Hold one captured frame for its exact annotations |
| Timed watch | HLS video | Sample up to four times per second, skip duplicate media timestamps and hold the result |
| Timed watch | JPEG or MP4 with a still | Sample the image every five seconds |
| Continuous overlay prototype | Eligible catalogue HLS video only | Keep the player visible and draw the latest accepted boxes over it |

## Integrating the Rust controller

Use one [Live](../src/live.rs) instance per analysis session. Supply a monotonic elapsed time, player media time, visibility, playback state and stream generation every display tick. Call `tick` while buffering as well. A returned ticket admits one asynchronous detector job. Continue drawing the ordinary player regardless of job state. Supply that ticket to `complete` with the current clocks and detections, or supply an absent result on failure. Read the optional overlay independently. Scaling and letterboxing remain the renderer's responsibility.

The controller allows 1, 2, 4 or 6 samples per second and one pending result per session. It rejects old sessions, seeks, paused or replaced streams, frames over 900 ms behind the player and jobs over 1,200 ms old. Hidden views suppress new work. A visible stall or an unresponsive detector beyond 18 seconds needs explicit restart. Call `stop` and cancel the underlying worker before releasing a session. Stopping the controller invalidates tickets but cannot terminate a caller-owned job.

A new seek starts fresh tracks while preserving the total. During continuous analysis, tracks unseen for two minutes expire and the recent vehicle count uses at most 301 cumulative samples. No images are stored by the controller. The caller owns resource admission, cancellation, the model and GPU safety. These checks alone do not bound model memory.

[Record 007](../bench/results/007/README.md) covers software tests. Desktop integration, real stream playback, detection accuracy and thermal qualification remain open. Keep the installed application unchanged until those gates pass.
