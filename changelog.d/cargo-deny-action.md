kind: Additive
---
**A composite action runs cargo-deny from its release binary, checked against a pinned SHA-256** (`.github/actions/cargo-deny`), so a repository need not pull the EmbarkStudios Docker image from Docker Hub, which throttles. Same inputs as the Docker action (`command`, `arguments`, `manifest-path`, `log-level`); Linux x64 and arm64 are pinned, any other runner fails loudly. The hashes are the ones in `src/tools/tools.lock`, from the publisher's own `.sha256` files. This repository's `deny` job uses it with its name and `deny.toml` unchanged.

— lane: coderipper
