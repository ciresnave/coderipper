// SPDX-License-Identifier: MIT OR Apache-2.0
//! WSP-003: internal library versions stay within the skew policy.
//!
//! **What this judges:** each `[[internal_library]]` entry of the repository's `.coderipper.toml` against the root `Cargo.lock`.
//! With `checkout` and `max_behind`, the releases (the `v<version>` tags of that checkout) newer than the version in use are
//! counted. With `retired`, depending on the library from that date on is reported. Pre-releases count only when the version in
//! use is itself a pre-release.
//!
//! **What it cannot see:** a release the checkout has not fetched (that hides a finding, never invents one), manifests of other
//! languages, and a dependency nobody declared.
//!
//! An entry that cannot be judged (no tags, a package the lock file does not have, a bad date) is a finding, never a pass.

use super::{RepoView, Verdict};
use crate::architecture::Date;
use crate::checks::version_consistency::compare_versions;
use crate::config::{InternalLibrary, FILE_NAME};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::cmp::Ordering;
use std::collections::BTreeSet;

const ID: &str = crate::rule_id::WSP_003;
const LOCK: &str = "Cargo.lock";

/// The release tags of the checkout an entry names, as version strings.
type Releases<'a> = dyn Fn(&str) -> Result<Vec<String>, String> + 'a;

pub(super) fn judge(view: &RepoView) -> Verdict {
    judge_with(view, Date::today(), &|checkout| {
        let root = view
            .root()
            .ok_or_else(|| "there is no directory to resolve the path from".to_string())?;
        tags(&root.join(checkout))
    })
}

fn tags(dir: &std::path::Path) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Err(format!("{} is not a directory", dir.display()));
    }
    // `--git-dir` keeps git from walking up to an enclosing repository and answering with its tags
    let git_dir = if dir.join(".git").exists() {
        ".git"
    } else {
        "."
    };
    let output = crate::conformance::git_command(dir)
        .args(["--git-dir", git_dir, "tag", "--list", "v*"])
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|tag| tag.trim().strip_prefix('v'))
        .filter(|v| v.starts_with(|c: char| c.is_ascii_digit()))
        .map(str::to_string)
        .collect())
}

/// Every version of `package` the lock file holds.
fn locked(lock: &toml::Table, package: &str) -> BTreeSet<String> {
    lock.get("package")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter(|p| p.get("name").and_then(toml::Value::as_str) == Some(package))
        .filter_map(|p| p.get("version").and_then(toml::Value::as_str))
        .map(str::to_string)
        .collect()
}

fn is_prerelease(version: &str) -> bool {
    version.split('+').next().unwrap_or(version).contains('-')
}

fn finding(
    severity: Severity,
    project: &str,
    file: &str,
    subject: &str,
    summary: String,
    detail: String,
) -> Finding {
    Finding::absence(
        ID,
        severity,
        Confidence::High,
        project,
        summary,
        detail,
        format!("read [[internal_library]] in {FILE_NAME} against {LOCK}"),
    )
    .location(Location::new(file, None))
    .subject(subject)
}

