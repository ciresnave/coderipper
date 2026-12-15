kind: Additive
---
**A failed build's cause says why, not what cargo ran.** Two lines of cargo's stderr stood in for the cause when they said nothing: the trailer `build failed, waiting for other jobs to finish...` (now skipped), and a failed `rustc`'s whole command line (hundreds of `-L` flags on a big dependency tree), whose first 400 characters were all flags while the reason, `(exit code: ...)`, sits at its end. A line over 300 characters is now kept as its first 100 and last 150 characters, so the exit status survives. A wrapper that cannot start `rustc` (sccache: `The filename or extension is too long. (os error 206)`, Windows' command-line limit, hit when the build cache path is long and the crate has many dependencies) is now named as the cause, with the remedy: set `CODERIPPER_CACHE_DIR` to a short path such as `C:\cb`. Cargo's stderr is also cut after its huge lines are shortened, so the reason is no longer pushed out by one command line. This is why MOD-011, RDB-014 and OPS-011 on `configurant-gui` with a non-default feature reported no usable cause.

— lane: coderipper

**On Windows the build cache now defaults to `%SystemDrive%\crc`** (was `%LOCALAPPDATA%\coderipper\build`), a short path, so a crate with many dependencies no longer exceeds Windows' command-line limit under a wrapper such as sccache (`os error 206`). `CODERIPPER_CACHE_DIR` still wins; the old directory is no longer used and can be deleted.

— lane: coderipper
