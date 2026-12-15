// SPDX-License-Identifier: MIT OR Apache-2.0
//! ERR-002's TypeScript half, on `tree-sitter`. Every TypeScript `catch` catches everything, so the site is the narrow form: a
//! `catch` that neither narrows (`instanceof`, or a comparison or `switch` on the `.code` or `.name` of what was caught) nor
//! propagates (a `throw`, or a call of `reject`), in a function that is not a boundary. An empty block is ERR-001's.
//!
//! **A boundary:** an enclosing function, method or bound name with a boundary word of the Rust half among its `_` or camel-case
//! words; `fetch`, `queue` and `scheduled` inside an `export default` object; an exported `GET`, `POST` or other HTTP verb (a
//! route handler); or a comment in the clause, on its line or in the three lines above, that holds one of the Rust half's
//! justification words.
//!
//! **Not seen:** `.catch(..)` callbacks, and whether the function is in fact the outermost one of its task.

use crate::module::neutral::ts_source::language_for;
use tree_sitter::{Node, Parser};

const HANDLER_KEYS: &[&str] = &["fetch", "queue", "scheduled"];
/// An exported function of one of these names answers that HTTP method (the route files of Astro, Next and the like).
const HTTP_VERBS: &[&str] = &[
    "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "ALL",
];
const FUNCTIONS: &[&str] = &[
    "arrow_function",
    "function_expression",
    "function_declaration",
    "generator_function",
    "generator_function_declaration",
    "method_definition",
];

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

fn row(node: Node) -> usize {
    node.start_position().row
}

/// `handleRequest` and `run_server` as their words, in lower case.
fn words(name: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut lower = false;
    for c in name.chars() {
        if !c.is_ascii_alphanumeric() || (c.is_ascii_uppercase() && lower) {
            out.push(String::new());
        }
        if c.is_ascii_alphanumeric() {
            if let Some(last) = out.last_mut() {
                last.push(c.to_ascii_lowercase());
            }
        }
        lower = c.is_ascii_lowercase() || c.is_ascii_digit();
    }
    out
}

/// Whether the block, outside nested functions, holds a node `wanted` accepts.
fn holds(node: Node, wanted: &dyn Fn(Node) -> bool) -> bool {
    !FUNCTIONS.contains(&node.kind())
        && (wanted(node) || children(node).into_iter().any(|c| holds(c, wanted)))
}

fn propagates(node: Node, src: &str) -> bool {
    node.kind() == "throw_statement"
        || (node.kind() == "call_expression"
            && node.child_by_field_name("function").is_some_and(|f| {
                let called = f.child_by_field_name("property").unwrap_or(f);
                text(called, src) == "reject"
            }))
}

/// Whether `node` reads `.code` or `.name` of `binding`.
fn reads_kind(node: Node, binding: &str, src: &str) -> bool {
    if node.kind() == "member_expression"
        && node
            .child_by_field_name("property")
            .is_some_and(|p| matches!(text(p, src), "code" | "name"))
    {
        return node.child_by_field_name("object").is_some_and(|o| {
            text(o, src)
                .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
                .any(|w| w == binding)
        });
    }
    children(node)
        .into_iter()
        .any(|c| reads_kind(c, binding, src))
}

fn narrows(node: Node, binding: &str, src: &str) -> bool {
    match node.kind() {
        "binary_expression" => match node.child_by_field_name("operator").map(|o| text(o, src)) {
            Some("instanceof") => true,
            Some("===" | "!==" | "==" | "!=") => reads_kind(node, binding, src),
            _ => false,
        },
        "switch_statement" => node
            .child_by_field_name("value")
            .is_some_and(|v| reads_kind(v, binding, src)),
        _ => false,
    }
}

/// One catch-all clause away from a boundary.
pub(super) struct Site {
    pub(super) line: u32,
    pub(super) function: String,
}

/// Which `export` statements a node sits inside.
#[derive(Clone, Copy, Default)]
struct Exports {
    /// Inside any `export` statement.
    exported: bool,
    /// Inside an `export default` one.
    in_default: bool,
}

