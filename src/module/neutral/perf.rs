// SPDX-License-Identifier: MIT OR Apache-2.0
//! The performance rules that read one shape each, exact on their syntax. All read tracked production `.rs` files (outside vendored
//! directories, tests, benches, examples, tools, `build.rs`, files over 2 MiB, and outside `#[cfg(test)]` and `#[test]` items) with
//! `syn`; none reads inside a macro body.
//!
//! - **PRF-009, a regex compiled in a loop:** `Regex::new` or `RegexSet::new` in the body of a `for`, `while` or `loop`, or in a
//!   closure written there. Not reported: a call whose argument names a variable of an enclosing `for` or `while let` pattern (it can vary),
//!   and the closure given to `get_or_init`, `get_or_insert_with`, `or_insert_with` or `LazyLock::new` (it runs once).
//! - **PRF-015, collect then iterate:** `.collect::<Vec<_>>()` directly followed by `.iter()` or `.into_iter()`. Not reported: a
//!   collect into another type (a set deduplicates), no turbofish, or a following `.rev()` (the collect may be what allows it).
//! - **PRF-019, `repr(C)` padding:** a `#[repr(C)]` struct whose fields are all primitives and whose C layout is at least 25% larger
//!   than the layout of the same fields in the best order. Not reported: `packed` or `align(..)` layouts.

use super::rust_src::{is_test_item, line_of, production_files, MAX_BYTES};
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use quote::ToTokens;
use syn::visit::Visit;

/// One thing found: the line, the subject and what to say about it.
struct Hit {
    line: u32,
    what: String,
}

/// Parses every production file that `may` hold the shape, and gives the hits of each to `report`.
fn sweep(
    view: &RepoView,
    may: fn(&str) -> bool,
    hits: fn(&syn::File) -> Vec<Hit>,
    report: impl Fn(&str, &[Hit]) -> Vec<Finding>,
) -> Verdict {
    let files = production_files(view);
    if files.is_empty() {
        return Verdict::NotApplicable("the repository tracks no Rust package source".into());
    }
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    let mut read = 0usize;
    for path in &files {
        let Some(text) = view.read(path) else {
            continue;
        };
        if text.len() > MAX_BYTES || !may(&text) {
            continue;
        }
        let Ok(file) = syn::parse_file(&text) else {
            notes.push(format!(
                "{path} could not be parsed and was not read for this shape"
            ));
            continue;
        };
        read += 1;
        let found = hits(&file);
        if !found.is_empty() {
            findings.extend(report(path, &found));
        }
    }
    let control = format!("{read} file(s) that could hold the shape were parsed");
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

/// One finding for a file, at its first hit, with the count.
fn per_file(
    view: &RepoView,
    id: &'static str,
    path: &str,
    hits: &[Hit],
    noun: &str,
    fix: &str,
) -> Vec<Finding> {
    let Some(first) = hits.first() else {
        return Vec::new();
    };
    vec![Finding::new(
        id,
        Severity::Low,
        Confidence::Medium,
        view.name(),
        format!(
            "{path} has {} {noun}, the first ({}) at line {}",
            hits.len(),
            first.what,
            first.line
        ),
        fix,
    )
    .location(Location::new(path, Some(first.line)))
    .subject(path)]
}

/// The skips every visitor here shares: test items are not read.
macro_rules! skip_tests {
    () => {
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
                syn::visit::visit_item_fn(self, i);
            }
        }

        fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
            if !is_test_item(&i.attrs) {
                syn::visit::visit_impl_item_fn(self, i);
            }
        }
    };
}

// PRF-009

/// Calls whose closure runs once, however often the call is reached.
const ONCE: &[&str] = &["get_or_init", "get_or_insert_with", "or_insert_with"];

#[derive(Default)]
struct RegexInLoop {
    depth: usize,
    /// The variables of the enclosing `for` patterns.
    vars: Vec<String>,
    hits: Vec<Hit>,
}

struct Idents(Vec<String>);

impl<'ast> Visit<'ast> for Idents {
    fn visit_ident(&mut self, i: &'ast proc_macro2::Ident) {
        self.0.push(i.to_string());
    }
}

