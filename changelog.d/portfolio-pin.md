kind: Fix
---
**The reusable portfolio workflow installs CodeRipper 0.54.1 (was 0.52.3).** 0.54.1 is on crates.io (tag `v0.54.1`); its embedded secrets waivers and the rules added since 0.52.3 reach callers only through this pin.
