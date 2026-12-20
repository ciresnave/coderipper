kind: Change
---
**REL-011 is built, opt-in: breakers and bulkheads where required.** With `[[isolated_dependency]]` entries (`crate`, `through`, optional `exempt`) in `.coderipper.toml`, a first-party Rust file that uses the crate and never names the declared breaker (the last segment of `through`) is a Low finding at its first use of the crate. It reads the file, not the call graph, so it is low confidence, skips vendored code and tests, takes the wrapper itself in `exempt`, and runs only when asked for by id (`check REL-011`).