/// The names bound by the `let` patterns of a `while` condition.
struct LetNames(Vec<String>);

impl<'ast> Visit<'ast> for LetNames {
    fn visit_expr_let(&mut self, e: &'ast syn::ExprLet) {
        let mut names = Idents(Vec::new());
        names.visit_pat(&e.pat);
        self.0.extend(names.0);
        self.visit_expr(&e.expr);
    }
}

/// The last two segments of a called path, as `Type::function`.
fn called(func: &syn::Expr) -> Option<String> {
    let syn::Expr::Path(p) = func else {
        return None;
    };
    let mut last = p.path.segments.iter().rev();
    let name = last.next()?;
    let owner = last.next()?;
    Some(format!("{}::{}", owner.ident, name.ident))
}

impl<'ast> Visit<'ast> for RegexInLoop {
    skip_tests!();

    fn visit_expr_for_loop(&mut self, e: &'ast syn::ExprForLoop) {
        self.visit_expr(&e.expr);
        let held = self.vars.len();
        let mut names = Idents(Vec::new());
        names.visit_pat(&e.pat);
        self.vars.extend(names.0);
        self.depth += 1;
        self.visit_block(&e.body);
        self.depth -= 1;
        self.vars.truncate(held);
    }

    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        let held = self.vars.len();
        let mut names = LetNames(Vec::new());
        names.visit_expr(&e.cond);
        self.vars.extend(names.0);
        self.depth += 1;
        syn::visit::visit_expr_while(self, e);
        self.depth -= 1;
        self.vars.truncate(held);
    }

    fn visit_expr_loop(&mut self, e: &'ast syn::ExprLoop) {
        self.depth += 1;
        syn::visit::visit_expr_loop(self, e);
        self.depth -= 1;
    }

    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        if ONCE.iter().any(|m| e.method == m) {
            self.visit_expr(&e.receiver);
        } else {
            syn::visit::visit_expr_method_call(self, e);
        }
    }

    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        let name = called(&e.func);
        if name
            .as_deref()
            .is_some_and(|n| n == "LazyLock::new" || n == "Lazy::new")
        {
            return;
        }
        if let Some(name) =
            name.filter(|n| self.depth > 0 && (n == "Regex::new" || n == "RegexSet::new"))
        {
            // read as tokens: a loop variable inside `format!` (or captured in its string) is one the visitor does not see
            let args = e.args.to_token_stream().to_string();
            let varies = args
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|word| self.vars.iter().any(|v| v == word));
            if !varies {
                let line = match e.func.as_ref() {
                    syn::Expr::Path(p) => p
                        .path
                        .segments
                        .last()
                        .map_or(0, |s| line_of(s.ident.span())),
                    _ => 0,
                };
                self.hits.push(Hit { line, what: name });
            }
        }
        syn::visit::visit_expr_call(self, e);
    }
}

fn regex_hits(file: &syn::File) -> Vec<Hit> {
    let mut v = RegexInLoop::default();
    v.visit_file(file);
    v.hits.sort_by_key(|h| h.line);
    v.hits
}

pub(super) fn prf009(view: &RepoView) -> Verdict {
    sweep(
        view,
        |t| t.contains("Regex"),
        regex_hits,
        |path, hits| {
            per_file(
                view,
                crate::rule_id::PRF_009,
                path,
                hits,
                "regex compilation(s) inside a loop",
                "Compile the pattern once, before the loop or in a `LazyLock` static.",
            )
        },
    )
}

// PRF-015

#[derive(Default)]
struct CollectThenIterate {
    hits: Vec<Hit>,
}

/// Whether the call is `collect::<Vec<..>>()`.
fn collects_a_vec(e: &syn::Expr) -> bool {
    let syn::Expr::MethodCall(m) = e else {
        return false;
    };
    m.method == "collect"
        && m.turbofish.as_ref().is_some_and(|t| {
            matches!(t.args.first(), Some(syn::GenericArgument::Type(syn::Type::Path(p)))
                if p.path.segments.last().is_some_and(|s| s.ident == "Vec"))
        })
}

