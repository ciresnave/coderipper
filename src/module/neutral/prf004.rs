// SPDX-License-Identifier: MIT OR Apache-2.0
//! PRF-004: a loop tagged as hot writes no allocation.
//!
//! **What tags it:** a comment that begins `PERF-HOT:` (the convention of `PRF-006`'s `PERF-EXCEPTION:`), in the comment and
//! attribute lines directly above a loop. With no tag the rule is not applicable.
//!
//! **What is reported in TypeScript:** see `prf004/typescript.rs`.
//!
//! **What is reported in Rust:** inside the tagged loop (the body and a `while` condition; not what a `for` iterates), a call written as an
//! allocation: `Vec::new`, `String::new`, `String::from`, `Box::new`, any `::with_capacity`, `vec![..]`, `format!(..)`, and
//! `.to_string()`, `.to_owned()`, `.to_vec()`, `.collect()`, `.clone()` (which may allocate). One finding per tagged loop, at its
//! first site. A tag that sits above no loop is noted, never skipped.
//!
//! **What it cannot see:** an allocation inside a called function, a push that grows a collection, a macro's arguments, and the
//! types: a `clone` of a cheap value is reported like any other. Test items are not read.

mod typescript;

use super::efx003::is_dev_path;
use super::rust_src::{is_test_item, line_of, production_files, MAX_BYTES};
use super::ts_source::is_source;
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::BTreeSet;
use syn::visit::Visit;

const ID: &str = crate::rule_id::PRF_004;
const MARKER: &str = "PERF-HOT:";

const CONSTRUCTORS: &[(&str, &[&str])] = &[
    ("Vec", &["new"]),
    ("String", &["new", "from"]),
    ("Box", &["new"]),
];
const METHODS: &[&str] = &["to_string", "to_owned", "to_vec", "clone", "collect"];

fn is_marker(line: &str) -> bool {
    let line = line.trim_start();
    (line.starts_with("//") || line.starts_with("/*"))
        && line
            .trim_start_matches(['/', '!', '*'])
            .trim_start()
            .starts_with(MARKER)
}

/// One tagged loop and the allocations written in it.
struct Region {
    function: String,
    sites: Vec<(u32, String)>,
}

struct Tagged<'a> {
    lines: &'a [&'a str],
    /// The marker lines that tagged a loop.
    used: BTreeSet<u32>,
    owner: Option<String>,
    function: String,
    /// Set while a tagged loop is being read.
    open: Option<Region>,
    regions: Vec<Region>,
}

/// The marker above the loop whose keyword is on `line`, if there is one.
fn marker_above(lines: &[&str], line: u32) -> Option<u32> {
    let mut n = line.saturating_sub(1);
    while n > 0 {
        let text = lines.get(n as usize - 1).map_or("", |l| l.trim());
        if is_marker(text) {
            return Some(n);
        }
        if !(text.starts_with("//") || text.starts_with("#[")) {
            break;
        }
        n -= 1;
    }
    None
}

/// What one file's read found.
#[derive(Default)]
struct Read {
    /// The marker lines that tagged a loop.
    used: BTreeSet<u32>,
    regions: Vec<Region>,
}

impl Tagged<'_> {
    fn site(&mut self, line: u32, what: impl Into<String>) {
        if let Some(region) = &mut self.open {
            region.sites.push((line, what.into()));
        }
    }

    /// Reads a loop; a tagged loop inside a tagged one is part of the outer one.
    fn loop_at(&mut self, keyword: proc_macro2::Span, walk: impl FnOnce(&mut Self)) {
        let marker = marker_above(self.lines, line_of(keyword));
        self.used.extend(marker);
        if marker.is_none() || self.open.is_some() {
            walk(self);
            return;
        }
        self.open = Some(Region {
            function: self.function.clone(),
            sites: Vec::new(),
        });
        walk(self);
        if let Some(region) = self.open.take() {
            self.regions.push(region);
        }
    }

    fn function(
        &mut self,
        attrs: &[syn::Attribute],
        sig: &syn::Signature,
        walk: impl FnOnce(&mut Self),
    ) {
        if is_test_item(attrs) {
            return;
        }
        let name = sig.ident.to_string();
        let full = match &self.owner {
            Some(owner) => format!("{owner}::{name}"),
            None => name,
        };
        let held = std::mem::replace(&mut self.function, full);
        walk(self);
        self.function = held;
    }
}

