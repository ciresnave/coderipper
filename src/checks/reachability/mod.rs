// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reachability check (project scope): does every function in a Rust crate get called from
//! somewhere, including `pub` items that `rustc`'s own `dead_code` lint deliberately exempts.
//!
//! Rule record: `reachability` in `rules/mod.toml` (the rule catalog). Background in `docs/rules/mod.md`; it overlaps MOD-001 (partly) and RDB-006 (partly) of the owner's knowledge base, which this check covers only in part.
//!
//! **Packages with a library:** only the library is built (the `pub` downgrade would break every
//! other target that imports it by crate name). A lib item that a bin, an integration test, an
//! example or a bench names is therefore NOT reported, and neither is anything such an item reaches:
//! matching is by bare identifier (`rescue`), so it can over-rescue (a dead `new` is hidden when a bin
//! calls some other `new`) rather than reporting a live item as dead. Edges it follows, beyond a name
//! appearing in an item's source: `macro_rules!` bodies, `use a as b` renames, inherent-impl headers,
//! trait impls (live with their type), names inside format strings and path-shaped string literals
//! (`#[serde(default = "f")]`), and every non-lib target the manifest declares, custom paths included.
//! **In a workspace**, the members that depend on this package (directly or through other members, by
//! `path`) count like its own bins and tests: an item one of them names is live, so a library's API used
//! only by its sibling crates is not reported. A member that does not depend on this package rescues
//! nothing. A dependency redirected to a member's directory by the workspace root manifest's `[patch]` or
//! `[replace]` table counts as a `path` dependency; one redirected through a git source, a directory outside
//! the workspace or a `.cargo/config.toml` is not seen. What it cannot see: items used only by proc-macro or derive output that never spells their name.
//!
//! **Known limitations, found and confirmed during implementation and review:**
//! - **A group rustc does not name:** when rustc reports many unused items at once it writes one warning ("multiple methods are never
//!   used", also associated items, functions, constants, variants, fields) that names none of them; each item's name is then read from
//!   the text rustc highlights at its span. Before 0.47.14 the names were read from the message alone, so every item of such a group
//!   was dropped and the check reported nothing for it (a large `impl` looked clean). An item whose span lies in macro-expanded code
//!   and which rustc does not name cannot be read: the run says how many in a note.
//! - **`pub` items inside bin targets are not analyzed** when the package also has a library: rustc
//!   exempts them unless downgraded, and downgrading a bin against an unmodified lib is a separate
//!   pass. A package with no library is analyzed as before (all targets).
//! - **Custom `[lib] path`** is not followed: only `src/lib.rs` counts as the library (custom paths of
//!   bins, tests, examples and benches are).
//! - **A function called only from a `#[test]`** is not rescued from `dead_code` by rustc (confirmed
//!   empirically, many independent fresh builds) -- "a test counts as reachability" (the design
//!   doc's stated intent) is not delivered for this case.
//! - **The `pub` downgrade is line-based**: a `pub` that does not begin its line (after the outer attributes written on it) is
//!   not downgraded, so a second item written after another on one line (`pub fn a() {} pub fn b() {}`), and a `pub` and its
//!   keyword split across two lines, keep rustc's `pub` exemption and are not reported. `rustfmt` writes neither.
//! - **Analysis is HEAD-only**: uncommitted edits in the real working tree aren't seen (a property of
//!   using a git worktree, not a bug).
//! - **A `--project` pointing at a crate nested inside a larger repo** analyzes that crate (cargo's diagnostic paths are
//!   re-based from the workspace root); a directory that is not a package's own is refused with the member names.

mod classify;
mod diagnostics;
mod foreign;
mod rescue;
mod rewriter;
mod rooted;
mod scip;
mod sentinel;

use crate::check::{Check, CheckContext, Network, Scope};
use crate::finding::{Confidence, Finding, Location, Severity};
use crate::worktree::RewrittenWorktree;
use diagnostics::{collect_dead_code_in, DeadCodeHit, Targets};
use foreign::{dependent_member_identifiers, foreign_identifiers, lib_module_files};
use rescue::rescue;
use rewriter::rewrite_pub_to_pub_crate;
use sentinel::{inject_sentinel, SENTINEL_SYMBOL};

/// Reports functions nothing calls, including `pub` ones (see the module docs). Construct it with
/// [`ReachabilityCheck::new`] (or `Default`): the struct is `#[non_exhaustive]`, so a field can be added later.
///
/// ```compile_fail,E0423
/// let _ = coderipper::checks::ReachabilityCheck;
/// ```
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct ReachabilityCheck;

