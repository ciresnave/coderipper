// SPDX-License-Identifier: MIT OR Apache-2.0
//! SEC-001: two shapes where unchecked data reaches a dangerous sink (the Rust, syntactic floor; **opt-in**).
//!
//! **What this judges:** production `.rs` files (see [`production_files`]; test items are skipped), parsed with `syn`, one function
//! at a time.
//!
//! * **A shell script built from values:** `Command::new` of a literal shell, where the argument after `-c`, `/C` or `-Command` is
//!   a `format!` with an argument or inline capture, a `+`, a `.replace(..)` with a non-literal, or a local bound to one of these or
//!   extended with `push_str`.
//! * **An archive entry's name joined to a path:** an entry from `by_index`, `by_name` or a loop over `entries()`, whose `name()`,
//!   `name_raw()`, `path()` or `link_name()` is the argument of `.join(..)`, in a function that shows no traversal check
//!   (`enclosed_name`, `unpack_in`, `ParentDir`, a `".."` literal).
//!
//! **Silenced:** a comment on the line of the call or the line above (the stated reason).
//!
//! **What it cannot see:** whether the value is attacker-controlled; a script built in another function; a shell named by a
//! variable; an extraction helper that is handed the entry name; other sinks and other languages. A pass is no evidence of
//! absence of injection.

use super::rust_src::{comment_beside, is_test_item, line_of, production_files, MAX_BYTES};
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::{HashMap, HashSet};
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Block, Expr, ExprForLoop, ExprMethodCall, ImplItemFn, ItemFn, ItemImpl, ItemMod};
use syn::{Lit, Local, Pat, Token};

const ID: &str = crate::rule_id::SEC_001;

const SHELLS: &[&str] = &["sh", "bash", "zsh", "cmd", "powershell", "pwsh"];
const SCRIPT_FLAGS: &[&str] = &["-c", "/c", "-command"];
const ENTRY_SOURCES: &[&str] = &["by_index", "by_name"];
const ENTRY_NAMES: &[&str] = &["name", "name_raw", "path", "link_name"];
const CHECKS: &[&str] = &["enclosed_name", "unpack_in", "ParentDir", "\"..\""];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Shape {
    Shell,
    Archive,
}

fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(l) => match &l.lit {
            Lit::Str(s) => Some(s.value()),
            _ => None,
        },
        Expr::Reference(r) => literal(&r.expr),
        _ => None,
    }
}

/// The expression with `&`, `?`, `.await`, parentheses and method calls taken off: what the chain starts from.
fn root(expr: &Expr) -> &Expr {
    match expr {
        Expr::Reference(r) => root(&r.expr),
        Expr::Try(t) => root(&t.expr),
        Expr::Await(a) => root(&a.base),
        Expr::Paren(p) => root(&p.expr),
        Expr::MethodCall(m) => root(&m.receiver),
        _ => expr,
    }
}

fn ident_of(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
        _ => None,
    }
}

fn bound_name(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Ident(i) => Some(i.ident.to_string()),
        Pat::Type(t) => bound_name(&t.pat),
        _ => None,
    }
}

/// Whether the expression is `Command::new("<a shell>")`.
fn is_shell_new(expr: &Expr) -> bool {
    let Expr::Call(c) = expr else { return false };
    let Expr::Path(p) = &*c.func else {
        return false;
    };
    let mut back = p.path.segments.iter().rev().map(|s| s.ident.to_string());
    if back.next().as_deref() != Some("new") || back.next().as_deref() != Some("Command") {
        return false;
    }
    c.args.first().and_then(literal).is_some_and(|program| {
        let file = program.rsplit(['/', '\\']).next().unwrap_or_default();
        let file = file.to_ascii_lowercase();
        SHELLS.contains(&file.strip_suffix(".exe").unwrap_or(&file))
    })
}

/// Finds a method call, anywhere inside an expression, for which `wanted` holds, or a path naming one of `names`.
struct Search<'a> {
    wanted: &'a dyn Fn(&ExprMethodCall) -> bool,
    names: &'a HashSet<String>,
    found: bool,
}

impl<'ast> Visit<'ast> for Search<'_> {
    fn visit_expr_method_call(&mut self, m: &'ast ExprMethodCall) {
        self.found |= (self.wanted)(m);
        syn::visit::visit_expr_method_call(self, m);
    }

    fn visit_expr(&mut self, e: &'ast Expr) {
        self.found |= ident_of(e).is_some_and(|n| self.names.contains(&n));
        syn::visit::visit_expr(self, e);
    }
}

