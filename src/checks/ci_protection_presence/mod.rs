// SPDX-License-Identifier: MIT OR Apache-2.0
//! CI/protection-presence check (project scope, NETWORK): does the repository's default branch enforce
//! required status checks?
//!
//! Rule record: `ci-protection-presence` in `rules/wsp.toml` (the rule catalog). Background in `docs/rules/wsp.md`; there is no knowledge-base rule; the closest context is SUP-008 and GOV-008.
//!
//! CireSnave's standing rule: every repo gets CI, and branch protection that REQUIRES it. This reads
//! GitHub's branch-protection settings for the repository `origin` points at and reports a default
//! branch that enforces nothing.
//!
//! **Never `.protected`.** GitHub's `protected: true` is true for a branch whose only rule is, say,
//! "no force pushes", and for branches that require zero status checks: it reads `true` on branches
//! that enforce nothing. What counts is `protection.required_status_checks`: its `enforcement_level`
//! (`off` / `non_admins` / `everyone`) and how many `contexts` it requires. A finding when the level is
//! `off` or no context is required; `non_admins` (admins may bypass) and `everyone` both pass. A repository
//! RULESET that requires checks (GitHub's newer mechanism, which needs no classic protection) also passes, so
//! a branch is only called unprotected after `rules/branches/<branch>` has been read too.
//!
//! Network tier: it runs under `coderipper sweep` or `coderipper check ci-protection-presence`, never in
//! `fast`. Reads only (`gh api` GETs), as whichever account `gh` has active; it never switches accounts.
//!
//! **Settings audit (0.9.27).** Beside the required-checks question, one `Medium` finding per repository setting that differs from
//! CireSnave's (6.5; CLAUDE.md 3 and 4): `allow_squash_merge` on, `allow_merge_commit` and `allow_rebase_merge` off,
//! `delete_branch_on_merge` on (all from `repos/<slug>`), and, when classic protection is enabled, `enforce_admins` OFF (admins keep
//! a bypass, 2026-09-18), `allow_force_pushes` off and `allow_deletions` off (from `branches/<branch>/protection`). A branch governed
//! only by rulesets gets the repository-level audit alone, plus (0.9.41) one `Medium` finding when no active rule is of type
//! `non_fast_forward` (force-push) or `deletion`. These fields need admin on the repository: an answer that omits one is an
//! error. A **fork** is excluded from everything here (6.5: forks he has not taken over are not his): one `Info` finding says so.
//!
//! **A check that cannot see must not report clean.** No `origin`, an origin that is not GitHub, an API
//! failure, or a reply that omits the `protection` object (GitHub hides it from tokens without push
//! access to a private repo) is an error. The two honest non-findings, each an `Info` finding saying so: an
//! archived repository, and one with no commits yet (its default branch does not exist).

use crate::check::{Check, CheckContext, Network, Scope, Unit};
use crate::finding::{Confidence, Finding, Location, Severity};
use crate::github::{origin_url, parse_github_remote, ApiErrorKind, GhCli, Github};

/// The check's id, as `coderipper check` and allowlist entries name it.
pub const CHECK_ID: &str = crate::rule_id::CI_PROTECTION_PRESENCE;

/// `Finding.location.file` of every finding here: repository settings are not a file, so this names
/// the settings page an `[[allow]]` entry would point at (`file = "github:branch-protection"`,
/// `symbol = "owner/repo@branch"`).
pub const SETTINGS_FILE: &str = "github:branch-protection";

/// Reports a default branch that enforces no required status checks (see the module docs).
pub struct CiProtectionPresenceCheck {
    api: Box<dyn Github>,
}

impl CiProtectionPresenceCheck {
    /// The real check, reading GitHub through `gh`.
    pub fn new() -> Self {
        Self::with_api(Box::new(GhCli))
    }

    /// The check over any [`Github`] — what tests use, with canned responses.
    pub fn with_api(api: Box<dyn Github>) -> Self {
        Self { api }
    }
}

impl Default for CiProtectionPresenceCheck {
    fn default() -> Self {
        Self::new()
    }
}