impl<'ast> Visit<'ast> for Tagged<'_> {
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        if !is_test_item(&i.attrs) {
            syn::visit::visit_item_mod(self, i);
        }
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if is_test_item(&i.attrs) {
            return;
        }
        let owner = match i.self_ty.as_ref() {
            syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
            _ => None,
        };
        let held = std::mem::replace(&mut self.owner, owner);
        syn::visit::visit_item_impl(self, i);
        self.owner = held;
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        self.function(&i.attrs, &i.sig, |v| syn::visit::visit_item_fn(v, i));
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        self.function(&i.attrs, &i.sig, |v| syn::visit::visit_impl_item_fn(v, i));
    }

    fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
        self.function(&i.attrs, &i.sig, |v| syn::visit::visit_trait_item_fn(v, i));
    }

    fn visit_expr_for_loop(&mut self, e: &'ast syn::ExprForLoop) {
        // evaluated once, before the first iteration
        self.visit_expr(&e.expr);
        self.loop_at(e.for_token.span, |v| v.visit_block(&e.body));
    }

    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        self.loop_at(e.while_token.span, |v| syn::visit::visit_expr_while(v, e));
    }

    fn visit_expr_loop(&mut self, e: &'ast syn::ExprLoop) {
        self.loop_at(e.loop_token.span, |v| syn::visit::visit_expr_loop(v, e));
    }

    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = e.func.as_ref() {
            let mut last = p.path.segments.iter().rev();
            if let (Some(name), Some(owner)) = (last.next(), last.next()) {
                if name.ident == "with_capacity"
                    || CONSTRUCTORS
                        .iter()
                        .any(|(o, names)| owner.ident == o && names.iter().any(|n| name.ident == n))
                {
                    self.site(
                        line_of(name.ident.span()),
                        format!("{}::{}", owner.ident, name.ident),
                    );
                }
            }
        }
        syn::visit::visit_expr_call(self, e);
    }

    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        // the receiver first, so the sites of a chain come in the order they are written
        syn::visit::visit_expr_method_call(self, e);
        if METHODS.iter().any(|m| e.method == m) {
            self.site(line_of(e.method.span()), format!(".{}()", e.method));
        }
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if let Some(s) = m.path.segments.last() {
            if s.ident == "vec" || s.ident == "format" {
                self.site(line_of(s.ident.span()), format!("{}!", s.ident));
            }
        }
    }
}

