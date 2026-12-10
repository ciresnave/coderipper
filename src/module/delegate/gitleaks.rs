// SPDX-License-Identifier: MIT OR Apache-2.0
//! SEC-002 (no committed secrets), delegated to [gitleaks](https://github.com/gitleaks/gitleaks) (MIT).
//!
//! **What this judges:** gitleaks scans the repository's whole git history (`gitleaks git`), so a secret that was committed and
//! later deleted is still reported: it stays readable to anyone with a clone. What it matches is gitleaks' own rule set at the
//! version the lock pins; a secret in a format that rule set does not know is not seen, and the rule says nothing about secrets
//! outside git (an untracked `.env`, a build log).
//!
//! **What is read:** gitleaks' JSON report, written to a file in a scratch directory, with the secrets redacted by gitleaks itself
//! (`--redact`): the value of a secret is never read into CodeRipper, so it cannot reach a finding, a log or the JSON output.
//! gitleaks' exit code is not the verdict (`--exit-code 0`; a non-zero exit is a failure of the tool).
//!
//! **The mapping record:** every gitleaks `RuleID` becomes a SEC-002 finding at `File`:`StartLine`, subject the file, severity
//! `Critical` (the rule's record says Critical: a committed credential is exploitable by anyone who can read the repository; under
//! OPS-006 it stays `High`, that rule's own severity). Confidence is capped at `Medium`
//! until this module's own fixtures say more (design section 7), and is `Low` for the generic rule, which matches by entropy
//! near a name and is the one that fires on non-secrets.

use super::gitleaks_waivers::{self, Waiver};
use super::{resolve, run_tool_with_env, Resolved, Verdict};
use crate::architecture::Date;
use crate::finding::{Confidence, Finding, Location, Severity};
use crate::module::{ErrorKind, Request};
use crate::tools::ToolEnv;
use serde::Deserialize;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The catalog rule this evidences.
pub(super) const RULE: &str = crate::rule_id::SEC_002;
/// The second rule this tool evidences: secrets in files that are configuration.
pub(super) const OPS_RULE: &str = crate::rule_id::OPS_006;
/// The tool's name in the lock.
pub(super) const TOOL: &str = "gitleaks";

/// The mapping from gitleaks' `RuleID` to what is reported. A `RuleID` not in this table gets [`DEFAULT_CONFIDENCE`].
const CONFIDENCE: &[(&str, Confidence)] = &[("generic-api-key", Confidence::Low)];
const DEFAULT_CONFIDENCE: Confidence = Confidence::Medium;

/// One entry of gitleaks' JSON report (only the fields used; the redacted `Secret` and `Match` are deliberately not read).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct Leak {
    #[serde(rename = "RuleID")]
    pub(super) rule_id: String,
    #[serde(default)]
    pub(super) description: String,
    pub(super) file: String,
    #[serde(default)]
    pub(super) start_line: u32,
    #[serde(default)]
    pub(super) commit: String,
}

impl gitleaks_waivers::Reported for Leak {
    fn commit(&self) -> &str {
        &self.commit
    }
    fn file(&self) -> String {
        self.file.replace('\\', "/")
    }
    fn rule(&self) -> &str {
        &self.rule_id
    }
    fn line(&self) -> u32 {
        self.start_line
    }
}

/// Reads gitleaks' JSON report. Anything but a JSON array of leaks is unreadable; an empty array is a clean scan.
fn parse_report(text: &str) -> Result<Vec<Leak>, String> {
    serde_json::from_str::<Vec<Leak>>(text).map_err(|e| {
        format!(
            "the report is not a JSON array of gitleaks findings ({e}): {}",
            crate::redact::scrub(text)
                .chars()
                .take(200)
                .collect::<String>()
        )
    })
}

