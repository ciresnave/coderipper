// SPDX-License-Identifier: MIT OR Apache-2.0
//! RDB-001 (code matches the project formatter), delegated to [rustfmt](https://github.com/rust-lang/rustfmt)
//! (MIT OR Apache-2.0). Rust only.
//!
//! **What this judges:** each tracked `.rs` file, given to `rustfmt --check` on **stdin**, one at a time, so rustfmt follows no `mod`
//! declaration and a missing or generated module cannot abort the run. The edition is the nearest `Cargo.toml`'s, the settings are
//! the nearest tracked-or-present `rustfmt.toml` / `.rustfmt.toml` (an empty one when there is none, so a settings file in the home
//! directory is not read). rustfmt is not a pinned tool: it is the toolchain's, run from a scratch directory, so the project's
//! `rust-toolchain.toml` is not followed and the finding names the version that judged.
//!
//! **What is not judged:** vendored, generated and fixture directories; a project whose settings need a nightly rustfmt (a gap, or
//! its files would all be judged by the wrong rules); a file rustfmt cannot parse (a gap unless other files already differ).
//!
//! **The mapping record:** one finding per file that would change, at that file, severity Low, confidence High.

use super::osv::clean;
use super::{run_tool_feeding, tracked_listing, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use crate::module::{ErrorKind, Limits, Request};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The catalog rule this evidences.
pub(super) const RULE: &str = crate::rule_id::RDB_001;
/// The program, found on `PATH`: it is part of the Rust toolchain, not a tool of the lock.
pub(super) const TOOL: &str = "rustfmt";

const SETTINGS: &[&str] = &[".rustfmt.toml", "rustfmt.toml"];
/// Directories of code that is a copy on purpose or is not written by hand.
const SKIPPED_DIRS: &[&str] = &[
    "vendor",
    "third_party",
    "target",
    "fixtures",
    "testdata",
    "conformance",
    "generated",
];
/// What rustfmt prints for stdin that would change.
const DIFFERS: &str = "<stdin>";

/// The version line of the rustfmt on `PATH`, if it runs.
pub(super) fn version() -> Option<String> {
    let out = Command::new(TOOL).arg("--version").output().ok()?;
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && line.starts_with(TOOL)).then_some(line)
}

fn is_judged(path: &str) -> bool {
    let mut segments: Vec<&str> = path.split('/').collect();
    let name = segments.pop().unwrap_or_default();
    name.ends_with(".rs")
        && !segments
            .iter()
            .any(|s| SKIPPED_DIRS.iter().any(|d| s.eq_ignore_ascii_case(d)))
}

/// `dir` and its ancestors, down to and including `root`.
fn upwards<'a>(root: &'a Path, dir: &'a Path) -> impl Iterator<Item = &'a Path> {
    dir.ancestors().take_while(move |a| a.starts_with(root))
}

fn manifest(dir: &Path) -> Option<toml::Table> {
    std::fs::read_to_string(dir.join("Cargo.toml"))
        .ok()?
        .parse()
        .ok()
}

/// The edition cargo would give rustfmt for a file in `dir`: the nearest package's, inherited from the workspace if it says so.
fn edition(root: &Path, dir: &Path) -> String {
    let mut inherited = false;
    for at in upwards(root, dir) {
        let Some(table) = manifest(at) else { continue };
        if !inherited {
            if let Some(package) = table.get("package") {
                match package.get("edition") {
                    Some(toml::Value::String(e)) => return e.clone(),
                    Some(_) => inherited = true,
                    None => break,
                }
            }
        }
        let shared = table
            .get("workspace")
            .and_then(|w| w.get("package"))
            .and_then(|p| p.get("edition"))
            .and_then(|e| e.as_str());
        if let Some(e) = shared {
            return e.to_string();
        }
    }
    // rustfmt's and cargo's default
    "2015".to_string()
}

/// The settings file rustfmt would take for a file in `dir`, looked for no higher than the project.
fn settings(root: &Path, dir: &Path) -> Option<PathBuf> {
    upwards(root, dir).find_map(|at| {
        SETTINGS
            .iter()
            .map(|name| at.join(name))
            .find(|p| p.is_file())
    })
}

