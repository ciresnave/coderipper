// SPDX-License-Identifier: MIT OR Apache-2.0
//! `patent-sweep-record`: a patent sweep record is not tracked in a repository that could be published.
//!
//! **What this judges (CireSnave, 2026-12-13, board 635 A: patent numbers, sweeps and readings go in `C:/Projects/patent-records/<repo>/`,
//! never into a public repo):** the repository declares a version that could be published (the root `Cargo.toml`'s `[package]` version,
//! else `[workspace.package]` version, unless `publish = false`; or the root `package.json`'s `version`, unless `"private": true`), and then:
//! - **Medium:** it tracks `docs/PATENT-SWEEP.md` (or `PATENT-SWEEP.md` at the root): the record belongs outside the repository.
//! - **Clean:** it tracks neither. An absent file says nothing about whether a sweep was done, and this rule does not claim it.
//!
//! This rule used to demand that the tracked record be a sweep naming the manifest's version line; the board's decision reversed it, so a
//! repository that complies is no longer flagged.
//!
//! **What it cannot see:** whether the repository is public (a releasable manifest is the stand-in; a repository that is private on purpose
//! opts out with an `[[allow]]` entry and a reason); patent numbers written in other files; manifests below the root; `pyproject.toml`.

use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};

const ID: &str = crate::rule_id::PATENT_SWEEP_RECORD;

/// Where the record lives, relative to the repository root.
const RECORD: &str = "docs/PATENT-SWEEP.md";
/// Where a repository that keeps its documents at the top has it; read when [`RECORD`] is not tracked.
const ROOT_RECORD: &str = "PATENT-SWEEP.md";

/// `(manifest, version)` of the root manifest that could be published.
pub(super) fn releasable(view: &RepoView) -> Option<(&'static str, String)> {
    if let Some(text) = view.read("Cargo.toml") {
        if let Ok(doc) = text.parse::<toml::Table>() {
            let package = doc.get("package");
            let publish_off = package.and_then(|p| p.get("publish")).is_some_and(|p| {
                p.as_bool() == Some(false) || p.as_array().is_some_and(|a| a.is_empty())
            });
            let version = package
                .and_then(|p| p.get("version"))
                .and_then(|v| v.as_str())
                .or_else(|| {
                    doc.get("workspace")
                        .and_then(|w| w.get("package"))
                        .and_then(|p| p.get("version"))
                        .and_then(|v| v.as_str())
                });
            if let (Some(version), false) = (version, publish_off) {
                return Some(("Cargo.toml", version.to_string()));
            }
        }
    }
    if let Some(text) = view.read("package.json") {
        if let Ok(doc) = serde_json::from_str::<serde_json::Value>(&text) {
            let private = doc.get("private").and_then(|p| p.as_bool()) == Some(true);
            if let (Some(version), false) = (doc.get("version").and_then(|v| v.as_str()), private) {
                return Some(("package.json", version.to_string()));
            }
        }
    }
    None
}

/// The version line of `version`: `0.9` for `0.9.37`, `2` for `2.1.0`; `None` when it does not start with `major.minor`.
pub(super) fn line_of(version: &str) -> Option<String> {
    let mut parts = version
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+']);
    let major = parts.next()?;
    let minor = parts.next()?;
    if major.is_empty() || !major.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if major == "0" {
        minor
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| format!("0.{minor}"))
    } else {
        Some(major.to_string())
    }
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let Some((manifest, version)) = releasable(view) else {
        return Verdict::NotApplicable(
            "no root Cargo.toml or package.json declares a version that could be published".into(),
        );
    };
    let project = view.name();
    let found: Vec<Finding> = [RECORD, ROOT_RECORD]
        .into_iter()
        .filter(|record| view.has(record))
        .map(|record| {
            Finding::new(
                ID,
                Severity::Medium,
                Confidence::High,
                project,
                format!(
                    "{record} is tracked in a repository that could be published ({manifest} version {version})"
                ),
                format!(
                    "A patent sweep record is private: its numbers and readings go in the portfolio's patent-records directory \
                     (C:/Projects/patent-records/<repo>/), never into a repository that may be public. Delete {record} in an ordinary \
                     change with a neutral commit message (history is not rewritten). A repository that is private on purpose opts out \
                     with an [[allow]] entry and a reason."
                ),
            )
            .location(Location::new(record, Some(1)))
            .subject("patent-sweep-record:tracked")
        })
        .collect();
    Verdict::Findings(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(files: &[(&str, &str)]) -> Verdict {
        judge(&RepoView::from_files(files))
    }

    fn findings(v: Verdict) -> Vec<Finding> {
        match v {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f,
            Verdict::NotApplicable(why) => panic!("not applicable: {why}"),
        }
    }

    const CARGO: &str = "[package]\nname = \"a\"\nversion = \"0.9.37\"\n";

    #[test]
    fn a_releasable_project_that_tracks_no_record_is_clean() {
        assert!(findings(run(&[("Cargo.toml", CARGO)])).is_empty());
    }

    #[test]
    fn a_tracked_record_is_a_finding_whatever_it_holds() {
        for path in [RECORD, ROOT_RECORD] {
            for text in [
                "# Patent sweep 0.9.37\n## Ideas\n## Queries\n## Hits\n",
                "todo\n",
            ] {
                let f = findings(run(&[("Cargo.toml", CARGO), (path, text)]));
                assert_eq!(f.len(), 1, "{path} {text:?}");
                assert!(f[0].summary.contains(path), "{}", f[0].summary);
            }
        }
        // both files: one finding each
        let both = findings(run(&[
            ("Cargo.toml", CARGO),
            (RECORD, "x\n"),
            (ROOT_RECORD, "y\n"),
        ]));
        assert_eq!(both.len(), 2, "{both:?}");
    }

    #[test]
    fn a_project_that_cannot_be_released_is_not_judged() {
        for files in [
            vec![
                (
                    "Cargo.toml",
                    "[package]\nname = \"a\"\nversion = \"0.1.0\"\npublish = false\n",
                ),
                (RECORD, "x\n"),
            ],
            vec![
                (
                    "package.json",
                    "{\"name\":\"a\",\"version\":\"1.0.0\",\"private\":true}",
                ),
                (RECORD, "x\n"),
            ],
            vec![("README.md", "no manifest\n"), (RECORD, "x\n")],
        ] {
            assert!(
                matches!(run(&files), Verdict::NotApplicable(_)),
                "{files:?}"
            );
        }
    }

    #[test]
    fn package_json_and_a_workspace_version_are_read() {
        let npm = "{\"name\":\"a\",\"version\":\"1.2.3\"}";
        assert_eq!(
            findings(run(&[("package.json", npm), (RECORD, "x\n")])).len(),
            1
        );
        let ws = "[workspace]\nmembers = [\"a\"]\n[workspace.package]\nversion = \"0.4.0\"\n";
        assert_eq!(
            findings(run(&[("Cargo.toml", ws), (RECORD, "x\n")])).len(),
            1
        );
    }
}
