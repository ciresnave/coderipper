// SPDX-License-Identifier: MIT OR Apache-2.0
//! SUP-019: the licence a provenance record claims for a source is the licence that source publishes (**opt-in, network**).
//!
//! **What this judges:** the records of the repository: files whose name starts with `PROVENANCE`, `NOTICE`, `ATTRIBUTION`,
//! `SOURCES` or `CREDITS`, or ends `.provenance`, `.PROVENANCE.md` or `.PIN`. A claim is read from a `*.provenance` TOML file
//! (`[[asset]]` with `source`, `revision`, `licence`), from a Markdown table whose header has `source` and `licence` columns (and
//! optionally `revision`), or, when a record has neither, from prose that names **exactly one** source URL and **exactly one**
//! licence id. A source is a Hugging Face Hub repository (model or dataset) or a GitHub repository; a bare `owner/name` counts
//! only when exactly one of the two has it. The rule asks the source's public API once per distinct source and revision, and
//! reports a **High** finding when the licence it publishes is none of the ids the record claims (`-only`, `-or-later` and `+`
//! are not compared).
//!
//! **A source it cannot compare is a gap, never a pass:** unreachable or rate-limited, not found, or publishing no licence id
//! (`other`, `unknown`, `NOASSERTION`). With no finding, any such source makes the rule "not applicable" with the reasons; with
//! findings, they are notes.
//!
//! `https://forge.invalid/<licence>/<name>` is a stand-in source that publishes `<licence>` with no network (`.invalid` names no
//! real host): it is how the fixtures prove the rule.
//!
//! **What it cannot see:** a source that is not one of those two hosts; a model card or licence detection that is itself wrong; a
//! file that is a derivative of the source; whether the use is within the licence; a prose record that names several sources or
//! licences.

