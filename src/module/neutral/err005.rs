// SPDX-License-Identifier: MIT OR Apache-2.0
//! ERR-005: an error's cause is dropped when it is rewrapped (the Rust, syntactic half; **opt-in**).
//!
//! **What this judges:** every tracked `.rs` file that is production source (outside vendored trees, development tooling, test
//! directories and `build.rs`; items under `#[cfg(test)]` or `#[test]` are skipped) is parsed with `syn`. A call
//! `.map_err(|_| ..)`, or one whose closure parameter begins with `_`, is a site: the closure cannot use the original error, so
//! the new error cannot carry it as its cause. One **Low** finding at low confidence per site.
//!
//! **Silenced:** a comment on the line of the `map_err` or the line above (the stated reason), and a receiver whose error carries
//! nothing worth keeping, named by the last call before `map_err` (see [`nothing_to_keep`]).
//!
//! **Why opt-in:** it fires widely; the corpus counts are in `docs/superpowers/plans/2026-12-10-err005-dropped-cause.md`.
//!
//! **What it cannot see:** another language; whether the new message says what was being attempted; a `match` arm
//! `Err(_) => Err(..)`; `.ok().ok_or(..)`; a closure that binds the error under an ordinary name and ignores it; macro bodies;
//! whether the two sides are in different components. A file `syn` cannot parse is counted in a note, never read as clean.

use super::rust_src::{comment_beside, is_test_item, line_of, production_files, MAX_BYTES};
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use syn::visit::Visit;
use syn::{Expr, ExprMethodCall, ImplItemFn, ItemFn, ItemImpl, ItemMod, Pat};

const ID: &str = crate::rule_id::ERR_005;

struct Scan<'a> {
    lines: &'a [&'a str],
    /// The line and the parameter's text of each site.
    hits: Vec<(u32, String)>,
}

/// The name of a closure parameter that says the value is not used: `_`, `_e`, either with a type.
fn unused_name(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Wild(_) => Some("_".into()),
        Pat::Ident(i) => {
            let name = i.ident.to_string();
            name.starts_with('_').then_some(name)
        }
        Pat::Type(t) => unused_name(&t.pat),
        _ => None,
    }
}

