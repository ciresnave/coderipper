// SPDX-License-Identifier: MIT OR Apache-2.0
//! DOC-007: diagrams that have drifted from the dependency graph.
//!
//! **What this judges:** the Mermaid flowcharts the repository tracks (```` ```mermaid ```` blocks in `.md` files, and `.mmd` /
//! `.mermaid` files) against the packages its own manifests declare (`Cargo.toml` and `package.json`). A node stands for a package
//! when its label, or its id if it has none, is that package's name (`-` and `_` are the same). A flowchart is read as a
//! **dependency diagram** once one plain arrow `A --> B` in it matches a real dependency of `A` on `B`, direct or transitive. In
//! such a diagram, a plain arrow between two packages neither of which depends on the other is reported.
//!
//! **What it cannot see:** a dependency the diagram leaves out (a diagram may be partial on purpose); an arrow drawn backwards; a
//! labelled or dotted arrow, which may mean something other than "depends on"; class, sequence and PlantUML diagrams; and a
//! diagram whose nodes are not package names.

use super::efx003::is_dev_path;
use super::global_state::vendored;
use super::{file_name, RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const ID: &str = crate::rule_id::DOC_007;

/// Package name (normalised) to the names it depends on directly.
type Graph = BTreeMap<String, BTreeSet<String>>;

fn norm(name: &str) -> String {
    name.trim().replace('_', "-")
}

fn cargo_tables(manifest: &toml::Table) -> Vec<&toml::Table> {
    let mut scopes = vec![manifest];
    if let Some(targets) = manifest.get("target").and_then(|t| t.as_table()) {
        scopes.extend(targets.values().filter_map(|t| t.as_table()));
    }
    scopes
        .into_iter()
        .flat_map(|s| {
            ["dependencies", "dev-dependencies", "build-dependencies"]
                .iter()
                .filter_map(|k| s.get(*k).and_then(|d| d.as_table()))
        })
        .collect()
}

fn renamed(value: &toml::Value) -> Option<&str> {
    value.get("package").and_then(|p| p.as_str())
}

/// The dependency graph of the packages the tracked manifests declare.
fn graph(view: &RepoView) -> Graph {
    let manifests = |name: &str| -> Vec<String> {
        view.paths()
            .iter()
            .filter(|p| file_name(p) == name && !vendored(p) && !is_dev_path(p))
            .filter_map(|p| view.read(p))
            .collect()
    };
    let cargo: Vec<toml::Table> = manifests("Cargo.toml")
        .iter()
        .filter_map(|t| t.parse::<toml::Table>().ok())
        .collect();
    // `[workspace.dependencies]` renames, which a member's `key.workspace = true` inherits.
    let inherited: HashMap<&str, &str> = cargo
        .iter()
        .filter_map(|m| m.get("workspace")?.get("dependencies")?.as_table())
        .flat_map(|t| t.iter())
        .filter_map(|(key, value)| Some((key.as_str(), renamed(value)?)))
        .collect();
    let mut graph = Graph::new();
    for manifest in &cargo {
        let Some(name) = manifest
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
        else {
            continue;
        };
        let deps = graph.entry(norm(name)).or_default();
        for (key, value) in cargo_tables(manifest).into_iter().flatten() {
            let package = renamed(value)
                .or_else(|| inherited.get(key.as_str()).copied())
                .unwrap_or(key);
            deps.insert(norm(package));
        }
    }
    for text in manifests("package.json") {
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let Some(name) = json["name"].as_str() else {
            continue;
        };
        let deps = graph.entry(norm(name)).or_default();
        for key in ["dependencies", "devDependencies", "peerDependencies"] {
            deps.extend(
                json[key]
                    .as_object()
                    .into_iter()
                    .flat_map(|o| o.keys().map(|k| norm(k))),
            );
        }
    }
    graph
}

fn depends_on(graph: &Graph, from: &str, to: &str) -> bool {
    let mut seen = BTreeSet::new();
    let mut todo = vec![from];
    while let Some(node) = todo.pop() {
        for next in graph.get(node).into_iter().flatten() {
            if next == to {
                return true;
            }
            if seen.insert(next.as_str()) {
                todo.push(next);
            }
        }
    }
    false
}

/// An open code fence and, for a Mermaid one, the lines read so far.
type OpenFence<'a> = (&'a str, Option<Vec<(u32, String)>>);

