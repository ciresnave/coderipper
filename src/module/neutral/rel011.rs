// SPDX-License-Identifier: MIT OR Apache-2.0
//! `REL-011`: where the repository says a shared dependency must be isolated, the code that uses it goes through the declared breaker.
//!
//! **What this judges.** The specification's statement ("this dependency is isolated by that breaker") is written down in
//! `.coderipper.toml`, once per dependency:
//!
//! ```toml
//! [[isolated_dependency]]
//! crate = "reqwest"                    # the shared dependency
//! through = "resilience::guarded"      # the declared breaker or bulkhead, as a path
//! exempt = ["src/resilience.rs"]       # optional: files that may use the crate directly (the wrapper itself)
//! ```
//!
//! Every tracked Rust file that is first-party non-test source (not under a vendored, `tests`, `benches` or `examples` directory) is
//! parsed with `syn`. A file whose paths or `use` items reach the crate (a path that begins with it, or a `use` of it) and that never
//! names the last segment of `through` (`guarded`) anywhere is one **Low**, Low-confidence finding at the first place it reaches the
//! crate, subject `<crate>: <file>`. A file that names the breaker is read as going through it.
//!
//! **What it cannot see:** whether a particular call is inside the breaker (the rule reads the file, not the call graph); a crate
//! reached through a re-export under another name, or a macro that expands to its paths; a breaker that is another name for the same
//! word (a file that merely names `guarded` satisfies it); the thresholds. A file `syn` cannot parse is named in a note, never read as
//! clean. Opt-in: it runs when asked for by id. A repository with no `[[isolated_dependency]]` is not judged.

use syn::visit::Visit;

use super::efx003::is_dev_path;
use super::rust_package::skipped;
use super::{RepoView, Verdict};
use crate::config::FILE_NAME;
use crate::finding::{Confidence, Finding, Location, Severity};

const ID: &str = crate::rule_id::REL_011;

fn norm(name: &str) -> String {
    name.replace('-', "_")
}

/// Where a file reaches `target` (the first line), and whether it names `breaker` anywhere.
struct Reads<'a> {
    target: &'a str,
    breaker: &'a str,
    first_use: Option<u32>,
    names_breaker: bool,
}

fn line_of(span: proc_macro2::Span) -> u32 {
    u32::try_from(span.start().line).unwrap_or(0)
}

impl Reads<'_> {
    fn ident(&mut self, ident: &syn::Ident) {
        if ident == self.breaker {
            self.names_breaker = true;
        }
    }

    fn reach(&mut self, ident: &syn::Ident) {
        if norm(&ident.to_string()) == self.target && self.first_use.is_none() {
            self.first_use = Some(line_of(ident.span()));
        }
    }

    fn tree(&mut self, tree: &syn::UseTree, first: bool) {
        match tree {
            syn::UseTree::Path(p) => {
                self.ident(&p.ident);
                if first {
                    self.reach(&p.ident);
                }
                self.tree(&p.tree, false);
            }
            syn::UseTree::Name(n) => {
                self.ident(&n.ident);
                if first {
                    self.reach(&n.ident);
                }
            }
            syn::UseTree::Rename(r) => {
                self.ident(&r.ident);
                if first {
                    self.reach(&r.ident);
                }
            }
            syn::UseTree::Group(g) => {
                for item in &g.items {
                    self.tree(item, first);
                }
            }
            syn::UseTree::Glob(_) => {}
        }
    }
}