/// Whether the error of this receiver says nothing a caller would miss: a failed slice or integer conversion, the unsent value of
/// a channel send, a poisoned lock, an elapsed timeout, a random generator's `fill` (its error is a unit), an environment variable
/// that is not set, a literal pattern given to `Regex::new`, a NUL byte found by `CString` or `CStr`. `read` and `write` count
/// only with no arguments (a lock), so I/O is kept.
fn nothing_to_keep(receiver: &Expr) -> bool {
    match receiver {
        Expr::Await(a) => nothing_to_keep(&a.base),
        Expr::Paren(p) => nothing_to_keep(&p.expr),
        Expr::MethodCall(m) => match m.method.to_string().as_str() {
            "strip_prefix" | "try_into" | "try_from" | "send" | "try_send" | "timeout" | "fill" => {
                true
            }
            "lock" | "read" | "write" => m.args.is_empty(),
            _ => false,
        },
        Expr::Call(c) => {
            let Expr::Path(p) = &*c.func else {
                return false;
            };
            let mut back = p.path.segments.iter().rev().map(|s| s.ident.to_string());
            let name = back.next().unwrap_or_default();
            let owner = back.next().unwrap_or_default();
            match (owner.as_str(), name.as_str()) {
                (_, "try_from" | "timeout") => true,
                ("env", "var" | "var_os") | ("SecureRandom", "fill") => true,
                ("CString", "new") | ("CStr", "from_bytes_with_nul") => true,
                ("Regex", "new") => matches!(c.args.first(), Some(Expr::Lit(_))),
                _ => false,
            }
        }
        _ => false,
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
            syn::visit::visit_item_fn(self, f);
        }
    }

    fn visit_item_impl(&mut self, i: &'ast ItemImpl) {
        if !is_test_item(&i.attrs) {
            syn::visit::visit_item_impl(self, i);
        }
    }

    fn visit_impl_item_fn(&mut self, f: &'ast ImplItemFn) {
        if !is_test_item(&f.attrs) {
            syn::visit::visit_impl_item_fn(self, f);
        }
    }

    fn visit_expr_method_call(&mut self, m: &'ast ExprMethodCall) {
        if m.method == "map_err" && m.args.len() == 1 {
            if let Expr::Closure(c) = &m.args[0] {
                let name = (c.inputs.len() == 1)
                    .then(|| unused_name(&c.inputs[0]))
                    .flatten();
                if let Some(name) = name {
                    let line = line_of(m.method.span());
                    if !nothing_to_keep(&m.receiver) && !comment_beside(self.lines, line, line) {
                        self.hits.push((line, name));
                    }
                }
            }
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let files = production_files(view);
    if files.is_empty() {
        return Verdict::NotApplicable(
            "the repository tracks no Rust source outside tests, tooling and vendored trees".into(),
        );
    }
    let mut sites: Vec<(String, u32, String)> = Vec::new();
    let mut unparsed: Vec<&str> = Vec::new();
    let mut parsed = 0usize;
    for path in &files {
        let Some(text) = view.read(path) else {
            unparsed.push(path);
            continue;
        };
        if text.len() > MAX_BYTES || !text.contains("map_err") {
            continue;
        }
        let Ok(file) = syn::parse_file(&text) else {
            unparsed.push(path);
            continue;
        };
        parsed += 1;
        let lines: Vec<&str> = text.lines().collect();
        let mut scan = Scan {
            lines: &lines,
            hits: Vec::new(),
        };
        scan.visit_file(&file);
        sites.extend(scan.hits.into_iter().map(|(l, n)| (path.clone(), l, n)));
    }
    sites.sort();
    let total = files.len();
    let out: Vec<Finding> = sites
        .into_iter()
        .map(|(path, line, name)| {
            Finding::new(
                ID,
                Severity::Low,
                Confidence::Low,
                view.name(),
                format!("{path}:{line}: `map_err(|{name}| ..)` drops the original error, so the new one cannot carry its cause"),
                "Bind the error and keep it as the source of the new one, or write a comment on that line or the line above that says why it has nothing worth keeping.",
            )
            .location(Location::new(path.as_str(), Some(line)))
            .subject(view.name())
            .positive_control(format!(
                "{total} production Rust file(s) tracked, {parsed} of them parsed for `map_err`; this site is at {path}:{line}"
            ))
        })
        .collect();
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
        match judge(&RepoView::from_files(&[("src/lib.rs", src)])) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f
                .iter()
                .filter_map(|x| x.location.as_ref().and_then(|l| l.line))
                .collect(),
            Verdict::NotApplicable(why) => panic!("not applicable: {why}"),
        }
    }

    #[test]
    fn each_way_of_ignoring_the_error_is_found() {
        let src = "\
fn f(s: &str) -> Result<(), E> {
    s.parse::<u8>().map_err(|_| E::Bad)?;
    s.parse::<u8>().map_err(|_e| E::Bad)?;
    s.parse::<u8>().map_err(|_: ParseIntError| E::Bad)?;
    file.read(&mut buf).map_err(|_| E::Bad)?;
    out.write(&buf).map_err(|_| E::Bad)?;
}
";
        assert_eq!(lines(src), vec![2, 3, 4, 5, 6]);
    }

    #[test]
    fn a_closure_that_binds_the_error_or_a_function_path_is_not_a_site() {
        let src = "\
fn f(s: &str) {
    a().map_err(|e| E::Bad(e));
    a().map_err(E::from);
    a().map_err(|e| E::Fixed);
}
";
        assert!(lines(src).is_empty());
    }

    #[test]
    fn a_receiver_with_nothing_to_keep_is_silent() {
        let src = "\
async fn f() {
    s.strip_prefix(\"a\").map_err(|_| E);
    x.try_into().map_err(|_| E);
    u8::try_from(x).map_err(|_| E);
    tx.send(1).map_err(|_| E);
    tx.send(1).await.map_err(|_| E);
    tx.try_send(1).map_err(|_| E);
    m.lock().map_err(|_| E);
    m.read().map_err(|_| E);
    m.write().map_err(|_| E);
    tokio::time::timeout(d, g()).await.map_err(|_| E);
    rt.timeout(d).await.map_err(|_| E);
    rng.fill(&mut buf).map_err(|_| E);
    ring::rand::SecureRandom::fill(&rng, &mut buf).map_err(|_| E);
    std::env::var(\"HOME\").map_err(|_| E);
    env::var_os(\"HOME\").map_err(|_| E);
    Regex::new(r\"^a$\").map_err(|_| E);
    CString::new(s).map_err(|_| E);
    std::ffi::CStr::from_bytes_with_nul(b).map_err(|_| E);
}
";
        assert!(lines(src).is_empty());
    }

    #[test]
    fn a_pattern_from_input_and_another_new_or_var_are_kept() {
        let src = "\
fn f() {
    Regex::new(pattern).map_err(|_| E);
    Url::new(s).map_err(|_| E);
    config.var(s).map_err(|_| E);
}
";
        assert_eq!(lines(src), vec![2, 3, 4]);
    }

    #[test]
    fn a_comment_on_the_line_or_above_is_the_stated_reason() {
        let src = "\
fn f() {
    // the library's error is a unit struct
    a().map_err(|_| E);
    b().map_err(|_| E); // nothing in it
    c().map_err(|_| E);
}
";
        assert_eq!(lines(src), vec![5]);
    }

    #[test]
    fn test_items_are_skipped() {
        let src = "\
#[test]
fn t() { a().map_err(|_| E); }
#[cfg(test)]
mod tests { fn u() { a().map_err(|_| E); } }
#[cfg(test)]
impl S { fn v() { a().map_err(|_| E); } }
";
        assert!(lines(src).is_empty());
    }

    #[test]
    fn a_file_that_does_not_parse_is_noted_never_clean() {
        match judge(&RepoView::from_files(&[("src/lib.rs", "fn ( x.map_err")])) {
            Verdict::Noted(f, notes) => {
                assert!(f.is_empty());
                assert!(notes[0].contains("could not be parsed"), "{notes:?}");
            }
            _ => panic!("expected a Noted verdict"),
        }
    }
}
