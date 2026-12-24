// SPDX-License-Identifier: MIT OR Apache-2.0
//! [`NeutralModule`]: the language-neutral rules, built in. They read the repository's tracked files (manifests, lockfiles, CI
//! workflows, documents), never a parser's output, so one implementation serves every language.
//!
//! The module answers the same protocol as [`super::RustModule`], in process. Every rule id it claims is a catalog id
//! (`SUP-001`), and each claim carries the conformance fixture that earns it (`conformance/<rule>/`, run by this repository's own
//! tests). What each rule judges is stated in its own file, with what it cannot see: these are narrow, deterministic readings
//! of broader rules, and the module says so rather than claiming the whole rule.
//!
//! Files are read from `HEAD` (`git ls-tree`, `git show`), as the Rust checks analyse `HEAD`, so a dirty working tree changes
//! nothing. A project that is not a git repository with a commit is an error for every rule, never a clean run.

mod aih007;
mod api008;
mod architecture_ratchet;
mod ci_security;
mod con005;
mod con010;
mod con012;
mod concurrency;
mod conflict_marker;
mod cor002;
mod cor003;
mod cor006;
mod cor007;
mod cor012;
mod deadline;
mod doc003;
mod doc005;
mod doc007;
mod doc009;
mod efx003;
mod efx005;
mod efx007;
mod err001;
mod err002;
mod err003;
mod err005;
mod err007;
mod err011;
mod ext001;
mod ext002;
mod ext003;
mod ext004;
mod ext005;
mod ext007;
mod global_state;
mod licence;
mod licence_compat;
mod licence_gate;
mod licence_manifest;
mod lint_suppression;
mod lock_order;
mod mod007;
mod ops001;
mod ops002;
mod ops003;
mod ops007;
mod ops009;
mod ops010;
mod ops012;
mod patent_index;
mod patent_sweep;
mod perf;
mod prf003;
mod prf004;
mod prf005;
mod prf006;
mod prf020;
pub(crate) use prf006::has_benchmark;
pub(crate) mod py_source;
mod rdb002;
mod rdb003;
mod rdb004;
mod rdb007;
mod rdb008;
mod rel002;
mod rel006;
mod rel009;
mod rel011;
mod rust_package;
mod rust_src;
mod sec001;
mod sec004;
mod sec005;
mod sec007;
mod sec012;
mod sensitive_output;
mod sup001;
mod sup004;
mod sup005;
mod sup006;
mod sup009;
mod sup010;
mod sup011;
mod sup013;
mod sup018;
mod sup019;
mod sup021;
mod support_statement;
mod surface;
mod test_artifact_path;
pub(crate) mod ts_source;
mod tst003;
mod tst004;
mod tst006;
mod tst009;
mod typ001;
mod typ002;
mod typ004;
mod typ005;
mod typ006;
mod typ007;
mod typ008;
#[cfg(test)]
mod variants;
mod version_changelog;
mod wsp001;
mod wsp002;
mod wsp003;
mod wsp008;

use super::{
    Capabilities, ErrorKind, Event, Hello, Module, ModuleOutput, ModuleSummary, Request, RuleClaim,
    RuleRan, RuleResult,
};
use crate::finding::Finding;
#[cfg(test)]
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What a rule concluded about the repository it was shown.
pub(crate) enum Verdict {
    /// It ran; these are its findings (none means the rule is clean).
    Findings(Vec<Finding>),
    /// As `Findings`, with notes the run prints beside them (they never change the verdict).
    Noted(Vec<Finding>, Vec<String>),
    /// The rule does not apply to this repository (the reason is shown). A coverage gap, never "clean".
    NotApplicable(String),
}

/// One rule: its catalog id and the function that judges a repository.
struct Rule {
    id: &'static str,
    judge: fn(&RepoView) -> Verdict,
}