impl Check for CiProtectionPresenceCheck {
    fn id(&self) -> &'static str {
        CHECK_ID
    }

    fn scope(&self) -> Scope {
        Scope::Project
    }

    /// It reads one GitHub repository's settings: one finding per repository, not one per workspace member.
    fn unit(&self) -> Unit {
        Unit::Repository
    }

    fn network(&self) -> Network {
        Network::NetworkRequired
    }

    fn run(&self, ctx: &CheckContext) -> anyhow::Result<Vec<Finding>> {
        let url = origin_url(&ctx.project_root)?;
        let repo = parse_github_remote(&url).ok_or_else(|| {
            anyhow::anyhow!(
                "origin ({url}) is not a GitHub repository; WSP-011 reads GitHub's \
                 branch-protection settings"
            )
        })?;
        let slug = format!("{}/{}", repo.owner, repo.name);
        let slug = slug.as_str();

        let info = self
            .api
            .get(&format!("repos/{slug}"))
            .map_err(|e| anyhow::anyhow!("cannot read {slug} from GitHub: {e}"))?;
        if info["archived"].as_bool() == Some(true) {
            return Ok(vec![info_finding(
                &canonical_name(&info, slug),
                None,
                format!("{slug} is archived, so branch protection is not applicable"),
                format!("GET repos/{slug} reported `archived: true`"),
            )]);
        }
        let branch = info["default_branch"].as_str().ok_or_else(|| {
            anyhow::anyhow!("GitHub's answer for {slug} has no `default_branch`; cannot tell which branch to read")
        })?;

        // The name an `[[allow]]` entry is written with is GitHub's, not the origin URL's spelling.
        let canonical = canonical_name(&info, slug);

        // Not ours (CireSnave 2026-09-17): a fork that was never renamed or taken over gets no extra CI or protection.
        if info["fork"].as_bool() == Some(true) {
            return Ok(vec![info_finding(
                &canonical,
                None,
                format!("{canonical} is a fork, so it is not audited for protection or settings"),
                format!("GET repos/{slug} reported `fork: true`; CireSnave's rule (6.5) excludes a fork he has not renamed or taken over in its README, and a fork he has taken over is not told apart here"),
            )]);
        }

        let (mut findings, classic) = self.presence(slug, &canonical, branch)?;
        let presence_clean = findings.is_empty();
        findings.extend(self.audit_settings(slug, &canonical, branch, &info, classic)?);
        // A branch that passed on its rulesets alone (no classic protection) is audited for force-push and deletion there.
        if presence_clean && !classic {
            findings.extend(self.audit_ruleset_rules(slug, &canonical, branch)?);
        }
        Ok(findings)
    }
}

