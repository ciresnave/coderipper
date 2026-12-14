// SPDX-License-Identifier: MIT OR Apache-2.0
//! OPS-001: one typed, validated configuration entry point; the "parsed once" half.
//!
//! **What this judges:** the same source files, and the same reads of the process environment, as `EFX-003`. A variable that is
//! spelled out (`env::var("PORT")`, `process.env.PORT`, ...) and read in **two or more files** is one finding: each of those files
//! interprets the setting for itself, so their defaults and validation can differ.
//!
//! **What it cannot see:** whether the one place that reads a variable parses it into a type and validates it; settings read from
//! files; a read through a wrapper or with a name held in a constant; the same variable read twice within one file. `NODE_ENV` is
//! not counted: it names the runtime's mode, and libraries expect to read it where they need it.

use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};

const ID: &str = crate::rule_id::OPS_001;

pub(super) fn judge(view: &RepoView) -> Verdict {
    let mut findings = Vec::new();
    for (name, sites) in super::efx003::reads_by_variable(view) {
        let mut files: Vec<&str> = sites.iter().map(|(p, _)| p.as_str()).collect();
        files.dedup();
        if name == "NODE_ENV" || files.len() < 2 {
            continue;
        }
        let (first, line) = &sites[0];
        findings.push(
            Finding::new(
                ID,
                Severity::Low,
                Confidence::Medium,
                view.name(),
                format!(
                    "the setting `{name}` is read from the environment in {} files ({})",
                    files.len(),
                    files.join(", ")
                ),
                "Each reader applies its own default and validation. Read the variable once, in a configuration module, and pass the parsed value on.",
            )
            .location(Location::new(first.as_str(), Some(*line)))
            .positive_control(format!("`{name}` is read at {first}:{line}"))
            .subject(name.clone()),
        );
    }
    Verdict::Findings(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(files: &[(&str, &str)]) -> Vec<String> {
        match judge(&RepoView::from_files(files)) {
            Verdict::Findings(f) => f.into_iter().map(|f| f.summary).collect(),
            _ => panic!("expected findings"),
        }
    }

    #[test]
    fn one_variable_read_in_two_files_is_one_finding() {
        let f = found(&[
            ("src/a.rs", "fn f() { let _ = std::env::var(\"PORT\"); }\n"),
            ("web/b.ts", "const p = process.env.PORT;\n"),
            ("src/c.rs", "fn f() { let _ = std::env::var(\"HOST\"); }\n"),
        ]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].contains("`PORT`") && f[0].contains("2 files"), "{f:?}");
    }

    #[test]
    fn twice_in_one_file_a_name_in_a_variable_and_node_env_are_not_findings() {
        let twice = "import os\na = os.getenv('A')\nb = os.getenv('A')\n";
        let held = "fn f(key: &str) { let _ = std::env::var(key); }\n";
        let mode = "const m = process.env.NODE_ENV;\n";
        let f = found(&[
            ("a.py", twice),
            ("src/b.rs", held),
            ("src/c.rs", held),
            ("d.ts", mode),
            ("e.ts", mode),
        ]);
        assert!(f.is_empty(), "{f:?}");
    }
}