impl<'ast> Visit<'ast> for CollectThenIterate {
    skip_tests!();

    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        if e.method == "rev" {
            // `..collect().into_iter().rev()`: skip the pair, keep reading what was collected from
            if let syn::Expr::MethodCall(inner) = e.receiver.as_ref() {
                if collects_a_vec(&inner.receiver) {
                    self.visit_expr(&inner.receiver);
                    return;
                }
            }
        }
        if (e.method == "iter" || e.method == "into_iter") && collects_a_vec(&e.receiver) {
            self.hits.push(Hit {
                line: line_of(e.method.span()),
                what: format!("`collect().{}()`", e.method),
            });
        }
        syn::visit::visit_expr_method_call(self, e);
    }
}

fn collect_hits(file: &syn::File) -> Vec<Hit> {
    let mut v = CollectThenIterate::default();
    v.visit_file(file);
    v.hits.sort_by_key(|h| h.line);
    v.hits
}

pub(super) fn prf015(view: &RepoView) -> Verdict {
    sweep(
        view,
        |t| t.contains("collect::<"),
        collect_hits,
        |path, hits| {
            per_file(
                view,
                crate::rule_id::PRF_015,
                path,
                hits,
                "collect(s) that are iterated at once",
                "Keep the iterator chain: drop the `collect` and the `iter` that follows it.",
            )
        },
    )
}

// PRF-019

/// The size (and alignment) of a primitive type on a 64-bit target.
fn primitive(ty: &syn::Type) -> Option<u64> {
    let syn::Type::Path(p) = ty else {
        return None;
    };
    Some(match p.path.get_ident()?.to_string().as_str() {
        "u8" | "i8" | "bool" => 1,
        "u16" | "i16" => 2,
        "u32" | "i32" | "f32" | "char" => 4,
        "u64" | "i64" | "f64" | "usize" | "isize" => 8,
        "u128" | "i128" => 16,
        _ => return None,
    })
}

/// Whether the attributes are `#[repr(C)]` with no `packed` or `align`.
fn plain_repr_c(attrs: &[syn::Attribute]) -> bool {
    let reprs: Vec<String> = attrs
        .iter()
        .filter(|a| a.path().is_ident("repr"))
        .filter_map(|a| a.meta.require_list().ok())
        .map(|l| l.tokens.to_string())
        .collect();
    reprs.iter().any(|r| r.split(',').any(|p| p.trim() == "C"))
        && !reprs
            .iter()
            .any(|r| r.contains("packed") || r.contains("align"))
}

/// The size of the struct as declared, and with its fields in the best order.
fn layout(sizes: &[u64]) -> (u64, u64) {
    let align = sizes.iter().copied().max().unwrap_or(1);
    let declared = sizes
        .iter()
        .fold(0u64, |at, size| at.next_multiple_of(*size) + size);
    let best = sizes.iter().sum::<u64>();
    (
        declared.next_multiple_of(align),
        best.next_multiple_of(align),
    )
}

#[derive(Default)]
struct Padding {
    hits: Vec<(Hit, String)>,
}

impl<'ast> Visit<'ast> for Padding {
    skip_tests!();

    fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
        if is_test_item(&s.attrs) || !plain_repr_c(&s.attrs) {
            return;
        }
        let Some(sizes) = s
            .fields
            .iter()
            .map(|f| primitive(&f.ty))
            .collect::<Option<Vec<u64>>>()
        else {
            return;
        };
        let (declared, best) = layout(&sizes);
        if best > 0 && declared * 4 >= best * 5 {
            let name = s.ident.to_string();
            self.hits.push((
                Hit {
                    line: line_of(s.ident.span()),
                    what: format!("{declared} bytes, {best} with the fields reordered"),
                },
                name,
            ));
        }
    }
}