impl CiProtectionPresenceCheck {
    /// Whether the default branch enforces required checks. The flag is whether classic branch protection is enabled, which
    /// the settings audit reads next; it is false for an empty repository or a branch governed only by rulesets (the
    /// settings audited are classic-protection fields).
    fn presence(
        &self,
        slug: &str,
        canonical: &str,
        branch: &str,
    ) -> anyhow::Result<(Vec<Finding>, bool)> {
        let branch_path = format!("repos/{slug}/branches/{}", encode_path(branch));
        let doc = match self.api.get(&branch_path) {
            Ok(doc) => doc,
            Err(e) if e.status == Some(404) => {
                // A 404 alone is not "empty": a deleted default branch answers it too. Only the
                // repository itself saying it has no commits makes this informational.
                let commits_path = format!("repos/{slug}/commits?per_page=1");
                return match self.api.get(&commits_path) {
                    Err(c) if c.kind() == ApiErrorKind::EmptyRepository => {
                        Ok((vec![info_finding(canonical,
                            Some(branch),
                            format!("{canonical} has no commits yet, so its default branch `{branch}` does not exist to protect"),
                            format!("GET {branch_path} answered 404 and GET {commits_path} answered 409 \"{}\"", c.message),
                        )], false))
                    }
                    Err(c) => anyhow::bail!(
                        "GET {branch_path} answered 404 and the repository's emptiness could not be confirmed: \
                         cannot read {commits_path} from GitHub: {c}"
                    ),
                    Ok(_) => anyhow::bail!(
                        "GET {branch_path} answered 404 but GET {commits_path} shows the repository has commits, \
                         so the default branch `{branch}` is unreadable, not absent; not reporting clean"
                    ),
                };
            }
            Err(e) => anyhow::bail!("cannot read {branch_path} from GitHub: {e}"),
        };

        // The `protection` object is what holds the settings; `protected` alone proves nothing.
        let protection = doc.get("protection").ok_or_else(|| {
            anyhow::anyhow!(
                "GitHub's answer for {branch_path} has no `protection` object, so the settings cannot be \
                 read (a private repository hides them from a token without push access); not reporting \
                 clean"
            )
        })?;
        let enabled = protection["enabled"].as_bool().unwrap_or(false);
        let checks = &protection["required_status_checks"];
        // Settings that are present but unreadable must not be guessed into "off" (a false High).
        let level = match checks["enforcement_level"].as_str() {
            Some(level) => level,
            None if checks.is_object() => anyhow::bail!(
                "GitHub's answer for {branch_path} has `required_status_checks` without an \
                 `enforcement_level`; cannot tell whether it is enforced"
            ),
            None => "off",
        };
        // GitHub reports the requirement twice (`contexts`, `checks`); either list counts.
        let required = ["contexts", "checks"]
            .iter()
            .filter_map(|key| checks[*key].as_array().map(Vec::len))
            .max()
            .unwrap_or(0);

        if level != "off" && required > 0 {
            return Ok((Vec::new(), enabled));
        }

        // Classic branch protection requires nothing. A repository ruleset can require checks WITHOUT any
        // classic protection, so look there before calling the branch unprotected.
        // (100 is the page maximum; a branch with more rules than that is not a case worth a pager.)
        let rules_path = format!(
            "repos/{slug}/rules/branches/{}?per_page=100",
            encode_path(branch)
        );
        let rules_note = match self.api.get(&rules_path) {
            Ok(rules) => {
                let list = rules.as_array().ok_or_else(|| {
                    anyhow::anyhow!(
                        "GitHub's answer for {rules_path} is not a list of rules; not reporting clean"
                    )
                })?;
                if ruleset_requires_checks(list) {
                    return Ok((Vec::new(), enabled));
                }
                format!(
                    "GET {rules_path}: {} rule(s), none requiring status checks or workflows",
                    list.len()
                )
            }
            // Real answer for a private repo on a free plan: rulesets cannot exist there.
            Err(e) if e.kind() == ApiErrorKind::PlanLimit => {
                format!(
                    "GET {rules_path} answered 403 \"{}\": this repository's plan cannot have rulesets",
                    e.message
                )
            }
            Err(e) => anyhow::bail!("cannot read {rules_path} from GitHub: {e}"),
        };

        let sha = doc["commit"]["sha"].as_str().unwrap_or("?");
        let sha = &sha[..sha.len().min(7)];
        let flag = doc["protected"].as_bool();
        let summary = if enabled {
            format!(
                "{canonical}: the default branch `{branch}` is protected but requires no status checks \
                 (enforcement `{level}`, {required} required)"
            )
        } else {
            format!("{canonical}: the default branch `{branch}` has no branch protection")
        };
        let detail = format!(
            "CireSnave's rule: every repo gets CI and branch protection that REQUIRES it. GitHub reports \
             `protection.enabled: {enabled}`, `required_status_checks.enforcement_level: \"{level}\"` and \
             {required} required context(s) for `{branch}`. No active ruleset requires status checks either \
             ({rules_note}). (`protected: {}` is not \
             evidence: it is true for a branch whose rules require no checks.)",
            flag.map_or("absent".to_string(), |f| f.to_string())
        );
        Ok((vec![Finding {
            check_id: CHECK_ID.into(),
            claim: crate::finding::Claim::Absence,
            severity: Severity::High,
            confidence: Confidence::High,
            project: project_of(canonical),
            location: Some(Location {
                file: SETTINGS_FILE.into(),
                line: None,
            }),
            subject: Some(format!("{canonical}@{branch}")),
            summary,
            detail,
            positive_control: Some(format!(
                "GET {branch_path} succeeded: branch `{}` at commit {sha}, with a `protection` object \
                 (enabled: {enabled}, enforcement_level: {level}, {required} required context(s)), so the \
                 settings were readable, not merely missing",
                doc["name"].as_str().unwrap_or(branch)
            )),
            member: None,
        }], enabled))
    }
}

impl CiProtectionPresenceCheck {
    /// The ruleset half of the force-push and deletion settings (audit row C5): a default branch governed by rulesets alone is
    /// protected against a force-push by a `non_fast_forward` rule and against deletion by a `deletion` rule in the active
    /// rules for the branch (`rules/branches/<branch>`). One `Medium` finding per missing rule. A branch with classic protection
    /// is audited from its classic settings instead, so the two are not mixed. Read as the account `gh` has; the rules endpoint
    /// needs no admin, but an answer that is not a list is an error, never clean.
    fn audit_ruleset_rules(
        &self,
        slug: &str,
        canonical: &str,
        branch: &str,
    ) -> anyhow::Result<Vec<Finding>> {
        let path = format!(
            "repos/{slug}/rules/branches/{}?per_page=100",
            encode_path(branch)
        );
        let rules = self
            .api
            .get(&path)
            .map_err(|e| anyhow::anyhow!("cannot read {path} from GitHub: {e}"))?;
        let list = rules.as_array().ok_or_else(|| {
            anyhow::anyhow!(
                "GitHub's answer for {path} is not a list of rules; not reporting clean"
            )
        })?;
        let has = |kind: &str| list.iter().any(|rule| rule["type"].as_str() == Some(kind));
        let subject = format!("{canonical}@{branch}");
        let wants: [(&str, &str, &str); 2] = [
            (
                "non_fast_forward",
                "force-pushes are not blocked by a ruleset",
                "the template protection allows no force-push",
            ),
            (
                "deletion",
                "the branch can be deleted: no ruleset blocks deletion",
                "the template protection allows no deletion",
            ),
        ];
        Ok(wants
            .into_iter()
            .filter(|(kind, _, _)| !has(kind))
            .map(|(kind, why, rule)| {
                settings_finding(
                    canonical,
                    subject.clone(),
                    format!("{canonical}: the default branch `{branch}`: {why}"),
                    format!(
                        "none of the {} active rule(s) for `{branch}` on {path} is of type `{kind}`; the portfolio wants one ({rule}; 6.5).                          This branch has no classic protection, so rulesets are what govern it",
                        list.len()
                    ),
                    format!(
                        "GET {path} answered with a list of {} rule(s), and a `required_status_checks` or `workflows` rule was among them, so rulesets govern this branch and the list was readable",
                        list.len()
                    ),
                )
            })
            .collect())
    }

