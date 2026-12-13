// SPDX-License-Identifier: MIT OR Apache-2.0
//! WSP-008: repositories agree on their conventions.
//!
//! **What this judges:** this repository against each `[[sibling_repository]]` of its `.coderipper.toml`, both as committed at
//! `HEAD`: the minimum Rust version, the settings in `rustfmt.toml`, the lint levels of the root `Cargo.toml` and the channel of
//! `rust-toolchain.toml`. One finding per item and sibling that differs, naming both values.
//!
//! **What it cannot see:** which side is right, CI templates, lints set in source attributes, manifests below the root, and
//! other languages. A sibling with no root `Cargo.toml` is noted and not compared.
//!
//! An entry that cannot be judged (not a checkout, a file that does not parse) is a finding, never a pass.

use super::{RepoView, Verdict};
use crate::config::{SiblingRepository, FILE_NAME};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::{BTreeMap, BTreeSet};

const ID: &str = crate::rule_id::WSP_008;
const MANIFEST: &str = "Cargo.toml";
const FORMAT_FILES: [&str; 2] = ["rustfmt.toml", ".rustfmt.toml"];
const TOOLCHAIN: &str = "rust-toolchain.toml";

/// The repository at the checkout an entry names.
type Open<'a> = dyn Fn(&str) -> Result<RepoView, String> + 'a;

pub(super) fn judge(view: &RepoView) -> Verdict {
    judge_with(view, &|checkout| {
        let root = view
            .root()
            .ok_or_else(|| "there is no directory to resolve the path from".to_string())?;
        let dir = crate::config::sibling_root(root, checkout)?;
        RepoView::from_git(&dir).map_err(|e| e.to_string())
    })
}

/// One compared thing: what it is called, the file it is read from here, and its settings by name.
struct Item {
    what: &'static str,
    file: &'static str,
    settings: BTreeMap<String, String>,
}

fn table(view: &RepoView, path: &str) -> Result<Option<toml::Table>, String> {
    let Some(text) = view.read(path) else {
        return Ok(None);
    };
    toml::from_str(&text)
        .map(Some)
        .map_err(|e| format!("{path} could not be parsed: {}", e.message()))
}

/// A string as itself, anything else as TOML writes it.
fn shown(value: &toml::Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_string)
}

fn section<'a>(table: &'a toml::Table, path: &[&str]) -> Option<&'a toml::Table> {
    path.iter()
        .try_fold(table, |t, key| t.get(*key).and_then(toml::Value::as_table))
}

fn minimum_rust(manifest: &toml::Table) -> BTreeMap<String, String> {
    // `rust-version.workspace = true` is a table, so it falls through to the workspace's own
    [&["package"][..], &["workspace", "package"][..]]
        .iter()
        .find_map(|path| {
            section(manifest, path)
                .and_then(|t| t.get("rust-version"))
                .and_then(toml::Value::as_str)
        })
        .map(|v| ("rust-version".to_string(), v.to_string()))
        .into_iter()
        .collect()
}

fn lint_levels(manifest: &toml::Table) -> BTreeMap<String, String> {
    let mut levels = BTreeMap::new();
    // the package's own tables are read last, so they win
    for path in [&["workspace", "lints"][..], &["lints"][..]] {
        for (tool, lints) in section(manifest, path).into_iter().flatten() {
            let Some(lints) = lints.as_table() else {
                continue; // `workspace = true`
            };
            for (name, value) in lints {
                let level = value.get("level").unwrap_or(value);
                levels.insert(format!("{tool}::{name}"), shown(level));
            }
        }
    }
    levels
}

