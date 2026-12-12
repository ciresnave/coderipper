// SPDX-License-Identifier: MIT OR Apache-2.0
//! WSP-006 (copied code across repositories), delegated to [jscpd](https://github.com/kucherenko/jscpd) (MIT).
//!
//! **What this judges:** each `[[sibling_repository]]` of the repository's `.coderipper.toml`. The *tracked* Rust, TypeScript and
//! Python files of this repository and of the sibling (`git ls-files`, never a walk of the disk) are copied into a scratch
//! directory, so neither repository's jscpd configuration is read, and jscpd reports the blocks of at least [`MIN_LINES`] lines and
//! [`MIN_TOKENS`] tokens they share. Only a block with one side in each is reported: one finding per pair of files.
//!
//! **What it cannot see:** a rewritten look-alike, which side is the original, a copy in a file larger than jscpd reads (1 MB) or
//! below a directory of fixtures, vendored or generated code, and a block the code excludes with jscpd's own ignore comments.
//!
//! An entry that cannot be judged (no repository there, no source file in it) is a finding, never a pass.

use super::{resolve, run_tool, tracked_listing, Resolved, Verdict};
use crate::config::{SiblingRepository, FILE_NAME};
use crate::finding::{Confidence, Finding, Location, Severity};
use crate::module::{ErrorKind, Request};
use crate::tools::ToolEnv;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

/// The catalog rule this evidences.
pub(super) const RULE: &str = crate::rule_id::WSP_006;
/// The tool's name in the lock.
pub(super) const TOOL: &str = "jscpd";

const MIN_LINES: &str = "30";
const MIN_TOKENS: &str = "100";
const EXTENSIONS: &[&str] = &["rs", "ts", "tsx", "py"];
/// Directories of code that is a copy on purpose or is not written by hand.
const SKIPPED_DIRS: &[&str] = &[
    "node_modules",
    "vendor",
    "third_party",
    "target",
    "fixtures",
    "testdata",
    "conformance",
    "generated",
];
/// The scratch directories the two sides are copied into.
const HERE: &str = "here";
const THERE: &str = "there";