impl ReachabilityCheck {
    /// The check.
    pub fn new() -> Self {
        Self
    }
}

/// Whether the item at `file:line` was written `pub` (the rewritten tree has it as `pub(crate)`): read from the
/// real project root, and false when either line cannot be read or the two disagree (an edited working tree).
fn was_written_pub(
    project_root: &std::path::Path,
    rewritten_root: &std::path::Path,
    file: &str,
    line: u32,
) -> bool {
    let nth = |root: &std::path::Path| {
        std::fs::read_to_string(root.join(file))
            .ok()
            .and_then(|text| {
                text.lines()
                    .nth((line as usize).saturating_sub(1))
                    .map(|l| l.trim_start().to_string())
            })
    };
    match (nth(project_root), nth(rewritten_root)) {
        (Some(original), Some(rewritten)) => match original.strip_prefix("pub ") {
            Some(rest) => rewritten.strip_prefix("pub(crate) ") == Some(rest),
            None => false,
        },
        _ => false,
    }
}

/// "`x` is reachable only from `a`, which has no callers found within this crate" (at most three
/// names, then a count).
fn reachable_only_from(symbol: &str, from: &[String], cyclic: bool) -> String {
    const SHOWN: usize = 3;
    let shown: Vec<String> = from.iter().take(SHOWN).map(|n| format!("`{n}`")).collect();
    let mut names = shown.join(", ");
    if from.len() > SHOWN {
        names.push_str(&format!(" and {} more", from.len() - SHOWN));
    }
    if cyclic {
        // The items that call it are themselves reached only through it: "which has no callers" would be
        // false of each, so say what is true of the group.
        format!(
            "`{symbol}` is reachable only from {names}, and those are reachable only through it or each other: \
             nothing outside that group has callers found within this crate"
        )
    } else if from.len() == 1 {
        format!("`{symbol}` is reachable only from {names}, which has no callers found within this crate")
    } else {
        format!("`{symbol}` is reachable only from {names}, none of which has callers found within this crate")
    }
}

