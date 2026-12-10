kind: Fix
---
**MOD-011 runs on crates with `#[napi]` methods.** The visibility rewrite made them `pub(crate)`, which the macro refuses ("only pub method supported by #[napi]"), so the check ended as could-not-run (exit 3). An item marked `#[napi]` now stays `pub`, as a proc-macro entry point does.