struct Walk<'a> {
    src: &'a str,
    lines: Vec<&'a str>,
    is_boundary_word: fn(&str) -> bool,
    justifications: &'a [&'a str],
    functions: Vec<(&'a str, bool)>,
    out: Vec<Site>,
}

impl<'a> Walk<'a> {
    fn justified(&self, clause: Node) -> bool {
        let says = |l: &str| {
            l.find("//")
                .or_else(|| l.find("/*"))
                .or_else(|| l.trim_start().starts_with('*').then_some(0))
                .is_some_and(|i| {
                    let comment = l.get(i..).unwrap_or("").to_lowercase();
                    self.justifications.iter().any(|j| comment.contains(j))
                })
        };
        let first = row(clause);
        let inside =
            (first..=clause.end_position().row).any(|n| self.lines.get(n).is_some_and(|l| says(l)));
        inside
            || (first.saturating_sub(3)..first)
                .rev()
                .map(|n| self.lines.get(n).map_or("", |l| l.trim_start()))
                .take_while(|l| l.is_empty() || l.starts_with('/') || l.starts_with('*'))
                .any(says)
    }

    fn clause(&mut self, clause: Node) {
        let src = self.src;
        let Some(body) = clause.child_by_field_name("body") else {
            return;
        };
        if children(body).iter().all(|c| c.kind() == "comment") {
            return;
        }
        if holds(body, &|n| propagates(n, src)) {
            return;
        }
        if let Some(binding) = clause.child_by_field_name("parameter") {
            let binding = text(binding, src);
            if holds(body, &|n| narrows(n, binding, src)) {
                return;
            }
        }
        if self.functions.iter().any(|f| f.1) || self.justified(clause) {
            return;
        }
        self.out.push(Site {
            line: u32::try_from(row(clause) + 1).unwrap_or(0),
            function: self
                .functions
                .last()
                .map_or("<module>", |f| f.0)
                .to_string(),
        });
    }

    fn visit(&mut self, node: Node, outer: Exports) {
        let src = self.src;
        let export = node.kind() == "export_statement";
        let inside = Exports {
            exported: outer.exported || export,
            in_default: outer.in_default
                || (export && {
                    let mut cursor = node.walk();
                    let found = node.children(&mut cursor).any(|c| c.kind() == "default");
                    found
                }),
        };
        let name = match node.kind() {
            "function_declaration" | "generator_function_declaration" | "method_definition" => {
                node.child_by_field_name("name")
            }
            "variable_declarator" | "public_field_definition" => node.child_by_field_name("name"),
            "pair" => node.child_by_field_name("key"),
            _ => None,
        }
        .filter(|_| {
            !matches!(
                node.kind(),
                "variable_declarator" | "pair" | "public_field_definition"
            ) || node
                .child_by_field_name("value")
                .is_some_and(|v| FUNCTIONS.contains(&v.kind()))
        })
        .map(|n| text(n, src));
        if let Some(name) = name {
            let boundary = words(name).iter().any(|w| (self.is_boundary_word)(w))
                || (inside.in_default && HANDLER_KEYS.contains(&name))
                || (inside.exported && HTTP_VERBS.contains(&name));
            self.functions.push((name, boundary));
        }
        if node.kind() == "catch_clause" {
            self.clause(node);
        }
        for child in children(node) {
            self.visit(child, inside);
        }
        if name.is_some() {
            self.functions.pop();
        }
    }
}

/// The sites of `src`; `None` when the grammar cannot parse it cleanly.
pub(super) fn read(
    path: &str,
    src: &str,
    is_boundary_word: fn(&str) -> bool,
    justifications: &[&str],
) -> Option<Vec<Site>> {
    let mut parser = Parser::new();
    parser.set_language(&language_for(path)).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut walk = Walk {
        src,
        lines: src.lines().collect(),
        is_boundary_word,
        justifications,
        functions: Vec::new(),
        out: Vec::new(),
    };
    walk.visit(tree.root_node(), Exports::default());
    Some(walk.out)
}
