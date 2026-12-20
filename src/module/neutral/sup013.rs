// SPDX-License-Identifier: MIT OR Apache-2.0
//! `SUP-013`: in the parts of a repository designated sensitive, every dependency version has a recorded human audit.
//!
//! **What this judges.** The repository names what is sensitive and who audited what, in `.coderipper.toml`:
//!
//! ```toml
//! [sup013]
//! sensitive = ["crates/auth"]          # Cargo package directories; "." is the root package
//!
//! [[audited_dependency]]
//! name = "ring"
//! version = "0.17.8"                   # exactly as Cargo.lock writes it
//! by = "A. Reviewer"                   # an entry with no name does not count
//! ```
//!
//! For each sensitive package, every dependency its `Cargo.toml` declares (`[dependencies]`, `[build-dependencies]` and their
//! `[target.*]` forms; not `[dev-dependencies]`, which do not ship) is looked up in the tracked `Cargo.lock`. Each version of it that
//! came from a registry or a git source (a package with no `source` is this repository's own code) needs an `[[audited_dependency]]`
//! entry with that name and version and a `by`. One **Medium** finding per unaudited version, at the line of the dependency in the
//! package's manifest. A sensitive entry that names no tracked `Cargo.toml` is a finding too: a list that quietly judges nothing is
//! not read as clean.
//!
//! **What it cannot see:** what an audit found, or whether it was done (the list is the record, and the rule trusts its `by`);
//! transitive dependencies (only what the sensitive package declares directly); a dependency whose lock entry is missing (the lockfile
//! is then out of date, and the rule says so as a note); non-Rust ecosystems. A repository with no `[sup013] sensitive`, or with no
//! tracked `Cargo.lock`, is not judged. Opt-in: it runs when asked for by id.

use std::collections::BTreeSet;

use super::{join, RepoView, Verdict};
use crate::config::FILE_NAME;
use crate::finding::{Confidence, Finding, Location, Severity};

const ID: &str = crate::rule_id::SUP_013;

fn norm(name: &str) -> String {
    name.replace('-', "_")
}

/// The registry or git packages of a lockfile: `(name, version)`.
fn locked(lock: &str) -> Result<Vec<(String, String)>, String> {
    let doc: toml::Table = lock
        .parse()
        .map_err(|e: toml::de::Error| format!("Cargo.lock could not be parsed: {}", e.message()))?;
    let mut out = Vec::new();
    for package in doc
        .get("package")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
    {
        let name = package.get("name").and_then(toml::Value::as_str);
        let version = package.get("version").and_then(toml::Value::as_str);
        let sourced = package.get("source").is_some();
        if let (Some(name), Some(version), true) = (name, version, sourced) {
            out.push((name.to_string(), version.to_string()));
        }
    }
    Ok(out)
}