/// Whether the repository-relative path (with `/`) is source to compare.
fn is_source(path: &str) -> bool {
    let mut segments: Vec<&str> = path.split('/').collect();
    let name = segments.pop().unwrap_or_default();
    if segments
        .iter()
        .any(|s| SKIPPED_DIRS.iter().any(|d| s.eq_ignore_ascii_case(d)))
    {
        return false;
    }
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

/// Copies the tracked source files of the repository at `root` into `to`, and says how many there were. A symbolic link is not
/// followed.
fn copy_sources(root: &Path, to: &Path) -> Result<usize, String> {
    let mut copied = 0;
    for path in tracked_listing(root)?.split('\0') {
        if !is_source(path) {
            continue;
        }
        let from = root.join(path);
        if !std::fs::symlink_metadata(&from).is_ok_and(|m| m.is_file()) {
            continue;
        }
        let target = to.join(path);
        let parent = target.parent().unwrap_or(to);
        std::fs::create_dir_all(parent)
            .and_then(|()| std::fs::copy(&from, &target))
            .map_err(|e| format!("cannot copy {path}: {e}"))?;
        copied += 1;
    }
    Ok(copied)
}

#[derive(Debug, Deserialize)]
struct Report {
    duplicates: Vec<Duplicate>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Duplicate {
    first_file: Side,
    second_file: Side,
}

#[derive(Debug, Deserialize)]
struct Side {
    name: String,
    start: u32,
    end: u32,
}

/// The blocks one file of this repository shares with one file of the sibling, as `(this start, this end, their start, their end)`.
type Pairs = BTreeMap<(String, String), Vec<(u32, u32, u32, u32)>>;

/// Which side a printed path is on, and its path within that repository. `work` is the name of the scratch directory, which is
/// unique, so whatever prefix the tool prints before it (`\\?\`, `/private`) does not matter.
fn locate<'a>(path: &'a str, work: &str) -> Option<(bool, &'a str)> {
    let after = &path[path.find(work)? + work.len()..];
    let (side, rest) = after.strip_prefix('/')?.split_once('/')?;
    match side {
        HERE => Some((true, rest)),
        THERE => Some((false, rest)),
        _ => None,
    }
}

/// Reads jscpd's JSON report and keeps the blocks with one side in each repository.
fn parse_report(text: &str, work: &str) -> Result<Pairs, String> {
    let report: Report =
        serde_json::from_str(text).map_err(|e| format!("the report is not a jscpd result: {e}"))?;
    let mut pairs = Pairs::new();
    for d in report.duplicates {
        let (a, b) = (
            d.first_file.name.replace('\\', "/"),
            d.second_file.name.replace('\\', "/"),
        );
        let (Some(a_at), Some(b_at)) = (locate(&a, work), locate(&b, work)) else {
            return Err("the report names a file outside the two trees it was given".into());
        };
        let (here, there, mine, theirs) = match (a_at, b_at) {
            ((true, h), (false, t)) => (h, t, &d.first_file, &d.second_file),
            ((false, t), (true, h)) => (h, t, &d.second_file, &d.first_file),
            _ => continue,
        };
        pairs
            .entry((here.to_string(), there.to_string()))
            .or_default()
            .push((mine.start, mine.end, theirs.start, theirs.end));
    }
    for blocks in pairs.values_mut() {
        blocks.sort_unstable();
    }
    Ok(pairs)
}

fn to_findings(pairs: &Pairs, project: &str, entry: &SiblingRepository) -> Vec<Finding> {
    let checkout = &entry.checkout;
    pairs
        .iter()
        .map(|((here, there), blocks)| {
            let lines: Vec<String> = blocks
                .iter()
                .map(|(a, b, c, d)| format!("lines {a}-{b} match {c}-{d}"))
                .collect();
            Finding::new(
                RULE,
                Severity::Low,
                Confidence::High,
                project,
                format!("`{here}` shares code with `{there}` in `{checkout}`"),
                format!(
                    "jscpd: {}. Extract the shared code into one library, or record why the copy is intended. The sibling is listed because: {}",
                    lines.join("; "),
                    entry.reason
                ),
            )
            .location(Location::new(here.clone(), blocks.first().map(|b| b.0)))
            .subject(format!("{checkout}:{there}"))
            .positive_control(format!("jscpd compared `{here}` with `{there}`"))
        })
        .collect()
}

fn unusable(project: &str, checkout: &str, why: &str) -> Finding {
    let summary =
        format!("the [[sibling_repository]] entry for `{checkout}` cannot be judged: {why}");
    Finding::absence(
        RULE,
        Severity::Medium,
        Confidence::High,
        project,
        summary,
        "Correct or remove the entry; until then it is not being compared.",
        format!("read [[sibling_repository]] in {FILE_NAME}"),
    )
    .location(Location::new(FILE_NAME, None))
    .subject(checkout)
}

/// The sibling's directory, when it is the root of another repository.
fn sibling_root(root: &Path, checkout: &str) -> Result<std::path::PathBuf, String> {
    let dir = root.join(checkout);
    // without its own `.git`, git would walk up and list an enclosing repository
    if !dir.join(".git").exists() {
        return Err("it is not the root of a git checkout".into());
    }
    match (dir.canonicalize(), root.canonicalize()) {
        (Ok(a), Ok(b)) if a == b => Err("it is this repository".into()),
        _ => Ok(dir),
    }
}

fn arguments(out: &Path, work: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "--min-lines",
        MIN_LINES,
        "--min-tokens",
        MIN_TOKENS,
        "--no-gitignore",
        "--absolute",
        "--silent",
        "--reporters",
        "json",
        "--output",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    args.push(out.into());
    args.push(work.join(HERE).into());
    args.push(work.join(THERE).into());
    args
}

/// Compares this repository (already copied to `work/here`) with one sibling.
fn compare(program: &Path, request: &Request, work: &Path) -> Result<Pairs, (ErrorKind, String)> {
    let run = run_tool(
        program,
        |scratch| arguments(scratch, work),
        &request.limits,
        &[],
    )?;
    let unreadable = |why: String| (ErrorKind::ToolOutputUnreadable, format!("{TOOL}: {why}"));
    let report = std::fs::read_to_string(run.scratch().join("jscpd-report.json"))
        .map_err(|e| unreadable(format!("no report: {e}")))?;
    let name = work.file_name().unwrap_or_default().to_string_lossy();
    parse_report(&report, &name).map_err(unreadable)
}

pub(super) fn run(env: &ToolEnv, request: &Request) -> Verdict {
    let root =
        std::path::absolute(&request.project_root).unwrap_or_else(|_| request.project_root.clone());
    let undeclared = || {
        Verdict::Unavailable(format!(
            "{FILE_NAME} declares no [[sibling_repository]], so there is nothing to compare with"
        ))
    };
    let Ok(text) = std::fs::read_to_string(root.join(FILE_NAME)) else {
        return undeclared();
    };
    let entries = match crate::config::sibling_repositories(&text) {
        Ok(entries) if entries.is_empty() => return undeclared(),
        Ok(entries) => entries,
        Err(e) => {
            return Verdict::Failed(
                ErrorKind::ConfigInvalid,
                format!("{FILE_NAME} could not be parsed: {e}"),
            )
        }
    };
    let program = match resolve(env, TOOL) {
        Resolved::Ready(path) => path,
        Resolved::Unavailable(why) => {
            return Verdict::Unavailable(format!("{TOOL} is not available: {why}"))
        }
        Resolved::Failed(kind, why) => return Verdict::Failed(kind, why),
    };
    let project = root
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let mut findings = Vec::new();
    for entry in &entries {
        let sibling = match sibling_root(&root, &entry.checkout) {
            Ok(dir) => dir,
            Err(why) => {
                findings.push(unusable(&project, &entry.checkout, &why));
                continue;
            }
        };
        let work = match tempfile::Builder::new().prefix("cr-wsp006-").tempdir() {
            Ok(work) => work,
            Err(e) => {
                return Verdict::Failed(
                    ErrorKind::Internal,
                    format!("cannot make a scratch directory: {e}"),
                )
            }
        };
        match copy_sources(&root, &work.path().join(HERE)) {
            Ok(0) => {
                return Verdict::Unavailable(
                    "the repository has no tracked Rust, TypeScript or Python file".into(),
                )
            }
            Ok(_) => {}
            Err(why) => return Verdict::Failed(ErrorKind::ToolFailed, why),
        }
        match copy_sources(&sibling, &work.path().join(THERE)) {
            Ok(0) => {
                let why = "it has no tracked Rust, TypeScript or Python file";
                findings.push(unusable(&project, &entry.checkout, why));
                continue;
            }
            Ok(_) => {}
            Err(why) => {
                findings.push(unusable(&project, &entry.checkout, &why));
                continue;
            }
        }
        match compare(&program, request, work.path()) {
            Ok(pairs) => findings.extend(to_findings(&pairs, &project, entry)),
            Err((kind, why)) => return Verdict::Failed(kind, why),
        }
    }
    if findings.len() > request.limits.max_findings {
        return Verdict::Failed(
            ErrorKind::LimitExceeded,
            format!(
                "{TOOL}: {} findings, past the limit of {}",
                findings.len(),
                request.limits.max_findings
            ),
        );
    }
    Verdict::Findings(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(pairs: &[(&str, u32, &str, u32)]) -> String {
        let duplicates: Vec<String> = pairs
            .iter()
            .map(|(a, at, b, bt)| {
                format!(
                    r#"{{"firstFile":{{"name":"\\\\?\\C:\\t\\cr-x\\{a}","start":{at},"end":{}}},"secondFile":{{"name":"\\\\?\\C:\\t\\cr-x\\{b}","start":{bt},"end":{}}}}}"#,
                    at + 29,
                    bt + 29
                )
            })
            .collect();
        format!(r#"{{"duplicates":[{}]}}"#, duplicates.join(","))
    }

    #[test]
    fn only_blocks_across_the_two_trees_are_kept_and_merged_per_file_pair() {
        let text = report(&[
            ("there/b.rs", 100, "here/a.rs", 50),
            ("here/a.rs", 1, "there/b.rs", 7),
            ("here/a.rs", 1, "here/c.rs", 1),
            ("there/b.rs", 1, "there/d.rs", 1),
        ]);
        let pairs = parse_report(&text, "cr-x").unwrap();
        assert_eq!(pairs.len(), 1);
        assert_eq!(
            pairs[&("a.rs".to_string(), "b.rs".to_string())],
            [(1, 30, 7, 36), (50, 79, 100, 129)]
        );
    }

    #[test]
    fn a_report_naming_another_place_is_unreadable_not_clean() {
        assert!(parse_report(&report(&[("here/a.rs", 1, "there/b.rs", 1)]), "cr-y").is_err());
        assert!(parse_report("{}", "cr-x").is_err());
    }

    #[test]
    fn only_hand_written_source_is_compared() {
        assert!(is_source("src/a.rs"));
        assert!(is_source(".github/scripts/gate.py"));
        assert!(!is_source("conformance/X/a.rs"));
        assert!(!is_source("web/node_modules/p/i.ts"));
        assert!(!is_source("README.md"));
    }
}
