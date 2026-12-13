// SPDX-License-Identifier: MIT OR Apache-2.0
//! PRF-020: code written for speed sits in a crate that has a benchmark.
//!
//! **What this judges (Rust, from the source alone):** tracked production `.rs` files (outside vendored directories, tests, benches,
//! examples, tools, `build.rs`, files over 2 MiB, and outside `#[cfg(test)]` and `#[test]` items) are read for **performance
//! claims**:
//!
//! - `#[inline(always)]` on a function or method;
//! - a call of `get_unchecked`, `get_unchecked_mut`, `unwrap_unchecked`, `from_utf8_unchecked` or `from_utf8_unchecked_mut`;
//! - an `unsafe` block or function with a plain comment on its line or the line above that says `for speed` or `for performance`.
//!
//! A claim belongs to the nearest `Cargo.toml` above it that has a `[package]` table. That package **has a benchmark** when it
//! tracks a file under `benches/`, its manifest has a `[[bench]]` table or depends on `criterion` or `divan`, one of its sources
//! uses `#[bench]`, `criterion` or `divan`, or the repository's `.coderipper.toml` declares one elsewhere:
//! `[perf] benchmarks = ["<package name>: <tracked path>"]`. A claim in a package with none is **one Low finding per file**, at the
//! first claim, with the count. A declared entry that does not resolve is a finding too.
//!
//! **What it cannot see:** a claim inside a macro body; speed-motivated code with none of these shapes (hand unrolling, manual
//! layout); a benchmark kept in a form this does not know and not declared; whether a benchmark measures the claimed code. It does
//! not say the code is slow or fast.

use super::rust_src::{comment_text, is_test_item, line_of, production_files, MAX_BYTES};
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::BTreeMap;
use syn::visit::Visit;

const ID: &str = crate::rule_id::PRF_020;

const UNCHECKED: &[&str] = &[
    "get_unchecked",
    "get_unchecked_mut",
    "unwrap_unchecked",
    "from_utf8_unchecked",
    "from_utf8_unchecked_mut",
];

const SPEED_WORDS: &[&str] = &["for speed", "for performance"];

/// Dependencies that are benchmark harnesses.
const HARNESSES: &[&str] = &["criterion", "divan"];

/// Whether a file's text can hold a claim at all (parsing is skipped otherwise).
fn may_claim(text: &str) -> bool {
    text.contains("inline(always")
        || text.contains("_unchecked")
        || (text.contains("unsafe") && {
            let lower = text.to_ascii_lowercase();
            SPEED_WORDS.iter().any(|w| lower.contains(w))
        })
}

struct Claims<'a> {
    lines: &'a [&'a str],
    /// `(line, what)` of each claim.
    found: Vec<(u32, String)>,
}

impl Claims<'_> {
    fn attrs(&mut self, attrs: &[syn::Attribute]) {
        for a in attrs {
            if a.path().is_ident("inline")
                && a.meta
                    .require_list()
                    .is_ok_and(|l| l.tokens.to_string() == "always")
            {
                let line = line_of(a.pound_token.span);
                self.found.push((line, "#[inline(always)]".into()));
            }
        }
    }

    fn call(&mut self, name: &syn::Ident) {
        let text = name.to_string();
        if UNCHECKED.contains(&text.as_str()) {
            self.found.push((line_of(name.span()), text));
        }
    }

    /// An `unsafe` keyword at `line`: a claim when a plain comment there or on the line above gives speed as the reason.
    fn unsafe_at(&mut self, line: u32) {
        let at = line.max(1) as usize;
        let says = |n: usize| {
            n.checked_sub(1)
                .and_then(|i| self.lines.get(i))
                .and_then(|l| comment_text(l))
                .filter(|c| !c.starts_with("///") && !c.starts_with("//!"))
                .map(str::to_ascii_lowercase)
                .is_some_and(|c| SPEED_WORDS.iter().any(|w| c.contains(w)))
        };
        if says(at) || says(at - 1) {
            self.found
                .push((line, "`unsafe` commented as for speed".into()));
        }
    }
}

