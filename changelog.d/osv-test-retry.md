kind: Fix
---
**The real-osv-scanner tests retry when osv.dev is unreachable.** `tests/delegated_osv.rs` runs each scan up to three times, with a pause, but only while the tool's output says osv.dev or the network could not be reached; a wrong answer from a reachable osv.dev fails at once, and after the third try the failure stands (no skip, no `#[ignore]`). Test-only; no change to the shipped crate.