    /// CireSnave's repository settings (6.5; CLAUDE.md 3 and 4): admins can bypass (`enforce_admins` off), the default branch
    /// refuses force-pushes and deletion, merges are squash-only, and a merged branch is deleted. One finding per setting
    /// that differs. `classic` is whether classic protection is enabled; only then is the branch endpoint read, and a branch
    /// governed only by rulesets gets the repository-level audit alone.
    ///
    /// Reading these needs admin on the repository, so an answer that omits them is an error, never clean.
    fn audit_settings(
        &self,
        slug: &str,
        canonical: &str,
        branch: &str,
        info: &serde_json::Value,
        classic: bool,
    ) -> anyhow::Result<Vec<Finding>> {
        let mut findings = Vec::new();

        // Repository-level merge settings, from the `repos/{slug}` document already read.
        let repo_flag = |key: &str| -> anyhow::Result<bool> {
            info[key].as_bool().ok_or_else(|| {
                anyhow::anyhow!(
                    "GitHub's answer for repos/{slug} has no `{key}`, so the merge settings cannot be read (they need admin \
                     on the repository); not reporting clean"
                )
            })
        };
        let wants: [(&str, bool, &str); 4] = [
            (
                "allow_squash_merge",
                true,
                "squash merging is off, but this portfolio squash-merges",
            ),
            (
                "allow_merge_commit",
                false,
                "merge commits are allowed, but merges here are squash-only",
            ),
            (
                "allow_rebase_merge",
                false,
                "rebase merging is allowed, but merges here are squash-only",
            ),
            (
                "delete_branch_on_merge",
                true,
                "a merged branch is not deleted automatically",
            ),
        ];
        for (key, want, why) in wants {
            let have = repo_flag(key)?;
            if have != want {
                findings.push(settings_finding(
                    canonical,
                    canonical.to_string(),
                    format!("{canonical}: {why}"),
                    format!(
                        "`{key}` is {have} on repos/{slug}; the portfolio wants {want} (CLAUDE.md 3 and 4: repositories squash-merge, \
                         and a merged branch is deleted)"
                    ),
                    format!("GET repos/{slug} answered with all four merge settings present, so they were readable"),
                ));
            }
        }

        if !classic {
            return Ok(findings);
        }
        let path = format!("repos/{slug}/branches/{}/protection", encode_path(branch));
        let doc = match self.api.get(&path) {
            Ok(doc) => doc,
            // A permission wall is not a failure to run and not missing protection: the token can see that checks are required
            // (the branch document answered) but may not read the settings (they need admin). Say so, at Info.
            Err(e) if matches!(e.status, Some(403 | 404)) => {
                findings.push(unverifiable_finding(
                    canonical,
                    branch,
                    format!(
                        "{canonical}: the default branch `{branch}`'s protection settings are unverifiable with this token"
                    ),
                    format!(
                        "GET {path} answered {e}: it needs admin on the repository, and a 403 or 404 there is a permission wall,                          not a statement that protection is off. The required-checks presence was read from the branch document                          and is judged above; enforce_admins, force-push and deletion were NOT checked. Read it with an admin token. The token is the account `gh` has active (`gh auth status` names it; GH_TOKEN or GITHUB_TOKEN in the environment overrides it), and the missing permission is repository admin (Administration: read)."
                    ),
                    format!("GET repos/{slug}/branches/{branch} answered with its `protection` object, so the token could read the branch"),
                ));
                return Ok(findings);
            }
            Err(e) => anyhow::bail!(
                "cannot read {path} from GitHub: {e} (it needs admin on the repository)"
            ),
        };
        let on = |key: &str| -> anyhow::Result<bool> {
            doc[key]["enabled"].as_bool().ok_or_else(|| {
                anyhow::anyhow!("GitHub's answer for {path} has no `{key}.enabled`; cannot tell whether it is set")
            })
        };
        let subject = format!("{canonical}@{branch}");
        let branch_wants: [(&str, bool, &str, &str); 3] = [
            (
                "enforce_admins",
                false,
                "admins cannot bypass the protection",
                "CireSnave 2026-09-18: admins keep a bypass, to unstick a stuck repository",
            ),
            (
                "allow_force_pushes",
                false,
                "force-pushes are allowed",
                "the template protection allows no force-push",
            ),
            (
                "allow_deletions",
                false,
                "the branch can be deleted",
                "the template protection allows no deletion",
            ),
        ];
        for (key, want, why, rule) in branch_wants {
            let have = on(key)?;
            if have != want {
                findings.push(settings_finding(
                    canonical,
                    subject.clone(),
                    format!("{canonical}: the default branch `{branch}`: {why}"),
                    format!("`{key}.enabled` is {have} on {path}; the portfolio wants {want} ({rule}; 6.5)"),
                    format!("GET {path} answered with `{key}` present, so the setting was readable"),
                ));
            }
        }
        Ok(findings)
    }
}