/// The finding for one leak.
fn to_finding(leak: &Leak, project: &str) -> Finding {
    let file = leak.file.replace('\\', "/");
    let confidence = CONFIDENCE
        .iter()
        .find(|(id, _)| *id == leak.rule_id)
        .map_or(DEFAULT_CONFIDENCE, |(_, c)| *c);
    let short: String = leak.commit.chars().take(8).collect();
    let line = (leak.start_line > 0).then_some(leak.start_line);
    let finding = Finding::new(
        RULE,
        Severity::Critical,
        confidence,
        project,
        format!("a committed secret (gitleaks rule {})", leak.rule_id),
        format!(
            "gitleaks rule {} matched at {file}{} in commit {short}: {} The value is redacted on purpose. A secret in history stays \
             readable to anyone with a clone, so revoke and replace it first; rewriting history comes second.",
            leak.rule_id,
            line.map_or(String::new(), |l| format!(":{l}")),
            if leak.description.is_empty() {
                "a secret."
            } else {
                leak.description.as_str()
            },
        ),
    )
    .location(Location::new(file.clone(), line))
    .subject(file.clone());
    // The summary is built from the rule id, which could in principle contain a whole word the host reads as an absence claim;
    // such a finding carries a control rather than being dropped.
    match finding.clone().validate() {
        Ok(f) => f,
        Err(_) => finding.positive_control(format!(
            "gitleaks scanned the history and reported rule {} at {file} in commit {short}",
            leak.rule_id
        )),
    }
}

/// Finishes a finding built from a rule id or a waiver's text: the summary could in principle contain a whole word the host reads as an
/// absence claim, and such a finding carries a control rather than being dropped.
fn finish(finding: Finding, control: String) -> Finding {
    match finding.clone().validate() {
        Ok(f) => f,
        Err(_) => finding.positive_control(control),
    }
}

/// A leak a live reviewed waiver names: `Info`, visible, never gating (the scan found it; a review judged it not a secret).
fn waived_finding(leak: &Leak, waiver: &Waiver, project: &str) -> Finding {
    let file = leak.file.replace('\\', "/");
    let line = (leak.start_line > 0).then_some(leak.start_line);
    let finding = Finding::new(
        RULE,
        Severity::Info,
        Confidence::High,
        project,
        format!("a secret-scan finding waived after review (gitleaks rule {})", leak.rule_id),
        format!(
            "gitleaks rule {} matched at {file}:{} in commit {}, and CodeRipper's own waiver list names that exact finding ({}). It is \
             reported so the run says what it accepted; it does not gate.",
            leak.rule_id,
            leak.start_line,
            waiver.commit.chars().take(8).collect::<String>(),
            waiver.reason(),
        ),
    )
    .location(Location::new(file.clone(), line))
    .subject(file.clone());
    finish(
        finding,
        format!(
            "gitleaks reported rule {} at {file} and a waiver names it",
            leak.rule_id
        ),
    )
}

/// A leak whose waiver has expired: `Medium`, and the message says so. History cannot change, so the way out is a new reviewed entry.
fn expired_finding(leak: &Leak, waiver: &Waiver, project: &str) -> Finding {
    let file = leak.file.replace('\\', "/");
    let line = (leak.start_line > 0).then_some(leak.start_line);
    let finding = Finding::new(
        RULE,
        Severity::Medium,
        Confidence::High,
        project,
        format!("waiver expired for a secret-scan finding (gitleaks rule {})", leak.rule_id),
        format!(
            "gitleaks rule {} matched at {file}:{} in commit {}. The waiver for it expired on {} ({}). It needs a new review: a \
             change to `waivers/secrets.toml` in CodeRipper that renews `reviewed` and `evidence`.",
            leak.rule_id,
            leak.start_line,
            waiver.commit.chars().take(8).collect::<String>(),
            waiver.expires,
            waiver.reason(),
        ),
    )
    .location(Location::new(file.clone(), line))
    .subject(file.clone());
    finish(
        finding,
        format!(
            "gitleaks reported rule {} at {file} and its waiver has expired",
            leak.rule_id
        ),
    )
}

/// A live waiver whose commit is in the history but which names no finding any more: `Medium`, so the list cannot rot silently.
fn stale_finding(waiver: &Waiver, project: &str) -> Finding {
    let line = (waiver.line > 0).then_some(waiver.line);
    let finding = Finding::new(
        RULE,
        Severity::Medium,
        Confidence::High,
        project,
        format!("a secret-scan waiver names a finding that no longer exists (gitleaks rule {})", waiver.rule),
        format!(
            "the waiver {} ({}) names a commit that is in this history, but gitleaks no longer reports that finding. Remove the entry \
             from `waivers/secrets.toml` in CodeRipper (or update it if the rule or line moved after a gitleaks upgrade).",
            waiver.fingerprint(),
            waiver.reason(),
        ),
    )
    .location(Location::new(waiver.file.clone(), line))
    .subject(waiver.file.clone());
    finish(
        finding,
        format!(
            "the scan read the history that holds commit {} and found nothing at {}",
            waiver.commit, waiver.file
        ),
    )
}

