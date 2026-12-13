// SPDX-License-Identifier: MIT OR Apache-2.0
//! SUP-018: a copyright holder named in a file's header is credited in the repository.
//!
//! **What this judges (any language, from the tracked text):** the first 15 lines of every tracked source file. A comment line there
//! that reads `Copyright [(c)] YEAR Holder`, or `SPDX-FileCopyrightText: [YEAR] Holder`, names a holder. The holder is **credited**
//! when the name appears in a notice-like file of the repository: one whose name starts with `LICENSE`, `LICENCE`, `COPYING`,
//! `COPYRIGHT`, `NOTICE`, `THIRD_PARTY`, `THIRD-PARTY`, `THIRDPARTY`, `README`, `PROVENANCE`, `ATTRIBUTION`, `CREDITS`, `AUTHORS`
//! or `SOURCES`, one ending `.provenance`, or one under a `licenses` directory. Names are compared without case or punctuation, and
//! without `Inc.`-style suffixes, `All rights reserved` or `and affiliates`. **One High finding at medium confidence per holder
//! credited nowhere**, at the first file that names it, with the count. The repository's own holder is credited by its own licence
//! file, so it needs no setting.
//!
//! **What it cannot see:** a holder named without a year; a header lower than line 15; code copied without its header; a licence
//! identifier with no holder; whether the credit is sufficient for the licence.

use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::BTreeMap;

const ID: &str = crate::rule_id::SUP_018;

const HEADER_LINES: usize = 15;

const MAX_BYTES: usize = 2 * 1024 * 1024;

const SOURCE_EXTENSIONS: &[&str] = &[
    "rs", "c", "h", "cc", "cpp", "hpp", "cu", "cuh", "py", "js", "jsx", "ts", "tsx", "go", "java",
    "kt", "swift", "cs", "rb", "sh", "ps1", "metal", "wgsl", "glsl", "comp", "hlsl", "sql", "lua",
    "zig", "m", "mm",
];

const COMMENT_STARTS: &[&str] = &["//", "#", "/*", "*", "--", ";", "<!--"];

const NOTICE_NAMES: &[&str] = &[
    "license",
    "licence",
    "copying",
    "copyright",
    "notice",
    "third_party",
    "third-party",
    "thirdparty",
    "readme",
    "provenance",
    "attribution",
    "credits",
    "authors",
    "sources",
];

/// Trailing words that are not part of a holder's name.
const SUFFIXES: &[&str] = &[
    "inc",
    "llc",
    "ltd",
    "limited",
    "corp",
    "corporation",
    "co",
    "gmbh",
];

