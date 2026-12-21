// SPDX-License-Identifier: MIT OR Apache-2.0
//! `AIH-007`: where the repository's policy asks for it, every commit of a branch carries the agreed trailer.
//!
//! **What this judges.** The policy is the repository's own, named in `.coderipper.toml`:
//!
//! ```toml
//! [ai_assistance]
//! trailer = "Assisted-by"      # or "Co-Authored-By"; the key is compared without regard to case, any value satisfies it
//! ```
//!
//! With that key, each commit of the branch (the commits reachable from `HEAD` and not from the merge-base with `origin/HEAD`,
//! `origin/main` or `origin/master`; merges left out) must end with a trailer block, the last paragraph of its message after the
//! subject, that holds a line `<trailer>: <value>`. A commit with none is **Info** (the rule is for analysis, never for blame;
//! the record says so). One finding per commit, subject `<abbreviated hash>`.
//!
//! **Not judged, and said so:** whether the commit really was made with an assistant (the tree cannot know; the rule asks
//! every commit to say yes or no, in the value, and never reads the value); a repository with no `[ai_assistance] trailer` (no
//! policy was declared); a run with no base (the default branch, a shallow clone) or with no git to ask. The rule is opt-in:
//! it runs when asked for by id.

use super::{Base, RepoView, Verdict};
use crate::config::FILE_NAME;
use crate::finding::{Confidence, Finding, Location, Severity};

const ID: &str = crate::rule_id::AIH_007;

/// Whether the last paragraph of a message, after the first, holds a `key: value` line for `key` (case ignored).
fn has_trailer(message: &str, key: &str) -> bool {
    let text = message.replace("\r\n", "\n");
    let paragraphs: Vec<&str> = text
        .trim_matches('\n')
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .collect();
    if paragraphs.len() < 2 {
        return false;
    }
    paragraphs.last().is_some_and(|block| {
        block.lines().any(|line| {
            line.split_once(':')
                .is_some_and(|(k, v)| k.trim().eq_ignore_ascii_case(key) && !v.trim().is_empty())
        })
    })
}

/// The commits that lack the trailer, by hash.
fn missing<'a>(commits: &'a [(String, String)], key: &str) -> Vec<&'a str> {
    commits
        .iter()
        .filter(|(_, message)| !has_trailer(message, key))
        .map(|(hash, _)| hash.as_str())
        .collect()
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let Some(text) = view.read(FILE_NAME) else {
        return Verdict::NotApplicable(format!("no {FILE_NAME} declares [ai_assistance]"));
    };
    let key = match crate::config::ai_assistance_settings(&text) {
        Ok(Some(settings)) => match settings.trailer.map(|t| t.trim().to_string()) {
            Some(t) if !t.is_empty() => t,
            _ => {
                return Verdict::NotApplicable(format!(
                    "[ai_assistance] in {FILE_NAME} names no trailer"
                ))
            }
        },
        Ok(None) => {
            return Verdict::NotApplicable(format!("{FILE_NAME} declares no [ai_assistance]"))
        }
        Err(e) => return Verdict::NotApplicable(format!("{FILE_NAME} could not be parsed: {e}")),
    };
    let base = match view.base() {
        Base::Tree(base) => base,
        Base::SameAsHead(why) | Base::Gap(why) => return Verdict::NotApplicable(why),
    };
    let Some(commits) = base.commit_messages() else {
        return Verdict::NotApplicable("git could not list the commits of the branch".into());
    };
    let findings = missing(&commits, &key)
        .into_iter()
        .map(|hash| {
            Finding::new(
                ID,
                Severity::Info,
                Confidence::High,
                view.name(),
                format!(
                    "commit {hash} has no `{key}:` trailer in its message ({} commits of {} read)",
                    commits.len(),
                    base.how()
                ),
                "The repository's policy asks every commit to say whether an assistant helped, in a trailer line. Add the trailer \
                 (any value) with `git commit --amend` or `git interpret-trailers`; the marker is for analysis, not for blame.",
            )
            .location(Location::new(FILE_NAME, Some(1)))
            .subject(hash.to_string())
        })
        .collect();
    Verdict::Findings(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trailer_block_after_the_subject_counts_and_a_subject_alone_does_not() {
        let key = "Assisted-by";
        assert!(has_trailer("fix it\n\nbody\n\nAssisted-by: claude\n", key));
        assert!(has_trailer("fix it\n\nassisted-by: none\n", key));
        assert!(has_trailer("fix it\r\n\r\nAssisted-by: x\r\n", key));
        assert!(!has_trailer("fix it\n", key));
        assert!(!has_trailer("Assisted-by: claude\n", key));
        assert!(!has_trailer("fix it\n\nAssisted-by:\n", key));
        assert!(!has_trailer(
            "fix it\n\nAssisted-by: x\n\nmore prose\n",
            key
        ));
        assert!(!has_trailer("fix it\n\nCo-Authored-By: x\n", key));
    }

    #[test]
    fn only_commits_without_the_trailer_are_named() {
        let commits = vec![
            ("aaa".to_string(), "one\n\nAssisted-by: no\n".to_string()),
            ("bbb".to_string(), "two\n".to_string()),
        ];
        assert_eq!(missing(&commits, "Assisted-by"), vec!["bbb"]);
        assert!(missing(&commits[..1], "Assisted-by").is_empty());
    }

    #[test]
    fn no_declared_policy_is_not_applicable() {
        let view = RepoView::from_files(&[("README.md", "x")]);
        assert!(matches!(judge(&view), Verdict::NotApplicable(_)));
        let view = RepoView::from_files(&[(FILE_NAME, "[ai_assistance]\n")]);
        assert!(matches!(judge(&view), Verdict::NotApplicable(_)));
        let view = RepoView::from_files(&[(FILE_NAME, "[ai_assistance]\ntrailer = \"X\"\n")]);
        assert!(matches!(judge(&view), Verdict::NotApplicable(_)), "no base");
    }
}
