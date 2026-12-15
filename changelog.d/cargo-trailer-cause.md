kind: Additive
---
**A failed build's cause is never cargo's "waiting for other jobs" trailer.** When cargo's stderr held no `error:` line before it, the report named `build failed, waiting for other jobs to finish...` (the last line) as the cause, so a rule such as MOD-011, OPS-011 or RDB-014 on a project whose build failed said nothing about why. That line is now skipped: the report carries the last real line cargo wrote (for example a build script's panic), or says cargo wrote nothing to say why.

— lane: coderipper
