kind: Additive: MOD-011 root-set expectations and item facts
---
**`MOD-011` rooted mode compares root sets.** `[reachability.roots.<name>] expects = ["crate_name::path::function"]` names what that
set should reach; a function it does not reach is reported with the sets that do. `--message-format json` also prints one
`coderipper-item` line per function of the package (`path`, `file`, `line`, `reached_from`).