impl<'ast> Visit<'ast> for Claims<'_> {
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        if !is_test_item(&i.attrs) {
            syn::visit::visit_item_mod(self, i);
        }
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if !is_test_item(&i.attrs) {
            syn::visit::visit_item_impl(self, i);
        }
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        if !is_test_item(&i.attrs) {
            self.attrs(&i.attrs);
            if let syn::Safety::Unsafe(u) = &i.sig.safety {
                self.unsafe_at(line_of(u.span));
            }
            syn::visit::visit_item_fn(self, i);
        }
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        if !is_test_item(&i.attrs) {
            self.attrs(&i.attrs);
            if let syn::Safety::Unsafe(u) = &i.sig.safety {
                self.unsafe_at(line_of(u.span));
            }
            syn::visit::visit_impl_item_fn(self, i);
        }
    }

    fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
        if !is_test_item(&i.attrs) {
            self.attrs(&i.attrs);
            syn::visit::visit_trait_item_fn(self, i);
        }
    }

    fn visit_expr_unsafe(&mut self, e: &'ast syn::ExprUnsafe) {
        self.unsafe_at(line_of(e.unsafe_token.span));
        syn::visit::visit_expr_unsafe(self, e);
    }

    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        self.call(&e.method);
        syn::visit::visit_expr_method_call(self, e);
    }

    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = e.func.as_ref() {
            if let Some(last) = p.path.segments.last() {
                self.call(&last.ident);
            }
        }
        syn::visit::visit_expr_call(self, e);
    }
}

/// The claims of one source text, in line order; `None` when `syn` cannot parse it.
fn claims(text: &str) -> Option<Vec<(u32, String)>> {
    let file = syn::parse_file(text).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let mut v = Claims {
        lines: &lines,
        found: Vec::new(),
    };
    v.visit_file(&file);
    v.found.sort();
    v.found.dedup();
    Some(v.found)
}

struct Package {
    name: String,
    /// The manifest itself shows a benchmark.
    manifest_bench: bool,
}

/// The packages of the repository, by directory (`""` for the root).
fn packages(view: &RepoView) -> BTreeMap<String, Package> {
    let mut out = BTreeMap::new();
    for path in view.paths() {
        let dir = match path.strip_suffix("Cargo.toml") {
            Some("") => "",
            Some(d) if d.ends_with('/') => d.trim_end_matches('/'),
            _ => continue,
        };
        let Some(manifest) = view.read(path).and_then(|t| t.parse::<toml::Table>().ok()) else {
            continue;
        };
        let Some(package) = manifest.get("package") else {
            continue;
        };
        let name = package
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let depends = |table: &toml::Table| {
            ["dependencies", "dev-dependencies"]
                .iter()
                .filter_map(|k| table.get(*k).and_then(toml::Value::as_table))
                .any(|deps| HARNESSES.iter().any(|h| deps.contains_key(*h)))
        };
        let manifest_bench = manifest.contains_key("bench")
            || depends(&manifest)
            || manifest
                .get("target")
                .and_then(toml::Value::as_table)
                .is_some_and(|targets| {
                    targets
                        .values()
                        .filter_map(toml::Value::as_table)
                        .any(depends)
                });
        out.insert(
            dir.to_string(),
            Package {
                name,
                manifest_bench,
            },
        );
    }
    out
}

/// The directory of the package a file belongs to: the longest package directory above it.
fn package_of<'a>(packages: &'a BTreeMap<String, Package>, path: &str) -> Option<&'a str> {
    packages
        .keys()
        .filter(|d| {
            d.is_empty()
                || path
                    .strip_prefix(d.as_str())
                    .is_some_and(|r| r.starts_with('/'))
        })
        .max_by_key(|d| d.len())
        .map(String::as_str)
}

/// Whether the package at `dir` tracks a benchmark: a file under its `benches/`, or a source that names a harness.
fn has_bench(view: &RepoView, packages: &BTreeMap<String, Package>, dir: &str) -> bool {
    if packages.get(dir).is_some_and(|p| p.manifest_bench) {
        return true;
    }
    view.paths()
        .iter()
        .filter(|p| p.ends_with(".rs") && package_of(packages, p) == Some(dir))
        .any(|p| {
            let rest = p.strip_prefix(dir).unwrap_or(p).trim_start_matches('/');
            rest.starts_with("benches/")
                || view.read(p).is_some_and(|t| {
                    t.lines().map(str::trim_start).any(|l| {
                        l.starts_with("#[bench]")
                            || HARNESSES.iter().any(|h| {
                                l.starts_with(&format!("use {h}::"))
                                    || l.starts_with(&format!("{h}::"))
                            })
                    })
                })
        })
}

