kind: Additive: MOD-011 rooted mode (opt-in)
---
**`MOD-011` can judge reachability from declared entry points.** With `[reachability] scip_index` (a `rust-analyzer scip` index of the
workspace) and `[reachability.roots.<name>] items = ["crate_name::path::item"]` in the repository's `.coderipper.toml`, a function of the
package that no root reaches is reported at Info: `pub` is not a root, calls from test code are not edges, and edges are path-resolved, so
two unrelated `resolve` methods are two items. A root that names nothing, an empty root set, a missing index or a stale one is an error.
Source files the index does not hold are named in a note as not analysed.
The graph is the whole workspace: a root or a caller may be in any member, and each package reports its own items. Without these keys
nothing changes.
