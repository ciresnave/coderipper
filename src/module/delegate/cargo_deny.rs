// SPDX-License-Identifier: MIT OR Apache-2.0
//! SUP-003 (dependency licences satisfy policy), delegated to [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
//! (MIT OR Apache-2.0).
//!
//! **What this judges:** `cargo deny check licenses` over the Rust dependency graph the project's `Cargo.lock` pins, against the
//! project's own policy file (`deny.toml`, `.deny.toml` or `.cargo/deny.toml`, the first that exists). No policy file is a **gap**:
//! cargo-deny would fall back to a default policy, and that would be a licence decision made for the project. It runs in a scratch
//! directory with `--frozen`, so it fetches nothing and writes nothing in the project: a missing or stale lockfile, or crate sources
//! that are not already downloaded, is a gap too. Only Rust is covered.
//!
//! **What is read:** its JSON diagnostics, which it writes to stderr, one object per line, closed by a summary. The number of error
//! diagnostics read must be the number the summary counts: output cut short is unreadable, never a partial result.
//!
//! **The mapping record:** one finding per package and version with an error diagnostic, at `Cargo.lock`, subject
//! `cargo:name@version`, severity Medium (the catalog's), confidence High. A workspace's own root packages (nothing depends on them)
//! are not dependencies and are not reported. The project's own policy (its exceptions and clarifications) is what silences a
//! finding, besides the `.coderipper.toml` allowlist.

use super::osv::clean;
use super::{resolve, run_tool_keeping, Resolved, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use crate::module::{ErrorKind, Request};
use crate::tools::ToolEnv;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The catalog rule this evidences.
pub(super) const RULE: &str = crate::rule_id::SUP_003;
/// The tool's name in the lock.
pub(super) const TOOL: &str = "cargo-deny";

/// The policy files cargo-deny looks for, in its order.
const POLICIES: &[&str] = &["deny.toml", ".deny.toml", ".cargo/deny.toml"];
/// What cargo-deny exits with besides 0: it could not run (1), the licence check failed (4).
const EXIT_ERROR: i32 = 1;
const EXIT_REJECTED: i32 = 4;

#[derive(Debug, Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    fields: Fields,
}

#[derive(Debug, Default, Deserialize)]
struct Fields {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    severity: Option<String>,
    #[serde(default)]
    level: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    graphs: Vec<Node>,
    #[serde(default)]
    labels: Vec<Label>,
    #[serde(default)]
    licenses: Option<Counts>,
}

#[derive(Debug, Deserialize)]
struct Counts {
    errors: usize,
}

#[derive(Debug, Deserialize)]
struct Label {
    #[serde(default)]
    message: String,
    #[serde(default)]
    span: String,
}

/// A node of an inclusion graph. A feature node has no `Krate`; its parents are still walked through.
#[derive(Debug, Deserialize)]
struct Node {
    #[serde(rename = "Krate", default)]
    krate: Option<Krate>,
    #[serde(default)]
    parents: Vec<Node>,
}

#[derive(Debug, Deserialize)]
struct Krate {
    name: String,
    version: String,
}

/// One dependency the policy does not allow.
#[derive(Debug, Default, Clone, PartialEq)]
struct Rejected {
    /// The licence expressions cargo-deny rejected (none when the crate states none).
    licences: Vec<String>,
    codes: Vec<String>,
    /// One package that depends on it.
    via: Option<String>,
}

/// What the run came to.
#[derive(Debug, PartialEq)]
enum Read {
    /// By `(name, version)`.
    Judged(BTreeMap<(String, String), Rejected>),
    Gap(String),
    Failed(ErrorKind, String),
}

/// The first package above `node`.
fn dependant(node: &Node) -> Option<String> {
    node.parents.iter().find_map(|p| match &p.krate {
        Some(k) => Some(format!("{} {}", k.name, k.version)),
        None => dependant(p),
    })
}

/// What a run that could not do its check says, sorted into a gap (the project is not ready to be judged offline) or a failure.
fn could_not_run(errors: &[String]) -> Read {
    let why = clean(
        errors.first().map_or("it gave no reason", String::as_str),
        300,
    );
    if errors.iter().any(|e| e.contains("failed to parse config")) {
        return Read::Failed(ErrorKind::ConfigInvalid, format!("{TOOL}: {why}"));
    }
    if errors.iter().any(|e| {
        e.contains("--frozen") || e.contains("--offline") || e.contains("failed to fetch crates")
    }) {
        return Read::Gap(format!(
            "{TOOL} could not read the dependency graph without the network and without changing the project ({why}); this needs a \
             current Cargo.lock and the crate sources downloaded (`cargo fetch`)"
        ));
    }
    Read::Failed(ErrorKind::ToolFailed, format!("{TOOL}: {why}"))
}