use super::{file_name, RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::BTreeMap;

const ID: &str = crate::rule_id::SUP_019;

const MAX_BYTES: usize = 512 * 1024;

/// How many distinct sources one run asks about; the rest are gaps.
const MAX_SOURCES: usize = 100;

const RECORD_PREFIXES: &[&str] = &["provenance", "notice", "attribution", "sources", "credits"];

/// The licence ids recognised in prose, lower-case.
const PROSE_IDS: &[&str] = &[
    "mit",
    "apache-2.0",
    "bsd-2-clause",
    "bsd-3-clause",
    "gpl-2.0",
    "gpl-3.0",
    "lgpl-2.1",
    "lgpl-3.0",
    "agpl-3.0",
    "mpl-2.0",
    "isc",
    "zlib",
    "bsl-1.0",
    "unlicense",
    "cc0-1.0",
    "cc-by-4.0",
    "cc-by-sa-4.0",
    "cc-by-nc-4.0",
    "cc-by-nc-sa-4.0",
];

/// `Ok(None)` is "there is no such thing" (404); `Err` is "could not ask".
type Fetch<'a> = dyn Fn(&str) -> Result<Option<Vec<u8>>, String> + 'a;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Host {
    /// A Hugging Face repository: model, or dataset when the URL said so.
    Hub {
        dataset: bool,
    },
    GitHub,
    /// A bare `owner/name`.
    Either,
    /// The offline stand-in; the owner part is the licence it publishes.
    Stub,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Source {
    host: Host,
    repo: String,
    revision: Option<String>,
}

#[derive(Debug, Clone)]
struct Claim {
    source: Source,
    licences: Vec<String>,
    path: String,
    line: u32,
    prose: bool,
}

/// A name that is safe to put in a URL path.
fn safe(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn repo_of(owner: &str, name: &str) -> Option<String> {
    let name = name.strip_suffix(".git").unwrap_or(name);
    let name = name.trim_end_matches('.');
    (safe(owner) && safe(name)).then(|| format!("{owner}/{name}"))
}

/// What follows `https://` or `http://`, in any case.
fn after_scheme(text: &str) -> Option<&str> {
    let (scheme, rest) = text.split_once("://")?;
    (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")).then_some(rest)
}

/// The source a URL or a bare `owner/name` names.
fn source_of(text: &str) -> Option<Source> {
    let text = text
        .trim()
        .trim_matches(|c| matches!(c, '`' | '<' | '>' | '"' | '\''));
    let (url, rest) = match after_scheme(text) {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let mut parts: Vec<&str> = rest.split('/').collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    if !url {
        let [owner, name] = parts[..] else {
            return None;
        };
        return Some(Source {
            host: Host::Either,
            repo: repo_of(owner, name)?,
            revision: None,
        });
    }
    let (host, path) = parts.split_first()?;
    let host = host.to_ascii_lowercase();
    let (host, path) = match host.strip_prefix("www.").unwrap_or(&host) {
        "huggingface.co" => match path.split_first() {
            Some((&"datasets", path)) => (Host::Hub { dataset: true }, path),
            _ => (Host::Hub { dataset: false }, path),
        },
        "github.com" => (Host::GitHub, path),
        "forge.invalid" => (Host::Stub, path),
        _ => return None,
    };
    let [owner, name, ref tail @ ..] = path[..] else {
        return None;
    };
    let revision = match tail {
        ["tree" | "blob" | "resolve" | "commit", revision, ..] if safe(revision) => {
            Some((*revision).to_string())
        }
        _ => None,
    };
    Some(Source {
        host,
        repo: repo_of(owner, name)?,
        revision,
    })
}

/// A licence id as compared: lower case, without `-only`, `-or-later` or `+`.
fn normal(id: &str) -> String {
    let id = id.trim().to_ascii_lowercase();
    let id = id.trim_end_matches('+').trim_end_matches('.');
    let id = id.strip_suffix("-only").unwrap_or(id);
    id.strip_suffix("-or-later").unwrap_or(id).to_string()
}

/// The ids of a claimed licence expression (`MIT OR Apache-2.0`, `MIT/Apache-2.0`).
fn claimed_ids(cell: &str) -> Vec<String> {
    cell.split(|c: char| c.is_whitespace() || matches!(c, '/' | '(' | ')' | ',' | '`' | '*'))
        .filter(|t| !t.is_empty())
        .filter(|t| !matches!(t.to_ascii_uppercase().as_str(), "OR" | "AND" | "WITH"))
        .map(normal)
        .collect()
}

fn is_record(path: &str) -> bool {
    let name = file_name(path).to_ascii_lowercase();
    let extension = name.rsplit_once('.').map_or("", |(_, e)| e);
    matches!(extension, "provenance" | "pin")
        || name.ends_with(".provenance.md")
        || (matches!(extension, "" | "md" | "txt" | "toml")
            && RECORD_PREFIXES.iter().any(|p| name.starts_with(p)))
}

fn line_of(text: &str, needle: &str) -> u32 {
    let at = text.lines().position(|l| l.contains(needle)).unwrap_or(0);
    u32::try_from(at + 1).unwrap_or(u32::MAX)
}

fn toml_claims(path: &str, text: &str) -> Vec<Claim> {
    let Ok(table) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let Some(assets) = table.get("asset").and_then(toml::Value::as_array) else {
        return Vec::new();
    };
    assets
        .iter()
        .filter_map(|asset| {
            let get = |key: &str| asset.get(key).and_then(toml::Value::as_str);
            let written = get("source")?;
            let mut source = source_of(written)?;
            if let Some(revision) = get("revision").filter(|r| safe(r)) {
                source.revision = Some(revision.to_string());
            }
            Some(Claim {
                source,
                licences: claimed_ids(get("licence").or_else(|| get("license"))?),
                path: path.to_string(),
                line: line_of(text, written),
                prose: false,
            })
        })
        .collect()
}

/// The cells of a Markdown table row, or `None` for any other line.
fn cells(line: &str) -> Option<Vec<&str>> {
    let line = line.trim().strip_prefix('|')?;
    let line = line.strip_suffix('|').unwrap_or(line);
    Some(line.split('|').map(str::trim).collect())
}

/// The target of `[text](target)`, else the cell itself.
fn link_target(cell: &str) -> &str {
    cell.split_once("](")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map_or(cell, |(target, _)| target)
}

/// Claims from the tables of a record; the flag says whether it had a provenance table at all.
fn table_claims(path: &str, text: &str) -> (Vec<Claim>, bool) {
    let mut claims = Vec::new();
    let mut columns: Option<(usize, usize, Option<usize>)> = None;
    let mut had_table = false;
    for (i, line) in text.lines().enumerate() {
        let Some(row) = cells(line) else {
            columns = None;
            continue;
        };
        let find = |names: &[&str]| {
            row.iter()
                .position(|c| names.iter().any(|n| c.eq_ignore_ascii_case(n)))
        };
        let Some((source_at, licence_at, revision_at)) = columns else {
            if let (Some(s), Some(l)) = (find(&["source"]), find(&["licence", "license"])) {
                columns = Some((s, l, find(&["revision"])));
                had_table = true;
            }
            continue;
        };
        let (Some(written), Some(licence)) = (row.get(source_at), row.get(licence_at)) else {
            continue;
        };
        let Some(mut source) = source_of(link_target(written)) else {
            continue;
        };
        if let Some(revision) = revision_at
            .and_then(|at| row.get(at))
            .map(|r| r.trim_matches('`'))
            .filter(|r| safe(r))
        {
            source.revision = Some(revision.to_string());
        }
        claims.push(Claim {
            source,
            licences: claimed_ids(licence),
            path: path.to_string(),
            line: u32::try_from(i + 1).unwrap_or(u32::MAX),
            prose: false,
        });
    }
    (claims, had_table)
}

/// The one claim of a prose record that names exactly one source URL and exactly one licence id.
fn prose_claim(path: &str, text: &str) -> Option<Claim> {
    let mut sources: BTreeMap<(Host, String), (Source, u32)> = BTreeMap::new();
    let mut licences: BTreeMap<String, ()> = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for token in line.split(|c: char| {
            c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | '"' | '`' | ',')
        }) {
            let token = token.trim_end_matches(['.', ':', ';']);
            if after_scheme(token).is_some() {
                if let Some(source) = source_of(token) {
                    let line = u32::try_from(i + 1).unwrap_or(u32::MAX);
                    let entry = sources
                        .entry((source.host.clone(), source.repo.clone()))
                        .or_insert((source.clone(), line));
                    if entry.0.revision.is_none() {
                        entry.0.revision = source.revision;
                    }
                }
                continue;
            }
            let id = normal(token);
            if PROSE_IDS.contains(&id.as_str()) {
                licences.insert(id, ());
            }
        }
    }
    if sources.len() != 1 || licences.len() != 1 {
        return None;
    }
    let (source, line) = sources.into_values().next()?;
    Some(Claim {
        source,
        licences: licences.into_keys().collect(),
        path: path.to_string(),
        line,
        prose: true,
    })
}

fn claims_of(path: &str, text: &str) -> Vec<Claim> {
    if path.ends_with(".provenance") || path.ends_with(".toml") {
        let claims = toml_claims(path, text);
        if !claims.is_empty() {
            return claims;
        }
    }
    let (claims, had_table) = table_claims(path, text);
    if had_table {
        claims
    } else {
        prose_claim(path, text).into_iter().collect()
    }
}

fn json(bytes: &[u8]) -> Result<serde_json::Value, String> {
    serde_json::from_slice(bytes).map_err(|e| format!("the answer is not JSON: {e}"))
}

/// The licence ids a hub answer publishes.
fn hub_licences(answer: &serde_json::Value) -> Vec<String> {
    let card = &answer["cardData"]["license"];
    let mut ids: Vec<String> = card
        .as_str()
        .into_iter()
        .chain(
            card.as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str()),
        )
        .map(str::to_string)
        .collect();
    if ids.is_empty() {
        ids = answer["tags"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t.as_str()?.strip_prefix("license:"))
            .map(str::to_string)
            .collect();
    }
    ids
}

fn ask_hub(source: &Source, dataset: bool, fetch: &Fetch) -> Result<Option<Vec<String>>, String> {
    let kind = if dataset { "datasets" } else { "models" };
    let mut url = format!("https://huggingface.co/api/{kind}/{}", source.repo);
    if let Some(revision) = &source.revision {
        url = format!("{url}/revision/{revision}");
    }
    let Some(bytes) = fetch(&url)? else {
        return Ok(None);
    };
    Ok(Some(hub_licences(&json(&bytes)?)))
}

fn ask_github(source: &Source, fetch: &Fetch) -> Result<Option<Vec<String>>, String> {
    let mut url = format!("https://api.github.com/repos/{}/license", source.repo);
    if let Some(revision) = &source.revision {
        url = format!("{url}?ref={revision}");
    }
    let Some(bytes) = fetch(&url)? else {
        return Ok(None);
    };
    let answer = json(&bytes)?;
    Ok(Some(
        answer["license"]["spdx_id"]
            .as_str()
            .map(str::to_string)
            .into_iter()
            .collect(),
    ))
}

/// The licence ids the source publishes, or why they cannot be compared.
fn published(source: &Source, fetch: &Fetch) -> Result<Vec<String>, String> {
    let missing = || "the source was not found".to_string();
    let ids = match source.host {
        Host::Stub => source.repo.split('/').take(1).map(str::to_string).collect(),
        Host::Hub { dataset } => ask_hub(source, dataset, fetch)?.ok_or_else(missing)?,
        Host::GitHub => ask_github(source, fetch)?.ok_or_else(missing)?,
        Host::Either => match (ask_hub(source, false, fetch)?, ask_github(source, fetch)?) {
            (Some(ids), None) | (None, Some(ids)) => ids,
            (None, None) => return Err(missing()),
            (Some(_), Some(_)) => {
                return Err("both the hub and GitHub have it: write the full URL".into())
            }
        },
    };
    let ids: Vec<String> = ids
        .iter()
        .map(|i| normal(i))
        .filter(|i| !matches!(i.as_str(), "" | "other" | "unknown" | "noassertion"))
        .collect();
    if ids.is_empty() {
        Err("it publishes no licence id".into())
    } else {
        Ok(ids)
    }
}

#[cfg(feature = "cli")]
fn http(url: &str) -> Result<Option<Vec<u8>>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(crate::tools::tls_config())
        .timeout_global(Some(std::time::Duration::from_secs(20)))
        .https_only(true)
        .user_agent("coderipper")
        .build()
        .into();
    match agent.get(url).call() {
        Ok(mut response) => response
            .body_mut()
            .with_config()
            .limit(4 * 1024 * 1024)
            .read_to_vec()
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(feature = "cli"))]
fn http(_: &str) -> Result<Option<Vec<u8>>, String> {
    Err("this build has no HTTP client (the `cli` feature is off)".into())
}

fn judge_with(view: &RepoView, fetch: &Fetch) -> Verdict {
    let claims: Vec<Claim> = view
        .paths()
        .iter()
        .filter(|p| is_record(p))
        .filter_map(|p| view.read(p).map(|t| (p, t)))
        .filter(|(_, t)| t.len() <= MAX_BYTES)
        .flat_map(|(p, t)| claims_of(p, &t))
        .filter(|c| !c.licences.is_empty())
        .collect();
    if claims.is_empty() {
        return Verdict::NotApplicable(
            "no provenance record names a Hugging Face or GitHub source and a licence".into(),
        );
    }
    let mut answers: BTreeMap<Source, Result<Vec<String>, String>> = BTreeMap::new();
    let mut gaps: Vec<String> = Vec::new();
    let mut findings = Vec::new();
    for claim in &claims {
        if !answers.contains_key(&claim.source) {
            let answer = if answers.len() >= MAX_SOURCES {
                Err(format!("more than {MAX_SOURCES} sources in one run"))
            } else {
                published(&claim.source, fetch)
            };
            if let Err(why) = &answer {
                gaps.push(format!(
                    "{} ({}:{}) was not compared: {why}",
                    claim.source.repo, claim.path, claim.line
                ));
            }
            answers.insert(claim.source.clone(), answer);
        }
        let Some(Ok(ids)) = answers.get(&claim.source) else {
            continue;
        };
        if ids.iter().any(|i| claim.licences.contains(i)) {
            continue;
        }
        let confidence = if claim.prose {
            Confidence::Medium
        } else {
            Confidence::High
        };
        findings.push(
            Finding::new(
                ID,
                Severity::High,
                confidence,
                view.name(),
                format!(
                    "the record says {} is {}, and the source publishes {}",
                    claim.source.repo,
                    claim.licences.join(" or "),
                    ids.join(" and ")
                ),
                "Correct the record to the licence the source publishes, and check that the copy may be distributed under it.",
            )
            .location(Location::new(claim.path.as_str(), Some(claim.line)))
            .subject(claim.source.repo.as_str()),
        );
    }
    let control = format!(
        "{} claim(s) read; {} source(s) asked",
        claims.len(),
        answers.len()
    );
    let findings: Vec<Finding> = findings
        .into_iter()
        .map(|f| f.positive_control(control.clone()))
        .collect();
    match (findings.is_empty(), gaps.is_empty()) {
        (_, true) => Verdict::Findings(findings),
        (true, false) => Verdict::NotApplicable(gaps.join("; ")),
        (false, false) => Verdict::Noted(findings, gaps),
    }
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    judge_with(view, &http)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stub forge: the URLs it has; anything else is a 404. A body of `!` is an unreachable source.
    fn forge(answers: &[(&str, &str)]) -> impl Fn(&str) -> Result<Option<Vec<u8>>, String> {
        let map: BTreeMap<String, String> = answers
            .iter()
            .map(|(u, b)| ((*u).to_string(), (*b).to_string()))
            .collect();
        move |url| match map.get(url).map(String::as_str) {
            Some("!") => Err("connection failed".into()),
            body => Ok(body.map(|b| b.as_bytes().to_vec())),
        }
    }

    fn run(files: &[(&str, &str)], answers: &[(&str, &str)]) -> (Vec<Finding>, Vec<String>) {
        match judge_with(&RepoView::from_files(files), &forge(answers)) {
            Verdict::Findings(f) => (f, Vec::new()),
            Verdict::Noted(f, n) => (f, n),
            Verdict::NotApplicable(why) => (Vec::new(), vec![why]),
        }
    }

    const MODEL: &str = "https://huggingface.co/api/models/o/m-AWQ/revision/9f607bee";
    const GPL: &str = r#"{"cardData":{"license":"gpl-3.0"}}"#;

    #[test]
    fn the_incident_record_in_prose_is_one_finding() {
        let record = "Verbatim bytes of https://huggingface.co/o/m-AWQ/tree/9f607bee.\nModel licence Apache-2.0, as for the base.\n";
        let (f, notes) = run(&[("fix/PROVENANCE.md", record)], &[(MODEL, GPL)]);
        assert_eq!((f.len(), notes.len()), (1, 0), "{f:?} {notes:?}");
        assert!(
            f[0].summary.contains("publishes gpl-3.0"),
            "{}",
            f[0].summary
        );
        f[0].clone().validate().unwrap();
    }

    #[test]
    fn a_table_and_a_toml_record_are_read_and_a_matching_claim_is_clean() {
        let table = "| source | revision | licence |\n|---|---|---|\n| [m](https://huggingface.co/o/m-AWQ) | `9f607bee` | Apache-2.0 |\n";
        let toml =
            "[[asset]]\nsource = \"https://github.com/a/b\"\nlicence = \"MIT OR Apache-2.0\"\n";
        let github = "https://api.github.com/repos/a/b/license";
        let (f, _) = run(
            &[("NOTICE", table), ("data.provenance", toml)],
            &[
                (MODEL, GPL),
                (github, r#"{"license":{"spdx_id":"Apache-2.0"}}"#),
            ],
        );
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].location.as_ref().map(|l| l.line), Some(Some(3)));
    }

    #[test]
    fn what_cannot_be_compared_is_a_gap_and_never_a_pass() {
        let record = "https://github.com/a/b is MIT\n";
        let url = "https://api.github.com/repos/a/b/license";
        for answer in [
            Some("!"),
            None,
            Some(r#"{"license":{"spdx_id":"NOASSERTION"}}"#),
            Some("<html>"),
        ] {
            let answers: Vec<(&str, &str)> = answer.map(|a| (url, a)).into_iter().collect();
            let got = judge_with(
                &RepoView::from_files(&[("NOTICE", record)]),
                &forge(&answers),
            );
            assert!(matches!(got, Verdict::NotApplicable(_)), "{answer:?}");
        }
    }

    #[test]
    fn a_prose_record_with_two_licences_or_two_sources_makes_no_claim() {
        for record in [
            "https://github.com/a/b: the checkpoint is GPL-3.0, its base Apache-2.0\n",
            "https://github.com/a/b and https://github.com/c/d are MIT\n",
            "see https://example.org/a/b, MIT\n",
        ] {
            assert!(claims_of("NOTICE", record).is_empty(), "{record}");
        }
    }

    #[test]
    fn every_finding_counts_every_source_asked() {
        let table = "| source | licence |\n|---|---|\n| https://forge.invalid/gpl-3.0/a | Apache-2.0 |\n| https://forge.invalid/mit/b | Apache-2.0 |\n";
        let (f, _) = run(&[("PROVENANCE.md", table)], &[]);
        assert_eq!(f.len(), 2, "{f:?}");
        for finding in &f {
            let control = finding.positive_control.as_deref().unwrap_or_default();
            assert!(control.contains("2 source(s) asked"), "{control}");
        }
    }

    #[test]
    fn a_host_is_read_in_any_case_with_www_or_http() {
        for text in [
            "https://www.github.com/a/b",
            "http://github.com/a/b",
            "https://GitHub.com/a/b",
            "HTTPS://WWW.HUGGINGFACE.CO/o/m",
        ] {
            assert!(source_of(text).is_some(), "{text}");
        }
        assert_eq!(
            claims_of("NOTICE", "http://github.com/a/b is MIT\n").len(),
            1
        );
    }

    #[test]
    fn a_name_that_could_change_the_request_is_not_a_source() {
        for text in [
            "https://github.com/a/..",
            "https://github.com/a/b%2F..",
            "a b/c",
            "a/b/c",
            "https://evil.example/a/b",
        ] {
            assert!(source_of(text).is_none(), "{text}");
        }
        assert_eq!(
            source_of("https://github.com/a/b.git").map(|s| s.repo),
            Some("a/b".into())
        );
    }
}