fn items(view: &RepoView, manifest: &toml::Table) -> Result<[Item; 4], String> {
    let format_file = FORMAT_FILES
        .into_iter()
        .find(|f| view.has(f))
        .unwrap_or(FORMAT_FILES[0]);
    let format = table(view, format_file)?
        .unwrap_or_default()
        .iter()
        .map(|(k, v)| (k.clone(), shown(v)))
        .collect();
    let toolchain = table(view, TOOLCHAIN)?
        .and_then(|t| {
            section(&t, &["toolchain"])
                .and_then(|t| t.get("channel"))
                .map(shown)
        })
        .map(|c| ("channel".to_string(), c))
        .into_iter()
        .collect();
    Ok([
        Item {
            what: "minimum Rust",
            file: MANIFEST,
            settings: minimum_rust(manifest),
        },
        Item {
            what: "formatter settings",
            file: format_file,
            settings: format,
        },
        Item {
            what: "lint levels",
            file: MANIFEST,
            settings: lint_levels(manifest),
        },
        Item {
            what: "pinned toolchain",
            file: TOOLCHAIN,
            settings: toolchain,
        },
    ])
}

/// `name: this here, that there` for every setting the two do not share.
fn differences(here: &BTreeMap<String, String>, there: &BTreeMap<String, String>) -> Vec<String> {
    let names: BTreeSet<&String> = here.keys().chain(there.keys()).collect();
    let value = |map: &BTreeMap<String, String>, name: &str| {
        map.get(name)
            .map_or_else(|| "not set".to_string(), Clone::clone)
    };
    names
        .into_iter()
        .filter(|name| here.get(*name) != there.get(*name))
        .map(|name| {
            format!(
                "{name}: {} here, {} there",
                value(here, name),
                value(there, name)
            )
        })
        .collect()
}

fn finding(project: &str, file: &str, subject: &str, summary: String, detail: String) -> Finding {
    Finding::absence(
        ID,
        Severity::Low,
        Confidence::Medium,
        project,
        summary,
        detail,
        format!("read [[sibling_repository]] in {FILE_NAME} and compare both repositories at HEAD"),
    )
    .location(Location::new(file, None))
    .subject(subject)
}

fn unusable(project: &str, entry: &SiblingRepository, why: &str) -> Finding {
    let checkout = entry.checkout.as_str();
    finding(
        project,
        FILE_NAME,
        checkout,
        format!("the [[sibling_repository]] entry for `{checkout}` cannot be judged: {why}"),
        "Correct or remove the entry; until then nothing is compared with it.".into(),
    )
}