/// The configuration gitleaks is run with, written to the scratch directory: its default rules and nothing the analysed repository
/// supplies. (Left alone, gitleaks reads `.gitleaks.toml` and `.gitleaksignore` from the repository it scans, so the project could
/// silence its own findings; the project's way to suppress a finding is the `.coderipper.toml` allowlist, which is visible.)
///
/// One precision exception (issue #394): `vault-service-token` is `s.` and 24 letters or digits, which is also a Rust field access
/// on a closure parameter `s` with a 24-character camelCase field (Vulkan's `storageBuffer16BitAccess`). Such a match is not reported,
/// only in a `.rs` file and only when every capital starts a word of three or more letters; a random token almost never has that
/// shape.
const CONFIG: &str = r#"[extend]
useDefault = true

[[rules]]
id = "vault-service-token"
[[rules.allowlists]]
condition = "AND"
regexTarget = "secret"
paths = ['''\.rs$''']
regexes = ['''^s\.[a-z]+(?:[0-9]{0,3}[A-Z][a-z]{2,})+$''']
"#;

/// `core.longpaths=true` for the `git` gitleaks runs, through git's environment configuration (not the repository's or the user's
/// config). Without it Windows git warns "Filename too long" for every directory of a tracked path past 260 characters, gitleaks logs
/// each warning as an error and stops reading, and the rule could only be reported as a failure. Reading the object database needs
/// no file-system path, so the setting changes what git says, not what it reads.
const GIT_LONG_PATHS: &[(&str, &str)] = &[
    ("GIT_CONFIG_COUNT", "1"),
    ("GIT_CONFIG_KEY_0", "core.longpaths"),
    ("GIT_CONFIG_VALUE_0", "true"),
];

/// The arguments of the scan: history of the repository at `repo`, the report and the configuration in `scratch`, secrets
/// redacted, exit code not the verdict, and no `gitleaks:allow` comment, `.gitleaksignore` or `.gitleaks.toml` of the repository
/// honoured. The source is last and must be absolute (the tool runs in `scratch`, and an absolute path cannot be read as a flag). It
/// is the repository's **git directory**, not its working tree: gitleaks looks for `.gitleaksignore` in the source it is given
/// whatever `--gitleaks-ignore-path` says, and a `.git` directory holds no committed file.
fn scan_args(git_dir: &Path, scratch: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "git",
        "--no-banner",
        "--no-color",
        "--redact",
        "--exit-code",
        "0",
        "--ignore-gitleaks-allow",
        "--report-format",
        "json",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    for (flag, file) in [
        ("--report-path", "report.json"),
        ("--config", "config.toml"),
        ("--gitleaks-ignore-path", "gitleaksignore"),
    ] {
        args.push(flag.into());
        args.push(scratch.join(file).into());
    }
    args.push(git_dir.into());
    args
}

pub(super) fn run(env: &ToolEnv, request: &Request) -> Verdict {
    let program = match resolve(env, TOOL) {
        Resolved::Ready(path) => path,
        Resolved::Unavailable(why) => {
            return Verdict::Unavailable(format!("{TOOL} is not available: {why}"))
        }
        Resolved::Failed(kind, why) => return Verdict::Failed(kind, why),
    };
    scan_with(&program, scan_args, request)
}

/// Whether `path` is a configuration file: the formats and names a program is set up with (`app.yaml`, `settings.ini`, a dotenv
/// file, `application.properties`, `docker-compose.yml`), by extension or name. Source code, documents and lockfiles are not: a
/// secret in them is `SEC-002`'s, not this rule's.
fn is_config_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    if name == ".env" || name.starts_with(".env.") || name.ends_with(".env") {
        return true;
    }
    if name.starts_with("docker-compose") {
        return true;
    }
    if name.ends_with("lock.json") {
        return false;
    }
    let Some((_, ext)) = name.rsplit_once('.') else {
        return false;
    };
    matches!(
        ext,
        "yml"
            | "yaml"
            | "toml"
            | "ini"
            | "cfg"
            | "conf"
            | "config"
            | "properties"
            | "tfvars"
            | "xml"
            | "json"
    )
}

