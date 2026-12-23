# osiris-rs

An independent Rust migration of [Osiris](https://github.com/simplifaisoul/osiris), starting with local resource supervision. The aim is to keep the map useful when video, feeds or model workers have to stop.

**Early development.** This repository does not ship a working dashboard yet. Keep an existing installation separate. No hardware protection is installed by checking out this project.

## Migration order

1. Exercise worker admission, shutdown and recovery with simulated sensor readings.
2. Add read-only device telemetry and a low-load startup path. Verify device identity across suspend and resume.
3. Reproduce feed health and caching behavior using sanitized fixtures.
4. Move map data and video coordination in small steps. Check playback independently of overlay updates.
5. Add typed app commands and optional voice and reasoning workers. Keep the microphone and model loading opt-in.
6. Compare desktop shells and native rendering against the existing application before switching.

See the [migration gates](docs/migration.md) and [contribution guide](CONTRIBUTING.md).

## Origins and license

This independent project follows [simplifaisoul/osiris at 2197d83](https://github.com/simplifaisoul/osiris/commit/2197d83afcc6b02115cd44f2d49ae62066592d68). It is unaffiliated with the original maintainers. New code is offered under the [MIT license](LICENSE). The [original copyright and MIT notice](docs/UPSTREAM-LICENSE) are preserved for upstream material.
