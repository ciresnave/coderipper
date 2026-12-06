kind: Fix
---
**Portfolio installs 0.48.16.** `CODERIPPER_VERSION` in `.github/workflows/portfolio.yml` moves from 0.48.12 to 0.48.16, so callers pinned to a current commit install the current CodeRipper; unblocks auth-framework#524.