const RULES: &[Rule] = &[
    Rule {
        id: "SUP-001",
        judge: sup001::judge,
    },
    Rule {
        id: "SUP-004",
        judge: sup004::judge,
    },
    Rule {
        id: "SUP-011",
        judge: sup011::judge,
    },
    Rule {
        id: "DOC-005",
        judge: doc005::judge,
    },
    Rule {
        id: "DOC-003",
        judge: doc003::judge,
    },
    Rule {
        id: "MOD-007",
        judge: mod007::judge,
    },
    Rule {
        id: "DOC-007",
        judge: doc007::judge,
    },
    Rule {
        id: "OPS-001",
        judge: ops001::judge,
    },
    Rule {
        id: "DOC-009",
        judge: doc009::judge,
    },
    Rule {
        id: "WSP-001",
        judge: wsp001::judge,
    },
    Rule {
        id: "WSP-002",
        judge: wsp002::judge,
    },
    Rule {
        id: "WSP-003",
        judge: wsp003::judge,
    },
    Rule {
        id: "WSP-008",
        judge: wsp008::judge,
    },
    Rule {
        id: "GOV-010",
        judge: lint_suppression::judge,
    },
    Rule {
        id: "test-artifact-path",
        judge: test_artifact_path::judge,
    },
    Rule {
        id: "architecture-ratchet",
        judge: architecture_ratchet::judge,
    },
    Rule {
        id: "GOV-011",
        judge: conflict_marker::judge,
    },
    Rule {
        id: "SUP-014",
        judge: patent_index::judge,
    },
    Rule {
        id: "SUP-016",
        judge: licence::judge,
    },
    Rule {
        id: "SUP-017",
        judge: ci_security::judge,
    },
    Rule {
        id: "WSP-012",
        judge: version_changelog::judge,
    },
    Rule {
        id: "WSP-013",
        judge: patent_sweep::judge,
    },
    Rule {
        id: "CON-006",
        judge: lock_order::judge,
    },
    Rule {
        id: "OPS-012",
        judge: ops012::judge,
    },
    Rule {
        id: "OPS-010",
        judge: ops010::judge,
    },
    Rule {
        id: "WSP-014",
        judge: support_statement::judge,
    },
    Rule {
        id: "RDB-008",
        judge: rdb008::judge,
    },
    Rule {
        id: "EFX-003",
        judge: efx003::judge,
    },
    Rule {
        id: "SEC-004",
        judge: sec004::judge,
    },
    Rule {
        id: "CON-002",
        judge: concurrency::judge_con002,
    },
    Rule {
        id: "CON-003",
        judge: concurrency::judge_con003,
    },
    Rule {
        id: "CON-004",
        judge: concurrency::judge_con004,
    },
    Rule {
        id: "API-004",
        judge: surface::judge_api004,
    },
    Rule {
        id: "API-009",
        judge: surface::judge_api009,
    },
    Rule {
        id: "COR-001",
        judge: surface::judge_cor001,
    },
    Rule {
        id: "ERR-004",
        judge: surface::judge_err004,
    },
    Rule {
        id: "ERR-005",
        judge: err005::judge,
    },
    Rule {
        id: "SEC-001",
        judge: sec001::judge,
    },
    Rule {
        id: "SEC-005",
        judge: sec005::judge,
    },
    Rule {
        id: "EXT-003",
        judge: ext003::judge,
    },
    Rule {
        id: "TYP-007",
        judge: typ007::judge,
    },
    Rule {
        id: "SUP-006",
        judge: sup006::judge,
    },
    Rule {
        id: "RDB-003",
        judge: rdb003::judge,
    },
    Rule {
        id: "SUP-021",
        judge: sup021::judge,
    },
    Rule {
        id: "SUP-013",
        judge: sup013::judge,
    },
    Rule {
        id: "API-008",
        judge: api008::judge,
    },
    Rule {
        id: "AIH-007",
        judge: aih007::judge,
    },
    Rule {
        id: "EXT-007",
        judge: ext007::judge,
    },
    Rule {
        id: "CON-010",
        judge: con010::judge,
    },
    Rule {
        id: "CON-012",
        judge: con012::judge,
    },
    Rule {
        id: "TYP-005",
        judge: typ005::judge,
    },
    Rule {
        id: "SEC-007",
        judge: sec007::judge_threat,
    },
    Rule {
        id: "REL-007",
        judge: sec007::judge_failure,
    },
    Rule {
        id: "SUP-009",
        judge: sup009::judge,
    },
    Rule {
        id: "OPS-009",
        judge: ops009::judge,
    },
    Rule {
        id: "SUP-005",
        judge: sup005::judge,
    },
    Rule {
        id: "ERR-001",
        judge: err001::judge,
    },
    Rule {
        id: "ERR-003",
        judge: err003::judge,
    },
    Rule {
        id: "TYP-006",
        judge: typ006::judge,
    },
    Rule {
        id: "PRF-003",
        judge: prf003::judge,
    },
    Rule {
        id: "PRF-004",
        judge: prf004::judge,
    },
    Rule {
        id: "PRF-005",
        judge: prf005::judge,
    },
    Rule {
        id: "PRF-006",
        judge: prf006::judge,
    },
    Rule {
        id: "SUP-018",
        judge: sup018::judge,
    },
    Rule {
        id: "SUP-019",
        judge: sup019::judge,
    },
    Rule {
        id: "PRF-009",
        judge: perf::prf009,
    },
    Rule {
        id: "PRF-015",
        judge: perf::prf015,
    },
    Rule {
        id: "PRF-019",
        judge: perf::prf019,
    },
    Rule {
        id: "PRF-020",
        judge: prf020::judge,
    },
    Rule {
        id: "RDB-004",
        judge: rdb004::judge,
    },
    Rule {
        id: "RDB-007",
        judge: rdb007::judge,
    },
    Rule {
        id: "TST-003",
        judge: tst003::judge,
    },
    Rule {
        id: "TST-006",
        judge: tst006::judge,
    },
    Rule {
        id: "TST-009",
        judge: tst009::judge,
    },
    Rule {
        id: "EXT-002",
        judge: ext002::judge,
    },
    Rule {
        id: "ERR-009",
        judge: sensitive_output::judge_err009,
    },
    Rule {
        id: "OPS-003",
        judge: ops003::judge,
    },
    Rule {
        id: "EFX-002",
        judge: global_state::judge_efx002,
    },
    Rule {
        id: "CON-011",
        judge: global_state::judge_con011,
    },
    Rule {
        id: "EFX-007",
        judge: efx007::judge,
    },
    Rule {
        id: "EFX-005",
        judge: efx005::judge,
    },
    Rule {
        id: "REL-006",
        judge: rel006::judge,
    },
    Rule {
        id: "TYP-008",
        judge: typ008::judge,
    },
    Rule {
        id: "REL-011",
        judge: rel011::judge,
    },
    Rule {
        id: "REL-009",
        judge: rel009::judge,
    },
    Rule {
        id: "TYP-001",
        judge: typ001::judge,
    },
    Rule {
        id: "TYP-002",
        judge: typ002::judge,
    },
    Rule {
        id: "COR-006",
        judge: cor006::judge,
    },
    Rule {
        id: "SEC-012",
        judge: sec012::judge,
    },
    Rule {
        id: "EXT-004",
        judge: ext004::judge,
    },
    Rule {
        id: "EXT-005",
        judge: ext005::judge,
    },
    Rule {
        id: "CON-008",
        judge: deadline::judge_con008,
    },
    Rule {
        id: "REL-001",
        judge: deadline::judge_rel001,
    },
    Rule {
        id: "ERR-011",
        judge: err011::judge,
    },
    Rule {
        id: "CON-005",
        judge: con005::judge,
    },
    Rule {
        id: "RDB-002",
        judge: rdb002::judge,
    },
    Rule {
        id: "OPS-002",
        judge: ops002::judge,
    },
    Rule {
        id: "TYP-004",
        judge: typ004::judge,
    },
    Rule {
        id: "ERR-007",
        judge: err007::judge,
    },
    Rule {
        id: "OPS-007",
        judge: ops007::judge,
    },
    Rule {
        id: "ERR-002",
        judge: err002::judge,
    },
    Rule {
        id: "REL-002",
        judge: rel002::judge,
    },
    Rule {
        id: "EXT-001",
        judge: ext001::judge,
    },
    Rule {
        id: "COR-002",
        judge: cor002::judge,
    },
    Rule {
        id: "COR-003",
        judge: cor003::judge,
    },
    Rule {
        id: "COR-007",
        judge: cor007::judge,
    },
    Rule {
        id: "COR-012",
        judge: cor012::judge,
    },
    Rule {
        id: "TST-004",
        judge: tst004::judge,
    },
    Rule {
        id: "SUP-010",
        judge: sup010::judge,
    },
    Rule {
        id: "SUP-022",
        judge: licence_manifest::judge_sup022,
    },
    Rule {
        id: "SUP-023",
        judge: licence_manifest::judge_sup023,
    },
    Rule {
        id: "SUP-024",
        judge: licence_manifest::judge_sup024,
    },
    Rule {
        id: "SUP-025",
        judge: licence_manifest::judge_sup025,
    },
    Rule {
        id: "SUP-026",
        judge: licence_manifest::judge_sup026,
    },
];