/// What rustfmt said about one file.
#[derive(Debug, PartialEq)]
enum Read {
    Same,
    Differs,
    Unparsed,
    Gap(String),
    Failed(ErrorKind, String),
}

fn judge(code: Option<i32>, stdout: &str, log: &str) -> Read {
    if log.contains("unstable features are only available in nightly") {
        return Read::Gap(format!(
            "the project's {TOOL} settings use options only a nightly {TOOL} applies, so this one cannot judge its layout"
        ));
    }
    if log.contains("failed to parse") && log.contains("toml") {
        return Read::Failed(
            ErrorKind::ConfigInvalid,
            format!("{TOOL}: {}", clean(log, 300)),
        );
    }
    match code {
        // with `--check -l` a file that would change is named on stdout, and the exit code is 0 for stdin
        Some(0 | 1) if stdout.trim() == DIFFERS => Read::Differs,
        Some(0) => Read::Same,
        Some(1) if log.contains("error") => Read::Unparsed,
        _ => Read::Failed(
            ErrorKind::ToolFailed,
            format!("{TOOL} ended with exit code {code:?}: {}", clean(log, 300)),
        ),
    }
}

fn arguments(edition: &str, config: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["--check", "-l", "--edition", edition, "--config-path"]
        .iter()
        .map(OsString::from)
        .collect();
    args.push(config.into());
    args
}

/// Judges `source` (which ends with a newline) with the settings file at `config`.
fn check(source: &str, edition: &str, config: &Path, limits: &Limits) -> Read {
    // cargo-style settings live in the user's home: without these two the rustup shim cannot find the toolchain
    let extra: Vec<(&str, String)> = ["CARGO_HOME", "RUSTUP_HOME"]
        .into_iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| (k, v)))
        .collect();
    let extra: Vec<(&str, &str)> = extra.iter().map(|(k, v)| (*k, v.as_str())).collect();
    // the runner writes the text and one newline after it
    let body = source.strip_suffix('\n').unwrap_or(source);
    match run_tool_feeding(
        Path::new(TOOL),
        |_| arguments(edition, config),
        limits,
        &[1],
        &extra,
        body,
    ) {
        Ok(run) => judge(run.exit_code(), &run.stdout(), run.log()),
        Err((kind, why)) => Read::Failed(kind, format!("{TOOL}: {why}")),
    }
}

fn to_finding(path: &str, project: &str, version: &str) -> Finding {
    let shown = clean(path, 200);
    Finding::new(
        RULE,
        Severity::Low,
        Confidence::High,
        project,
        format!("`{shown}` is not as {TOOL} would format it"),
        format!("{version} would change this file. Run `cargo fmt` and commit the result."),
    )
    .location(Location::new(path.to_string(), None))
    .subject(path.to_string())
    .positive_control(format!("{version} read `{shown}`"))
}