pub(super) fn prf019(view: &RepoView) -> Verdict {
    let files = production_files(view);
    let mut findings = Vec::new();
    let mut notes = Vec::new();
    let mut read = 0usize;
    if files.is_empty() {
        return Verdict::NotApplicable("the repository tracks no Rust package source".into());
    }
    for path in &files {
        let Some(text) = view.read(path) else {
            continue;
        };
        if text.len() > MAX_BYTES || !text.contains("repr(") {
            continue;
        }
        let Ok(file) = syn::parse_file(&text) else {
            notes.push(format!(
                "{path} could not be parsed and was not read for this shape"
            ));
            continue;
        };
        read += 1;
        let mut v = Padding::default();
        v.visit_file(&file);
        for (hit, name) in v.hits {
            findings.push(
                Finding::new(
                    crate::rule_id::PRF_019,
                    Severity::Low,
                    Confidence::High,
                    view.name(),
                    format!("`{name}` is `#[repr(C)]` and padded: {}", hit.what),
                    "Order the fields from the largest alignment to the smallest, if this repository owns the layout.",
                )
                .location(Location::new(path.as_str(), Some(hit.line)))
                .subject(name.as_str()),
            );
        }
    }
    let control = format!("{read} file(s) with a `repr` attribute were parsed");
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

    fn lines(hits: fn(&syn::File) -> Vec<Hit>, src: &str) -> Vec<u32> {
        hits(&syn::parse_file(src).unwrap())
            .into_iter()
            .map(|h| h.line)
            .collect()
    }

    fn found(judge: fn(&RepoView) -> Verdict, src: &str) -> Vec<Finding> {
        match judge(&RepoView::from_files(&[("src/lib.rs", src)])) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f,
            Verdict::NotApplicable(r) => panic!("not applicable: {r}"),
        }
    }

    #[test]
    fn a_regex_in_a_loop_is_reported_and_a_hoisted_or_varying_one_is_not() {
        let bad = "fn f(xs: &[u8]) {\n for _ in xs {\n  Regex::new(\"a+\");\n  xs.iter().map(|_| regex::RegexSet::new([\"a\"]));\n }\n while g() { Regex::new(\"b\"); }\n}\n";
        assert_eq!(lines(regex_hits, bad), [3, 4, 6]);
        let good = "fn f(xs: &[&str]) {\n let re = Regex::new(\"a+\");\n for x in xs {\n  Regex::new(x);\n  Regex::new(&format!(\"^{}\", x));\n  C.get_or_init(|| Regex::new(\"a\"));\n  static R: LazyLock<Regex> = LazyLock::new(|| Regex::new(\"a\"));\n }\n}\n";
        assert!(lines(regex_hits, good).is_empty());
        let while_let =
            "fn f(mut it: I) {\n while let Some(p) = it.next() {\n  Regex::new(p);\n }\n}\n";
        assert!(lines(regex_hits, while_let).is_empty());
        let f = found(prf009, bad);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].summary.contains("3 regex"), "{}", f[0].summary);
        f[0].clone().validate().unwrap();
    }

    #[test]
    fn a_collect_that_is_iterated_at_once_is_reported_unless_it_does_something() {
        let bad = "fn f() {\n (0..3).map(g).collect::<Vec<_>>().iter();\n for x in a.collect::<Vec<u8>>().into_iter() {}\n}\n";
        assert_eq!(lines(collect_hits, bad), [2, 3]);
        let good = "fn f() {\n a.collect::<HashSet<_>>().into_iter();\n a.collect::<Vec<_>>().into_iter().rev();\n let v = a.collect::<Vec<_>>();\n v.iter();\n a.collect::<Result<Vec<_>, E>>()?.into_iter();\n}\n";
        assert!(lines(collect_hits, good).is_empty());
        found(prf015, bad)[0].clone().validate().unwrap();
    }

    #[test]
    fn a_padded_repr_c_struct_is_reported_and_an_unavoidable_tail_is_not() {
        let bad = "#[repr(C)]\npub struct P { a: u8, b: u64, c: u8 }\n";
        let f = found(prf019, bad);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].summary.contains("24 bytes, 16"), "{}", f[0].summary);
        f[0].clone().validate().unwrap();
        for good in [
            "#[repr(C)]\nstruct P { b: u64, a: u8 }\n",
            "#[repr(C, packed)]\nstruct P { a: u8, b: u64, c: u8 }\n",
            "struct P { a: u8, b: u64, c: u8 }\n",
            "#[repr(C)]\nstruct P { a: u8, b: Other, c: u8 }\n",
        ] {
            assert!(found(prf019, good).is_empty(), "{good}");
        }
    }
}