fn read_rust(_path: &str, src: &str, lines: &[&str]) -> Option<Read> {
    let file = syn::parse_file(src).ok()?;
    let mut v = Tagged {
        lines,
        used: BTreeSet::new(),
        owner: None,
        function: String::new(),
        open: None,
        regions: Vec::new(),
    };
    v.visit_file(&file);
    Some(Read {
        used: v.used,
        regions: v.regions,
    })
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let rust = production_files(view);
    let ts: Vec<String> = view
        .paths()
        .iter()
        .filter(|p| is_source(p) && !is_dev_path(p))
        .cloned()
        .collect();
    if rust.is_empty() && ts.is_empty() {
        return Verdict::NotApplicable(
            "the repository tracks no Rust or TypeScript source outside tests and vendored trees"
                .into(),
        );
    }
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    let mut tagged = 0usize;
    let mut parsed = 0usize;
    type Reader = fn(&str, &str, &[&str]) -> Option<Read>;
    let files = rust
        .iter()
        .map(|p| (p, read_rust as Reader))
        .chain(ts.iter().map(|p| (p, typescript::read as Reader)));
    for (path, read) in files {
        let Some(text) = view.read(path) else {
            continue;
        };
        if text.len() > MAX_BYTES || !text.contains(MARKER) {
            continue;
        }
        let lines: Vec<&str> = text.lines().collect();
        let markers: Vec<u32> = (1u32..)
            .zip(&lines)
            .filter(|(_, l)| is_marker(l))
            .map(|(n, _)| n)
            .collect();
        if markers.is_empty() {
            continue;
        }
        tagged += markers.len();
        let Some(v) = read(path, &text, &lines) else {
            notes.push(format!(
                "{path} could not be parsed and was not read for this shape"
            ));
            continue;
        };
        parsed += 1;
        for n in markers.iter().filter(|n| !v.used.contains(n)) {
            notes.push(format!(
                "{path}:{n}: the `{MARKER}` tag is not directly above a loop outside test code, so it tags nothing"
            ));
        }
        for mut region in v.regions {
            region.sites.sort();
            let Some((line, _)) = region.sites.first().cloned() else {
                continue;
            };
            let subject = if region.function.is_empty() {
                path.clone()
            } else {
                region.function
            };
            let sites: Vec<String> = region
                .sites
                .iter()
                .map(|(l, what)| format!("`{what}` (line {l})"))
                .collect();
            findings.push(
                Finding::new(
                    ID,
                    Severity::Low,
                    Confidence::Low,
                    view.name(),
                    format!(
                        "the hot loop in `{subject}` writes {} call(s) that may allocate: {}",
                        sites.len(),
                        sites.join(", ")
                    ),
                    "Make the buffer before the loop and reuse it, and confirm the gain with an allocation counter.",
                )
                .location(Location::new(path.as_str(), Some(line)))
                .subject(subject.as_str()),
            );
        }
    }
    if tagged == 0 {
        return Verdict::NotApplicable(format!("no `{MARKER}` tag: no loop is tagged as hot"));
    }
    let control = format!("{parsed} file(s) with a tag were parsed");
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

    fn run(files: &[(&str, &str)]) -> (Vec<Finding>, Vec<String>) {
        match judge(&RepoView::from_files(files)) {
            Verdict::Findings(f) => (f, Vec::new()),
            Verdict::Noted(f, n) => (f, n),
            Verdict::NotApplicable(r) => panic!("not applicable: {r}"),
        }
    }

    #[test]
    fn a_tagged_loop_reports_its_allocations_and_nothing_outside_it() {
        let src = "fn f(xs: &[u8]) {\n let a = Vec::new();\n // PERF-HOT: decode\n for x in xs.to_vec() {\n  let s = format!(\"{x}\");\n  let v = vec![x];\n  g(s.clone(), Box::new(v), HashMap::with_capacity(1));\n }\n let b = a.to_vec();\n}\n";
        let (f, n) = run(&[("src/lib.rs", src)]);
        assert!(n.is_empty(), "{n:?}");
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].summary.contains("5 call"), "{}", f[0].summary);
        assert!(f[0].summary.contains("loop in `f`"), "{}", f[0].summary);
        f[0].clone().validate().unwrap();
    }

    #[test]
    fn a_tagged_typescript_loop_reports_its_allocations() {
        let src = "class S {\n f(xs: number[]) {\n  const a = [1];\n  // PERF-HOT: decode\n  for (const x of xs.slice(1)) {\n   const o = { x };\n   const d = new Date();\n   const s = `${x}`;\n   g(...o.x, xs.map((y) => y), [...xs]);\n  }\n  return { a };\n }\n}\n";
        let (f, n) = run(&[("src/a.ts", src)]);
        assert!(n.is_empty(), "{n:?}");
        assert_eq!(f.len(), 1, "{f:?}");
        let said = &f[0].summary;
        assert!(said.contains("loop in `S.f`"), "{said}");
        // {..}, new Date, template, spread argument, .map(), its closure, [..]
        assert!(said.contains("7 call"), "{said}");
        f[0].clone().validate().unwrap();
    }

    #[test]
    fn a_typescript_condition_counts_an_initializer_does_not_and_a_plain_loop_is_silent() {
        let src = "const f = () => {\n // PERF-HOT:\n for (let q = [1]; q.length; ) { q.pop(); }\n // PERF-HOT:\n do { n++; } while (more([n]));\n // PERF-HOT:\n let z = 1;\n};\n";
        let (f, n) = run(&[("src/a.tsx", src)]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].summary.contains("loop in `f`"), "{}", f[0].summary);
        assert!(f[0].summary.contains("line 5"), "{}", f[0].summary);
        assert!(n.len() == 1 && n[0].contains("src/a.tsx:6"), "{n:?}");
        let (f, n) = run(&[("src/b.ts", "// PERF-HOT:\nfor (;;) {\n")]);
        assert!(
            f.is_empty() && n[0].contains("could not be parsed"),
            "{n:?}"
        );
    }

    #[test]
    fn nested_tags_count_once_and_a_clean_loop_is_silent() {
        let src = "impl S {\n fn f(&self) {\n  // PERF-HOT:\n  // why\n  while self.go() {\n   // PERF-HOT:\n   loop { self.name.to_string(); }\n  }\n  /* PERF-HOT: */\n  loop { self.n += 1; }\n }\n}\n";
        let (f, n) = run(&[("src/lib.rs", src)]);
        assert!(n.is_empty(), "{n:?}");
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].summary.contains("loop in `S::f`"), "{}", f[0].summary);
    }

    #[test]
    fn a_tag_above_no_loop_is_noted_and_no_tag_is_not_applicable() {
        let src = "fn f() {\n // PERF-HOT: x\n let x = 1;\n}\n";
        let (f, n) = run(&[("src/lib.rs", src)]);
        assert!(f.is_empty(), "{f:?}");
        assert!(n.len() == 1 && n[0].contains("src/lib.rs:2"), "{n:?}");
        let untagged = "// about PERF-HOT: loops\nfn f() { for _ in 0..1 { Box::new(1); } }\n";
        assert!(matches!(
            judge(&RepoView::from_files(&[("src/lib.rs", untagged)])),
            Verdict::NotApplicable(_)
        ));
    }
}