/// What the exit code and the log add up to.
fn judge(code: Option<i32>, log: &str) -> Read {
    let unreadable =
        |why: &str| Read::Failed(ErrorKind::ToolOutputUnreadable, format!("{TOOL}: {why}"));
    let lines: Vec<Line> = log
        .lines()
        .filter_map(|l| serde_json::from_str(l.trim()).ok())
        .collect();
    if code == Some(EXIT_ERROR) {
        let errors: Vec<String> = lines
            .iter()
            .filter(|l| l.fields.level.as_deref() == Some("ERROR"))
            .filter_map(|l| l.fields.message.clone())
            .collect();
        return could_not_run(&errors);
    }
    if !matches!(code, Some(0 | EXIT_REJECTED)) {
        return Read::Failed(
            ErrorKind::ToolFailed,
            format!("{TOOL} ended with exit code {code:?}"),
        );
    }
    let Some(counted) = lines
        .iter()
        .rev()
        .find(|l| l.kind == "summary")
        .and_then(|l| l.fields.licenses.as_ref())
    else {
        return unreadable("its output has no licence summary");
    };
    let mut read = 0;
    let mut out: BTreeMap<(String, String), Rejected> = BTreeMap::new();
    for line in &lines {
        let fields = &line.fields;
        if line.kind != "diagnostic" || fields.severity.as_deref() != Some("error") {
            continue;
        }
        read += 1;
        let Some(node) = fields.graphs.first() else {
            return unreadable("an error names no package");
        };
        let Some(krate) = &node.krate else {
            return unreadable("an error names no package");
        };
        // nothing depends on it: it is the workspace's own package, not a dependency
        let Some(via) = dependant(node) else {
            continue;
        };
        let entry = out
            .entry((krate.name.clone(), krate.version.clone()))
            .or_default();
        entry.via.get_or_insert(via);
        if let Some(code) = &fields.code {
            entry.codes.push(code.clone());
        }
        for label in &fields.labels {
            if label.message.starts_with("rejected") && !entry.licences.contains(&label.span) {
                entry.licences.push(label.span.clone());
            }
        }
    }
    if read != counted.errors {
        return unreadable(&format!(
            "its summary counts {} errors and {read} were read",
            counted.errors
        ));
    }
    if code == Some(EXIT_REJECTED) && read == 0 {
        return unreadable("it failed the check and reported no error");
    }
    Read::Judged(out)
}

fn to_finding(name: &str, version: &str, hit: &Rejected, policy: &str, project: &str) -> Finding {
    let package = format!("{} {}", clean(name, 80), clean(version, 40));
    let (summary, what) = if hit.licences.is_empty() {
        (
            format!("{package} has no licence the policy can accept"),
            "it states no licence cargo-deny could read".to_string(),
        )
    } else {
        let licences = clean(&hit.licences.join(", "), 120);
        (
            format!("{package} is licensed {licences}, which the policy does not allow"),
            format!("its licence is {licences}"),
        )
    };
    let via = hit
        .via
        .as_deref()
        .map(|v| format!(", a dependency of {}", clean(v, 120)))
        .unwrap_or_default();
    let finding = Finding::new(
        RULE,
        Severity::Medium,
        Confidence::High,
        project,
        summary,
        format!(
            "cargo-deny checked {package}{via} against the licence policy in {policy}: {what}. Replace the dependency, obtain \
             different terms, or amend the policy deliberately and record the decision."
        ),
    )
    .location(Location::new("Cargo.lock".to_string(), None))
    .subject(format!("cargo:{name}@{version}"));
    // The summary is built from a package name, which could be a whole word the host reads as an absence claim.
    match finding.clone().validate() {
        Ok(f) => f,
        Err(_) => {
            finding.positive_control(format!("cargo-deny named {package} in {policy}'s check"))
        }
    }
}

/// The arguments of the check of the project at `root` against `policy`, fetching and writing nothing.
fn check_args(root: &Path, policy: &str) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["--format".into(), "json".into(), "--manifest-path".into()];
    args.push(root.join("Cargo.toml").into());
    args.push("--config".into());
    args.push(root.join(policy).into());
    args.extend(["--frozen", "check", "licenses"].map(OsString::from));
    args
}

