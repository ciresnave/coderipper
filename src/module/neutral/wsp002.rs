// SPDX-License-Identifier: MIT OR Apache-2.0
//! WSP-002: repository dependencies point the right way and do not loop.
//!
//! **What this judges:** this repository against each `[[sibling_repository]]` of its `.coderipper.toml`, both as committed at
//! `HEAD`, using the layering the repository declares in `[tiers]` (`order`, lowest first, and `own`) and a `tier` on each sibling.
//! A repository depends on another when a tracked `Cargo.toml` of the one declares a dependency (in `[dependencies]`,
//! `[dev-dependencies]`, `[build-dependencies]`, `[workspace.dependencies]` or a `target` table; a `package = "x"` rename is read)
//! on a package name a tracked `Cargo.toml` of the other declares in `[package] name`.
//! - **Medium:** this repository depends on a sibling of a higher tier, or a sibling of a lower tier depends on this one.
//! - **Medium:** this repository and some siblings of its own tier depend on each other, directly or through one another.
//!
//! **What it cannot see:** repositories not declared as siblings (the portfolio's whole graph is the union of every repository's
//! own run, not one run's view), dependencies by `path` or `git` to a package whose name differs, other languages, a package that
//! two repositories both publish under one name, and which side of a cycle is wrong. A dependency a repository also provides itself
//! is not an edge. A sibling with no tracked `Cargo.toml` is noted and not compared. An entry that cannot be judged (not a
//! checkout, a file that does not parse, no tier or a tier not in `order`) is a finding, never a pass.

use super::{RepoView, Verdict};
use crate::config::{SiblingRepository, TierSettings, FILE_NAME};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::{BTreeMap, BTreeSet};

const ID: &str = crate::rule_id::WSP_002;
const MANIFEST: &str = "Cargo.toml";
const DEP_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// The repository at the checkout an entry names.
type Open<'a> = dyn Fn(&str) -> Result<RepoView, String> + 'a;

pub(super) fn judge(view: &RepoView) -> Verdict {
    judge_with(view, &|checkout| {
        let root = view
            .root()
            .ok_or_else(|| "there is no directory to resolve the path from".to_string())?;
        let dir = crate::config::sibling_root(root, checkout)?;
        RepoView::from_git(&dir).map_err(|e| e.to_string())
    })
}

/// What a repository's tracked manifests provide and declare, by package name (a hyphen and an underscore are the same).
#[derive(Default)]
struct Crates {
    provides: BTreeSet<String>,
    /// A dependency's package name and the first manifest that declares it.
    depends: BTreeMap<String, String>,
}

fn norm(name: &str) -> String {
    name.replace('-', "_")
}

fn collect_deps(table: &toml::Table, path: &str, into: &mut BTreeMap<String, String>) {
    for (key, value) in table {
        let package = value
            .get("package")
            .and_then(toml::Value::as_str)
            .unwrap_or(key);
        into.entry(norm(package))
            .or_insert_with(|| path.to_string());
    }
}

fn read_crates(view: &RepoView) -> Result<Crates, String> {
    let mut crates = Crates::default();
    for path in view.paths() {
        if path != MANIFEST && !path.ends_with("/Cargo.toml") {
            continue;
        }
        let Some(text) = view.read(path) else {
            continue;
        };
        let manifest: toml::Table = toml::from_str(&text)
            .map_err(|e| format!("{path} could not be parsed: {}", e.message()))?;
        if let Some(name) = manifest
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(toml::Value::as_str)
        {
            crates.provides.insert(norm(name));
        }
        let mut tables: Vec<&toml::Table> = Vec::new();
        for key in DEP_TABLES {
            tables.extend(manifest.get(key).and_then(toml::Value::as_table));
        }
        tables.extend(
            manifest
                .get("workspace")
                .and_then(|w| w.get("dependencies"))
                .and_then(toml::Value::as_table),
        );
        for target in manifest
            .get("target")
            .and_then(toml::Value::as_table)
            .into_iter()
            .flat_map(toml::Table::values)
        {
            for key in DEP_TABLES {
                tables.extend(target.get(key).and_then(toml::Value::as_table));
            }
        }
        for table in tables {
            collect_deps(table, path, &mut crates.depends);
        }
    }
    Ok(crates)
}