/// The rules this module can check, in the order it reports them.
pub fn rule_ids() -> Vec<&'static str> {
    RULES.iter().map(|r| r.id).collect()
}

/// The rules of [`rule_ids`] that no profile runs on its own: they are claimed and proven like the others, and run when asked for
/// by id (`check EFX-003`). A rule is here when the portfolio run found too many false findings to put it in front of everyone.
pub fn opt_in_rule_ids() -> &'static [&'static str] {
    &[
        "EFX-003", "CON-003", "CON-004", "SEC-005", "API-009", "COR-001", "ERR-004", "SEC-007",
        "REL-007", "ERR-001", "TYP-006", "EXT-002", "TYP-005", "RDB-004", "RDB-007", "PRF-003",
        "PRF-005", "COR-007", "COR-003", "EXT-001", "CON-005", "ERR-011", "CON-008", "REL-001",
        "EFX-002", "CON-011", "OPS-003", "ERR-009", "TST-006", "TST-004", "TST-009", "SUP-010",
        "AIH-007", "SUP-013", "EFX-007", "CON-010", "REL-009", "TYP-002", "EXT-004", "COR-006",
        "API-008", "CON-012", "RDB-003", "SUP-021", "COR-012", "DOC-003", "PRF-006", "MOD-007",
        "EFX-005", "RDB-002", "OPS-002", "TYP-004", "ERR-007", "OPS-007", "ERR-002", "REL-002",
        "ERR-003", "ERR-005", "SEC-001", "COR-002", "SUP-019", "REL-006", "EXT-005", "DOC-007",
        "OPS-001", "REL-011", "TYP-008",
    ]
}

/// Where a [`RepoView`] gets its files.
enum Source {
    /// `HEAD` of the git repository at this directory.
    Git(PathBuf),
    /// Files held in memory (unit tests).
    #[cfg(test)]
    Memory(BTreeMap<String, String>),
}

/// The tracked files of a repository at `HEAD`: the list of paths, and their contents on demand.
pub(crate) struct RepoView {
    name: String,
    files: Vec<String>,
    source: Source,
    /// The tree a branch started from, for tests (`None`: no base can be found).
    #[cfg(test)]
    base: Option<BTreeMap<String, String>>,
}

/// The branches whose merge-base with `HEAD` is where a change started, in the order they are tried.
const DEFAULT_BRANCHES: &[&str] = &["origin/HEAD", "origin/main", "origin/master"];

/// Where [`RepoView::base`] got the tree a branch started from.
pub(crate) enum Base {
    /// The tree of the merge-base commit.
    Tree(BaseTree),
    /// `HEAD` is the base, so there is nothing to compare (a run on the default branch). The reason is shown.
    SameAsHead(String),
    /// No base could be found (no default branch, or a clone without the history). A coverage gap, never "clean".
    Gap(String),
}

