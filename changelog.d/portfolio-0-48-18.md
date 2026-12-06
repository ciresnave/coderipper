kind: Fix
---
**Portfolio installs 0.48.18.** `CODERIPPER_VERSION` in `.github/workflows/portfolio.yml` moves from 0.48.16 to 0.48.18, the first release that carries the second auth-framework SEC-002 waiver (commit 4d5a2b61, coderipper#392); the waiver list is compiled into the binary. Unblocks auth-framework#525.