/// The package names `from` declares that `to` provides and `from` does not provide itself, each with the manifest that declares it.
fn edge(from: &Crates, to: &Crates) -> Vec<(String, String)> {
    from.depends
        .iter()
        .filter(|(name, _)| to.provides.contains(*name) && !from.provides.contains(*name))
        .map(|(name, path)| (name.clone(), path.clone()))
        .collect()
}

fn names(edge: &[(String, String)]) -> String {
    edge.iter()
        .map(|(n, _)| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn finding(project: &str, file: &str, subject: &str, summary: String, detail: String) -> Finding {
    Finding::new(
        ID,
        Severity::Medium,
        Confidence::Medium,
        project,
        summary,
        detail,
    )
    .location(Location::new(file, None))
    .subject(subject)
}

fn unusable(project: &str, subject: &str, why: &str) -> Finding {
    finding(
        project,
        FILE_NAME,
        subject,
        format!("{subject} cannot be judged: {why}"),
        format!("Correct {FILE_NAME} (`[tiers]` and the `tier` of each `[[sibling_repository]]`); until then nothing is compared."),
    )
}

/// What one declared repository is: its name, rank in the tier order and manifests.
struct Node {
    name: String,
    tier: String,
    rank: usize,
    crates: Crates,
}

fn judge_with(view: &RepoView, open: &Open) -> Verdict {
    let Some(text) = view.read(FILE_NAME) else {
        return Verdict::NotApplicable(format!("no {FILE_NAME} declares [tiers]"));
    };
    let tiers = match crate::config::tier_settings(&text) {
        Ok(Some(tiers)) => tiers,
        Ok(None) => {
            return Verdict::NotApplicable(format!("{FILE_NAME} declares no [tiers] table"))
        }
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let entries = match crate::config::sibling_repositories(&text) {
        Ok(entries) if entries.is_empty() => {
            return Verdict::NotApplicable(format!(
                "{FILE_NAME} declares no [[sibling_repository]]"
            ))
        }
        Ok(entries) => entries,
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let project = view.name();
    let own = match own_rank(&tiers) {
        Ok(rank) => rank,
        Err(why) => return Verdict::Findings(vec![unusable(project, "[tiers]", &why)]),
    };
    let here = match read_crates(view) {
        Ok(c) if c.provides.is_empty() && c.depends.is_empty() => {
            return Verdict::NotApplicable(format!("no tracked {MANIFEST} to read"))
        }
        Ok(c) => c,
        Err(e) => return Verdict::NotApplicable(e),
    };
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    let mut nodes = vec![Node {
        name: project.to_string(),
        tier: tiers.order[own].clone(),
        rank: own,
        crates: here,
    }];
    for entry in &entries {
        match sibling(project, entry, &tiers, open) {
            Ok(Some(node)) => nodes.push(node),
            Ok(None) => notes.push(format!(
                "`{}` has no tracked {MANIFEST}, so its dependencies were not compared",
                entry.checkout
            )),
            Err(found) => findings.push(*found),
        }
    }
    direction(project, &nodes, &mut findings);
    cycle(project, &nodes, &mut findings);
    if nodes.len() == 1 && findings.is_empty() {
        return Verdict::NotApplicable(notes.join("; "));
    }
    Verdict::Noted(findings, notes)
}

fn own_rank(tiers: &TierSettings) -> Result<usize, String> {
    if tiers.order.is_empty() {
        return Err("[tiers] order is empty".into());
    }
    let unique: BTreeSet<&String> = tiers.order.iter().collect();
    if unique.len() != tiers.order.len() {
        return Err("[tiers] order names a tier twice".into());
    }
    let Some(own) = &tiers.own else {
        return Err("[tiers] has no `own` tier".into());
    };
    tiers
        .order
        .iter()
        .position(|t| t == own)
        .ok_or_else(|| format!("the own tier `{own}` is not in [tiers] order"))
}

/// The node for one entry; `Ok(None)` when the sibling has no manifest to read, `Err` with the finding when the entry cannot be judged.
fn sibling(
    project: &str,
    entry: &SiblingRepository,
    tiers: &TierSettings,
    open: &Open,
) -> Result<Option<Node>, Box<Finding>> {
    let checkout = entry.checkout.as_str();
    let fail = |why: &str| Box::new(unusable(project, checkout, why));
    let Some(tier) = &entry.tier else {
        return Err(fail("the entry has no `tier`"));
    };
    let Some(rank) = tiers.order.iter().position(|t| t == tier) else {
        return Err(fail(&format!("its tier `{tier}` is not in [tiers] order")));
    };
    let view = open(checkout).map_err(|why| fail(&why))?;
    let crates = read_crates(&view).map_err(|why| fail(&why))?;
    if crates.provides.is_empty() && crates.depends.is_empty() {
        return Ok(None);
    }
    Ok(Some(Node {
        name: checkout.to_string(),
        tier: tier.clone(),
        rank,
        crates,
    }))
}

/// A dependency that points up the order, from this repository (node 0) or onto it.
fn direction(project: &str, nodes: &[Node], findings: &mut Vec<Finding>) {
    let here = &nodes[0];
    for other in &nodes[1..] {
        let down = edge(&here.crates, &other.crates);
        if !down.is_empty() && other.rank > here.rank {
            let file = down[0].1.as_str();
            findings.push(finding(
                project,
                file,
                &format!("{}: direction", other.name),
                format!(
                    "this repository (tier `{}`) depends on `{}` (tier `{}`), a higher tier, through {}",
                    here.tier, other.name, other.tier, names(&down)
                ),
                "Move the shared code down to the lower tier, or invert the dependency; a repository may depend only on its own tier and the tiers before it in [tiers] order.".into(),
            ));
        }
        let up = edge(&other.crates, &here.crates);
        if !up.is_empty() && here.rank > other.rank {
            findings.push(finding(
                project,
                FILE_NAME,
                &format!("{}: direction", other.name),
                format!(
                    "`{}` (tier `{}`) depends on this repository (tier `{}`), a higher tier, through {}",
                    other.name, other.tier, here.tier, names(&up)
                ),
                "The lower tier leans on this repository; fix it there, or correct the tiers if they are wrong.".into(),
            ));
        }
    }
}

/// A cycle through this repository whose members all sit in its own tier.
fn cycle(project: &str, nodes: &[Node], findings: &mut Vec<Finding>) {
    let n = nodes.len();
    let linked =
        |a: usize, b: usize| a != b && !edge(&nodes[a].crates, &nodes[b].crates).is_empty();
    let reach = |forward: bool| {
        let mut seen = vec![false; n];
        seen[0] = true;
        let mut stack = vec![0];
        while let Some(at) = stack.pop() {
            let found: Vec<usize> = (0..n)
                .filter(|&next| {
                    !seen[next]
                        && if forward {
                            linked(at, next)
                        } else {
                            linked(next, at)
                        }
                })
                .collect();
            for next in found {
                seen[next] = true;
                stack.push(next);
            }
        }
        seen
    };
    let (forward, backward) = (reach(true), reach(false));
    let members: Vec<&Node> = (1..n)
        .filter(|&i| forward[i] && backward[i])
        .map(|i| &nodes[i])
        .collect();
    if members.is_empty() || members.iter().any(|m| m.rank != nodes[0].rank) {
        return;
    }
    let list = members
        .iter()
        .map(|m| format!("`{}`", m.name))
        .collect::<Vec<_>>()
        .join(", ");
    findings.push(finding(
        project,
        FILE_NAME,
        &format!(
            "cycle: {}",
            members
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        format!(
            "this repository and {list}, all of tier `{}`, depend on one another in a cycle",
            nodes[0].tier
        ),
        "Break the cycle: extract what they share into a repository of a lower tier.".into(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(own: &str, sibling_tier: &str) -> String {
        format!(
            "[tiers]\nown = \"{own}\"\norder = [\"platform\", \"product\"]\n\
             [[sibling_repository]]\ncheckout = \"../other\"\nreason = \"r\"\ntier = \"{sibling_tier}\"\n"
        )
    }

    fn run(config: &str, here: &str, there: &str) -> Verdict {
        let files = [(MANIFEST, here), (FILE_NAME, config)];
        let view = RepoView::from_files(&files);
        judge_with(&view, &|_| Ok(RepoView::from_files(&[(MANIFEST, there)])))
    }

    fn summaries(config: &str, here: &str, there: &str) -> Vec<String> {
        match run(config, here, there) {
            Verdict::Noted(f, _) | Verdict::Findings(f) => {
                f.into_iter().map(|f| f.summary).collect()
            }
            Verdict::NotApplicable(why) => panic!("not applicable: {why}"),
        }
    }

    const APP: &str = "[package]\nname = \"app\"\n[dependencies]\nlib-core = \"1\"\n";
    const LIB: &str = "[package]\nname = \"lib-core\"\n";
    const LIB_USING_APP: &str = "[package]\nname = \"lib-core\"\n[dependencies]\napp = \"1\"\n";

    #[test]
    fn a_dependency_on_a_lower_tier_is_clean() {
        assert!(summaries(&config("product", "platform"), APP, LIB).is_empty());
    }

    #[test]
    fn a_dependency_on_a_higher_tier_is_reported_at_the_manifest() {
        let cfg = config("platform", "product");
        let Verdict::Noted(found, _) = run(&cfg, APP, LIB) else {
            panic!("expected findings")
        };
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].summary.contains("higher tier"), "{:?}", found[0]);
        assert!(found[0].summary.contains("`lib_core`"));
        assert_eq!(found[0].location.as_ref().unwrap().file, MANIFEST);
        assert_eq!(found[0].subject.as_deref(), Some("../other: direction"));
        assert!(found[0].clone().validate().is_ok());
    }

    #[test]
    fn a_lower_tier_that_depends_on_this_repository_is_reported() {
        let got = summaries(
            &config("product", "platform"),
            "[package]\nname = \"app\"\n",
            LIB_USING_APP,
        );
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("depends on this repository"), "{got:?}");
    }

    #[test]
    fn two_repositories_of_one_tier_that_need_each_other_are_a_cycle() {
        let got = summaries(&config("product", "product"), APP, LIB_USING_APP);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("cycle"), "{got:?}");
        // control: the same two on different tiers are a direction finding, not a cycle
        let across = summaries(&config("product", "platform"), APP, LIB_USING_APP);
        assert!(across.iter().all(|s| !s.contains("cycle")), "{across:?}");
        assert_eq!(across.len(), 1);
    }

    #[test]
    fn a_dependency_in_a_workspace_member_or_a_rename_is_read() {
        let here = "[workspace]\nmembers = [\"x\"]\n[workspace.dependencies]\nrenamed = { package = \"lib_core\", version = \"1\" }\n";
        let got = summaries(&config("platform", "product"), here, LIB);
        assert_eq!(got.len(), 1, "{got:?}");
    }

    #[test]
    fn a_name_both_provide_is_not_an_edge() {
        let here = "[package]\nname = \"lib-core\"\n[dependencies]\nlib-core = \"1\"\n";
        assert!(summaries(&config("platform", "product"), here, LIB).is_empty());
    }

    #[test]
    fn an_entry_with_no_tier_or_an_unknown_tier_is_a_finding() {
        let no_tier = "[tiers]\nown = \"platform\"\norder = [\"platform\"]\n\
                       [[sibling_repository]]\ncheckout = \"../other\"\nreason = \"r\"\n";
        let got = summaries(no_tier, APP, LIB);
        assert!(got[0].contains("cannot be judged"), "{got:?}");
        let bad = config("platform", "nowhere");
        assert!(summaries(&bad, APP, LIB)[0].contains("not in [tiers] order"));
    }

    #[test]
    fn a_bad_own_tier_is_a_finding_and_no_tiers_table_is_not_applicable() {
        let bad = "[tiers]\nown = \"mid\"\norder = [\"platform\", \"product\"]\n\
                   [[sibling_repository]]\ncheckout = \"../o\"\nreason = \"r\"\ntier = \"platform\"\n";
        assert!(summaries(bad, APP, LIB)[0].contains("not in [tiers] order"));
        let none = "[[sibling_repository]]\ncheckout = \"../o\"\nreason = \"r\"\n";
        assert!(matches!(run(none, APP, LIB), Verdict::NotApplicable(_)));
    }

    #[test]
    fn a_sibling_that_cannot_be_opened_is_a_finding() {
        let cfg = config("product", "platform");
        let files = [(MANIFEST, APP), (FILE_NAME, cfg.as_str())];
        let view = RepoView::from_files(&files);
        let Verdict::Noted(found, _) = judge_with(&view, &|_| Err("it is not a checkout".into()))
        else {
            panic!("expected findings")
        };
        assert!(
            found[0].summary.contains("it is not a checkout"),
            "{found:?}"
        );
    }
}
