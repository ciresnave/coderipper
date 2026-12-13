// SPDX-License-Identifier: MIT OR Apache-2.0
//! ERR-005's TypeScript half, on `tree-sitter`: a `throw new ..Error(..)` or `..Exception(..)` inside a `catch` whose arguments
//! mention neither the clause's binding nor a `const` or `let` of the clause that was made from it. A `catch` with no binding
//! cannot carry the cause, so such a throw in it is a site. A comment on the `throw` line or the line above silences it.
//!
//! **Nothing to keep:** the `catch` of a `try` that builds a `URL` and awaits nothing is not read: that error says only that the
//! text is not a URL.
//!
//! **Not seen:** `.catch(..)` callbacks, an error that is returned, or built on an earlier line and thrown later.

use crate::module::neutral::rust_src::comment_beside;
use crate::module::neutral::ts_source::language_for;
use tree_sitter::{Node, Parser};

/// A `throw` in a function written inside a `catch` is not that clause rewrapping its error.
const FUNCTIONS: &[&str] = &[
    "arrow_function",
    "function_expression",
    "function_declaration",
    "generator_function",
    "generator_function_declaration",
    "method_definition",
];
const NAMES: &[&str] = &[
    "identifier",
    "shorthand_property_identifier",
    "shorthand_property_identifier_pattern",
];

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

fn line(node: Node) -> u32 {
    u32::try_from(node.start_position().row + 1).unwrap_or(0)
}

/// Every name written in `node`.
fn names<'a>(node: Node, src: &'a str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if NAMES.contains(&n.kind()) {
            out.push(text(n, src));
        }
        stack.extend(children(n));
    }
    out
}

/// Whether this clause's `try` builds a `URL` and awaits nothing.
fn only_parses_a_url(clause: Node, src: &str) -> bool {
    let Some(body) = clause.parent().and_then(|t| t.child_by_field_name("body")) else {
        return false;
    };
    let mut url = false;
    let mut stack = vec![body];
    while let Some(node) = stack.pop() {
        match node.kind() {
            "await_expression" => return false,
            "new_expression" => {
                url |= node
                    .child_by_field_name("constructor")
                    .is_some_and(|c| text(c, src) == "URL");
            }
            _ => {}
        }
        stack.extend(children(node));
    }
    url
}

/// One `throw` that drops the caught error.
pub(super) struct Site {
    pub(super) line: u32,
    pub(super) class: String,
}

struct Walk<'a> {
    src: &'a str,
    lines: &'a [&'a str],
    out: Vec<Site>,
}

impl<'a> Walk<'a> {
    /// The class a `throw new X(..)` builds, when `X` names an error and no argument mentions a name in `carried`.
    fn drops(&self, throw: Node, carried: &[&str]) -> Option<&'a str> {
        let src = self.src;
        let new = children(throw)
            .into_iter()
            .find(|c| c.kind() == "new_expression")?;
        let class = text(new.child_by_field_name("constructor")?, src);
        let short = class.rsplit('.').next().unwrap_or(class);
        if !(short.ends_with("Error") || short.ends_with("Exception")) {
            return None;
        }
        let mentions = new
            .child_by_field_name("arguments")
            .is_some_and(|args| names(args, src).iter().any(|n| carried.contains(n)));
        (!mentions).then_some(class)
    }

    /// `carried` holds the names that carry the caught error, in every enclosing `catch`; `None` outside one.
    fn visit(&mut self, node: Node, carried: &mut Option<Vec<&'a str>>) {
        let src = self.src;
        match node.kind() {
            kind if FUNCTIONS.contains(&kind) => {
                for child in children(node) {
                    self.visit(child, &mut None);
                }
                return;
            }
            "catch_clause" => {
                let mut inner = carried.clone().unwrap_or_default();
                if let Some(parameter) = node.child_by_field_name("parameter") {
                    inner.extend(names(parameter, src));
                }
                if let Some(body) = node.child_by_field_name("body") {
                    let mut inside = (!only_parses_a_url(node, src)).then_some(inner);
                    self.visit(body, &mut inside);
                }
                return;
            }
            "variable_declarator" => {
                if let (Some(held), Some(name), Some(value)) = (
                    carried.as_mut(),
                    node.child_by_field_name("name"),
                    node.child_by_field_name("value"),
                ) {
                    if names(value, src).iter().any(|n| held.contains(n)) {
                        held.extend(names(name, src));
                    }
                }
            }
            "throw_statement" => {
                if let Some(held) = carried {
                    if let Some(class) = self.drops(node, held) {
                        let at = line(node);
                        if !comment_beside(self.lines, at, at) {
                            self.out.push(Site {
                                line: at,
                                class: class.to_string(),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
        for child in children(node) {
            self.visit(child, carried);
        }
    }
}

/// The sites of `src`, in the order written; `None` when the grammar cannot parse it cleanly.
pub(super) fn read(path: &str, src: &str) -> Option<Vec<Site>> {
    let mut parser = Parser::new();
    parser.set_language(&language_for(path)).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let lines: Vec<&str> = src.lines().collect();
    let mut walk = Walk {
        src,
        lines: &lines,
        out: Vec::new(),
    };
    walk.visit(tree.root_node(), &mut None);
    Some(walk.out)
}