/// The Mermaid sources in a file, each as `(line number, text)` pairs.
fn blocks(path: &str, text: &str) -> Vec<Vec<(u32, String)>> {
    let numbered = (1u32..).zip(text.lines());
    if !path.ends_with(".md") {
        return vec![numbered.map(|(n, l)| (n, l.to_string())).collect()];
    }
    let mut found = Vec::new();
    // The fence that opened the current block, and its lines when it is a Mermaid block.
    let mut open: Option<OpenFence> = None;
    for (number, line) in numbered {
        let trimmed = line.trim_start();
        match &mut open {
            None => {
                let ticks = trimmed.len() - trimmed.trim_start_matches(['`', '~']).len();
                if ticks >= 3 {
                    let (fence, info) = trimmed.split_at(ticks);
                    let mermaid = info.trim().starts_with("mermaid");
                    open = Some((fence, mermaid.then(Vec::new)));
                }
            }
            Some((fence, lines)) => {
                if trimmed.starts_with(*fence) {
                    found.extend(lines.take());
                    open = None;
                } else if let Some(lines) = lines {
                    lines.push((number, line.to_string()));
                }
            }
        }
    }
    found
}

fn is_flowchart(block: &[(u32, String)]) -> bool {
    let mut front_matter = false;
    for (_, line) in block {
        let line = line.trim();
        if line == "---" {
            front_matter = !front_matter;
        } else if !front_matter && !line.is_empty() && !line.starts_with("%%") {
            return line.starts_with("graph") || line.starts_with("flowchart");
        }
    }
    false
}

/// `id[label]` (or any other node shape) as `(id, label)`; `None` when the text is not one node.
fn node(text: &str) -> Option<(&str, Option<&str>)> {
    let text = text.trim().trim_end_matches(';').trim_end();
    let text = text.split(":::").next()?;
    let end = text
        .find(|c: char| !(c.is_alphanumeric() || "_-.@/".contains(c)))
        .unwrap_or(text.len());
    let (id, shape) = text.split_at(end);
    let shape = shape.trim();
    if id.is_empty() {
        return None;
    }
    if shape.is_empty() {
        return Some((id, None));
    }
    if !shape.starts_with(['[', '(', '{', '>']) {
        return None;
    }
    let label = shape.trim_matches(|c| "[](){}<>/\\\"` ".contains(c));
    Some((id, (!label.is_empty()).then_some(label)))
}

struct Arrow {
    line: u32,
    from: String,
    to: String,
}

