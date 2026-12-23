# Contributing

Start with a reproducible failure or a scoped feature request. Use a short-lived branch, add a test and submit a pull request against `main`. Explain the behavior change and how to roll it back. Link the relevant issue and review the complete diff before merging.

Use stable Rust, rustfmt and Clippy. Keep CI deterministic and hardware independent. Use synthetic data only. Never submit credentials, local paths, private stream URLs, captured camera frames, microphone recordings, device dumps or private configuration. Strip identifiers from logs before sharing them.

Changes to model loading, network access or process management should describe the default behavior, user consent, cancellation and failure handling. Never use a real thermal shutdown as a test.

## Merging changes

Only the repository owner can merge into `main`. Every change goes through a pull request. Update the branch against the current base, resolve all review conversations and wait for the GitHub Actions `offline` job. The owner is subject to these checks too. Outside contributors need approval to run workflows from forks. That approval only permits testing.
