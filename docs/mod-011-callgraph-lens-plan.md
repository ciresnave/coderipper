# MOD-011 call-graph lens: scope and slice plan

**Status:** plan (no code). **Ask:** CireSnave 2026-11-17, via the PM: *"Option 2 — call-graph lens, coderipper lane, as a MOD-011 extension."*
**Oracle:** Pip's spike report, section "Validation vs the audit" (`analysant/reference/pip-spike-2026-11-16/`), the three rows where the spike's lens
disagreed with the audit: `pick_route`, `capability_gated_rules`, `optimize_to_fixpoint`. The other four rows are doc-vs-code, not MOD-011.

## MOD-011 today (0.47.12, main 2c7a08d)

Ships, lifecycle advisory, alias `reachability`, numbered 2026-11-15 (0.46.0). The dead verdict is rustc's `dead_code` lint in a throwaway worktree of
HEAD with every top-level `pub` item narrowed to `pub(crate)`; callers outside the library (bins, tests, examples, benches, path-dependent members) and the
Info/Medium grading are **bare-identifier** matches; a documented `pub` item counts as live when working out what else is dead.

## Real-Fuel measurement (Fuel origin/main 6b66664d3258d5c1349f5878796e2659339bcf92, read-only scratch worktree; the 0.47.12 binary, `--no-config`)

| case | audit (b0d74ef) | call sites at 6b66664 (grep plus `#[cfg(test)]` line markers, so a reading, not a proof) | MOD-011 today | agree? |
| --- | --- | --- | --- | --- |
| `pick_route`, `RouteCache` | STUB: not called on the realize path | `pick_route` is called in production only from `RouteCache::resolve` (route_picker.rs:182); `RouteCache` appears only in a `pub use` and in tests | no finding for either | **no** (silent) |
| `LOOKAHEAD_K` (same row) | STUB: defined and re-exported, unused | defined route_picker.rs:81, re-exported, no use | Info "documented library API, zero callers" | yes |
| `default_rules`, `capability_gated_rules` | ABSENT on realize | `default_rules` has test callers only; `capability_gated_rules` has one production caller, `default_rules` | no finding for either | **no** (silent) |
| `optimize_to_fixpoint` | ABSENT on realize | production callers only through `lower_to_base_map` (opt.rs:377), itself called from `runtime_fused.rs`, `jit_ingest*.rs` | no finding | **no**, and not expressible: nothing names a *realize* entry point |

On a seeded free-function crate of the same shape the shipped check reports the dead chain (Medium) but not `pick_route`, because the only caller is a
documented `pub` method, which counts as live. Why the real crate is silent on the chain too (the same shape, as methods of a `pub` type) is not explained yet: slice 0.

## Slice 0 result: (B) measured through a SCIP index (2026-12-08)

`rust-analyzer 1.100.1 scip .` on Fuel `6b66664`, default features, toolchain override (Fuel pins 1.98.0, which has no rust-analyzer component).
One run on a shared laptop: **7655 s**, a **104 MB** index, 873 documents. Test/production is a reading (path, or at/after the file's first
unindented `#[cfg(test)]`), not something the index says.

| item | production references in the index | (B) rooted verdict | (A) shipped MOD-011 |
| --- | --- | --- | --- |
| `pick_route` | one, in `RouteCache::resolve` | dead unless a root reaches `resolve` | silent |
| `RouteCache::resolve` | none (three test references) | dead | silent |
| `default_rules` | none (two test references) | dead | silent |
| `capability_gated_rules` | one, in `default_rules` | dead with it | silent |
| `optimize_to_fixpoint` | one, in `lower_to_base_map` | needs roots | silent |
| `lower_to_base_map` | one, `runtime_fused.rs:138` | needs roots | silent |

**Gap:** the index holds only what the enabled features compile. `jit_ingest.rs` (feature `jit`) and `jit_ingest_probe.rs` are absent, so their three
calls to `lower_to_base_map` are not edges. A `jit` root set needs the index built with that feature, and an unresolvable root must stay an error.
(A) was not re-run chained across crates; its column is the 0.47.12 measurement above.