fn judge_with(view: &RepoView, today: Date, releases: &Releases) -> Verdict {
    let Some(text) = view.read(FILE_NAME) else {
        return Verdict::NotApplicable(format!("no {FILE_NAME} declares an [[internal_library]]"));
    };
    let entries = match crate::config::internal_libraries(&text) {
        Ok(entries) if entries.is_empty() => {
            return Verdict::NotApplicable(format!("{FILE_NAME} declares no [[internal_library]]"))
        }
        Ok(entries) => entries,
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let Some(lock) = view.read(LOCK) else {
        return Verdict::NotApplicable(format!(
            "no {LOCK} is tracked, so the versions in use are not known"
        ));
    };
    let lock: toml::Table = match toml::from_str(&lock) {
        Ok(lock) => lock,
        Err(e) => return Verdict::NotApplicable(format!("{LOCK} could not be parsed: {e}")),
    };
    let project = view.name();
    let mut seen = BTreeSet::new();
    let mut findings = Vec::new();
    for entry in &entries {
        let name = entry.package.as_str();
        let unusable = |why: String| {
            finding(
                Severity::Medium,
                project,
                FILE_NAME,
                name,
                format!("the [[internal_library]] entry for `{name}` cannot be judged: {why}"),
                "Correct or remove the entry; until then the policy it states is not being checked.".into(),
            )
        };
        if !seen.insert(name) {
            findings.push(unusable("the package is declared twice".into()));
            continue;
        }
        judge_entry(
            entry,
            &lock,
            today,
            releases,
            project,
            &mut findings,
            &unusable,
        );
    }
    Verdict::Findings(findings)
}

fn judge_entry(
    entry: &InternalLibrary,
    lock: &toml::Table,
    today: Date,
    releases: &Releases,
    project: &str,
    findings: &mut Vec<Finding>,
    unusable: &dyn Fn(String) -> Finding,
) {
    let name = entry.package.as_str();
    let used = locked(lock, name);
    if used.is_empty() {
        findings.push(unusable(format!("{LOCK} has no package of that name")));
        return;
    }
    let policy = match (&entry.checkout, entry.max_behind) {
        (Some(checkout), Some(max)) => Some((checkout, max)),
        (None, None) if entry.retired.is_some() => None,
        _ => {
            findings.push(unusable(
                "it needs `checkout` with `max_behind`, or `retired`".into(),
            ));
            return;
        }
    };
    if let Some(retired) = &entry.retired {
        match Date::parse(retired) {
            None => findings.push(unusable(format!(
                "`retired = \"{retired}\"` is not a YYYY-MM-DD date"
            ))),
            Some(date) if date <= today => findings.push(finding(
                Severity::High,
                project,
                LOCK,
                name,
                format!("`{name}` was retired on {date} and is still depended on"),
                format!("Move off it. The entry says: {}", entry.reason),
            )),
            Some(_) => {}
        }
    }
    let Some((checkout, max)) = policy else {
        return;
    };
    let all = match releases(checkout) {
        Ok(all) if all.is_empty() => {
            findings.push(unusable(format!("`{checkout}` has no v<version> tag")));
            return;
        }
        Ok(all) => all,
        Err(e) => {
            findings.push(unusable(format!(
                "the tags of `{checkout}` could not be read: {e}"
            )));
            return;
        }
    };
    for version in used {
        let newer: Vec<&String> = all
            .iter()
            .filter(|r| is_prerelease(&version) || !is_prerelease(r))
            .filter(|r| compare_versions(r, &version) == Ordering::Greater)
            .collect();
        if newer.len() <= max {
            continue;
        }
        let newest = newer
            .iter()
            .max_by(|a, b| compare_versions(a, b))
            .map_or("", |v| v.as_str());
        findings.push(finding(
            Severity::Medium,
            project,
            LOCK,
            name,
            format!(
                "`{name}` {version} is {} releases behind {newest}; the policy allows {max}",
                newer.len()
            ),
            format!("Upgrade it. The releases were read from the tags of `{checkout}`."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCKFILE: &str = "[[package]]\nname = \"ours\"\nversion = \"0.2.0\"\n";

    fn summaries(config: &str, tags: &[&str]) -> Vec<String> {
        let view = RepoView::from_files(&[(FILE_NAME, config), (LOCK, LOCKFILE)]);
        let today = Date::parse("2026-06-15").unwrap();
        let releases = |_: &str| Ok(tags.iter().map(|t| (*t).to_string()).collect());
        match judge_with(&view, today, &releases) {
            Verdict::Findings(f) => f.into_iter().map(|f| f.summary).collect(),
            Verdict::Noted(..) => panic!("no notes expected"),
            Verdict::NotApplicable(why) => panic!("not applicable: {why}"),
        }
    }

    fn skew(max: usize) -> String {
        format!("[[internal_library]]\npackage = \"ours\"\ncheckout = \"../ours\"\nmax_behind = {max}\nreason = \"r\"\n")
    }

    #[test]
    fn more_releases_behind_than_allowed_is_reported_with_the_newest() {
        let got = summaries(&skew(1), &["0.1.0", "0.2.0", "0.3.0", "0.10.0"]);
        assert_eq!(
            got,
            ["`ours` 0.2.0 is 2 releases behind 0.10.0; the policy allows 1"]
        );
    }

    #[test]
    fn exactly_the_allowed_number_behind_is_clean() {
        assert!(summaries(&skew(2), &["0.2.0", "0.3.0", "0.4.0"]).is_empty());
    }

    #[test]
    fn a_prerelease_does_not_count_against_a_release() {
        assert!(summaries(&skew(0), &["0.2.0", "0.3.0-rc.1"]).is_empty());
    }

    #[test]
    fn retired_counts_from_its_date_and_not_before() {
        let retired = |d: &str| {
            format!("[[internal_library]]\npackage = \"ours\"\nretired = \"{d}\"\nreason = \"r\"\n")
        };
        assert_eq!(summaries(&retired("2026-06-15"), &[]).len(), 1);
        assert!(summaries(&retired("2026-06-16"), &[]).is_empty());
    }

    #[test]
    fn an_entry_that_cannot_be_judged_is_a_finding() {
        for config in [
            skew(1).replace("\"ours\"\ncheckout", "\"absent\"\ncheckout"),
            skew(1).replace("max_behind = 1\n", ""),
            format!("{}{}", skew(9), skew(9)),
            "[[internal_library]]\npackage = \"ours\"\nretired = \"soon\"\nreason = \"r\"\n".into(),
        ] {
            let got = summaries(&config, &["0.2.0"]);
            assert_eq!(got.len(), 1, "{config}: {got:?}");
            assert!(got[0].contains("cannot be judged"), "{got:?}");
        }
        // no tags at all
        assert!(summaries(&skew(1), &[])[0].contains("no v<version> tag"));
    }
}