pub(super) fn run(request: &Request) -> Verdict {
    let root =
        std::path::absolute(&request.project_root).unwrap_or_else(|_| request.project_root.clone());
    let listing = match tracked_listing(&root) {
        Ok(listing) => listing,
        Err(why) => return Verdict::Unavailable(why),
    };
    let files: Vec<&str> = listing.split('\0').filter(|p| is_judged(p)).collect();
    if files.is_empty() {
        return Verdict::Unavailable(format!(
            "the repository has no tracked Rust file; {TOOL} judges Rust only"
        ));
    }
    let Some(version) = version() else {
        return Verdict::Unavailable(format!(
            "{TOOL} is not available: `rustup component add {TOOL}` installs it"
        ));
    };
    let scratch = match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(e) => {
            return Verdict::Failed(
                ErrorKind::Internal,
                format!("cannot make a scratch directory: {e}"),
            )
        }
    };
    let project = root
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    // each settings file of the project, copied once; `None` is the empty one
    let mut copies: BTreeMap<Option<PathBuf>, PathBuf> = BTreeMap::new();
    let mut findings = Vec::new();
    let mut unread = None;
    for path in files {
        let at = root.join(path);
        if !std::fs::symlink_metadata(&at).is_ok_and(|m| m.is_file()) {
            continue;
        }
        let Ok(source) = std::fs::read_to_string(&at) else {
            unread.get_or_insert(path);
            continue;
        };
        if source.is_empty() {
            continue;
        }
        if !source.ends_with('\n') {
            findings.push(to_finding(path, &project, &version));
            continue;
        }
        let dir = at.parent().unwrap_or(&root);
        let found = settings(&root, dir);
        let next = copies.len();
        let config = match copies.get(&found) {
            Some(copy) => copy.clone(),
            None => {
                let holder = scratch.path().join(next.to_string());
                let name = found
                    .as_deref()
                    .and_then(Path::file_name)
                    .map_or_else(|| "rustfmt.toml".into(), |n| n.to_os_string());
                let copy = holder.join(name);
                let written = std::fs::create_dir(&holder).and_then(|()| match &found {
                    Some(from) => std::fs::copy(from, &copy).map(|_| ()),
                    None => std::fs::write(&copy, ""),
                });
                if let Err(e) = written {
                    return Verdict::Failed(
                        ErrorKind::Internal,
                        format!("cannot copy the {TOOL} settings: {e}"),
                    );
                }
                copies.insert(found, copy.clone());
                copy
            }
        };
        match check(&source, &edition(&root, dir), &config, &request.limits) {
            Read::Same => {}
            Read::Differs => findings.push(to_finding(path, &project, &version)),
            Read::Unparsed => {
                unread.get_or_insert(path);
            }
            Read::Gap(why) => return Verdict::Unavailable(why),
            Read::Failed(kind, why) => return Verdict::Failed(kind, why),
        }
        if findings.len() > request.limits.max_findings {
            return Verdict::Failed(
                ErrorKind::LimitExceeded,
                format!(
                    "{TOOL}: more than {} files differ",
                    request.limits.max_findings
                ),
            );
        }
    }
    match unread {
        Some(path) if findings.is_empty() => Verdict::Unavailable(format!(
            "{version} could not read or parse `{}`, so the tree is not known to be formatted",
            clean(path, 200)
        )),
        _ => Verdict::Findings(findings),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_hand_written_rust_is_judged() {
        assert!(is_judged("src/a.rs"));
        assert!(is_judged("build.rs"));
        assert!(!is_judged("conformance/X/a.rs"));
        assert!(!is_judged("vendor/a/src/lib.rs"));
        assert!(!is_judged("src/a.ts"));
    }

    #[test]
    fn what_rustfmt_says_is_read() {
        assert_eq!(judge(Some(0), "<stdin>", ""), Read::Differs);
        assert_eq!(judge(Some(0), "", ""), Read::Same);
        // a file under #![rustfmt::skip] is echoed back
        assert_eq!(
            judge(Some(0), "#![rustfmt::skip]\nfn  f() {}", ""),
            Read::Same
        );
        assert_eq!(
            judge(Some(1), "", "error: unclosed delimiter"),
            Read::Unparsed
        );
        let nightly =
            "Warning: can't set `x`, unstable features are only available in nightly channel.";
        assert!(matches!(judge(Some(0), "", nightly), Read::Gap(_)));
        assert!(matches!(
            judge(Some(1), "", "The file `x/rustfmt.toml` failed to parse."),
            Read::Failed(ErrorKind::ConfigInvalid, _)
        ));
        assert!(matches!(judge(Some(2), "", ""), Read::Failed(..)));
    }

    #[test]
    fn the_edition_is_the_nearest_package_or_the_workspace_it_inherits() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let write = |at: &str, text: &str| {
            std::fs::create_dir_all(root.join(at)).unwrap();
            std::fs::write(root.join(at).join("Cargo.toml"), text).unwrap();
        };
        write("", "[workspace.package]\nedition = \"2024\"\n");
        write("a", "[package]\nname = \"a\"\nedition.workspace = true\n");
        write("b", "[package]\nname = \"b\"\nedition = \"2018\"\n");
        write("c", "[package]\nname = \"c\"\n");
        assert_eq!(edition(root, &root.join("a/src")), "2024");
        assert_eq!(edition(root, &root.join("b/src")), "2018");
        assert_eq!(edition(root, &root.join("c/src")), "2015");
    }
}
