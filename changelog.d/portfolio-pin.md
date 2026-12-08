kind: Fix
---
**Portfolio installs 0.48.21.** `CODERIPPER_VERSION` in `.github/workflows/portfolio.yml` moves from 0.48.18 to 0.48.21, which carries the serde_json 1.0.157 update (RUSTSEC-2026-0649/0650).