pub(super) fn run(env: &ToolEnv, request: &Request) -> Verdict {
    // the tool runs in a scratch directory, so the project's path must not be relative
    let root: PathBuf =
        std::path::absolute(&request.project_root).unwrap_or_else(|_| request.project_root.clone());
    if !root.join("Cargo.toml").is_file() {
        return Verdict::Unavailable(format!(
            "no Cargo.toml at the project root; {TOOL} judges Rust dependencies only"
        ));
    }
    let Some(policy) = POLICIES.iter().find(|p| root.join(p).is_file()) else {
        return Verdict::Unavailable(format!(
            "the project declares no licence policy ({}), so there is nothing to judge its dependencies against",
            POLICIES.join(", ")
        ));
    };
    let program = match resolve(env, TOOL) {
        Resolved::Ready(program) => program,
        Resolved::Unavailable(why) => {
            return Verdict::Unavailable(format!("{TOOL} is not available: {why}"))
        }
        Resolved::Failed(kind, why) => return Verdict::Failed(kind, why),
    };
    // cargo-deny asks `cargo metadata` for the graph; where cargo keeps its registry is not in the allowlisted environment
    let extra: Vec<(&str, String)> = ["CARGO_HOME", "RUSTUP_HOME"]
        .into_iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| (k, v)))
        .collect();
    let extra: Vec<(&str, &str)> = extra.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let run = match run_tool_keeping(
        &program,
        |_| check_args(&root, policy),
        &request.limits,
        &[EXIT_ERROR, EXIT_REJECTED],
        &extra,
        request.limits.max_output_bytes,
    ) {
        Ok(run) => run,
        Err((kind, detail)) => return Verdict::Failed(kind, format!("{TOOL}: {detail}")),
    };
    match judge(run.exit_code(), run.log()) {
        Read::Judged(hits) => {
            if hits.len() > request.limits.max_findings {
                return Verdict::Failed(
                    ErrorKind::LimitExceeded,
                    format!(
                        "{TOOL} rejected {} packages, past the limit of {}",
                        hits.len(),
                        request.limits.max_findings
                    ),
                );
            }
            let project = root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            Verdict::Findings(
                hits.iter()
                    .map(|((name, version), hit)| to_finding(name, version, hit, policy, &project))
                    .collect(),
            )
        }
        Read::Gap(why) => Verdict::Unavailable(why),
        Read::Failed(kind, why) => Verdict::Failed(kind, why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REJECTED: &str = r#"{"fields":{"code":"rejected","graphs":[{"Krate":{"name":"gpl","version":"1.2.3"},"parents":[{"Krate":{"name":"app","version":"0.1.0"}}]}],"labels":[{"message":"","span":"GPL-3.0-only"},{"message":"rejected: license is not explicitly allowed","span":"GPL-3.0-only"}],"severity":"error"},"type":"diagnostic"}"#;
    const WARNING: &str = r#"{"fields":{"code":"unlicensed","graphs":[{"Krate":{"name":"nolic","version":"0.3.0"}}],"severity":"warning"},"type":"diagnostic"}"#;
    const OWN: &str = r#"{"fields":{"code":"rejected","graphs":[{"Krate":{"name":"app","version":"0.1.0"}}],"severity":"error"},"type":"diagnostic"}"#;

    fn summary(errors: usize) -> String {
        format!(r#"{{"fields":{{"licenses":{{"errors":{errors}}}}},"type":"summary"}}"#)
    }

    fn judged(read: Read) -> BTreeMap<(String, String), Rejected> {
        match read {
            Read::Judged(hits) => hits,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_rejected_dependency_is_read_and_a_warning_and_the_own_package_are_not() {
        let log = [REJECTED, WARNING, OWN, &summary(2)].join("\n");
        let hits = judged(judge(Some(4), &log));
        assert_eq!(hits.len(), 1);
        let hit = &hits[&("gpl".to_string(), "1.2.3".to_string())];
        assert_eq!(hit.licences, ["GPL-3.0-only"]);
        assert_eq!(hit.via.as_deref(), Some("app 0.1.0"));
    }

    #[test]
    fn a_passing_check_has_no_findings() {
        assert!(judged(judge(Some(0), &summary(0))).is_empty());
    }

    #[test]
    fn output_cut_short_is_unreadable() {
        for (code, log) in [
            (Some(4), [REJECTED, &summary(2)].join("\n")),
            (Some(4), REJECTED.to_string()),
            (Some(0), String::new()),
            (Some(4), summary(0)),
        ] {
            assert!(
                matches!(
                    judge(code, &log),
                    Read::Failed(ErrorKind::ToolOutputUnreadable, _)
                ),
                "{log}"
            );
        }
    }

    #[test]
    fn a_run_that_could_not_check_is_a_gap_or_a_failure() {
        let log =
            |m: &str| format!(r#"{{"fields":{{"level":"ERROR","message":"{m}"}},"type":"log"}}"#);
        assert!(matches!(
            judge(Some(1), &log("failed to fetch crates: --frozen was passed")),
            Read::Gap(_)
        ));
        assert!(matches!(
            judge(Some(1), &log("failed to parse config from 'deny.toml'")),
            Read::Failed(ErrorKind::ConfigInvalid, _)
        ));
        assert!(matches!(
            judge(Some(1), &log("something else")),
            Read::Failed(ErrorKind::ToolFailed, _)
        ));
        assert!(matches!(
            judge(Some(2), ""),
            Read::Failed(ErrorKind::ToolFailed, _)
        ));
    }
}
