// SPDX-License-Identifier: MIT OR Apache-2.0
//! REL-006: a long-running service drains in-flight work before it exits (Rust and TypeScript).
//!
//! **What this judges (from the source alone):** a call that starts a network server, in a package whose own source shows no sign of
//! handling termination. Rust: `axum::serve(..)`, `warp::serve(..).run(..)`, and `.serve(..)` or `.serve_with_incoming(..)` on a
//! `Server::builder()`, `Server::bind(..)` or `Server::try_bind(..)` chain (tonic, hyper). TypeScript: `.listen(..)` whose first
//! argument names a port (a number, a name or property holding `port`, or `{ port }`). A package is the nearest `Cargo.toml`
//! (Rust) or `package.json` (TypeScript) above the file.
//!
//! **Not reported:** any call in a package that mentions a shutdown mechanism ([`RUST_HANDLES`], [`TS_HANDLES`]); development and
//! test files, and Rust under a directory named `*-bench`, `*_bench` or `*-benchmarks`.
//!
//! **Not seen:** whether the handler really drains (the rule's runtime tier), signals handled by another package of the workspace
//! (reported; waive it), servers started by other libraries, `serve` imported under another name, Python. A file that does not
//! parse is named in a note, never read as clean. Medium severity, Low confidence, opt-in (`check REL-006`).

mod typescript;

use super::rust_package::{load, unparsed_note};
use super::rust_src::MAX_BYTES;
use super::ts_source::is_source;
use super::{dir_and_ancestors, dir_of, join, RepoView, Verdict};
use crate::checks::size_coupling::is_cfg_test;
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::BTreeSet;
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprMethodCall, ImplItemFn, ItemFn, ItemMod, ItemUse, UseTree};

const ID: &str = crate::rule_id::REL_006;
const FIX: &str = "Attach a shutdown signal (SIGTERM and Ctrl-C) that stops accepting work and waits for what is running, up to a limit.";

/// A Rust package that holds one of these handles termination somewhere.
const RUST_HANDLES: &[&str] = &[
    "with_graceful_shutdown",
    "serve_with_shutdown",
    "serve_with_incoming_shutdown",
    "bind_with_graceful_shutdown",
    "graceful_shutdown",
    "tokio::signal",
    "signal::ctrl_c",
    "signal::unix",
    "SignalKind",
    "signal_hook",
    "ctrlc::",
    "shutdown_signal",
];

/// The same for TypeScript and JavaScript.
const TS_HANDLES: &[&str] = &[
    "SIGTERM",
    "SIGINT",
    "gracefulShutdown",
    "enableShutdownHooks",
    "close-with-grace",
    "http-terminator",
    "@godaddy/terminus",
    "stoppable",
];

fn line_of(span: proc_macro2::Span) -> u32 {
    u32::try_from(span.start().line).unwrap_or(0)
}

fn path_of(expr: &Expr) -> Vec<String> {
    match expr {
        Expr::Path(p) => p
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect(),
        _ => Vec::new(),
    }
}

/// The call a method chain starts from, looking through `.await` and `?`.
fn root(expr: &Expr) -> Option<&ExprCall> {
    match expr {
        Expr::Call(c) => Some(c),
        Expr::MethodCall(m) => root(&m.receiver),
        Expr::Await(a) => root(&a.base),
        Expr::Try(t) => root(&t.expr),
        _ => None,
    }
}

fn ends_with(path: &[String], tail: [&str; 2]) -> bool {
    path.len() >= 2 && path.iter().rev().take(2).eq(tail.iter().rev())
}

struct Site {
    what: String,
    line: u32,
}

#[derive(Default)]
struct Collect {
    /// `use axum::serve;` (or a glob-free group holding it) was seen.
    serve_is_axum: bool,
    sites: Vec<Site>,
}

fn imports_axum_serve(tree: &UseTree, under_axum: bool) -> bool {
    match tree {
        UseTree::Path(p) => imports_axum_serve(&p.tree, p.ident == "axum"),
        UseTree::Name(n) => under_axum && n.ident == "serve",
        UseTree::Group(g) => g.items.iter().any(|t| imports_axum_serve(t, under_axum)),
        _ => false,
    }
}

impl<'ast> Visit<'ast> for Collect {
    fn visit_item_mod(&mut self, i: &'ast ItemMod) {
        if !is_cfg_test(&i.attrs) {
            syn::visit::visit_item_mod(self, i);
        }
    }

    fn visit_item_fn(&mut self, i: &'ast ItemFn) {
        if !is_cfg_test(&i.attrs) && !i.attrs.iter().any(is_test_attr) {
            syn::visit::visit_item_fn(self, i);
        }
    }