/// The packages `[perf] benchmarks` covers, and the entries that do not resolve.
fn declared(view: &RepoView, entries: &[String]) -> (Vec<String>, Vec<String>) {
    let mut covered = Vec::new();
    let mut broken = Vec::new();
    for entry in entries {
        let resolved = entry.split_once(':').and_then(|(name, path)| {
            let path = path.trim().trim_end_matches('/');
            let tracked = !path.is_empty()
                && view
                    .paths()
                    .iter()
                    .any(|p| p == path || p.strip_prefix(path).is_some_and(|r| r.starts_with('/')));
            tracked.then(|| name.trim().to_string())
        });
        match resolved {
            Some(name) => covered.push(name),
            None => broken.push(entry.clone()),
        }
    }
    (covered, broken)
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let packages = packages(view);
    let files = production_files(view);
    if packages.is_empty() || files.is_empty() {
        return Verdict::NotApplicable("the repository tracks no Rust package source".into());
    }
    let mut notes = Vec::new();
    let entries = match view.read(crate::config::FILE_NAME) {
        Some(text) => match crate::config::perf_settings(&text) {
            Ok(settings) => settings.map(|s| s.benchmarks).unwrap_or_default(),
            Err(why) => {
                notes.push(format!(
                    "{} could not be parsed, so no `[perf] benchmarks` entry was read: {why}",
                    crate::config::FILE_NAME
                ));
                Vec::new()
            }
        },
        None => Vec::new(),
    };
    let (covered, broken) = declared(view, &entries);
    let mut findings = Vec::new();
    for entry in broken {
        findings.push(
            Finding::new(
                ID,
                Severity::Low,
                Confidence::High,
                view.name(),
                format!("`[perf] benchmarks` entry \"{entry}\" does not resolve to a tracked path"),
                "Write the entry as \"<package name>: <tracked path of the benchmark>\".",
            )
            .location(Location::new(crate::config::FILE_NAME, None))
            .subject(entry.as_str()),
        );
    }
    let mut benched: BTreeMap<String, bool> = BTreeMap::new();
    let (mut read, mut with_bench) = (0usize, 0usize);
    for path in &files {
        let Some(text) = view.read(path) else {
            continue;
        };
        if text.len() > MAX_BYTES || !may_claim(&text) {
            continue;
        }
        let Some(dir) = package_of(&packages, path) else {
            continue;
        };
        let Some(found) = claims(&text) else {
            notes.push(format!(
                "{path} could not be parsed and was not read for performance claims"
            ));
            continue;
        };
        let Some((line, what)) = found.first() else {
            continue;
        };
        read += 1;
        let name = packages.get(dir).map_or("", |p| p.name.as_str());
        let has = covered.iter().any(|c| c == name)
            || *benched
                .entry(dir.to_string())
                .or_insert_with(|| has_bench(view, &packages, dir));
        if has {
            with_bench += 1;
            continue;
        }
        findings.push(
            Finding::new(
                ID,
                Severity::Low,
                Confidence::Medium,
                view.name(),
                format!(
                    "{path} has {} performance claim(s) and no benchmark was found in package {name}, the first {what} at line {line}",
                    found.len()
                ),
                "Add a benchmark that covers the code (`benches/`), declare one elsewhere with `[perf] benchmarks = [\"<package>: <path>\"]`, or remove the speed-motivated form.",
            )
            .location(Location::new(path.as_str(), Some(*line)))
            .subject(path.as_str()),
        );
    }
    let control = format!(
        "{read} file(s) with a performance claim were read, {with_bench} of them in a package with a benchmark"
    );
    let findings: Vec<Finding> = findings
        .into_iter()
        .map(|f| f.positive_control(control.clone()))
        .collect();
    if notes.is_empty() {
        Verdict::Findings(findings)
    } else {
        Verdict::Noted(findings, notes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "[package]\nname = \"k\"\nversion = \"0.1.0\"\n";
    const CLAIM: &str = "#[inline(always)]\nfn a() {}\n";

    fn found(files: &[(&str, &str)]) -> Vec<Finding> {
        match judge(&RepoView::from_files(files)) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f,
            Verdict::NotApplicable(r) => panic!("not applicable: {r}"),
        }
    }

    fn lines(src: &str) -> Vec<u32> {
        claims(src).unwrap().into_iter().map(|c| c.0).collect()
    }

    #[test]
    fn each_claim_shape_is_read_and_near_misses_are_not() {
        assert_eq!(lines(CLAIM), [1]);
        let calls = "fn a(v: &[u8]) {\n unsafe {\n  v.get_unchecked(0);\n  std::str::from_utf8_unchecked(v);\n  Some(1).unwrap_unchecked();\n }\n}\n";
        assert_eq!(lines(calls), [3, 4, 5]);
        assert_eq!(lines("fn a() {\n // for speed\n unsafe { b() }\n}\n"), [3]);
        assert_eq!(lines("unsafe fn a() {} // for performance\n"), [1]);
        assert!(lines("#[inline]\nfn a() {}\nfn b() {\n // why\n unsafe { c() }\n}\n").is_empty());
        assert!(lines("/// for speed\nunsafe fn a() {}\n").is_empty());
    }

    #[test]
    fn test_code_is_not_read() {
        let src = "#[cfg(test)]\nmod t {\n #[inline(always)]\n fn a() {}\n}\n";
        assert!(lines(src).is_empty());
    }

    #[test]
    fn a_claim_without_a_benchmark_is_one_finding_per_file_with_the_count() {
        let two = "#[inline(always)]\nfn a() {}\n#[inline(always)]\nfn b() {}\n";
        let f = found(&[("Cargo.toml", MANIFEST), ("src/lib.rs", two)]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].location.as_ref().unwrap().line, Some(1));
        assert!(
            f[0].summary.contains("2 performance claim"),
            "{}",
            f[0].summary
        );
        f[0].clone().validate().unwrap();
    }

    #[test]
    fn every_form_of_benchmark_silences_it() {
        for (path, text) in [
            ("benches/b.rs", "fn main() {}\n"),
            ("src/bench.rs", "use criterion::Criterion;\n"),
            ("src/nightly.rs", "#[bench]\nfn b() {}\n"),
        ] {
            let files = [
                ("Cargo.toml", MANIFEST),
                ("src/lib.rs", CLAIM),
                (path, text),
            ];
            assert!(found(&files).is_empty(), "{path}");
        }
        for extra in [
            "[[bench]]\nname = \"b\"\n",
            "[dev-dependencies]\ndivan = \"1\"\n",
            "[target.'cfg(unix)'.dev-dependencies]\ncriterion = \"1\"\n",
        ] {
            let manifest = format!("{MANIFEST}{extra}");
            let files = [("Cargo.toml", manifest.as_str()), ("src/lib.rs", CLAIM)];
            assert!(found(&files).is_empty(), "{extra}");
        }
    }

    #[test]
    fn another_packages_benchmark_does_not_count_unless_declared() {
        let other = "[package]\nname = \"b\"\nversion = \"0.1.0\"\n";
        let mut files = vec![
            ("k/Cargo.toml", MANIFEST),
            ("k/src/lib.rs", CLAIM),
            ("b/Cargo.toml", other),
            ("b/benches/k.rs", "fn main() {}\n"),
        ];
        assert_eq!(found(&files).len(), 1);
        files.push((
            ".coderipper.toml",
            "[perf]\nbenchmarks = [\"k: b/benches/k.rs\"]\n",
        ));
        assert!(found(&files).is_empty());
    }

    #[test]
    fn a_declared_benchmark_that_does_not_resolve_is_reported_and_covers_nothing() {
        let f = found(&[
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", CLAIM),
            (
                ".coderipper.toml",
                "[perf]\nbenchmarks = [\"k: nowhere.rs\"]\n",
            ),
        ]);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(
            f[0].summary.contains("does not resolve"),
            "{}",
            f[0].summary
        );
    }
}