/// `OPS-006`: what the secret scan found in configuration files, under this rule's id. It is the same scan as `SEC-002` (the
/// whole history, the tool's default rules), narrowed to the files above; a secret in source code or a document is not reported
/// here. No detection of its own.
pub(super) fn run_config(env: &ToolEnv, request: &Request) -> Verdict {
    match run(env, request) {
        Verdict::Findings(found) => Verdict::Findings(
            found
                .into_iter()
                .filter(|f| f.location.as_ref().is_some_and(|l| is_config_file(&l.file)))
                .map(|mut f| {
                    f.check_id = OPS_RULE.to_string();
                    if f.severity == Severity::Critical {
                        f.severity = Severity::High;
                    }
                    f.summary = f.summary.replacen(
                        "a committed secret",
                        "a committed secret in a configuration file",
                        1,
                    );
                    f
                })
                .collect(),
        ),
        other => other,
    }
}

/// `git <args>` in `dir`: its output when it succeeded (only the line ending is trimmed: a path may begin with a space).
/// Whether `sha` is a commit the history scan reads: reachable from a ref (what `gitleaks git` walks, `git log --all`) or from `HEAD`.
/// An object that is merely present (left over after a branch was pruned, not yet collected) is not scanned, so a waiver for it is not
/// stale.
fn commit_is_scanned(repo: &Path, sha: &str) -> bool {
    let commit = format!("{sha}^{{commit}}");
    if git_output(repo, &["cat-file", "-e", &commit]).is_none() {
        return false;
    }
    let on_a_ref = git_output(repo, &["for-each-ref", "--count=1", "--contains", sha])
        .is_some_and(|refs| !refs.is_empty());
    on_a_ref || git_output(repo, &["merge-base", "--is-ancestor", sha, "HEAD"]).is_some()
}

fn git_output(dir: &Path, args: &[&str]) -> Option<String> {
    crate::conformance::git_command(dir)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim_end_matches(['\n', '\r'])
                .to_string()
        })
}

/// What gitleaks' log says about whether it really read the history, or `None` when it did.
///
/// gitleaks exits 0 with an empty report when the `git` it runs fails (a repository git calls unsafe, say): `ERR` lines and
/// "0 commits scanned". That is a scan that did not happen, and must not read as a clean rule. The log is not the verdict, only a
/// check on it: it can turn "nothing found" into a failure, never the reverse. `expected` is the number of commits in the repository.
fn log_problem(log: &str, expected: usize) -> Option<String> {
    if let Some(line) = log.lines().find(|l| l.contains(" ERR ")) {
        return Some(format!("it logged an error: {}", line.trim()));
    }
    let scanned = log.lines().find_map(|l| {
        let (before, _) = l.split_once(" commits scanned")?;
        before.rsplit(' ').next()?.parse::<usize>().ok()
    });
    match scanned {
        None => Some("its log does not say how many commits it scanned".to_string()),
        Some(0) if expected > 0 => Some(format!(
            "it scanned 0 commits of the {expected} in the repository"
        )),
        Some(_) => None,
    }
}