/// The files of the commit a branch started from.
pub(crate) struct BaseTree {
    how: String,
    source: BaseSource,
}

enum BaseSource {
    Git {
        root: PathBuf,
        sha: String,
    },
    #[cfg(test)]
    Memory(BTreeMap<String, String>),
}

impl BaseTree {
    /// How the base was chosen, for a message: `the merge-base of HEAD with origin/main (abc1234)`.
    pub(crate) fn how(&self) -> &str {
        &self.how
    }

    /// Every path the base tracked, sorted, with forward slashes; empty when git cannot list the tree.
    pub(crate) fn paths(&self) -> Vec<String> {
        match &self.source {
            #[cfg(test)]
            BaseSource::Memory(map) => map.keys().cloned().collect(),
            BaseSource::Git { root, sha } => {
                let Ok(output) = crate::conformance::git_command(root)
                    .args(["ls-tree", "-r", "-z", "--name-only", sha])
                    .output()
                else {
                    return Vec::new();
                };
                if !output.status.success() {
                    return Vec::new();
                }
                let mut paths: Vec<String> = output
                    .stdout
                    .split(|&byte| byte == 0)
                    .filter(|path| !path.is_empty())
                    .map(|path| String::from_utf8_lossy(path).into_owned())
                    .collect();
                paths.sort();
                paths
            }
        }
    }

    /// The commits of the branch: those reachable from `HEAD` and not from the base, merges left out, newest first, each as
    /// `(abbreviated hash, full message)`. `None` when git cannot say (or the base is held in memory, in unit tests).
    pub(crate) fn commit_messages(&self) -> Option<Vec<(String, String)>> {
        match &self.source {
            #[cfg(test)]
            BaseSource::Memory(_) => None,
            BaseSource::Git { root, sha } => {
                let output = crate::conformance::git_command(root)
                    .args(["log", "--no-merges", "--format=%h%x1f%B%x1e"])
                    .arg(format!("{sha}..HEAD"))
                    .output()
                    .ok()?;
                if !output.status.success() {
                    return None;
                }
                let text = String::from_utf8_lossy(&output.stdout).into_owned();
                Some(
                    text.split('\u{1e}')
                        .filter_map(|record| {
                            let (hash, message) =
                                record.trim_start_matches('\n').split_once('\u{1f}')?;
                            Some((hash.to_string(), message.to_string()))
                        })
                        .collect(),
                )
            }
        }
    }

    /// The text of a file as the base had it; `None` when the base did not have it.
    pub(crate) fn read(&self, path: &str) -> Option<String> {
        match &self.source {
            #[cfg(test)]
            BaseSource::Memory(map) => map.get(path).cloned(),
            BaseSource::Git { root, sha } => {
                let output = crate::conformance::git_command(root)
                    .arg("show")
                    .arg(format!("{sha}:./{path}"))
                    .output()
                    .ok()?;
                output.status.success().then(|| {
                    let text = String::from_utf8_lossy(&output.stdout);
                    text.strip_prefix('\u{feff}').unwrap_or(&text).to_string()
                })
            }
        }
    }
}