    fn visit_impl_item_fn(&mut self, i: &'ast ImplItemFn) {
        if !is_cfg_test(&i.attrs) && !i.attrs.iter().any(is_test_attr) {
            syn::visit::visit_impl_item_fn(self, i);
        }
    }

    fn visit_item_use(&mut self, i: &'ast ItemUse) {
        self.serve_is_axum |= imports_axum_serve(&i.tree, false);
    }

    fn visit_expr_call(&mut self, i: &'ast ExprCall) {
        let path = path_of(&i.func);
        let bare = self.serve_is_axum && path.len() == 1 && path[0] == "serve";
        if bare || ends_with(&path, ["axum", "serve"]) {
            if let Expr::Path(p) = &*i.func {
                if let Some(s) = p.path.segments.last() {
                    self.sites.push(Site {
                        what: "axum::serve".to_string(),
                        line: line_of(s.ident.span()),
                    });
                }
            }
        }
        syn::visit::visit_expr_call(self, i);
    }

    fn visit_expr_method_call(&mut self, i: &'ast ExprMethodCall) {
        let method = i.method.to_string();
        if let Some(start) = root(&i.receiver) {
            let path = path_of(&start.func);
            let builder = ["builder", "bind", "try_bind"]
                .iter()
                .any(|f| ends_with(&path, ["Server", f]));
            let what = if builder && (method == "serve" || method == "serve_with_incoming") {
                Some("Server::..serve")
            } else if (method == "run" || method == "run_incoming")
                && ends_with(&path, ["warp", "serve"])
            {
                Some("warp::serve")
            } else {
                None
            };
            if let Some(what) = what {
                self.sites.push(Site {
                    what: what.to_string(),
                    line: line_of(i.method.span()),
                });
            }
        }
        syn::visit::visit_expr_method_call(self, i);
    }
}

/// A crate or directory named for benchmarking (`x-bench`): its servers are measured, not deployed.
fn is_benchmark_crate(path: &str) -> bool {
    dir_of(path).split('/').any(|s| {
        ["-bench", "_bench", "-benchmarks"]
            .iter()
            .any(|e| s.ends_with(e))
    })
}

fn is_test_attr(a: &syn::Attribute) -> bool {
    a.path()
        .segments
        .last()
        .is_some_and(|s| s.ident == "test" || s.ident == "bench")
}

fn finding(view: &RepoView, path: &str, what: &str, line: u32, control: String) -> Finding {
    Finding::new(
        ID,
        Severity::Medium,
        Confidence::Low,
        view.name(),
        format!("`{what}` starts a server, and nothing in its package handles a termination signal: a deploy drops the requests in flight"),
        FIX,
    )
    .location(Location::new(path, Some(line)))
    .subject(what.to_string())
    .positive_control(control)
}

/// The directory of the nearest `package.json` at or above the file; the root when there is none.
fn ts_package(view: &RepoView, path: &str) -> String {
    dir_and_ancestors(dir_of(path))
        .into_iter()
        .find(|d| view.has(&join(d, "package.json")))
        .unwrap_or_default()
        .to_string()
}

