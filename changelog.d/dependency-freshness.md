kind: Change
---
**Dependencies at their latest compatible versions** (the lockfile only; no requirement changed): anyhow 1.0.105, clap 4.6.10, sha2 0.11.3, tar 0.4.47, thiserror 2.0.24, toml 1.2.3, tree-sitter 0.27.3 and zip 9.10.1. `ureq` stays at 3.5.2: 3.6.0 makes its `rustls` feature pull `aws-lc-rs`, which builds a C library with cmake, so taking it is a build-policy decision, not a version bump. The older pins in the `conformance/` fixtures are seeded on purpose and stay.