fn contains(
    expr: &Expr,
    names: &HashSet<String>,
    wanted: &dyn Fn(&ExprMethodCall) -> bool,
) -> bool {
    let mut search = Search {
        wanted,
        names,
        found: false,
    };
    search.visit_expr(expr);
    search.found
}

/// What one function has bound so far, in source order.
#[derive(Default)]
struct Body {
    /// Locals holding a string built from values.
    built: HashSet<String>,
    /// Locals holding a shell `Command`, with whether the last argument given to it was the script flag.
    shells: HashMap<String, bool>,
    /// Locals holding an archive entry.
    entries: HashSet<String>,
    /// Locals holding an archive entry's name or path.
    names: HashSet<String>,
    /// Whether the function shows a traversal check.
    checked: bool,
    hits: Vec<(u32, Shape)>,
}

impl Body {
    fn is_built(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Reference(r) => self.is_built(&r.expr),
            Expr::Paren(p) => self.is_built(&p.expr),
            Expr::Binary(b) => {
                matches!(b.op, syn::BinOp::Add(_))
                    && (literal(&b.left).is_none() || literal(&b.right).is_none())
            }
            Expr::Macro(m) if m.mac.path.is_ident("format") => {
                let Ok(args) = m
                    .mac
                    .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
                else {
                    return false;
                };
                args.len() > 1
                    || args.first().and_then(literal).is_some_and(|template| {
                        template.replace("{{", "").replace("}}", "").contains('{')
                    })
            }
            Expr::MethodCall(m) => match m.method.to_string().as_str() {
                "replace" => {
                    m.args.iter().nth(1).is_some_and(|a| literal(a).is_none())
                        || self.is_built(&m.receiver)
                }
                "as_str" | "as_ref" | "clone" | "to_string" | "to_owned" | "trim" => {
                    self.is_built(&m.receiver)
                }
                _ => false,
            },
            _ => ident_of(expr).is_some_and(|n| self.built.contains(&n)),
        }
    }

    fn reads_entry_name(&self, expr: &Expr) -> bool {
        let entries = &self.entries;
        contains(expr, &self.names, &|m| {
            ENTRY_NAMES.contains(&m.method.to_string().as_str())
                && ident_of(root(&m.receiver)).is_some_and(|n| entries.contains(&n))
        })
    }

    /// One argument given to a shell command: reports it when it is a built script, and returns whether it is the script flag.
    fn shell_arg(&mut self, arg: &Expr, after_flag: bool, line: u32) -> bool {
        if after_flag && self.is_built(arg) {
            self.hits.push((line, Shape::Shell));
        }
        literal(arg).is_some_and(|a| SCRIPT_FLAGS.contains(&a.to_ascii_lowercase().as_str()))
    }

    /// Handles `.arg(..)` and `.args([..])` on a shell command. `chain` carries the flag state along a method chain.
    fn command_call(&mut self, m: &ExprMethodCall, chain: &mut HashMap<*const Expr, bool>) {
        let method = m.method.to_string();
        if !matches!(method.as_str(), "arg" | "args") {
            return;
        }
        let start = root(&m.receiver);
        let local = ident_of(start).filter(|n| self.shells.contains_key(n));
        if local.is_none() && !is_shell_new(start) {
            return;
        }
        let key = std::ptr::from_ref(start);
        let mut flag = match &local {
            Some(n) => self.shells[n],
            None => chain.get(&key).copied().unwrap_or(false),
        };
        let line = line_of(m.method.span());
        let Some(first) = m.args.first() else { return };
        if method == "arg" {
            flag = self.shell_arg(first, flag, line);
        } else {
            let list = match first {
                Expr::Reference(r) => &*r.expr,
                other => other,
            };
            if let Expr::Array(a) = list {
                for item in &a.elems {
                    flag = self.shell_arg(item, flag, line);
                }
            }
        }
        match local {
            Some(n) => {
                self.shells.insert(n, flag);
            }
            None => {
                chain.insert(key, flag);
            }
        }
    }
}

struct Walk {
    body: Body,
    chain: HashMap<*const Expr, bool>,
}