fn is_script(path: &str) -> bool {
    [
        ".ts",
        ".tsx",
        ".mts",
        ".cts",
        ".js",
        ".jsx",
        ".mjs",
        ".cjs",
        "package.json",
    ]
    .iter()
    .any(|e| path.ends_with(e))
        && !super::rust_package::skipped(path)
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let loaded = load(view);
    let ts: Vec<&String> = view.paths().iter().filter(|p| is_source(p)).collect();
    if loaded.packages.is_empty() && ts.is_empty() {
        return super::rust_package::nothing_to_read(ID, &loaded, "the repository tracks no Rust package or TypeScript source outside tests, examples and vendored trees");
    }
    let mut findings = Vec::new();
    for p in &loaded.packages {
        if p.sources
            .iter()
            .any(|s| RUST_HANDLES.iter().any(|m| s.text.contains(m)))
        {
            continue;
        }
        for s in p.sources.iter().filter(|s| !is_benchmark_crate(&s.path)) {
            let mut c = Collect::default();
            c.visit_file(&s.file);
            for site in c.sites {
                let control = format!(
                    "{} Rust source file(s) of the package were read for a shutdown mechanism",
                    p.sources.len()
                );
                findings.push(finding(view, &s.path, &site.what, site.line, control));
            }
        }
    }
    let mut unparsed_ts: Vec<&str> = Vec::new();
    let mut sites = Vec::new();
    for path in &ts {
        let Some(text) = view.read(path) else {
            unparsed_ts.push(path);
            continue;
        };
        if text.len() > MAX_BYTES || !text.contains("listen") {
            continue;
        }
        match typescript::read(path, &text) {
            Some(lines) => sites.extend(lines.into_iter().map(|l| (*path, l))),
            None => unparsed_ts.push(path),
        }
    }
    if !sites.is_empty() {
        let handled: BTreeSet<String> = view
            .paths()
            .iter()
            .filter(|p| is_script(p))
            .filter(|p| {
                view.read(p)
                    .is_some_and(|t| TS_HANDLES.iter().any(|m| t.contains(m)))
            })
            .map(|p| ts_package(view, p))
            .collect();
        for (path, line) in sites {
            if handled.contains(&ts_package(view, path)) {
                continue;
            }
            let control = format!(
                "{} production TypeScript file(s) tracked; the scripts of {path}'s package were read for a shutdown mechanism",
                ts.len()
            );
            findings.push(finding(view, path, ".listen", line, control));
        }
    }
    findings.sort_by(|a, b| {
        let key = |f: &Finding| {
            f.location
                .as_ref()
                .map(|l| (l.file.clone(), l.line))
                .unwrap_or_default()
        };
        key(a).cmp(&key(b))
    });
    let mut notes: Vec<String> = unparsed_note(ID, &loaded.unparsed).into_iter().collect();
    if !unparsed_ts.is_empty() {
        notes.push(format!(
            "{ID}: {} TypeScript file(s) could not be parsed and were not read: {}",
            unparsed_ts.len(),
            unparsed_ts
                .iter()
                .take(5)
                .copied()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if notes.is_empty() {
        Verdict::Findings(findings)
    } else {
        Verdict::Noted(findings, notes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARGO: (&str, &str) = (
        "Cargo.toml",
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\n",
    );

    fn lines(files: &[(&str, &str)]) -> Vec<u32> {
        match judge(&RepoView::from_files(files)) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f
                .iter()
                .filter_map(|f| f.location.as_ref().and_then(|l| l.line))
                .collect(),
            Verdict::NotApplicable(r) => panic!("not applicable: {r}"),
        }
    }

    #[test]
    fn each_rust_server_start_is_reported() {
        let src = "use axum::serve;\nasync fn a() {\n    axum::serve(l, app).await.unwrap();\n    serve(l, app).await.unwrap();\n    Server::builder().add_service(s).serve(addr).await.unwrap();\n    warp::serve(routes).run(addr).await;\n}\n";
        assert_eq!(lines(&[CARGO, ("src/main.rs", src)]), vec![3, 4, 5, 6]);
    }

    #[test]
    fn a_package_that_handles_termination_is_not_reported() {
        let serve = "async fn a() { axum::serve(l, app).await.unwrap(); }\n";
        let handler = "pub async fn wait() { tokio::signal::ctrl_c().await.ok(); }\n";
        assert!(lines(&[CARGO, ("src/main.rs", serve), ("src/stop.rs", handler)]).is_empty());
    }

    #[test]
    fn a_shutdown_handler_in_every_javascript_extension_is_looked_for() {
        for path in [
            "src/a.js",
            "src/a.jsx",
            "src/a.mjs",
            "src/a.cjs",
            "src/a.ts",
        ] {
            assert!(is_script(path), "{path}");
        }
        assert!(!is_script("src/a.py"));
    }

    #[test]
    fn other_serve_calls_and_test_code_are_not_reported() {
        let src = "fn a() { files.serve(dir); serve(x); }\n#[cfg(test)]\nmod tests { fn b() { axum::serve(l, app); } }\n";
        assert!(lines(&[CARGO, ("src/lib.rs", src)]).is_empty());
    }

    #[test]
    fn a_benchmark_crate_is_not_reported() {
        let serve = "async fn a() { axum::serve(l, app).await.unwrap(); }\n";
        assert!(lines(&[CARGO, ("crates/x-bench/src/bare.rs", serve)]).is_empty());
    }

    #[test]
    fn a_typescript_listen_on_a_port_is_reported_unless_a_signal_is_handled() {
        let src = "const app = make();\napp.listen(3000);\nserver.listen(env.PORT, done);\nserver.listen({ port, host });\nemitter.listen(\"change\", f);\n";
        let package = ("package.json", "{}");
        assert_eq!(lines(&[package, ("src/main.ts", src)]), vec![2, 3, 4]);
        let stop = "process.once('SIGTERM', () => server.close());\n";
        assert!(lines(&[package, ("src/main.ts", src), ("src/stop.js", stop)]).is_empty());
    }
}