/// The `src` files of every member of the workspace holding `dir`, relative to the workspace root.
fn workspace_sources(dir: &std::path::Path) -> anyhow::Result<Vec<String>> {
    let (root, members) = crate::package::workspace_members(dir)?;
    let mut out = Vec::new();
    for member in members {
        let prefix = member
            .dir
            .strip_prefix(&root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        for file in crate::checks::rust_sources::read_sources(&member.dir)? {
            out.push(match prefix.as_str() {
                "" => file.path,
                p => format!("{p}/{}", file.path),
            });
        }
    }
    Ok(out)
}

impl Check for ReachabilityCheck {
    fn id(&self) -> &'static str {
        crate::rule_id::REACHABILITY
    }

    fn scope(&self) -> Scope {
        Scope::Project
    }

    fn requires_rust_crate(&self) -> bool {
        true
    }

    fn network(&self) -> Network {
        Network::LocalOnly
    }

    fn run(&self, ctx: &CheckContext) -> anyhow::Result<Vec<Finding>> {
        self.run_noted(ctx).map(|(findings, _)| findings)
    }

    fn run_noted(&self, ctx: &CheckContext) -> anyhow::Result<(Vec<Finding>, Vec<String>)> {
        // The rooted mode first: it builds nothing, so a mistyped root fails the run before the long build starts.
        let (rooted, rooted_notes) = match crate::config::read_file(
            &ctx.project_root.join(crate::config::FILE_NAME),
            false,
        )?
        .and_then(|file| file.reachability)
        .filter(|r| !r.roots.is_empty() || r.scip_index.is_some())
        {
            Some(settings) => {
                let project = ctx
                    .project_root
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let sources = workspace_sources(&ctx.project_root)?;
                rooted::findings(&ctx.project_root, &settings, &project, &sources)?
            }
            None => Default::default(),
        };

        let wt = RewrittenWorktree::create_with(&ctx.project_root, |_, source| {
            Ok(rewrite_pub_to_pub_crate(source))
        })?;
        let sentinel_file = inject_sentinel(&wt.root)?;
        // With a library, build ONLY the library: downgrading its `pub` items breaks every other target
        // that imports it by crate name (E0603), so bins, tests, examples and benches are not compiled.
        // What they use is accounted for by `rescue` below instead.
        let has_lib = wt.root.join("src/lib.rs").is_file();
        let targets = if has_lib {
            Targets::LibOnly
        } else {
            Targets::All
        };
        let result = collect_dead_code_in(
            &wt.root,
            Some(wt.source_repo()),
            targets,
            &ctx.cargo_features,
        )?;

        // A real compile error anywhere in the build must never look like a clean result, whatever
        // the sentinel found.
        anyhow::ensure!(
            !result.build_failed_for_other_reasons,
            "this crate's build reported real compiler error(s) unrelated to dead_code after the \
             rewrite, so no result can be trusted. Cause: {}",
            result.failure_cause
        );

        // The sentinel is a REAL per-run positive control, not a fixed narrative string: it's a
        // guaranteed-dead function injected into THIS run's own rewritten tree. If it doesn't come
        // back as a hit even though the build otherwise reported no errors, dead_code detection
        // itself didn't fire for some other reason (e.g. a crate-wide #[allow(dead_code)]) --
        // reporting empty findings here would be indistinguishable from "genuinely clean", which is
        // exactly the silent-false-negative this check exists to prevent elsewhere.
        let sentinel_confirmed = result
            .hits
            .iter()
            .any(|h| h.file == sentinel_file && h.symbol == SENTINEL_SYMBOL);
        anyhow::ensure!(
            sentinel_confirmed,
            "reachability check's own per-run positive control (a known-dead sentinel function) \
             was not detected as dead code even though the build reported no errors -- dead_code \
             detection itself is suppressed in this crate (e.g. a crate-wide #[allow(dead_code)]), \
             so this run's result can't be trusted."
        );

        let project_name = ctx
            .project_root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let unnamed = result.unnamed;
        let candidates: Vec<_> = result
            .hits
            .into_iter()
            .filter(|hit| hit.symbol != SENTINEL_SYMBOL) // the sentinel itself is not a real finding
            .collect();
        // Items a target the lib build never compiled (bin, test, example, bench) names are live as
        // far as this check can tell; set them aside, and everything they reach.
        // Items another workspace member that depends on this package names are live too (a member is
        // judged alone, so without this a library's API used by its sibling crates looks dead).
        // E8 facts: what the source says about each finding (public, documented library API; named only in the crate's tests).
        let facts = classify::read_facts(&ctx.project_root, has_lib)?;
        let (candidates, set_aside, by_members, dependents, only_from, by_api) = if has_lib {
            let lib_files = lib_module_files(&wt.root)?;
            let foreign = foreign_identifiers(&wt.root, &lib_files)?;
            let members = dependent_member_identifiers(&wt.root)?;
            let first = rescue(
                candidates.clone(),
                &foreign,
                &members.identifiers,
                &wt.root,
                &lib_files,
            )?;
            // A documented `pub` item of the library is its interface: callers outside this repository reach whatever it reaches, so
            // those items are live. Without this one public entry point (a `Plugin::build`, a constructor) with nothing calling it
            // in the crate is reported together with everything only it reaches, and the advice to "remove those first" would be
            // advice to delete the interface. The entry points themselves stay reported (Info).
            let roots: Vec<DeadCodeHit> = first
                .kept
                .iter()
                .filter(|h| {
                    let written_pub = was_written_pub(&ctx.project_root, &wt.root, &h.file, h.line);
                    classify::classify(&facts, &h.file, h.line, &h.symbol, written_pub)
                        == classify::Class::LibraryApi
                })
                .cloned()
                .collect();
            if roots.is_empty() && facts.api_idents.is_empty() {
                (
                    first.kept,
                    first.rescued.len(),
                    first.rescued_by_members,
                    members.names,
                    first.only_from,
                    0,
                )
            } else {
                let mut foreign_and_api = foreign.clone();
                foreign_and_api.extend(roots.iter().map(|h| h.symbol.clone()));
                // What a documented method of the interface calls is live too, though `rustc` never reported the method (it does not
                // report the methods of a type nothing constructs) and so it is no root above.
                foreign_and_api.extend(facts.api_idents.iter().cloned());
                let second = rescue(
                    candidates,
                    &foreign_and_api,
                    &members.identifiers,
                    &wt.root,
                    &lib_files,
                )?;
                let all_roots = roots.clone();
                let is_root = |h: &DeadCodeHit| {
                    all_roots
                        .iter()
                        .any(|r| r.file == h.file && r.line == h.line && r.symbol == h.symbol)
                };
                let by_api = second
                    .rescued
                    .len()
                    .saturating_sub(first.rescued.len() + roots.len());
                // A documented item that another documented entry point reaches is not "an item nothing calls" either: it is dropped.
                let names: std::collections::BTreeSet<String> =
                    roots.iter().map(|h| h.symbol.clone()).collect();
                let reached = rescue::api_roots_reached(
                    &names,
                    &foreign,
                    &members.identifiers,
                    &wt.root,
                    &lib_files,
                )?;
                let (dropped, roots): (Vec<DeadCodeHit>, Vec<DeadCodeHit>) =
                    roots.into_iter().partition(|h| reached.contains(&h.symbol));
                let by_api = by_api + dropped.len();
                let mut kept = roots.clone();
                kept.extend(second.kept.into_iter().filter(|h| !is_root(h)));
                // the roots keep what they had; the others' origins come from the second pass
                let mut only_from = second.only_from;
                for r in &roots {
                    let key = (r.file.clone(), r.line, r.symbol.clone());
                    match first.only_from.get(&key) {
                        Some(origin) => {
                            only_from.insert(
                                key,
                                rescue::Origin {
                                    from: origin.from.clone(),
                                    cyclic: origin.cyclic,
                                },
                            );
                        }
                        None => {
                            only_from.remove(&key);
                        }
                    }
                }
                kept.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
                (
                    kept,
                    first.rescued.len(),
                    first.rescued_by_members,
                    members.names,
                    only_from,
                    by_api,
                )
            }
        } else {
            (candidates, 0, 0, Vec::new(), Default::default(), 0)
        };
        let by_members_note = if by_members == 0 {
            String::new()
        } else {
            format!(
                " {by_members} of them because a workspace member that depends on this crate mentions their name \
                 (the members that do: {}).",
                dependents.join(", ")
            )
        };
        let from_members = if dependents.is_empty() {
            ""
        } else {
            ", or a workspace member that depends on it,"
        };
        let set_aside_note = if set_aside == 0 {
            String::new()
        } else {
            format!(
                " {set_aside} other candidate(s) in this crate were not reported because a file the \
                 library does not compile (a bin, test, example or bench){from_members} mentions their name.{by_members_note}"
            )
        };

        let set_aside_note = if by_api == 0 {
            set_aside_note
        } else {
            format!(
                "{set_aside_note} {by_api} more were not reported because a documented `pub` item of the library that is reported \
                 here reaches them: they are live for whoever calls that interface."
            )
        };

        let positive_control = format!(
            "this run's own per-run sentinel (a guaranteed-dead function, `{SENTINEL_SYMBOL}`, \
             injected into `{sentinel_file}` before this build) WAS detected as dead_code -- \
             confirming the pipeline could actually see dead code in THIS run, not just a fixed \
             claim from a different one"
        );

        // the subject is qualified (`S::new`), so same-named items in one file do not share an allowlist entry; the
        // rewrite keeps every line number, so the original file is indexed
        let mut qualifiers: std::collections::HashMap<String, crate::qualify::Qualifier> =
            std::collections::HashMap::new();
        let findings: Vec<Finding> = candidates
            .into_iter()
            .map(|hit| {
                let subject = qualifiers
                    .entry(hit.file.clone())
                    .or_insert_with(|| {
                        crate::qualify::Qualifier::new(
                            &std::fs::read_to_string(ctx.project_root.join(&hit.file))
                                .unwrap_or_default(),
                        )
                    })
                    .name(hit.line, &hit.symbol);
                // An item only other reported items mention is dead BECAUSE they are: say so, instead of
                // claiming it has no callers (it has, and they are dead too).
                let origin = only_from.get(&(hit.file.clone(), hit.line, hit.symbol.clone()));
                let (summary, origin_note) = match origin {
                    Some(origin) => (
                        reachable_only_from(&hit.symbol, &origin.from, origin.cyclic),
                        " Every item that mentions it is itself reported (matching is by identifier): \
                         remove or revive those first and this one follows."
                            .to_string(),
                    ),
                    None => (
                        format!("`{}` has zero callers found within this crate", hit.symbol),
                        String::new(),
                    ),
                };
                // A `pub` item of a published library has no consumer inside its own repository: say that this one
                // was written `pub`, so a reader can tell API from private code and knows both cures.
                let written_pub = has_lib && was_written_pub(&ctx.project_root, &wt.root, &hit.file, hit.line);
                let class = classify::classify(&facts, &hit.file, hit.line, &hit.symbol, written_pub);
                let summary = match (class, origin) {
                    (classify::Class::LibraryApi, None) => format!(
                        "`{}` is documented library API with zero callers found within this crate",
                        hit.symbol
                    ),
                    (classify::Class::Exported, None) => format!(
                        "`{}` is an exported item of the library with zero callers found within this crate",
                        hit.symbol
                    ),
                    (classify::Class::TestOnly, None) => format!(
                        "`{}` has no live caller in the library and is only used in this crate's tests or documentation examples",
                        hit.symbol
                    ),
                    _ => summary,
                };
                let class_note = match class {
                    classify::Class::LibraryApi => " It is public through `pub` modules and documented, so it is part of this library's interface: its callers are outside this repository and removing it is a breaking change. Info, not Medium; declare it under `[reachability] public_api` with a reason to have it listed as declared, or remove it with a major version.",
                    classify::Class::Exported => " It is public through `pub` modules, so it is exported: callers outside this repository can import it, and removing it is a breaking change (it is undocumented, which is why it is not listed as documented API). Info, not Medium; document it or declare it under `[reachability] public_api` with a reason, or remove it with a major version.",
                    classify::Class::TestOnly => " Its name appears in the crate's own test code (a `#[cfg(test)]` item or a test file) or in a documentation example, which the library build does not compile, and the library build finds no live caller for it (a caller that is itself dead does not count). Matching is by name, so a dead item that shares its name with something a test calls is graded Info too. Info, not Medium: remove it together with its tests, or use it.",
                    classify::Class::Plain => "",
                };
                let pub_note = if written_pub {
                    " It is written `pub`: if it is this library's API, declare it under `[reachability] public_api`                      with a reason; if not, remove it or narrow it to `pub(crate)`."
                } else {
                    ""
                };
                Finding {
                    check_id: "MOD-011".into(),
                    claim: crate::finding::Claim::Absence,
                    severity: match class {
                        classify::Class::Plain => Severity::Medium,
                        classify::Class::LibraryApi
                        | classify::Class::Exported
                        | classify::Class::TestOnly => Severity::Info,
                    },
                    confidence: Confidence::Medium,
                    project: project_name.clone(),
                    location: Some(Location {
                        file: hit.file.clone(),
                        line: Some(hit.line),
                    }),
                    subject: Some(subject),
                    summary,
                    detail: format!(
                        "Found via rustc's dead_code lint, with every top-level `pub` item downgraded to \
                         `pub(crate)` in a throwaway worktree, so the lint's normal `pub`-exemption doesn't \
                         hide it. File: {}, line {}.{pub_note}{class_note}{origin_note}{set_aside_note}",
                        hit.file, hit.line
                    ),
                    positive_control: Some(positive_control.clone()),
                    member: None,
                }
            })
            .collect();

        // A run that sets candidates aside and reports nothing would otherwise print the same "no issues found" as a
        // crate with nothing dead. Say what happened, as a NOTE: it is bookkeeping about what was not reported, not a
        // defect, so it must not fail a run (it was an Info finding before 0.6.3, and Info fails a run by default).
        let mut notes = rooted_notes;
        if unnamed > 0 {
            notes.push(format!(
                "reachability: {unnamed} dead-code item(s) that rustc reported could not be named (their spans lie in macro-expanded \n                 code and rustc named none) and are not reported"
            ));
        }
        if findings.is_empty() && set_aside > 0 {
            notes.push(format!(
                "reachability: {set_aside} dead-code candidate(s) were set aside because a bin, test, example or bench of this \
                 package{from_members} reaches them by name; nothing else was found. With a \
                 library only the library is built, so an item another target uses looks dead to rustc; matching is by \
                 identifier, so a dead item that shares a name with something live is hidden too"
            ));
        }

        // an item the default mode already reports is not reported twice
        let mut findings = findings;
        let at = |f: &Finding| f.location.as_ref().map(|l| (l.file.clone(), l.line));
        let reported: std::collections::HashSet<_> = findings.iter().filter_map(at).collect();
        findings.extend(
            rooted
                .into_iter()
                .filter(|f| at(f).is_none_or(|k| !reported.contains(&k))),
        );

        Ok((findings, notes))
    }
}

#[cfg(test)]
mod tests {
    use super::reachable_only_from;

    fn names(n: usize) -> Vec<String> {
        (1..=n).map(|i| format!("f{i}")).collect()
    }

    #[test]
    fn one_origin_reads_as_a_single_item_without_callers() {
        assert_eq!(
            reachable_only_from("x", &names(1), false),
            "`x` is reachable only from `f1`, which has no callers found within this crate"
        );
    }

    #[test]
    fn several_origins_are_listed_up_to_three_then_counted() {
        assert_eq!(
            reachable_only_from("x", &names(3), false),
            "`x` is reachable only from `f1`, `f2`, `f3`, none of which has callers found within this crate"
        );
        assert_eq!(
            reachable_only_from("x", &names(5), false),
            "`x` is reachable only from `f1`, `f2`, `f3` and 2 more, none of which has callers found within this crate"
        );
    }

    #[test]
    fn a_cycle_is_not_called_callerless() {
        let text = reachable_only_from("a", &names(1), true);
        assert!(text.contains("through it or each other"), "{text}");
        assert!(!text.contains("which has no callers"), "{text}");
    }
}
