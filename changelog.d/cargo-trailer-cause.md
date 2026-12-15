kind: Additive
---
**A failed build's cause says why, not what cargo ran.** Two lines of cargo's stderr stood in for the cause when they said nothing: the trailer `build failed, waiting for other jobs to finish...` (now skipped), and a failed `rustc`'s whole command line (hundreds of `-L` flags on a big dependency tree), whose first 400 characters were all flags while the reason, `(exit code: ...)`, sits at its end. A line over 300 characters is now kept as its first 100 and last 150 characters, so the exit status survives. This is why MOD-011, RDB-014 and OPS-011 on `configurant-gui` with a non-default feature reported no usable cause.

— lane: coderipper