/// Runs `program` with the arguments `args(repo, scratch)` builds, and reads the JSON report it was told to write at
/// `scratch/report.json`. (The arguments are a parameter so a test can stand in a program that misbehaves; the tool is always run
/// with [`scan_args`].)
pub(super) fn scan_with(
    program: &Path,
    args: fn(&Path, &Path) -> Vec<OsString>,
    request: &Request,
) -> Verdict {
    // The tool runs in a scratch directory, so a relative project path would be read from the wrong place and scan nothing.
    let repo =
        std::path::absolute(&request.project_root).unwrap_or_else(|_| request.project_root.clone());
    // gitleaks scans an empty history, and says so only in its log, when there is none: that must not read as a clean rule.
    if git_output(&repo, &["rev-parse", "--verify", "HEAD"]).is_none() {
        return Verdict::Failed(
            ErrorKind::ToolFailed,
            format!(
                "{} is not a git repository with a commit; {RULE} reads its history",
                repo.display()
            ),
        );
    }
    let Some(git_dir) = git_output(&repo, &["rev-parse", "--absolute-git-dir"]) else {
        return Verdict::Failed(
            ErrorKind::ToolFailed,
            format!("cannot find the git directory of {}", repo.display()),
        );
    };
    let git_dir = PathBuf::from(git_dir);
    let run = match run_tool_with_env(
        program,
        |scratch| {
            // a failure to write these surfaces as the tool failing to start with them
            let _ = std::fs::write(scratch.join("config.toml"), CONFIG);
            let _ = std::fs::write(scratch.join("gitleaksignore"), "");
            args(&git_dir, scratch)
        },
        &request.limits,
        &[],
        GIT_LONG_PATHS,
    ) {
        Ok(run) => run,
        Err((kind, detail)) => return Verdict::Failed(kind, format!("{TOOL}: {detail}")),
    };
    let report = run.scratch().join("report.json");
    let text = match std::fs::read(&report) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) => {
            return Verdict::Failed(
                ErrorKind::ToolOutputUnreadable,
                format!("{TOOL} wrote no report ({e})"),
            )
        }
    };
    let leaks = match parse_report(&text) {
        Ok(leaks) => leaks,
        Err(why) => {
            return Verdict::Failed(ErrorKind::ToolOutputUnreadable, format!("{TOOL}: {why}"))
        }
    };
    let expected = git_output(&repo, &["rev-list", "--all", "--count"])
        .and_then(|n| n.trim().parse::<usize>().ok())
        .unwrap_or(1);
    if let Some(why) = log_problem(run.log(), expected) {
        return Verdict::Failed(
            ErrorKind::ToolFailed,
            format!("{TOOL} did not read the history ({why}); its report says nothing"),
        );
    }
    if leaks.len() > request.limits.max_findings {
        return Verdict::Failed(
            ErrorKind::LimitExceeded,
            format!(
                "{TOOL} reported {} findings, past the limit of {}",
                leaks.len(),
                request.limits.max_findings
            ),
        );
    }
    // CodeRipper's own reviewed waivers, matched on the file as gitleaks names it (from the repository root), before the project's
    // prefix is applied.
    let waivers = match gitleaks_waivers::load() {
        Ok(w) => w,
        Err(why) => return Verdict::Failed(ErrorKind::ToolFailed, format!("{TOOL}: {why}")),
    };
    let repo_id = crate::github::origin_url(&repo)
        .ok()
        .and_then(|url| crate::github::parse_github_remote(&url))
        .map(|r| format!("{}/{}", r.owner, r.name));
    let mut applied =
        gitleaks_waivers::apply(&waivers, repo_id.as_deref(), leaks, Date::today(), |sha| {
            commit_is_scanned(&repo, sha)
        });
    // gitleaks scans the whole repository whatever directory it is given, and names files from the repository root. A project in a
    // subdirectory keeps the leaks under it, named relative to it, so a finding's location and the allowlist agree with the project.
    let prefix = git_output(&repo, &["rev-parse", "--show-prefix"]).unwrap_or_default();
    if !prefix.is_empty() {
        let under = |file: &str| {
            file.replace('\\', "/")
                .strip_prefix(prefix.as_str())
                .map(str::to_string)
        };
        let rebase = |mut leak: Leak| {
            leak.file = under(&leak.file)?;
            Some(leak)
        };
        applied.open = applied.open.into_iter().filter_map(rebase).collect();
        applied.waived = applied
            .waived
            .into_iter()
            .filter_map(|(l, w)| Some((rebase(l)?, w)))
            .collect();
        applied.expired = applied
            .expired
            .into_iter()
            .filter_map(|(l, w)| Some((rebase(l)?, w)))
            .collect();
        applied.stale = applied
            .stale
            .into_iter()
            .filter_map(|mut w| {
                w.file = under(&w.file)?;
                Some(w)
            })
            .collect();
    }
    let project = repo
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let nothing = applied.open.is_empty()
        && applied.waived.is_empty()
        && applied.expired.is_empty()
        && applied.stale.is_empty();
    // A shallow clone (CI's default checkout) holds only the commits it fetched: an empty report there is about those commits, not
    // about the history, so it must not read as a clean rule. Findings, if there are any, are true whatever else is hidden.
    if nothing
        && git_output(&repo, &["rev-parse", "--is-shallow-repository"]).as_deref() == Some("true")
    {
        return Verdict::Unavailable(
            "the repository is a shallow clone, so gitleaks saw only the commits that were fetched and an empty report says nothing \
             about the rest of the history; fetch all of it (git fetch --unshallow) to check this rule"
                .into(),
        );
    }
    let mut findings: Vec<Finding> = applied
        .open
        .iter()
        .map(|l| to_finding(l, &project))
        .collect();
    findings.extend(
        applied
            .waived
            .iter()
            .map(|(l, w)| waived_finding(l, w, &project)),
    );
    findings.extend(
        applied
            .expired
            .iter()
            .map(|(l, w)| expired_finding(l, w, &project)),
    );
    findings.extend(applied.stale.iter().map(|w| stale_finding(w, &project)));
    Verdict::Findings(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs git in `dir`, panics when it fails.
    fn git(dir: &Path, args: &[&str]) {
        let _stdout = git_out(dir, args);
    }

    /// Runs git in `dir` and returns its trimmed stdout, panics when it fails.
    fn git_out(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .current_dir(dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn a_commit_left_over_after_its_branch_was_deleted_is_not_scanned() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        git(d, &["init", "-q", "-b", "main"]);
        git(d, &["commit", "-q", "--allow-empty", "-m", "on main"]);
        let on_main = git_out(d, &["rev-parse", "HEAD"]);
        git(d, &["checkout", "-q", "-b", "side"]);
        git(d, &["commit", "-q", "--allow-empty", "-m", "on side"]);
        let on_side = git_out(d, &["rev-parse", "HEAD"]);
        git(d, &["checkout", "-q", "main"]);
        // control: both are scanned while the branch exists
        assert!(commit_is_scanned(d, &on_main));
        assert!(commit_is_scanned(d, &on_side));
        git(d, &["branch", "-D", "side"]);
        // the object is still in the store, but no ref reaches it, so gitleaks does not read it
        git(d, &["cat-file", "-e", &on_side]);
        assert!(commit_is_scanned(d, &on_main));
        assert!(!commit_is_scanned(d, &on_side));
        assert!(!commit_is_scanned(
            d,
            "0000000000000000000000000000000000000000"
        ));
    }

    #[test]
    fn only_configuration_files_are_this_rules() {
        for yes in [
            "config/app.yaml",
            "prod.env",
            "settings.ini",
            "application.properties",
            "docker-compose.yml",
            "deploy/values.json",
            "terraform.tfvars",
        ] {
            assert!(is_config_file(yes), "{yes}");
        }
        for no in [
            "src/main.rs",
            "README.md",
            "Cargo.lock",
            "package-lock.json",
            "notes.txt",
            "scripts/run.sh",
        ] {
            assert!(!is_config_file(no), "{no}");
        }
    }

    /// What gitleaks 8.30.1 wrote for a one-commit repository holding `vendor_api_key = "..."` (measured 2026-10-09 with `--redact`).
    const REPORT: &str = r#"[
 {
  "RuleID": "generic-api-key",
  "Description": "Detected a Generic API Key, potentially exposing access to various services and sensitive operations.",
  "StartLine": 1,
  "EndLine": 1,
  "StartColumn": 1,
  "EndColumn": 50,
  "Match": "vendor_api_key = \"REDACTED\"",
  "Secret": "REDACTED",
  "File": "settings.cfg",
  "SymlinkFile": "",
  "Commit": "2fdc11483a2424d4bd488334c15eb3221d521abf",
  "Entropy": 5.121928,
  "Author": "t",
  "Email": "a@b.c",
  "Date": "2026-10-09T08:11:14Z",
  "Message": "init",
  "Tags": [],
  "Fingerprint": "2fdc11483a2424d4bd488334c15eb3221d521abf:settings.cfg:generic-api-key:1"
 }
]"#;

    #[test]
    fn the_real_report_shape_maps_to_a_sec_002_finding_at_the_leak() {
        let leaks = parse_report(REPORT).unwrap();
        assert_eq!(leaks.len(), 1);
        let f = to_finding(&leaks[0], "demo");
        assert_eq!(f.check_id, "SEC-002");
        assert_eq!(f.severity, Severity::Critical);
        assert_eq!(
            f.confidence,
            Confidence::Low,
            "the generic rule is the noisy one"
        );
        assert_eq!(f.project, "demo");
        let location = f.location.as_ref().unwrap();
        assert_eq!(
            (location.file.as_str(), location.line),
            ("settings.cfg", Some(1))
        );
        assert_eq!(f.subject.as_deref(), Some("settings.cfg"));
        assert_eq!(
            f.summary,
            "a committed secret (gitleaks rule generic-api-key)"
        );
        assert!(f.detail.contains("2fdc1148"), "{}", f.detail);
        assert!(f.clone().validate().is_ok());
    }

    #[test]
    fn a_specific_rule_is_medium_confidence_and_the_secret_never_appears() {
        // Joined at run time so the source holds no key-shaped literal for a scanner to read.
        let secret = ["AKIA", "REALLOOKINGVALUE"].concat();
        let text = REPORT
            .replace("generic-api-key", "aws-access-token")
            .replace("REDACTED", &secret);
        let leaks = parse_report(&text).unwrap();
        let f = to_finding(&leaks[0], "demo");
        assert_eq!(f.confidence, Confidence::Medium);
        let all = format!("{f:?}");
        assert!(
            !all.contains(&secret),
            "the secret was read into a finding: {all}"
        );
    }

    #[test]
    fn a_rule_id_with_an_absence_word_still_makes_a_valid_finding_with_a_control() {
        let mut leaks = parse_report(REPORT).unwrap();
        leaks[0].rule_id = "none".into(); // a whole word: the host would read the summary as an absence claim
        let f = to_finding(&leaks[0], "demo");
        assert!(f.positive_control.is_some());
        assert!(f.validate().is_ok());
    }

    #[test]
    fn the_scan_ignores_whatever_the_repository_says_about_itself() {
        let args: Vec<String> = scan_args(Path::new("/abs/repo/.git"), Path::new("/scratch"))
            .iter()
            .map(|a| a.to_string_lossy().replace('\\', "/"))
            .collect();
        let has = |flag: &str| args.iter().any(|a| a == flag);
        assert!(has("--redact"), "{args:?}");
        assert!(has("--ignore-gitleaks-allow"), "{args:?}");
        assert!(has("--config") && has("--gitleaks-ignore-path"), "{args:?}");
        let after = |flag: &str| args[args.iter().position(|a| a == flag).unwrap() + 1].clone();
        assert_eq!(after("--exit-code"), "0");
        assert_eq!(after("--config"), "/scratch/config.toml");
        assert_eq!(after("--gitleaks-ignore-path"), "/scratch/gitleaksignore");
        assert_eq!(args.last().map(String::as_str), Some("/abs/repo/.git"));
        assert_eq!(args[0], "git");
    }

    #[test]
    fn a_log_that_shows_the_history_was_not_read_is_a_failure_not_a_clean_scan() {
        // measured with gitleaks 8.30.1: a healthy scan, and git failing inside gitleaks (exit code 0, report `[]`)
        let healthy = "2:07AM INF 2 commits scanned.\n2:07AM INF scanned ~214 bytes (214 bytes) in 556ms\n2:07AM INF no leaks found\n";
        let unsafe_repo = "2:07AM ERR [git] fatal: detected dubious ownership in repository at 'C:/x'\n2:07AM ERR error=\"stderr is not empty\"\n2:07AM INF 0 commits scanned.\n2:07AM INF no leaks found\n";
        let nothing_scanned = "2:07AM INF 0 commits scanned.\n2:07AM INF no leaks found\n";
        assert_eq!(log_problem(healthy, 2), None);
        assert!(log_problem(unsafe_repo, 2)
            .unwrap()
            .contains("dubious ownership"));
        assert!(log_problem(nothing_scanned, 2)
            .unwrap()
            .contains("0 commits"));
        assert!(log_problem("", 2).unwrap().contains("does not say"));
        assert!(log_problem("garbage", 2).is_some());
    }

    #[test]
    fn windows_separators_in_a_path_become_slashes() {
        let mut leaks = parse_report(REPORT).unwrap();
        leaks[0].file = r"conf\prod\settings.cfg".into();
        let f = to_finding(&leaks[0], "demo");
        assert_eq!(f.location.unwrap().file, "conf/prod/settings.cfg");
    }

    #[test]
    fn an_empty_array_is_a_clean_scan_and_anything_else_is_unreadable() {
        assert_eq!(parse_report("[]").unwrap().len(), 0);
        for bad in ["", "null", "{}", "not json", r#"[{"File":"a"}]"#, "[1]"] {
            assert!(
                parse_report(bad).is_err(),
                "{bad:?} must be unreadable, not clean"
            );
        }
    }
}