impl<'ast> Visit<'ast> for Reads<'_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        for segment in &path.segments {
            self.ident(&segment.ident);
        }
        if path.segments.len() > 1 {
            if let Some(first) = path.segments.first() {
                self.reach(&first.ident);
            }
        }
        syn::visit::visit_path(self, path);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.tree(&item.tree, true);
    }

    fn visit_ident(&mut self, ident: &'ast proc_macro2::Ident) {
        self.ident(ident);
    }
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let Some(text) = view.read(FILE_NAME) else {
        return Verdict::NotApplicable(format!("no {FILE_NAME} declares an isolated dependency"));
    };
    let entries = match crate::config::isolated_dependencies(&text) {
        Ok(e) if e.is_empty() => {
            return Verdict::NotApplicable(format!(
                "{FILE_NAME} has no [[isolated_dependency]] entry"
            ))
        }
        Ok(e) => e,
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let files: Vec<&String> = view
        .paths()
        .iter()
        .filter(|p| p.ends_with(".rs") && !skipped(p) && !is_dev_path(p))
        .collect();
    if files.is_empty() {
        return Verdict::NotApplicable("the repository tracks no first-party Rust source".into());
    }
    let mut parsed = Vec::new();
    let mut unparsed = Vec::new();
    for path in &files {
        match view.read(path).and_then(|t| syn::parse_file(&t).ok()) {
            Some(file) => parsed.push((path.as_str(), file)),
            None => unparsed.push((*path).clone()),
        }
    }
    let mut findings = Vec::new();
    for entry in &entries {
        let target = norm(&entry.crate_name);
        let breaker = entry.through.rsplit("::").next().unwrap_or("").trim();
        if breaker.is_empty() {
            findings.push(
                Finding::new(
                    ID,
                    Severity::Low,
                    Confidence::Low,
                    view.name(),
                    format!("[[isolated_dependency]] for `{}` names no breaker in `through`", entry.crate_name),
                    "Give `through` the path of the declared breaker or bulkhead, for example `resilience::guarded`.",
                )
                .location(Location::new(FILE_NAME, Some(1)))
                .subject(format!("{}: no breaker", entry.crate_name)),
            );
            continue;
        }
        for (path, file) in &parsed {
            if entry.exempt.iter().any(|e| e == path) {
                continue;
            }
            let mut reads = Reads {
                target: &target,
                breaker,
                first_use: None,
                names_breaker: false,
            };
            reads.visit_file(file);
            let Some(line) = reads.first_use else {
                continue;
            };
            if reads.names_breaker {
                continue;
            }
            findings.push(
                Finding::new(
                    ID,
                    Severity::Low,
                    Confidence::Low,
                    view.name(),
                    format!(
                        "`{path}` uses `{}`, which the repository declares isolated through `{}`, and never names `{breaker}`",
                        entry.crate_name, entry.through
                    ),
                    "Wrap the calls to this dependency in the declared breaker or a separate resource pool, or, if this file is the wrapper \
                     itself, list it in `exempt`. Do not add breakers to cheap in-process calls.",
                )
                .location(Location::new((*path).to_string(), Some(line)))
                .subject(format!("{}: {path}", entry.crate_name)),
            );
        }
    }
    if unparsed.is_empty() {
        Verdict::Findings(findings)
    } else {
        Verdict::Noted(
            findings,
            vec![format!(
                "{} Rust file(s) could not be parsed and were not read: {}",
                unparsed.len(),
                unparsed.join(", ")
            )],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "[[isolated_dependency]]\ncrate = \"reqwest\"\nthrough = \"resilience::guarded\"\nexempt = [\"src/resilience.rs\"]\n";

    fn run(files: &[(&str, &str)]) -> Vec<Finding> {
        let mut all = vec![(FILE_NAME, CONFIG)];
        all.extend_from_slice(files);
        match judge(&RepoView::from_files(&all)) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f,
            Verdict::NotApplicable(w) => panic!("not applicable: {w}"),
        }
    }

    #[test]
    fn a_file_that_uses_the_crate_without_the_breaker_is_reported_at_its_first_use() {
        let f = run(&[(
            "src/api.rs",
            "use reqwest::Client;\n\nfn go() {\n    let _ = reqwest::get(\"x\");\n}\n",
        )]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].subject.as_deref(), Some("reqwest: src/api.rs"));
        assert_eq!(f[0].location.as_ref().unwrap().line, Some(1));
    }

    #[test]
    fn a_file_that_names_the_breaker_an_exempt_wrapper_and_an_unrelated_file_are_not_reported() {
        let through = "use reqwest::Client;\nuse crate::resilience::guarded;\nfn go() { guarded(|| Client::new()); }\n";
        assert!(run(&[("src/api.rs", through)]).is_empty());
        assert!(run(&[("src/resilience.rs", "use reqwest::Client;\n")]).is_empty());
        assert!(run(&[("src/other.rs", "fn f() { let _ = std::fs::read(\"x\"); }\n")]).is_empty());
        // a crate whose name only contains the target is not the target
        assert!(run(&[("src/a.rs", "use reqwest_middleware::X;\n")]).is_empty());
        // test files are not first-party source
        assert!(run(&[
            ("tests/api.rs", "use reqwest::Client;\n"),
            ("src/lib.rs", "pub fn f() {}\n")
        ])
        .is_empty());
    }

    #[test]
    fn no_entry_is_not_applicable() {
        let view = RepoView::from_files(&[
            (FILE_NAME, "profile = \"extended\"\n"),
            ("src/a.rs", "fn f() {}\n"),
        ]);
        assert!(matches!(judge(&view), Verdict::NotApplicable(_)));
    }
}