impl<'ast> Visit<'ast> for Walk {
    fn visit_local(&mut self, l: &'ast Local) {
        syn::visit::visit_local(self, l);
        let (Some(name), Some(init)) = (bound_name(&l.pat), &l.init) else {
            return;
        };
        let value = &*init.expr;
        let body = &mut self.body;
        let built = body.is_built(value);
        let is_entry = contains(value, &HashSet::new(), &|m| {
            ENTRY_SOURCES.contains(&m.method.to_string().as_str())
        }) || matches!(value, Expr::Try(t) if ident_of(&t.expr).is_some_and(|n| body.entries.contains(&n)));
        let is_name = !is_entry && body.reads_entry_name(value);
        for (set, yes) in [
            (&mut body.built, built),
            (&mut body.entries, is_entry),
            (&mut body.names, is_name),
        ] {
            if yes {
                set.insert(name.clone());
            } else {
                set.remove(&name);
            }
        }
        if is_shell_new(root(value)) {
            let flag = self.chain.get(&std::ptr::from_ref(root(value))).copied();
            body.shells.insert(name, flag.unwrap_or(false));
        } else {
            body.shells.remove(&name);
        }
    }

    fn visit_expr_for_loop(&mut self, f: &'ast ExprForLoop) {
        if contains(&f.expr, &HashSet::new(), &|m| m.method == "entries") {
            if let Some(name) = bound_name(&f.pat) {
                self.body.entries.insert(name);
            }
        }
        syn::visit::visit_expr_for_loop(self, f);
    }

    fn visit_expr_method_call(&mut self, m: &'ast ExprMethodCall) {
        // The receiver first, so that a chain's arguments are read left to right.
        syn::visit::visit_expr_method_call(self, m);
        self.body.command_call(m, &mut self.chain);
        let Some(first) = m.args.first() else { return };
        if m.method == "push_str" && literal(first).is_none() {
            if let Some(name) = ident_of(&m.receiver) {
                self.body.built.insert(name);
            }
        }
        if m.method == "join"
            && m.args.len() == 1
            && !self.body.checked
            && self.body.reads_entry_name(first)
        {
            self.body
                .hits
                .push((line_of(m.method.span()), Shape::Archive));
        }
    }
}

struct Scan<'a> {
    lines: &'a [&'a str],
    hits: Vec<(u32, Shape)>,
}