/// Info: a setting the token may not read. Not a defect and not a pass; the detail says what was and was not checked.
fn unverifiable_finding(
    canonical: &str,
    branch: &str,
    summary: String,
    detail: String,
    control: String,
) -> Finding {
    Finding {
        check_id: CHECK_ID.into(),
        claim: crate::finding::Claim::Absence,
        severity: Severity::Info,
        confidence: Confidence::High,
        project: project_of(canonical),
        location: Some(Location {
            file: SETTINGS_FILE.into(),
            line: None,
        }),
        subject: Some(format!("{canonical}@{branch}")),
        detail,
        summary,
        positive_control: Some(control),
        member: None,
    }
}

/// A settings finding: not a file, so it carries the same `github:` location as the presence finding.
fn settings_finding(
    canonical: &str,
    subject: String,
    summary: String,
    detail: String,
    control: String,
) -> Finding {
    Finding {
        check_id: CHECK_ID.into(),
        claim: crate::finding::Claim::Presence,
        severity: Severity::Medium,
        confidence: Confidence::High,
        project: project_of(canonical),
        location: Some(Location {
            file: SETTINGS_FILE.into(),
            line: None,
        }),
        subject: Some(subject),
        summary,
        detail,
        positive_control: Some(control),
        member: None,
    }
}

/// The repository-name half of `owner/repo`: what every other check calls the project.
fn project_of(slug: &str) -> String {
    slug.rsplit('/').next().unwrap_or(slug).to_string()
}

/// GitHub's own spelling of `owner/repo` (an origin may be spelled `Acme/Widgets`).
fn canonical_name(info: &serde_json::Value, fallback: &str) -> String {
    info["full_name"].as_str().unwrap_or(fallback).to_string()
}

/// Percent-encode a branch name for a URL path: everything but unreserved characters and `/`
/// (`dev#2` would otherwise be read as `dev` plus a fragment).
fn encode_path(name: &str) -> String {
    let mut out = String::new();
    for byte in name.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Does any active ruleset rule require CI: at least one status check, or a required workflow?
fn ruleset_requires_checks(rules: &[serde_json::Value]) -> bool {
    let non_empty = |v: &serde_json::Value| v.as_array().is_some_and(|a| !a.is_empty());
    rules.iter().any(|rule| match rule["type"].as_str() {
        Some("required_status_checks") => non_empty(&rule["parameters"]["required_status_checks"]),
        Some("workflows") => non_empty(&rule["parameters"]["workflows"]),
        _ => false,
    })
}

fn info_finding(slug: &str, branch: Option<&str>, summary: String, control: String) -> Finding {
    Finding {
        check_id: CHECK_ID.into(),
        claim: crate::finding::Claim::Absence,
        severity: Severity::Info,
        confidence: Confidence::High,
        project: project_of(slug),
        location: Some(Location {
            file: SETTINGS_FILE.into(),
            line: None,
        }),
        subject: Some(match branch {
            Some(b) => format!("{slug}@{b}"),
            None => slug.to_string(),
        }),
        detail: "Nothing to protect: this is informational, not a defect.".into(),
        summary,
        positive_control: Some(control),
        member: None,
    }
}
