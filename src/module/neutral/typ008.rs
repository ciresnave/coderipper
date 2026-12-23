// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TYP-008`: each important invariant is written down and also enforced by an assertion or a property test.
//!
//! **What this judges.** The repository names its important invariants in `.coderipper.toml`, with where each is stated and where
//! each is enforced:
//!
//! ```toml
//! [[invariant]]
//! name = "balance_never_negative"
//! written = "docs/invariants.md"          # a tracked file that must name it
//! enforced_in = ["src/account.rs"]        # tracked Rust files; one must name it and hold an assertion or a property test
//! ```
//!
//! Two findings, each **Low** and Low confidence, one per invariant and half:
//! - **not written down:** the `written` file is not tracked, or its text never names the invariant (matched as written).
//! - **not enforced:** none of the `enforced_in` files is a tracked Rust file that both names the invariant (in a comment, a string
//!   or an identifier) and contains an `assert!`-family macro (`assert`, `assert_eq`, `assert_ne`, `debug_assert*`) or a property
//!   test (`proptest!`, `prop_assert*`, `quickcheck!`). No `enforced_in` is the same finding.
//!
//! **What it cannot see:** that the assertion checks *this* invariant (the file names it and asserts something; the rule does not
//! read the condition); enforcement by a type (a newtype or a private constructor) with no assertion in the file; invariants the
//! repository did not list. A file `syn` cannot parse is named in a note, never read as clean. Opt-in: it runs when asked for by
//! id. A repository with no `[[invariant]]` is not judged.

use syn::visit::Visit;

use super::{RepoView, Verdict};
use crate::config::FILE_NAME;
use crate::finding::{Confidence, Finding, Location, Severity};

const ID: &str = crate::rule_id::TYP_008;

/// Macros that enforce a condition: an assertion or a property test.
const ENFORCING: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "proptest",
    "prop_assert",
    "prop_assert_eq",
    "prop_assert_ne",
    "quickcheck",
];

#[derive(Default)]
struct Macros(bool);

impl<'ast> Visit<'ast> for Macros {
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if let Some(last) = m.path.segments.last() {
            if ENFORCING.contains(&last.ident.to_string().as_str()) {
                self.0 = true;
            }
        }
        syn::visit::visit_macro(self, m);
    }
}

/// Whether a Rust file holds an enforcing macro; `None` when it does not parse.
fn enforces(text: &str) -> Option<bool> {
    let file = syn::parse_file(text).ok()?;
    let mut macros = Macros::default();
    macros.visit_file(&file);
    Some(macros.0)
}

fn finding(project: &str, file: &str, what: &str, name: &str, why: String, fix: &str) -> Finding {
    Finding::new(ID, Severity::Low, Confidence::Low, project, why, fix)
        .location(Location::new(file.to_string(), Some(1)))
        .subject(format!("{name}: {what}"))
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let Some(text) = view.read(FILE_NAME) else {
        return Verdict::NotApplicable(format!("no {FILE_NAME} lists an invariant"));
    };
    let entries = match crate::config::invariants(&text) {
        Ok(e) if e.is_empty() => {
            return Verdict::NotApplicable(format!("{FILE_NAME} has no [[invariant]] entry"))
        }
        Ok(e) => e,
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let project = view.name();
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    for entry in &entries {
        let name = entry.name.as_str();
        let written = view.read(&entry.written).is_some_and(|t| t.contains(name));
        if !written {
            findings.push(finding(
                project,
                &entry.written,
                "not written down",
                name,
                format!(
                    "the invariant `{name}` is not written down: `{}` is not tracked or never names it",
                    entry.written
                ),
                "State the invariant where readers look for it, using its name, or correct the `written` path.",
            ));
        }
        let mut enforced = false;
        for path in &entry.enforced_in {
            let Some(source) = view.read(path) else {
                continue;
            };
            if !source.contains(name) {
                continue;
            }
            match enforces(&source) {
                Some(true) => enforced = true,
                Some(false) => {}
                None => notes.push(format!("{path} could not be parsed and was not read")),
            }
        }
        if !enforced {
            let place = entry.enforced_in.first().map_or(FILE_NAME, String::as_str);
            findings.push(finding(
                project,
                place,
                "not enforced",
                name,
                format!(
                    "the invariant `{name}` is not enforced: none of its `enforced_in` files ({}) names it and holds an assertion or a property test",
                    if entry.enforced_in.is_empty() { "none listed".to_string() } else { entry.enforced_in.join(", ") }
                ),
                "Enforce the invariant by a type, an assertion (`assert!`, `debug_assert!`) or a property test that names it, in a file listed in `enforced_in`.",
            ));
        }
    }
    if notes.is_empty() {
        Verdict::Findings(findings)
    } else {
        Verdict::Noted(findings, notes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "[[invariant]]\nname = \"balance_never_negative\"\nwritten = \"docs/invariants.md\"\nenforced_in = [\"src/account.rs\"]\n";
    const DOC: &str = "# Invariants\n\n`balance_never_negative`: a balance is never below zero.\n";
    const CODE: &str = "// balance_never_negative\npub fn debit(b: i64, n: i64) -> i64 {\n    debug_assert!(b - n >= 0);\n    b - n\n}\n";

    fn run(files: &[(&str, &str)]) -> Vec<Finding> {
        let mut all = vec![(FILE_NAME, CONFIG)];
        all.extend_from_slice(files);
        match judge(&RepoView::from_files(&all)) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f,
            Verdict::NotApplicable(w) => panic!("not applicable: {w}"),
        }
    }

    #[test]
    fn a_written_and_enforced_invariant_is_clean() {
        assert!(run(&[("docs/invariants.md", DOC), ("src/account.rs", CODE)]).is_empty());
    }

    #[test]
    fn each_missing_half_is_its_own_finding() {
        let f = run(&[("src/account.rs", CODE)]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(
            f[0].subject.as_deref(),
            Some("balance_never_negative: not written down")
        );
        let f = run(&[
            ("docs/invariants.md", DOC),
            (
                "src/account.rs",
                "// balance_never_negative\npub fn debit() {}\n",
            ),
        ]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(
            f[0].subject.as_deref(),
            Some("balance_never_negative: not enforced")
        );
        // an assertion in a file that never names the invariant does not enforce it
        let f = run(&[
            ("docs/invariants.md", DOC),
            ("src/account.rs", "pub fn debit() { assert!(true); }\n"),
        ]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(run(&[]).len(), 2);
    }

    #[test]
    fn no_entry_is_not_applicable() {
        let view = RepoView::from_files(&[(FILE_NAME, "profile = \"extended\"\n")]);
        assert!(matches!(judge(&view), Verdict::NotApplicable(_)));
    }
}