/// Lower-case words separated by single spaces, punctuation dropped.
fn words(text: &str) -> String {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Drops a leading year, list of years or range of years; `None` when there is none.
fn after_years(text: &str) -> Option<&str> {
    let year = |t: &str| {
        t.len() >= 4
            && t.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            && (t.starts_with("19") || t.starts_with("20"))
    };
    let mut rest = text.trim_start();
    if !year(rest) {
        return None;
    }
    rest = rest.trim_start_matches(|c: char| {
        c.is_ascii_digit() || matches!(c, '-' | '–' | ',' | ' ' | '\t')
    });
    Some(rest.strip_prefix("present").unwrap_or(rest).trim_start())
}

/// The holder a comment line names, as written.
fn holder_of(line: &str) -> Option<&str> {
    let body = line.trim_start();
    if !COMMENT_STARTS.iter().any(|s| body.starts_with(s)) {
        return None;
    }
    let body = body.trim_start_matches(|c: char| {
        c.is_whitespace() || matches!(c, '/' | '#' | '*' | '-' | ';' | '<' | '!')
    });
    let name = if let Some(rest) = body.strip_prefix("SPDX-FileCopyrightText:") {
        let rest = rest.trim_start();
        let rest = ["Copyright", "(c)", "(C)", "©"]
            .iter()
            .fold(rest, |r, p| r.strip_prefix(p).unwrap_or(r).trim_start());
        after_years(rest).unwrap_or(rest)
    } else {
        let rest = body.strip_prefix("Copyright")?.trim_start();
        let rest = ["(c)", "(C)", "©"]
            .iter()
            .fold(rest, |r, p| r.strip_prefix(p).unwrap_or(r).trim_start());
        after_years(rest)?
    };
    let name = name
        .strip_prefix("by ")
        .unwrap_or(name)
        .split(['<', '(', '['])
        .next()
        .unwrap_or_default()
        .trim_end_matches("*/")
        .trim_end_matches("-->")
        .trim();
    (!name.is_empty()).then_some(name)
}

/// The words of a holder that a credit must contain; `None` for a name that names nobody.
fn key(holder: &str) -> Option<String> {
    let mut name = words(holder);
    for cut in [
        " all rights reserved",
        " and affiliates",
        " and its affiliates",
        " and contributors",
    ] {
        if let Some(at) = format!("{name} ").find(&format!("{cut} ")) {
            name.truncate(at);
        }
    }
    let mut parts: Vec<&str> = name.split(' ').filter(|p| !p.is_empty()).collect();
    while parts.last().is_some_and(|p| SUFFIXES.contains(p)) {
        parts.pop();
    }
    if parts.first() == Some(&"the") {
        parts.remove(0);
    }
    let generic = parts.iter().all(|p| {
        matches!(
            *p,
            "authors" | "author" | "contributors" | "developers" | "original" | "or"
        )
    });
    // more than eight words is a sentence that mentions copyright, not a name
    (!generic && parts.len() <= 8).then(|| parts.join(" "))
}

fn is_notice(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let (dirs, file) = lower.rsplit_once('/').unwrap_or(("", &lower));
    let extension = file.rsplit_once('.').map_or("", |(_, e)| e);
    !SOURCE_EXTENSIONS.contains(&extension)
        && (NOTICE_NAMES.iter().any(|n| file.starts_with(n))
            || extension == "provenance"
            || dirs.split('/').any(|d| d == "licenses" || d == "licences"))
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    // holder key -> (holder as first written, first file, its line, files naming it)
    let mut holders: BTreeMap<String, (String, String, u32, usize)> = BTreeMap::new();
    let mut read = 0usize;
    for path in view.paths() {
        let extension = path.rsplit_once('.').map_or("", |(_, e)| e);
        if !SOURCE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()) {
            continue;
        }
        let Some(text) = view.read(path) else {
            continue;
        };
        if text.len() > MAX_BYTES {
            continue;
        }
        read += 1;
        let mut seen: Vec<String> = Vec::new();
        for (i, line) in text.lines().take(HEADER_LINES).enumerate() {
            let Some(holder) = holder_of(line) else {
                continue;
            };
            let Some(key) = key(holder) else { continue };
            if seen.contains(&key) {
                continue;
            }
            seen.push(key.clone());
            holders
                .entry(key)
                .and_modify(|h| h.3 += 1)
                .or_insert_with(|| {
                    let line = u32::try_from(i + 1).unwrap_or(u32::MAX);
                    (holder.to_string(), path.clone(), line, 1)
                });
        }
    }
    if read == 0 {
        return Verdict::NotApplicable("the repository tracks no source file".into());
    }
    let credits: Vec<String> = view
        .paths()
        .iter()
        .filter(|p| is_notice(p))
        .filter_map(|p| view.read(p))
        .filter(|t| t.len() <= MAX_BYTES)
        .map(|t| format!(" {} ", words(&t)))
        .collect();
    let total = holders.len();
    let control = format!(
        "{read} source file header(s) and {} notice file(s) were read; {total} holder(s) named",
        credits.len()
    );
    let findings = holders
        .into_iter()
        .filter(|(key, _)| !credits.iter().any(|c| c.contains(&format!(" {key} "))))
        .map(|(_, (holder, path, line, files))| {
            Finding::new(
                ID,
                Severity::High,
                Confidence::Medium,
                view.name(),
                format!(
                    "\"{holder}\" is named as a copyright holder in {files} file header(s), first {path}, and in no notice file"
                ),
                "Credit the holder, with the licence the code came under, in NOTICE or a THIRD_PARTY file.",
            )
            .location(Location::new(path.as_str(), Some(line)))
            .subject(holder.as_str())
            .positive_control(control.clone())
        })
        .collect();
    Verdict::Findings(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(files: &[(&str, &str)]) -> Vec<Finding> {
        match judge(&RepoView::from_files(files)) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f,
            Verdict::NotApplicable(r) => panic!("not applicable: {r}"),
        }
    }

    #[test]
    fn holders_are_read_from_copyright_and_spdx_lines_only() {
        for (line, name) in [
            ("// Copyright (c) 2023 Tri Dao.", Some("tri dao")),
            (
                "# Copyright 2019-2024, Meta Platforms, Inc. and affiliates.",
                Some("meta platforms"),
            ),
            (
                " * Copyright © 2020 The Rust Project Developers",
                Some("rust project developers"),
            ),
            (
                "// SPDX-FileCopyrightText: 2024 Ada Byron <ada@x.org>",
                Some("ada byron"),
            ),
            ("// Copyright 2024 the original author or authors", None),
            ("// the copyright holders disclaim everything", None),
            ("// Copyright notices are kept", None),
            ("let s = \"Copyright (c) 2023 Nobody\";", None),
        ] {
            assert_eq!(holder_of(line).and_then(key).as_deref(), name, "{line}");
        }
    }

    #[test]
    fn a_holder_credited_nowhere_is_one_finding_with_the_file_count() {
        let header = "// Copyright (c) 2023 Tri Dao.\nfn a() {}\n";
        let f = found(&[("vendor/a.rs", header), ("vendor/b.rs", header)]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(
            f[0].summary.contains("in 2 file header"),
            "{}",
            f[0].summary
        );
        f[0].clone().validate().unwrap();
    }

    #[test]
    fn a_credit_in_any_notice_file_silences_it_and_one_in_a_source_file_does_not() {
        let header = "// Copyright (c) 2023 Tri Dao\n";
        for notice in [
            "NOTICE",
            "README.md",
            "vendor/LICENSE-MIT",
            "LICENSES/x.txt",
        ] {
            let files = [("a.rs", header), (notice, "Kernels by Tri Dao, BSD-3.")];
            assert!(found(&files).is_empty(), "{notice}");
        }
        let files = [("a.rs", header), ("src/license.rs", "// Tri Dao\n")];
        assert_eq!(found(&files).len(), 1);
    }

    #[test]
    fn a_header_below_the_window_is_not_read() {
        let low = format!("{}// Copyright (c) 2023 Tri Dao\n", "\n".repeat(15));
        assert!(found(&[("a.rs", low.as_str())]).is_empty());
    }
}