**Recommendation:** rooted mode reads a SCIP index (path-resolved edges, 525952 occurrences carry an enclosing range), supplied as a file or produced by
the user's own `rust-analyzer`. No `ra_ap_*` dependency. It stays opt-in because of the run time; the index records no features, so the run must state them.

## Slice 3 result: workspace-wide graph (2026-12-08)

Same index, Fuel `6b66664`. Two roots chosen for the measurement, not Fuel's real entry points:
`fuel_dispatch::ranker::route_picker::RouteCache::resolve` and `fuel_graph::runtime_fused::region_base_map_hash`. They reach 6953 of 33068
indexed definitions. `default_rules` and `capability_gated_rules` are reported; `pick_route` and `optimize_to_fixpoint` are not.
One release run: `fuel-graph` 30 s (467 findings), `fuel-dispatch` 10 s (482 findings). Every package parses the index again.

## Slice 6 result: the Fuel table from a real run (2026-12-08)

Same index, Fuel `6b66664`, `--project fuel-graph` and `--project fuel-dispatch`, `--message-format json`. Root sets chosen for the
measurement, **not Fuel's real entry points**: `resolve` = `RouteCache::resolve`, expecting nothing; `region` =
`runtime_fused::region_base_map_hash`, expecting `pick_route` (in `fuel-dispatch`) and `optimize_to_fixpoint` (in `fuel-graph`).

| function | reached from | reported by |
| --- | --- | --- |
| `fuel_graph::opt::RuleRegistry::default_rules` | no set | default mode |
| `fuel_graph::opt::RuleRegistry::capability_gated_rules` | no set | rooted |
| `fuel_graph::opt::RuleRegistry::optimize_to_fixpoint` | `region` | nothing |
| `fuel_graph::opt::lower_to_base_map` | `region` | nothing |
| `fuel_dispatch::ranker::route_picker::RouteCache::resolve` | `resolve` | nothing |
| `fuel_dispatch::ranker::route_picker::pick_route` | `resolve` | rooted |

"Reported by" is the finding at the function's own line; where the default mode already reports a line, the rooted finding is not repeated.
Those roots were chosen for the measurement; the acceptance run below replaces them.

## Acceptance run: Fuel's entry points, `jit` index (2026-12-10)

Fuel `cadba584a`, `rust-analyzer 1.100.1 scip .` with `cargo.features = ["fuel-dispatch/jit"]` (827 s). Root sets from the Fuel lane's list:
`realize` (51 functions: `PipelinedExecutor::realize*`, the `pipelined_bridge`, `lazy` and `inference_context` realize functions) and `jit`
(`jit_request_for_unplaceable_fused`, `adopt_from_response`, `fuel_graph::jit::match_region`). All 54 resolved.

| function | reached from | audit | agree? |
| --- | --- | --- | --- |
| `fuel_dispatch::ranker::route_picker::pick_route` | no set | not called on the realize path | yes |
| `fuel_graph::opt::RuleRegistry::default_rules` | no set | absent on realize | yes |
| `fuel_graph::opt::RuleRegistry::capability_gated_rules` | no set | absent on realize | yes |
| `fuel_graph::opt::RuleRegistry::optimize_to_fixpoint` | `jit` only | absent on realize | yes |

**Accepted on all three rows, for the non-CUDA build.** CUDA was not enabled, so the `*_cuda` realize functions and the `jit` roots
`ingest_one`, `verify_candidate` and `load_synth_kernel` are not in the index and were left out; the run names 67 source files as not analysed.

## Design

- The audit's question is not "is there a production caller" but "is it reachable from the **realize** path". That is reachability from a **declared root set**,
  so roots cannot be inferred: `pick_route` is live from `RouteCache::resolve` and `resolve` is documented API.