impl Scan<'_> {
    fn function(&mut self, name_line: u32, block: &Block) {
        let first = name_line.max(1) as usize;
        let last = line_of(block.brace_token.span.close()) as usize;
        let checked = self
            .lines
            .iter()
            .take(last)
            .skip(first - 1)
            .any(|l| CHECKS.iter().any(|c| l.contains(c)));
        let mut walk = Walk {
            body: Body {
                checked,
                ..Body::default()
            },
            chain: HashMap::new(),
        };
        walk.visit_block(block);
        let lines = self.lines;
        self.hits.extend(
            walk.body
                .hits
                .into_iter()
                .filter(|(l, _)| !comment_beside(lines, *l, *l)),
        );
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_item_mod(&mut self, m: &'ast ItemMod) {
        if !is_test_item(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }

    fn visit_item_impl(&mut self, i: &'ast ItemImpl) {
        if !is_test_item(&i.attrs) {
            syn::visit::visit_item_impl(self, i);
        }
    }

    fn visit_item_fn(&mut self, f: &'ast ItemFn) {
        if !is_test_item(&f.attrs) {
            self.function(line_of(f.sig.ident.span()), &f.block);
        }
    }

    fn visit_impl_item_fn(&mut self, f: &'ast ImplItemFn) {
        if !is_test_item(&f.attrs) {
            self.function(line_of(f.sig.ident.span()), &f.block);
        }
    }
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let files = production_files(view);
    if files.is_empty() {
        return Verdict::NotApplicable(
            "the repository tracks no Rust source outside tests, tooling and vendored trees".into(),
        );
    }
    let mut sites: Vec<(String, u32, Shape)> = Vec::new();
    let mut unparsed: Vec<&str> = Vec::new();
    let mut parsed = 0usize;
    for path in &files {
        let Some(text) = view.read(path) else {
            unparsed.push(path);
            continue;
        };
        if text.len() > MAX_BYTES || !(text.contains("Command::new") || text.contains(".join(")) {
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
        sites.extend(scan.hits.into_iter().map(|(l, s)| (path.clone(), l, s)));
    }
    sites.sort();
    sites.dedup();
    let total = files.len();
    let out: Vec<Finding> = sites
        .into_iter()
        .map(|(path, line, shape)| {
            let (what, fix) = match shape {
                Shape::Shell => (
                    "a shell script is built from values, so a value can add commands to it",
                    "Run the program directly and pass each value as its own argument, or pass values through the environment; if every value is fixed or quoted, say so in a comment on that line or the line above.",
                ),
                Shape::Archive => (
                    "an archive entry's name is joined to a path with no traversal check, so an entry can name a file outside the destination",
                    "Use `enclosed_name()` (zip) or `unpack_in` (tar), or refuse a name with a `..` or an absolute component; if the archive is trusted, say so in a comment on that line or the line above.",
                ),
            };
            Finding::new(
                ID,
                Severity::High,
                Confidence::Low,
                view.name(),
                format!("{path}:{line}: {what}"),
                fix,
            )
            .location(Location::new(path.as_str(), Some(line)))
            .subject(view.name())
            .positive_control(format!(
                "{total} production Rust file(s) tracked, {parsed} of them parsed for shell commands and path joins; this site is at {path}:{line}"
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
    fn a_script_built_from_a_value_is_found_in_each_form() {
        let src = "\
fn f(name: &str) {
    Command::new(\"sh\").arg(\"-c\").arg(format!(\"ls {name}\"));
    Command::new(\"/bin/bash\").args([\"-c\", &format!(\"ls {}\", name)]);
    std::process::Command::new(\"cmd.exe\").arg(\"/C\").arg(\"dir \".to_string() + name);
    let script = format!(\"Get-Item {name}\");
    Command::new(\"powershell\").args([\"-NoProfile\", \"-Command\", &script]);
    let mut c = Command::new(\"pwsh\");
    c.arg(\"-Command\");
    c.arg(script.as_str());
    let mut s = String::new();
    s.push_str(name);
    Command::new(\"sh\").arg(\"-c\").arg(&s);
    Command::new(\"sh\").arg(\"-c\").arg(TEMPLATE.replace(\"X\", name));
}
";
        assert_eq!(lines(src), vec![2, 3, 4, 6, 9, 12, 13]);
    }

    #[test]
    fn a_fixed_script_a_passed_in_script_and_a_plain_program_are_silent() {
        let src = "\
fn f(script: &str, name: &str) {
    Command::new(\"sh\").arg(\"-c\").arg(\"exit 0\");
    Command::new(\"sh\").arg(\"-c\").arg(format!(\"exit 0\"));
    Command::new(\"sh\").arg(\"-c\").arg(format!(\"echo ${{HOME}}\"));
    Command::new(\"sh\").args([\"-c\", script]);
    Command::new(\"sh\").arg(\"-c\").arg(\"echo \\\"$0\\\"\").arg(format!(\"{name}\"));
    Command::new(\"pwsh\").arg(\"-File\").arg(format!(\"{name}.ps1\"));
    Command::new(\"git\").arg(\"-c\").arg(format!(\"user.name={name}\"));
}
";
        assert!(lines(src).is_empty(), "{:?}", lines(src));
    }

    #[test]
    fn an_entry_name_joined_without_a_check_is_found() {
        let src = "\
fn zip(dest: &Path) {
    for i in 0..z.len() {
        let mut entry = z.by_index(i)?;
        let target = dest.join(entry.name());
    }
}
fn tar(dest: &Path) {
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        File::create(dest.join(&path))?;
    }
}
";
        assert_eq!(lines(src), vec![4, 11]);
    }

    #[test]
    fn a_checked_name_and_a_name_from_elsewhere_are_silent() {
        let src = "\
fn safe(dest: &Path) {
    let entry = z.by_index(0)?;
    let rel = entry.enclosed_name().ok_or(E)?;
    dest.join(rel);
    dest.join(entry.name());
}
fn refused(dest: &Path) {
    let entry = z.by_name(n)?;
    let p = entry.path()?;
    if p.components().any(|c| c == Component::ParentDir) {
        return Err(E);
    }
    dest.join(p);
}
fn other(dest: &Path, dir: DirEntry) {
    dest.join(dir.path());
    dest.join(config.name());
}
";
        assert!(lines(src).is_empty(), "{:?}", lines(src));
    }

    #[test]
    fn a_comment_is_the_stated_reason_and_tests_are_skipped() {
        let src = "\
fn f(n: &str) {
    // n is one of three fixed words
    Command::new(\"sh\").arg(\"-c\").arg(format!(\"ls {n}\"));
}
#[cfg(test)]
mod tests {
    fn g(n: &str) { Command::new(\"sh\").arg(\"-c\").arg(format!(\"ls {n}\")); }
}
";
        assert!(lines(src).is_empty());
    }
}