fn judge_with(view: &RepoView, open: &Open) -> Verdict {
    let Some(text) = view.read(FILE_NAME) else {
        return Verdict::NotApplicable(format!("no {FILE_NAME} declares a [[sibling_repository]]"));
    };
    let entries = match crate::config::sibling_repositories(&text) {
        Ok(entries) if entries.is_empty() => {
            return Verdict::NotApplicable(format!(
                "{FILE_NAME} declares no [[sibling_repository]]"
            ))
        }
        Ok(entries) => entries,
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let here = match table(view, MANIFEST) {
        Ok(Some(manifest)) => items(view, &manifest),
        Ok(None) => {
            return Verdict::NotApplicable(format!(
                "no root {MANIFEST} is tracked: only Rust conventions are compared"
            ))
        }
        Err(e) => Err(e),
    };
    let here = match here {
        Ok(here) => here,
        Err(e) => return Verdict::NotApplicable(e),
    };
    let project = view.name();
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    for entry in &entries {
        let checkout = entry.checkout.as_str();
        let there = open(checkout).and_then(|sibling| {
            table(&sibling, MANIFEST)?
                .map(|manifest| items(&sibling, &manifest))
                .transpose()
        });
        let there = match there {
            Ok(Some(there)) => there,
            Ok(None) => {
                notes.push(format!(
                    "`{checkout}` has no root {MANIFEST}, so its conventions were not compared"
                ));
                continue;
            }
            Err(why) => {
                findings.push(unusable(project, entry, &why));
                continue;
            }
        };
        for (ours, theirs) in here.iter().zip(&there) {
            let differ = differences(&ours.settings, &theirs.settings);
            if differ.is_empty() {
                continue;
            }
            let file = if view.has(ours.file) {
                ours.file
            } else {
                FILE_NAME
            };
            findings.push(finding(
                project,
                file,
                &format!("{checkout}: {}", ours.what),
                format!(
                    "{} differ from `{checkout}`: {}",
                    ours.what,
                    differ.join("; ")
                ),
                format!(
                    "Align one side, or record why they differ. The sibling is listed because: {}",
                    entry.reason
                ),
            ));
        }
    }
    if notes.len() == entries.len() {
        return Verdict::NotApplicable(notes.join("; "));
    }
    Verdict::Noted(findings, notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "[[sibling_repository]]\ncheckout = \"../other\"\nreason = \"r\"\n";
    const PLAIN: &str = "[package]\nname = \"a\"\nrust-version = \"1.80\"\n";

    fn run(here: &[(&str, &str)], there: &[(&str, &str)]) -> Verdict {
        let mut files = here.to_vec();
        files.push((FILE_NAME, CONFIG));
        let view = RepoView::from_files(&files);
        judge_with(&view, &|_| Ok(RepoView::from_files(there)))
    }

    fn summaries(here: &[(&str, &str)], there: &[(&str, &str)]) -> Vec<String> {
        match run(here, there) {
            Verdict::Noted(f, _) | Verdict::Findings(f) => {
                f.into_iter().map(|f| f.summary).collect()
            }
            Verdict::NotApplicable(why) => panic!("not applicable: {why}"),
        }
    }

    #[test]
    fn each_item_that_differs_is_one_finding_naming_both_values() {
        let here = [
            (
                MANIFEST,
                "[package]\nrust-version = \"1.80\"\n[lints.rust]\nunsafe_code = \"forbid\"\n",
            ),
            ("rustfmt.toml", "max_width = 100\n"),
            (TOOLCHAIN, "[toolchain]\nchannel = \"1.90\"\n"),
        ];
        let there = [(MANIFEST, "[package]\nrust-version = \"1.75\"\n")];
        assert_eq!(
            summaries(&here, &there),
            [
                "minimum Rust differ from `../other`: rust-version: 1.80 here, 1.75 there",
                "formatter settings differ from `../other`: max_width: 100 here, not set there",
                "lint levels differ from `../other`: rust::unsafe_code: forbid here, not set there",
                "pinned toolchain differ from `../other`: channel: 1.90 here, not set there",
            ]
        );
    }

    #[test]
    fn the_same_conventions_written_two_ways_are_clean() {
        let here = [(
            MANIFEST,
            "[package]\nrust-version.workspace = true\n[lints]\nworkspace = true\n\
             [workspace.package]\nrust-version = \"1.80\"\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n",
        )];
        let there = [(
            MANIFEST,
            "[package]\nrust-version = \"1.80\"\n[lints.rust]\nunsafe_code = { level = \"forbid\" }\n",
        )];
        assert!(summaries(&here, &there).is_empty());
    }

    #[test]
    fn a_sibling_that_cannot_be_read_or_parsed_is_a_finding() {
        let here = [(MANIFEST, PLAIN)];
        let got = summaries(&here, &[(MANIFEST, "[package")]);
        assert!(got[0].contains("cannot be judged"), "{got:?}");
        let mut files = here.to_vec();
        files.push((FILE_NAME, CONFIG));
        let view = RepoView::from_files(&files);
        match judge_with(&view, &|_| Err("absent".into())) {
            Verdict::Noted(f, _) => assert!(f[0].summary.ends_with("cannot be judged: absent")),
            _ => panic!("expected a finding"),
        }
    }

    #[test]
    fn nothing_to_compare_is_not_applicable_never_clean() {
        assert!(matches!(
            run(&[("package.json", "{}")], &[(MANIFEST, PLAIN)]),
            Verdict::NotApplicable(_)
        ));
        assert!(matches!(
            run(&[(MANIFEST, PLAIN)], &[("package.json", "{}")]),
            Verdict::NotApplicable(_)
        ));
    }
}