/// The names of the crates a manifest's shipped dependency tables declare (a `package = "..."` rename is read), with the
/// manifest line each is declared at.
fn declared(manifest: &str) -> Result<Vec<(String, u32)>, String> {
    let doc: toml::Table = manifest.parse().map_err(|e: toml::de::Error| {
        format!("the manifest could not be parsed: {}", e.message())
    })?;
    let mut tables: Vec<&toml::Table> = Vec::new();
    for key in ["dependencies", "build-dependencies"] {
        if let Some(t) = doc.get(key).and_then(toml::Value::as_table) {
            tables.push(t);
        }
    }
    for target in doc
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(toml::Table::values)
    {
        for key in ["dependencies", "build-dependencies"] {
            if let Some(t) = target.get(key).and_then(toml::Value::as_table) {
                tables.push(t);
            }
        }
    }
    let mut names = Vec::new();
    for table in tables {
        for (key, value) in table {
            let real = value
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(key);
            let line = manifest
                .lines()
                .position(|l| {
                    let l = l.trim_start();
                    l.starts_with(key.as_str()) && l[key.len()..].trim_start().starts_with('=')
                })
                .map_or(1, |i| i as u32 + 1);
            names.push((real.to_string(), line));
        }
    }
    Ok(names)
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let Some(text) = view.read(FILE_NAME) else {
        return Verdict::NotApplicable(format!("no {FILE_NAME} designates anything sensitive"));
    };
    let (settings, audits) = match crate::config::sup013_inputs(&text) {
        Ok(inputs) => inputs,
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let sensitive = settings.map(|s| s.sensitive).unwrap_or_default();
    if sensitive.is_empty() {
        return Verdict::NotApplicable(format!("{FILE_NAME} has no [sup013] sensitive list"));
    }
    let Some(lock_text) = view.read("Cargo.lock") else {
        return Verdict::NotApplicable(
            "no Cargo.lock is tracked, so the versions in use are not known".into(),
        );
    };
    let lock = match locked(&lock_text) {
        Ok(l) => l,
        Err(e) => return Verdict::NotApplicable(e),
    };
    let audited: BTreeSet<(String, String)> = audits
        .iter()
        .filter(|a| !a.by.trim().is_empty())
        .map(|a| (norm(&a.name), a.version.clone()))
        .collect();
    let project = view.name();
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    for dir in &sensitive {
        let dir = dir.trim().trim_matches('/');
        let dir = if dir == "." { "" } else { dir };
        let path = join(dir, "Cargo.toml");
        let shown = if dir.is_empty() {
            ".".to_string()
        } else {
            dir.to_string()
        };
        let Some(manifest) = view.read(&path) else {
            findings.push(
                Finding::new(
                    ID,
                    Severity::Medium,
                    Confidence::Medium,
                    project,
                    format!("[sup013] sensitive names `{shown}`, which has no tracked Cargo.toml, so nothing in it was judged"),
                    "Name the package directory (relative to the repository root, `.` for the root package) or remove the entry.",
                )
                .location(Location::new(FILE_NAME, Some(1)))
                .subject(format!("{shown}: no manifest")),
            );
            continue;
        };
        let names = match declared(&manifest) {
            Ok(n) => n,
            Err(e) => {
                notes.push(format!("{path}: {e}"));
                continue;
            }
        };
        for (name, line) in names {
            let versions: Vec<&str> = lock
                .iter()
                .filter(|(n, _)| norm(n) == norm(&name))
                .map(|(_, v)| v.as_str())
                .collect();
            if versions.is_empty() {
                notes.push(format!(
                    "{path}: `{name}` has no registry or git entry in Cargo.lock (a path dependency, or a lockfile out of date)"
                ));
            }
            for version in versions {
                if audited.contains(&(norm(&name), version.to_string())) {
                    continue;
                }
                findings.push(
                    Finding::new(
                        ID,
                        Severity::Medium,
                        Confidence::Medium,
                        project,
                        format!(
                            "`{name}` {version}, a dependency of the sensitive package `{shown}`, has no [[audited_dependency]] entry naming who audited it"
                        ),
                        "Audit this exact version and record it (`[[audited_dependency]]` with name, version and by), or replace the \
                         dependency with a version already audited. An update to the dependency needs a new audit.",
                    )
                    .location(Location::new(path.clone(), Some(line)))
                    .subject(format!("{shown}: {name} {version}")),
                );
            }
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

    const CONFIG: &str = "[sup013]\nsensitive = [\"core\"]\n\n[[audited_dependency]]\nname = \"ring\"\nversion = \"0.17.8\"\nby = \"A. Reviewer\"\n";
    const MANIFEST: &str = "[package]\nname = \"core\"\nversion = \"0.1.0\"\n\n[dependencies]\nring = \"0.17\"\nserde = \"1\"\nlocal = { path = \"../local\" }\n\n[dev-dependencies]\ncriterion = \"0.5\"\n";
    const LOCK: &str = "version = 4\n\n[[package]]\nname = \"core\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"local\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"ring\"\nversion = \"0.17.8\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";

    fn run(config: &str) -> (Vec<Finding>, Vec<String>) {
        let view = RepoView::from_files(&[
            (FILE_NAME, config),
            ("core/Cargo.toml", MANIFEST),
            ("Cargo.lock", LOCK),
        ]);
        match judge(&view) {
            Verdict::Findings(f) => (f, vec![]),
            Verdict::Noted(f, n) => (f, n),
            Verdict::NotApplicable(w) => panic!("not applicable: {w}"),
        }
    }

    #[test]
    fn an_unaudited_version_is_reported_at_its_line_and_audited_ones_are_not() {
        let (f, notes) = run(CONFIG);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].subject.as_deref(), Some("core: serde 1.0.1"));
        assert_eq!(f[0].location.as_ref().unwrap().line, Some(7));
        // `local` is a path dependency: first-party, noted not judged; `criterion` is a dev dependency: not read
        assert!(notes.iter().any(|n| n.contains("`local`")), "{notes:?}");
        assert!(!notes.iter().any(|n| n.contains("criterion")), "{notes:?}");
    }

    #[test]
    fn an_audit_for_another_version_or_with_no_auditor_does_not_count() {
        let other = CONFIG.replace("0.17.8", "0.17.7");
        assert_eq!(run(&other).0.len(), 2);
        let nameless = CONFIG.replace("by = \"A. Reviewer\"", "by = \"\"");
        assert_eq!(run(&nameless).0.len(), 2);
        let both = format!(
            "{CONFIG}\n[[audited_dependency]]\nname = \"serde\"\nversion = \"1.0.1\"\nby = \"B\"\n"
        );
        assert!(run(&both).0.is_empty());
    }

    #[test]
    fn a_sensitive_entry_with_no_manifest_is_a_finding_and_no_list_is_not_applicable() {
        let view = RepoView::from_files(&[
            (FILE_NAME, "[sup013]\nsensitive = [\"nowhere\"]\n"),
            ("Cargo.lock", LOCK),
        ]);
        match judge(&view) {
            Verdict::Findings(f) => assert_eq!(f.len(), 1),
            _ => panic!("expected a finding"),
        }
        let view = RepoView::from_files(&[(FILE_NAME, "[sup013]\n"), ("Cargo.lock", LOCK)]);
        assert!(matches!(judge(&view), Verdict::NotApplicable(_)));
        let view = RepoView::from_files(&[(FILE_NAME, CONFIG), ("core/Cargo.toml", MANIFEST)]);
        assert!(
            matches!(judge(&view), Verdict::NotApplicable(_)),
            "no lockfile"
        );
    }
}
