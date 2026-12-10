// SPDX-License-Identifier: MIT OR Apache-2.0
//! ERR-003: no panic on an input path (the Rust, syntactic core: command-line arguments and standard input; **opt-in**).
//!
//! **What this judges:** every tracked production `.rs` file (as TYP-006 reads them) is parsed with `syn`. Inside one function, a
//! value is *input* when it comes from `env::args()`, `env::args_os()` or `stdin()`: the call chain itself, a `let` bound from such
//! a chain or from an earlier input value, or the buffer given to `read_line` / `read_to_string` on such a chain. Two things are a
//! finding, each **High** severity at medium confidence:
//! - `.unwrap()` or `.expect(..)` whose receiver chain starts at an input value;
//! - indexing `value[i]` of an input value, unless the same function asks for `value.len()`, `value.is_empty()`, `value.get(..)`,
//!   `value.first()`, `value.last()` or `value.split_first()`.
//!
//! **Not a finding:** a site with a written invariant (TYP-006's markers); `unwrap` of the I/O result of `read_line`,
//! `read_to_string`, `read_to_end` or `flush`; the program name (`args().next()`, `args().nth(0)`, `args[0]`); `value[..]`.
//!
//! **What it cannot see:** input that crosses a function boundary, network, file or environment input, a value moved out in a
//! closure parameter or a `match` / `if let` pattern, slicing helpers that panic (`split_at`), other languages.

use super::rust_src::{is_test_item, line_of, production_files, statement_end, MAX_BYTES};
use super::typ006::marker_beside;
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::BTreeSet;
use syn::visit::Visit;
use syn::{Block, Expr, ExprIndex, ExprMethodCall, ImplItemFn, ItemFn, ItemMod, Lit, Local, Pat};

const ID: &str = crate::rule_id::ERR_003;

/// An `unwrap` of what these return fails on an I/O error, not on what the input says.
const IO_ONLY: &[&str] = &["read_line", "read_to_string", "read_to_end", "flush"];

/// A `let` bound from one of these holds a size or a flag, not the input.
const MEASURES: &[&str] = &["len", "is_empty", "count"];

fn is_source_call(func: &Expr) -> bool {
    let Expr::Path(p) = func else { return false };
    let mut rev = p.path.segments.iter().rev().map(|s| s.ident.to_string());
    let Some(last) = rev.next() else { return false };
    match last.as_str() {
        "stdin" => true,
        "args" | "args_os" => rev.next().is_some_and(|s| s == "env"),
        _ => false,
    }
}

fn ident_of(e: &Expr) -> Option<String> {
    match e {
        Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
        Expr::Reference(r) => ident_of(&r.expr),
        Expr::Paren(p) => ident_of(&p.expr),
        _ => None,
    }
}

/// Whether the chain `e` is read from starts at a source call or at an input value. Arguments are not followed.
fn from_input(e: &Expr, input: &BTreeSet<String>) -> bool {
    match e {
        Expr::Call(c) => is_source_call(&c.func),
        Expr::Path(_) => ident_of(e).is_some_and(|n| input.contains(&n)),
        Expr::MethodCall(m) => from_input(&m.receiver, input),
        Expr::Try(t) => from_input(&t.expr, input),
        Expr::Reference(r) => from_input(&r.expr, input),
        Expr::Paren(p) => from_input(&p.expr, input),
        Expr::Field(f) => from_input(&f.base, input),
        Expr::Index(i) => from_input(&i.expr, input),
        Expr::Unary(u) => from_input(&u.expr, input),
        _ => false,
    }
}

/// `args().next()` and `args().nth(0)`: the program name, which is there.
fn is_program_name(e: &Expr) -> bool {
    let Expr::MethodCall(m) = e else { return false };
    let Expr::Call(c) = &*m.receiver else {
        return false;
    };
    is_source_call(&c.func)
        && (m.method == "next" || (m.method == "nth" && m.args.first().is_some_and(is_zero)))
}

fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Lit(l) if matches!(&l.lit, Lit::Int(i) if i.base10_digits() == "0"))
}

fn is_full_range(e: &Expr) -> bool {
    matches!(e, Expr::Range(r) if r.start.is_none() && r.end.is_none())
}

fn pattern_names(p: &Pat, out: &mut Vec<String>) {
    match p {
        Pat::Ident(i) => out.push(i.ident.to_string()),
        Pat::Type(t) => pattern_names(&t.pat, out),
        Pat::Tuple(t) => t.elems.iter().for_each(|p| pattern_names(p, out)),
        Pat::TupleStruct(t) => t.elems.iter().for_each(|p| pattern_names(p, out)),
        _ => {}
    }
}