- **Default mode is unchanged** (documented `pub` counts as live; library API stays library API; no new findings without configuration).
- **Rooted mode** is opt-in. Roots come from the repository's own `.coderipper.toml`, visible like `[reachability] public_api` is:
  `[reachability.roots.<name>] items = ["crate::path::Item", ...]` (crate-qualified paths; an unresolvable path is an **error**, never an empty root set).
  In rooted mode `pub` is not a root unless declared, and calls from `#[cfg(test)]`, `#[test]`, `tests/` and `benches/` are never edges.
  Whoever knows the entry points writes them (for Fuel, the Fuel lane: realize, jit); CodeRipper does not guess.
- Output: for an item, the root sets it is reachable from, and a finding (Info, advisory) when a repository's own expectation says it should be reachable
  from a set and is not, or is reachable only from another. Identity is path-qualified, so `Rule::matches` and an unrelated `matches` are two items.

## Slices (one lane branch; one PR per day, not before the waiver PR #364 lands, and not on 11-19 or 11-20)

| slice | closes | sabotage test (must fail without the change) |
| --- | --- | --- |
| 0. Tooling spike, no PR (found: shipped MOD-011 drops grouped dead-code diagnostics with no names, a published false negative fixed separately as a patch PR on 2026-11-20; case 1 is name-rescue, not the documented-pub rule): run the three cases at Fuel with (A) rustc narrowing per crate, chained across crates, and (B) rust-analyzer call hierarchy; and find why the shipped check is silent on the chain | the "how" decision, with a measured table | n/a: a measurement; the deliverable is the table and a recommendation |
| 1. Root-set config: schema, parser, path resolution, errors | nothing alone (plumbing) | a typo'd path in a root set must fail the run by name; if it reads as an empty set the sabotage is "nothing reported" and the test fails |
| 2. Single-crate rooted analysis (test edges cut, pub not a root) | cases 1 and 2 when the roots are in the same crate | a seeded `resolve` with a production call from the root keeps `pick_route` live (finding disappears); the same call written in a `#[test]` does not rescue it (finding stays) |
| 2b. Path-resolved edges replace the bare-name `rescue` for the rooted analysis (real Fuel: `resolve` is in ~22k dependent-member identifiers, so a live-by-name `resolve` rescues `pick_route`) | case 1 on real Fuel | a fixture with two unrelated `resolve` methods and one production caller of the other: the dead one's callee is reported |
| 3. Cross-crate edges (per slice 0) | the real Fuel cases, whose roots are in other crates | delete one cross-crate edge in a fixture workspace: the dependent item flips to dead |
| 4. Two root sets compared | case 3: reachable from `jit`, not from `realize` | add one `realize` to `optimize_to_fixpoint` edge: the finding disappears |
| 5. Path-qualified item facts in `--message-format json` for analysant | the "236 BUILT is an upper bound inflated by generic-word matches" half: analysant joins on paths instead of bare words | a fixture with two unrelated `matches` and one live caller: exactly one is live |
| 6. Acceptance: the Fuel table against the oracle rows, README and CHANGELOG | "agrees with the audit on all three" | the table is produced by the run, not typed |

Order 0, 1+2, 3, 4+5, 6. Earliest PR day for the first lens PR is 2026-11-21 (11-19 is coderipper-c's, 11-20 the gitleaks tuning PR) unless the PM moves a day.

## Open decisions (the PM, or CireSnave)

1. Roots live in the repository's `.coderipper.toml` (recommended), not a file per crate: one declaration per workspace, reviewed with the code.
2. Rooted mode keeps the documented-`pub` rule only as the default mode's; in rooted mode a declared root is the only thing that makes `pub` live.
3. Slice 0 may recommend a dependency (rust-analyzer's `ra_ap_*`): heavy, but exact on method calls. If so that is an [ASK] before slice 3.
4. The 236 recount itself is analysant's: this plan gives it path-qualified facts (slice 5), not the recount.