/// The plain arrows of one flowchart, their ends resolved to labels.
fn arrows(block: &[(u32, String)]) -> Vec<Arrow> {
    let mut labels: HashMap<String, String> = HashMap::new();
    let mut raw: Vec<(u32, String, String)> = Vec::new();
    for (number, line) in block {
        let line = line.trim();
        // A link that is not a plain arrow: dotted, open, two-headed, or with text.
        let other = ["-.", "---", "<-", "--o", "--x", "~~~", "-- ", "== ", "|"];
        if line.starts_with("%%") {
            continue;
        }
        let plain = line.replace("==>", "-->");
        if other
            .iter()
            .any(|o| plain.replace(" --> ", " ").contains(o))
        {
            continue;
        }
        let steps: Vec<Vec<(&str, Option<&str>)>> = plain
            .split("-->")
            .map(|step| step.split('&').filter_map(node).collect())
            .collect();
        for (id, label) in steps.iter().flatten() {
            if let Some(label) = label {
                labels.insert(id.to_string(), label.to_string());
            }
        }
        for pair in steps.windows(2) {
            for (from, _) in &pair[0] {
                for (to, _) in &pair[1] {
                    raw.push((*number, from.to_string(), to.to_string()));
                }
            }
        }
    }
    let name = |id: String| norm(labels.get(&id).map_or(id.as_str(), String::as_str));
    raw.into_iter()
        .map(|(line, from, to)| Arrow {
            line,
            from: name(from),
            to: name(to),
        })
        .collect()
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let sources: Vec<&String> = view
        .paths()
        .iter()
        .filter(|p| [".md", ".mmd", ".mermaid"].iter().any(|e| p.ends_with(e)))
        .filter(|p| !vendored(p))
        .collect();
    let graph = graph(view);
    if graph.len() < 2 {
        return Verdict::NotApplicable(
            "the repository's manifests declare fewer than two packages".into(),
        );
    }
    let mut judged = false;
    let mut findings = Vec::new();
    for path in sources {
        let Some(text) = view.read(path) else {
            continue;
        };
        for block in blocks(path, &text) {
            if !is_flowchart(&block) {
                continue;
            }
            let between: Vec<Arrow> = arrows(&block)
                .into_iter()
                .filter(|a| {
                    a.from != a.to && graph.contains_key(&a.from) && graph.contains_key(&a.to)
                })
                .collect();
            let Some(real) = between.iter().find(|a| depends_on(&graph, &a.from, &a.to)) else {
                continue;
            };
            judged = true;
            for a in &between {
                if depends_on(&graph, &a.from, &a.to) || depends_on(&graph, &a.to, &a.from) {
                    continue;
                }
                findings.push(
                    Finding::new(
                        ID,
                        Severity::Low,
                        Confidence::Medium,
                        view.name(),
                        format!(
                            "{path} draws `{}` --> `{}`, but neither package depends on the other",
                            a.from, a.to
                        ),
                        "A diagram that has drifted gives a false picture of the system. Remove the arrow, or add the dependency it describes.",
                    )
                    .location(Location::new(path.as_str(), Some(a.line)))
                    .positive_control(format!(
                        "the same diagram draws `{}` --> `{}`, which the manifests confirm",
                        real.from, real.to
                    ))
                    .subject(format!("{} --> {}", a.from, a.to)),
                );
            }
        }
    }
    if !judged {
        return Verdict::NotApplicable(
            "no tracked Mermaid flowchart draws a dependency between two of the repository's packages".into(),
        );
    }
    Verdict::Findings(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str =
        "[package]\nname = \"app\"\n[dependencies]\ncore_lib = { path = \"../core\" }\n";
    const CORE: &str = "[package]\nname = \"core-lib\"\n";
    const CLI: &str = "[package]\nname = \"cli\"\n";

    fn run(diagram: &str) -> Option<Vec<String>> {
        let page = format!("# A\n\n```mermaid\n{diagram}\n```\n");
        let files = [
            ("app/Cargo.toml", APP),
            ("core/Cargo.toml", CORE),
            ("cli/Cargo.toml", CLI),
            ("docs/a.md", page.as_str()),
        ];
        match judge(&RepoView::from_files(&files)) {
            Verdict::Findings(f) => Some(f.into_iter().map(|f| f.summary).collect()),
            Verdict::Noted(..) => unreachable!("this rule reports no notes"),
            Verdict::NotApplicable(_) => None,
        }
    }

    #[test]
    fn an_arrow_between_unrelated_packages_is_reported() {
        let found = run("flowchart LR\n  app --> core-lib\n  app --> cli").unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("`app` --> `cli`"), "{found:?}");
    }

    #[test]
    fn labels_chains_and_shapes_resolve_to_package_names() {
        let found = run("graph TD\n  A[app] --> B(\"core_lib\")\n  C[[cli]]\n  B ==> C;").unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("`core-lib` --> `cli`"), "{found:?}");
    }

    #[test]
    fn a_reversed_arrow_and_links_that_are_not_plain_arrows_are_not_reported() {
        let diagram = "graph LR\n app --> core-lib\n core-lib --> app\n app -.-> cli\n app -->|calls| cli\n app -- calls --> cli\n app --- cli";
        assert_eq!(run(diagram), Some(vec![]));
    }

    #[test]
    fn a_diagram_with_no_confirmed_dependency_is_not_a_dependency_diagram() {
        assert_eq!(run("flowchart LR\n  app --> cli"), None);
        assert_eq!(run("classDiagram\n  app --> core-lib\n  app --> cli"), None);
    }

    #[test]
    fn package_json_workspaces_are_read_too() {
        let files = [
            (
                "a/package.json",
                r#"{"name":"@x/a","dependencies":{"@x/b":"*"}}"#,
            ),
            ("b/package.json", r#"{"name":"@x/b"}"#),
            ("c/package.json", r#"{"name":"@x/c"}"#),
            ("d.mmd", "graph LR\n a[@x/a] --> b[@x/b]\n a --> c[@x/c]\n"),
        ];
        let Verdict::Findings(found) = judge(&RepoView::from_files(&files)) else {
            panic!("not judged");
        };
        assert_eq!(found.len(), 1);
    }
}