/// A call of one of these on a value shows the function considers how long it is.
const LENGTH_CHECKS: &[&str] = &["len", "is_empty", "get", "first", "last", "split_first"];

/// The names a function checks the length of.
#[derive(Default)]
struct Guards(BTreeSet<String>);

impl<'ast> Visit<'ast> for Guards {
    fn visit_expr_method_call(&mut self, m: &'ast ExprMethodCall) {
        if LENGTH_CHECKS.iter().any(|x| m.method == x) {
            self.0.extend(ident_of(&m.receiver));
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

struct Site {
    line: u32,
    what: &'static str,
}

struct Scan<'a> {
    lines: &'a [&'a str],
    input: BTreeSet<String>,
    guarded: BTreeSet<String>,
    open: Vec<Site>,
}

impl Scan<'_> {
    fn report(&mut self, line: u32, what: &'static str) {
        if !marker_beside(self.lines, line, statement_end(self.lines, line)) {
            self.open.push(Site { line, what });
        }
    }

    /// Runs `visit` with a fresh function scope.
    fn function(&mut self, body: &Block, visit: impl FnOnce(&mut Self)) {
        let mut guards = Guards::default();
        guards.visit_block(body);
        let input = std::mem::take(&mut self.input);
        let guarded = std::mem::replace(&mut self.guarded, guards.0);
        visit(self);
        self.input = input;
        self.guarded = guarded;
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_item_mod(&mut self, m: &'ast ItemMod) {
        if !is_test_item(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }

    fn visit_item_fn(&mut self, f: &'ast ItemFn) {
        if !is_test_item(&f.attrs) {
            self.function(&f.block, |s| syn::visit::visit_item_fn(s, f));
        }
    }

    fn visit_impl_item_fn(&mut self, f: &'ast ImplItemFn) {
        if !is_test_item(&f.attrs) {
            self.function(&f.block, |s| syn::visit::visit_impl_item_fn(s, f));
        }
    }

    fn visit_local(&mut self, l: &'ast Local) {
        syn::visit::visit_local(self, l);
        let mut names = Vec::new();
        pattern_names(&l.pat, &mut names);
        let tainted = l.init.as_ref().is_some_and(|i| {
            let measure =
                matches!(&*i.expr, Expr::MethodCall(m) if MEASURES.iter().any(|x| m.method == x));
            !measure && from_input(&i.expr, &self.input)
        });
        for name in names {
            // a rebinding from something else ends the taint
            if tainted {
                self.input.insert(name);
            } else {
                self.input.remove(&name);
            }
        }
    }

    fn visit_expr_method_call(&mut self, m: &'ast ExprMethodCall) {
        if (m.method == "read_line" || m.method == "read_to_string")
            && from_input(&m.receiver, &self.input)
        {
            self.input.extend(m.args.first().and_then(ident_of));
        }
        let panics = (m.method == "unwrap" && m.args.is_empty())
            || (m.method == "expect" && m.args.len() == 1);
        if panics {
            let io_only = matches!(&*m.receiver, Expr::MethodCall(r) if IO_ONLY.iter().any(|x| r.method == x));
            if !io_only && !is_program_name(&m.receiver) && from_input(&m.receiver, &self.input) {
                let what = if m.method == "unwrap" {
                    "`unwrap()`"
                } else {
                    "`expect(..)`"
                };
                self.report(line_of(m.method.span()), what);
            }
        }
        syn::visit::visit_expr_method_call(self, m);
    }

    fn visit_expr_index(&mut self, i: &'ast ExprIndex) {
        if let Some(name) = ident_of(&i.expr) {
            if self.input.contains(&name)
                && !self.guarded.contains(&name)
                && !is_zero(&i.index)
                && !is_full_range(&i.index)
            {
                self.report(line_of(i.bracket_token.span.open()), "indexing");
            }
        }
        syn::visit::visit_expr_index(self, i);
    }
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let files = production_files(view);
    if files.is_empty() {
        return Verdict::NotApplicable(
            "the repository tracks no Rust source outside tests, tooling and vendored trees".into(),
        );
    }
    let total = files.len();
    let mut out: Vec<Finding> = Vec::new();
    let mut unparsed: Vec<&str> = Vec::new();
    for path in &files {
        let Some(text) = view.read(path) else {
            unparsed.push(path);
            continue;
        };
        if text.len() > MAX_BYTES || !(text.contains("args") || text.contains("stdin")) {
            continue;
        }
        let Ok(file) = syn::parse_file(&text) else {
            unparsed.push(path);
            continue;
        };
        let lines: Vec<&str> = text.lines().collect();
        let mut scan = Scan {
            lines: &lines,
            input: BTreeSet::new(),
            guarded: BTreeSet::new(),
            open: Vec::new(),
        };
        scan.visit_file(&file);
        for Site { line, what } in scan.open {
            out.push(
                Finding::new(
                    ID,
                    Severity::High,
                    Confidence::Medium,
                    view.name(),
                    format!(
                        "{path}:{line}: {what} on a value read from the command line or standard input can panic"
                    ),
                    "Handle the missing or malformed input and return an error (`get`, `?`, `let .. else`), or write the invariant in a comment beginning `INVARIANT`, `SAFETY` or `UNWRAP-OK`.",
                )
                .location(Location::new(path.as_str(), Some(line)))
                .subject(view.name())
                .positive_control(format!(
                    "{total} production Rust file(s) tracked; {path} was parsed and line {line} reads a value that came from `env::args` or `stdin`"
                )),
            );
        }
    }
    if unparsed.is_empty() {
        Verdict::Findings(out)
    } else {
        let note = format!(
            "{} Rust file(s) could not be parsed and were not read: {}",
            unparsed.len(),
            unparsed
                .iter()
                .take(5)
                .copied()
                .collect::<Vec<_>>()
                .join(", ")
        );
        Verdict::Noted(out, vec![note])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(src: &str) -> Vec<u32> {
        match judge(&RepoView::from_files(&[("src/main.rs", src)])) {
            Verdict::Findings(f) => f
                .iter()
                .filter_map(|f| f.location.as_ref().and_then(|l| l.line))
                .collect(),
            _ => panic!("expected findings or none"),
        }
    }

    #[test]
    fn an_unwrap_on_an_argument_and_on_a_value_bound_from_it_is_reported() {
        let src = "\
fn main() {
    let a = std::env::args().nth(1).unwrap();
    let raw = std::env::args().nth(2);
    let b = raw.expect(\"b\");
    let n: u8 = b.parse().unwrap();
}
";
        assert_eq!(lines(src), [2, 4, 5]);
    }

    #[test]
    fn a_line_from_stdin_is_input_but_the_read_itself_is_not_reported() {
        let src = "\
fn f() {
    let mut s = String::new();
    std::io::stdin().read_line(&mut s).unwrap();
    let n: u8 = s.trim().parse().unwrap();
}
";
        assert_eq!(lines(src), [4]);
    }

    #[test]
    fn indexing_arguments_is_reported_unless_the_length_is_asked() {
        let open =
            "fn f() {\n    let a: Vec<String> = std::env::args().collect();\n    g(&a[1]);\n}\n";
        assert_eq!(lines(open), [3]);
        let guarded = "fn f() {\n    let a: Vec<String> = std::env::args().collect();\n    if a.len() < 2 { return; }\n    g(&a[1]);\n}\n";
        assert!(lines(guarded).is_empty());
    }

    #[test]
    fn matching_on_the_first_argument_is_a_length_check() {
        let src = "fn f() {\n    let a: Vec<String> = std::env::args().skip(1).collect();\n    match a.first() {\n        Some(_) => g(&a[1..]),\n        None => {}\n    }\n}\n";
        assert!(lines(src).is_empty());
    }

    #[test]
    fn the_program_name_a_written_invariant_and_other_values_are_not_reported() {
        let src = "\
fn f(x: Option<u8>) {
    let me = std::env::args().next().unwrap();
    let a: Vec<String> = std::env::args().collect();
    g(&a[0]);
    // INVARIANT: the wrapper script always passes one argument
    let b = std::env::args().nth(1).unwrap();
    x.unwrap();
    let n = a.len();
}
fn other(a: &[u8]) -> u8 { a[1] }
";
        assert!(lines(src).is_empty());
    }

    #[test]
    fn a_rebinding_and_a_test_are_not_input() {
        let src = "\
fn f() {
    let a = std::env::args().nth(1);
    let a = Some(1);
    a.unwrap();
}
#[test]
fn t() { std::env::args().nth(1).unwrap(); }
";
        assert!(lines(src).is_empty());
    }
}