/// Stdout of `git` in `root`, trimmed; the error is git's own message.
fn git_out(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = crate::conformance::git_command(root)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

impl RepoView {
    /// The directory the files come from; `None` for files held in memory (unit tests).
    pub(crate) fn root(&self) -> Option<&Path> {
        match &self.source {
            Source::Git(root) => Some(root),
            #[cfg(test)]
            Source::Memory(_) => None,
        }
    }

    /// The repository at `root`, as committed at `HEAD`.
    pub(crate) fn from_git(root: &Path) -> anyhow::Result<Self> {
        let output = crate::conformance::git_command(root)
            .args(["ls-tree", "-r", "-z", "--name-only", "HEAD"])
            .output()
            .map_err(|e| anyhow::anyhow!("cannot run git: {e}"))?;
        if !output.status.success() {
            anyhow::bail!(
                "{} is not a git repository with a commit (the rules read HEAD): {}",
                root.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        let mut files: Vec<String> = String::from_utf8_lossy(&output.stdout)
            .split('\0')
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect();
        files.sort();
        Ok(Self {
            name: root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            files,
            source: Source::Git(root.to_path_buf()),
            #[cfg(test)]
            base: None,
        })
    }

    /// The commit this branch started from: the merge-base of `HEAD` with `origin/HEAD`, else `origin/main`, else `origin/master`.
    pub(crate) fn base(&self) -> Base {
        #[cfg(test)]
        let Source::Git(root) = &self.source
        else {
            return match &self.base {
                Some(map) => Base::Tree(BaseTree {
                    how: "the test base".into(),
                    source: BaseSource::Memory(map.clone()),
                }),
                None => Base::Gap("the test view has no base".into()),
            };
        };
        #[cfg(not(test))]
        let Source::Git(root) = &self.source;
        for candidate in DEFAULT_BRANCHES {
            let spec = format!("{candidate}^{{commit}}");
            if git_out(root, &["rev-parse", "--verify", "-q", &spec]).is_err() {
                continue;
            }
            let Ok(head) = git_out(root, &["rev-parse", "HEAD"]) else {
                break;
            };
            return match git_out(root, &["merge-base", "HEAD", candidate]) {
                Ok(sha) if sha == head => Base::SameAsHead(format!(
                    "HEAD is the merge-base of HEAD with {candidate}, so there is no branch to compare (a run on the default branch)"
                )),
                Ok(sha) => Base::Tree(BaseTree {
                    how: format!(
                        "the merge-base of HEAD with {candidate} ({})",
                        sha.chars().take(7).collect::<String>()
                    ),
                    source: BaseSource::Git {
                        root: root.clone(),
                        sha,
                    },
                }),
                Err(_) => Base::Gap(format!(
                    "HEAD and {candidate} share no commit here (a shallow clone does not have the history): fetch the full history (`fetch-depth: 0`)"
                )),
            };
        }
        Base::Gap(
            "the repository has no origin/HEAD, origin/main or origin/master to take a base from"
                .into(),
        )
    }

    /// A repository made of these `(path, contents)` pairs.
    #[cfg(test)]
    pub(crate) fn from_files(files: &[(&str, &str)]) -> Self {
        let map: BTreeMap<String, String> = files
            .iter()
            .map(|(p, c)| ((*p).to_string(), (*c).to_string()))
            .collect();
        Self {
            name: "repo".into(),
            files: map.keys().cloned().collect(),
            source: Source::Memory(map),
            base: None,
        }
    }

    /// As [`RepoView::from_files`], with the files the branch started from (`None`: no base).
    #[cfg(test)]
    pub(crate) fn from_files_with_base(
        files: &[(&str, &str)],
        base: Option<&[(&str, &str)]>,
    ) -> Self {
        let mut view = Self::from_files(files);
        view.base = base.map(|b| {
            b.iter()
                .map(|(p, c)| ((*p).to_string(), (*c).to_string()))
                .collect()
        });
        view
    }

    /// The project's directory name (what a finding's `project` says).
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// Every tracked path, sorted, with forward slashes.
    pub(crate) fn paths(&self) -> &[String] {
        &self.files
    }

    /// Whether `path` is tracked.
    pub(crate) fn has(&self, path: &str) -> bool {
        self.files
            .binary_search_by(|f| f.as_str().cmp(path))
            .is_ok()
    }

    /// The tracked paths with a line matching `pattern` (an extended regular expression), asked of git in one call so that a
    /// rule need not read every blob. `None` when git cannot say (or this view is not a git repository): the caller then reads
    /// every file. Every path git names must be one this view tracks, or the answer is not trusted.
    pub(crate) fn paths_matching(&self, pattern: &str) -> Option<Vec<String>> {
        // an in-memory view (tests only) has no git to ask
        #[cfg(test)]
        let Source::Git(root) = &self.source
        else {
            return None;
        };
        #[cfg(not(test))]
        let Source::Git(root) = &self.source;
        let output = crate::conformance::git_command(root)
            .args(["grep", "-l", "-z", "-I", "-E", pattern, "HEAD", "--", "."])
            .output()
            .ok()?;
        // exit 1 is "no match"; anything else that is not success is a failure
        if !output.status.success() && output.status.code() != Some(1) {
            return None;
        }
        let mut found = Vec::new();
        for entry in String::from_utf8_lossy(&output.stdout).split(' ') {
            if entry.is_empty() {
                continue;
            }
            let path = entry.strip_prefix("HEAD:")?;
            if !self.has(path) {
                return None;
            }
            found.push(path.to_string());
        }
        Some(found)
    }

    /// The text of a tracked file (invalid UTF-8 is replaced); `None` when it is not tracked or cannot be read.
    pub(crate) fn read(&self, path: &str) -> Option<String> {
        if !self.has(path) {
            return None;
        }
        match &self.source {
            #[cfg(test)]
            Source::Memory(map) => map.get(path).cloned(),
            Source::Git(root) => {
                let output = crate::conformance::git_command(root)
                    .arg("show")
                    // `./`: relative to the project directory, which may be a subdirectory of the repository
                    .arg(format!("HEAD:./{path}"))
                    .output()
                    .ok()?;
                output.status.success().then(|| {
                    let text = String::from_utf8_lossy(&output.stdout);
                    text.strip_prefix('\u{feff}').unwrap_or(&text).to_string()
                })
            }
        }
    }
}

/// The directory part of a tracked path (`""` for a file at the root).
pub(crate) fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// The file-name part of a path.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// `dir` and each of its ancestors, nearest first, ending with the root (`""`).
pub(crate) fn dir_and_ancestors(dir: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current = dir;
    loop {
        found.push(current.to_string());
        if current.is_empty() {
            return found;
        }
        current = dir_of(current);
    }
}

/// `dir/name`, or just `name` for the root.
pub(crate) fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}

/// The language-neutral rules, answering the module protocol in process.
#[derive(Debug, Default, Clone, Copy)]
pub struct NeutralModule;

impl NeutralModule {
    /// The module.
    pub fn new() -> Self {
        Self
    }
}

/// The rules whose claim is earned: each has a seeded-defect fixture and a clean twin under `conformance/`
/// (`tests/neutral_module.rs` fails if this list and the fixtures disagree).
/// Rules whose check reads the files of some languages only (the coverage report shows the others as gaps). `SUP-001` reads
/// Cargo manifests and lockfiles (`rust`) and npm-family manifests and lockfiles (`typescript`, which stands for the
/// JavaScript family); Python, Go and the rest are not read.
const READS_ONLY: &[(&str, &[&str])] = &[
    ("SUP-001", &["rust", "typescript"]),
    ("SUP-014", &["rust", "typescript", "python"]),
    ("CON-006", &["rust"]),
    ("OPS-012", &["rust"]),
    ("OPS-010", &["rust"]),
    ("CON-002", &["rust"]),
    ("CON-003", &["rust"]),
    ("CON-004", &["rust"]),
    ("API-004", &["rust"]),
    ("API-009", &["rust"]),
    ("COR-001", &["rust"]),
    ("ERR-004", &["rust"]),
    ("ERR-005", &["rust", "typescript"]),
    ("SEC-001", &["rust"]),
    ("SEC-005", &["rust"]),
    ("SEC-004", &["rust"]),
    ("EXT-003", &["rust"]),
    ("TYP-007", &["rust"]),
    ("SUP-006", &["rust"]),
    ("RDB-003", &["rust"]),
    ("SUP-021", &["rust"]),
    ("SUP-013", &["rust"]),
    ("API-008", &["rust"]),
    ("EXT-007", &["rust"]),
    ("CON-010", &["rust"]),
    ("CON-012", &["rust"]),
    ("TYP-005", &["rust"]),
    ("SUP-005", &["rust"]),
    ("ERR-001", &["rust"]),
    ("ERR-003", &["rust"]),
    ("TYP-006", &["rust"]),
    ("PRF-003", &["rust"]),
    ("PRF-004", &["rust", "typescript"]),
    ("PRF-005", &["rust"]),
    ("PRF-009", &["rust"]),
    ("PRF-015", &["rust"]),
    ("PRF-019", &["rust"]),
    ("PRF-020", &["rust"]),
    ("RDB-004", &["rust"]),
    ("RDB-007", &["rust"]),
    ("TST-003", &["rust"]),
    ("TST-006", &["rust"]),
    ("TST-009", &["rust"]),
    ("EXT-002", &["rust"]),
    ("ERR-009", &["rust"]),
    ("SEC-008", &["rust"]),
    ("OPS-003", &["rust"]),
    ("EFX-002", &["rust"]),
    ("CON-011", &["rust"]),
    ("EFX-007", &["rust"]),
    ("EFX-005", &["rust", "typescript"]),
    ("REL-006", &["rust", "typescript"]),
    ("REL-009", &["rust"]),
    ("REL-011", &["rust"]),
    ("TYP-008", &["rust"]),
    ("TYP-001", &["rust"]),
    ("TYP-002", &["rust"]),
    ("test-artifact-path", &["rust"]),
    ("COR-006", &["rust"]),
    ("SEC-012", &["rust"]),
    ("EXT-004", &["rust"]),
    ("EXT-005", &["typescript", "python"]),
    ("CON-008", &["rust"]),
    ("REL-001", &["rust"]),
    ("ERR-011", &["rust"]),
    ("CON-005", &["rust"]),
    ("RDB-002", &["rust"]),
    ("OPS-002", &["rust"]),
    ("TYP-004", &["rust"]),
    ("ERR-007", &["rust", "typescript"]),
    ("ERR-002", &["rust", "typescript"]),
    ("REL-002", &["rust"]),
    ("EXT-001", &["rust"]),
    ("COR-002", &["rust"]),
    ("COR-003", &["rust"]),
    ("COR-007", &["rust"]),
    ("COR-012", &["rust"]),
    ("TST-004", &["rust"]),
    ("WSP-003", &["rust"]),
    ("WSP-002", &["rust"]),
    ("WSP-008", &["rust"]),
];

const PROVEN: &[&str] = &[
    "SUP-001",
    "SUP-004",
    "SUP-011",
    "DOC-005",
    "DOC-003",
    "MOD-007",
    "DOC-007",
    "OPS-001",
    "DOC-009",
    "WSP-001",
    "WSP-002",
    "WSP-003",
    "WSP-008",
    "GOV-010",
    "test-artifact-path",
    "architecture-ratchet",
    "GOV-011",
    "SUP-014",
    "SUP-016",
    "SUP-017",
    "WSP-012",
    "WSP-013",
    "CON-006",
    "OPS-012",
    "OPS-010",
    "WSP-014",
    "RDB-008",
    "EFX-003",
    "SEC-004",
    "CON-002",
    "CON-003",
    "CON-004",
    "API-004",
    "API-009",
    "COR-001",
    "ERR-004",
    "ERR-005",
    "SEC-001",
    "SEC-005",
    "EXT-003",
    "TYP-007",
    "SUP-006",
    "RDB-003",
    "SUP-021",
    "SUP-013",
    "API-008",
    "AIH-007",
    "EXT-007",
    "CON-010",
    "CON-012",
    "TYP-005",
    "SEC-007",
    "REL-007",
    "SUP-009",
    "OPS-009",
    "SUP-005",
    "ERR-001",
    "TYP-006",
    "ERR-003",
    "PRF-003",
    "PRF-004",
    "PRF-005",
    "PRF-006",
    "PRF-009",
    "PRF-015",
    "PRF-019",
    "PRF-020",
    "SUP-018",
    "SUP-019",
    "RDB-004",
    "RDB-007",
    "TST-003",
    "TST-006",
    "TST-009",
    "EXT-002",
    "OPS-003",
    "ERR-011",
    "CON-005",
    "RDB-002",
    "OPS-002",
    "TYP-004",
    "ERR-007",
    "OPS-007",
    "ERR-002",
    "REL-002",
    "EXT-001",
    "COR-002",
    "COR-003",
    "COR-007",
    "COR-012",
    "CON-008",
    "REL-001",
    "EFX-002",
    "CON-011",
    "EFX-007",
    "EFX-005",
    "REL-006",
    "REL-009",
    "REL-011",
    "TYP-008",
    "TYP-001",
    "TYP-002",
    "COR-006",
    "SEC-012",
    "EXT-004",
    "EXT-005",
    "ERR-009",
    "SEC-008",
    "TST-004",
    "SUP-010",
    "SUP-022",
    "SUP-023",
    "SUP-024",
    "SUP-025",
    "SUP-026",
];

impl Module for NeutralModule {
    fn describe(&self) -> anyhow::Result<Hello> {
        Ok(Hello::new(
            "neutral",
            env!("CARGO_PKG_VERSION"),
            vec!["any".into()],
            vec![],
            // reads files and runs nothing of the project's
            Capabilities::new(false, false, false, false),
            RULES
                .iter()
                .map(|r| {
                    let mut claim = RuleClaim::native(r.id);
                    if let Some((_, languages)) = READS_ONLY.iter().find(|(id, _)| *id == r.id) {
                        claim = claim.only_languages(languages);
                    }
                    if PROVEN.contains(&r.id) {
                        claim.proof = Some(format!("conformance/{}", r.id));
                    }
                    claim
                })
                .collect(),
        ))
    }

    fn check(&self, request: &Request) -> ModuleOutput {
        let view = match RepoView::from_git(&request.project_root) {
            Ok(view) => view,
            Err(e) => {
                // every requested rule gets the same error, so the host sees an error per rule and never a clean run
                let mut events: Vec<Event> = request
                    .rules
                    .iter()
                    .map(|rule| {
                        Event::RuleResult(RuleResult::error(
                            rule,
                            ErrorKind::Internal,
                            e.to_string(),
                        ))
                    })
                    .collect();
                events.push(Event::Summary(ModuleSummary {
                    rules_requested: request.rules.len(),
                    rules_errored: request.rules.len(),
                    ..ModuleSummary::default()
                }));
                return ModuleOutput {
                    in_process: true,
                    ..ModuleOutput::from_events(events)
                };
            }
        };
        let mut events = Vec::new();
        let mut summary = ModuleSummary {
            rules_requested: request.rules.len(),
            ..ModuleSummary::default()
        };
        for rule in &request.rules {
            let Some(known) = RULES.iter().find(|r| r.id == rule) else {
                events.push(Event::RuleResult(RuleResult::error(
                    rule,
                    ErrorKind::Internal,
                    "the neutral module has no such rule",
                )));
                summary.rules_errored += 1;
                continue;
            };
            match (known.judge)(&view) {
                Verdict::Findings(found) => {
                    summary.rules_ran += 1;
                    summary.findings += found.len();
                    let count = found.len();
                    events.extend(found.into_iter().map(|f| Event::Finding(Box::new(f))));
                    events.push(Event::RuleResult(RuleResult::ran(rule, count)));
                }
                Verdict::Noted(found, notes) => {
                    summary.rules_ran += 1;
                    summary.findings += found.len();
                    let count = found.len();
                    events.extend(found.into_iter().map(|f| Event::Finding(Box::new(f))));
                    events.push(Event::RuleResult(RuleResult::ran_noted(
                        rule, count, &notes,
                    )));
                }
                Verdict::NotApplicable(why) => {
                    summary.rules_skipped += 1;
                    events.push(Event::RuleResult(RuleResult {
                        status: RuleRan::Skipped,
                        reason_code: Some("not_applicable_here".into()),
                        detail: Some(why),
                        ..RuleResult::ran(rule, 0)
                    }));
                }
            }
        }
        events.push(Event::Summary(summary));
        ModuleOutput {
            in_process: true,
            ..ModuleOutput::from_events(events)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Claims audit (2026-11-17): the claims every rule of this batch makes in its documentation, catalog entry and changelog entry.
    const BATCH: &[&str] = &[
        "RDB-002", "REL-002", "ERR-002", "TYP-004", "OPS-002", "OPS-007",
    ];

    #[test]
    fn every_rule_of_the_batch_is_opt_in_and_registered() {
        for id in BATCH {
            assert!(opt_in_rule_ids().contains(id), "{id} is opt-in");
            assert!(rule_ids().contains(id), "{id} is registered");
            assert!(RULES.iter().any(|r| r.id == *id), "{id} has a judge");
            assert!(PROVEN.contains(id), "{id} is claimed proven by a fixture");
        }
    }

    #[test]
    fn the_rust_rules_of_the_batch_read_rust_only_and_the_registry_rule_reads_any_language() {
        for id in ["RDB-002", "REL-002", "TYP-004", "OPS-002"] {
            let langs = READS_ONLY.iter().find(|(i, _)| i == &id).map(|(_, l)| *l);
            assert_eq!(langs, Some(&["rust"][..]), "{id}");
        }
        assert!(
            READS_ONLY.iter().all(|(i, _)| *i != "OPS-007"),
            "OPS-007 reads any language"
        );
    }

    #[test]
    fn a_repository_whose_only_rust_file_does_not_parse_gets_a_note_naming_it_from_every_rust_rule_of_the_batch(
    ) {
        let view = RepoView::from_files(&[
            (
                "Cargo.toml",
                "[package]
name = \"p\"
version = \"0.1.0\"
",
            ),
            ("src/lib.rs", "pub fn ("),
        ]);
        for id in ["RDB-002", "REL-002", "TYP-004", "OPS-002"] {
            let rule = RULES.iter().find(|r| r.id == id).unwrap();
            match (rule.judge)(&view) {
                Verdict::Noted(f, notes) => {
                    assert!(f.is_empty(), "{id}");
                    assert!(
                        notes
                            .iter()
                            .any(|n| n.contains("src/lib.rs") && n.contains("could not be parsed")),
                        "{id}: {notes:?}"
                    );
                }
                _ => panic!("{id}: expected a note naming the file"),
            }
        }
    }

    // PM [TASK] 2026-11-17: every rule that reads Rust packages says what an unparsable-only repository is (a note naming the file), never
    // "tracks no Rust package source". The guard half covers a rule added later: it fails if ANY rule answers that sentence here.
    #[test]
    fn every_rule_that_reads_rust_packages_names_an_unparsable_only_repository_and_none_calls_it_no_source(
    ) {
        let view = RepoView::from_files(&[
            (
                "Cargo.toml",
                "[package]
name = \"p\"
version = \"0.1.0\"
",
            ),
            ("src/lib.rs", "pub fn ("),
        ]);
        let mut named = Vec::new();
        for rule in RULES {
            match (rule.judge)(&view) {
                Verdict::Noted(f, notes)
                    if notes
                        .iter()
                        .any(|n| n.contains("src/lib.rs") && n.contains("could not be parsed")) =>
                {
                    assert!(f.is_empty(), "{}", rule.id);
                    named.push(rule.id);
                }
                Verdict::NotApplicable(why) => assert!(
                    !why.contains("tracks no Rust package source"),
                    "{}: says there is no Rust source when one file did not parse: {why}",
                    rule.id
                ),
                _ => {}
            }
        }
        // positive control: the expected rules, named, so a rule that stops reading is noticed too
        const EXPECTED: &[&str] = &[
            "API-004", "API-009", "CON-002", "CON-003", "CON-004", "CON-005", "CON-006", "CON-008",
            "CON-010", "CON-011", "CON-012", "COR-001", "COR-003", "COR-006", "COR-007", "COR-012",
            "EFX-002", "EFX-005", "EFX-007", "ERR-002", "ERR-004", "ERR-007", "ERR-009", "ERR-011",
            "EXT-001", "EXT-002", "EXT-003", "EXT-004", "EXT-007", "GOV-010", "OPS-002", "PRF-003",
            "PRF-005", "RDB-002", "RDB-003", "RDB-004", "RDB-007", "REL-001", "REL-002", "REL-006",
            "REL-009", "SEC-004", "SEC-005", "SEC-012", "TST-003", "TST-004", "TST-006", "TST-009",
            "TYP-001", "TYP-002", "TYP-004", "TYP-005", "TYP-007",
        ];
        for id in EXPECTED {
            assert!(
                named.contains(id),
                "{id} did not name the unparsable file; named: {named:?}"
            );
        }
        assert_eq!(
            named.len(),
            EXPECTED.len(),
            "a rule not in the list also names it (add it): {named:?}"
        );
    }

    #[test]
    fn paths_split_into_directory_and_name() {
        assert_eq!(dir_of("a/b/c.md"), "a/b");
        assert_eq!(dir_of("c.md"), "");
        assert_eq!(file_name("a/b/c.md"), "c.md");
        assert_eq!(join("", "x"), "x");
        assert_eq!(join("a", "x"), "a/x");
        assert_eq!(dir_and_ancestors("a/b"), vec!["a/b", "a", ""]);
        assert_eq!(dir_and_ancestors(""), vec![""]);
    }

    #[test]
    fn the_repo_view_reads_only_tracked_files() {
        let view = RepoView::from_files(&[("a.txt", "A"), ("d/b.txt", "B")]);
        assert_eq!(view.read("a.txt").as_deref(), Some("A"));
        assert_eq!(view.read("d/b.txt").as_deref(), Some("B"));
        assert_eq!(view.read("nope.txt"), None);
        assert!(view.has("a.txt") && !view.has("nope.txt"));
    }

    #[test]
    fn the_module_claims_exactly_its_rules_all_proven() {
        let hello = NeutralModule::new().describe().unwrap();
        let claimed: Vec<&str> = hello.rules.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(claimed, rule_ids());
        // a rule is registered exactly once (the count is not pinned: adding a rule must not touch this test)
        let mut sorted = rule_ids();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(
            sorted.len(),
            rule_ids().len(),
            "a rule id is registered twice: {:?}",
            rule_ids()
        );
        assert!(
            !sorted.is_empty(),
            "positive control: the registry is not empty"
        );
        assert!(hello.rules.iter().all(|r| r.proof.is_some()));
        assert!(hello.problem().is_none());
    }
}
