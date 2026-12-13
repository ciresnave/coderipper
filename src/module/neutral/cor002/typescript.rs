// SPDX-License-Identifier: MIT OR Apache-2.0
//! COR-002's TypeScript half, on `tree-sitter`: a class whose `/** .. */` comment claims an invariant (an `@invariant` tag, or
//! the heading or label the other languages use) while its body has no `throw`, no `assert(..)` or `invariant(..)` call and no
//! schema `.parse(..)` call. A nested class's body is that class's, not the outer one's.

use super::{claim, Claimed};
use crate::module::neutral::ts_source::language_for;
use tree_sitter::{Node, Parser};

const CLASS_KINDS: &[&str] = &["class_declaration", "abstract_class_declaration", "class"];
const ASSERTING_CALLS: &[&str] = &["assert", "invariant"];
/// Objects whose `parse` reads a value without validating it against anything.
const NOT_SCHEMAS: &[&str] = &["JSON", "Date", "path", "url"];

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

/// The lines of the `/** .. */` comment directly before the class, or before the `export` that wraps it.
fn doc_comment(class: Node, src: &str) -> Vec<String> {
    let outer = match class.parent() {
        Some(p) if p.kind() == "export_statement" => p,
        _ => class,
    };
    let Some(comment) = outer.prev_named_sibling().filter(|n| n.kind() == "comment") else {
        return Vec::new();
    };
    let Some(inner) = text(comment, src).strip_prefix("/**") else {
        return Vec::new();
    };
    inner
        .trim_end_matches("*/")
        .split('\n')
        .map(|line| line.trim().trim_start_matches('*').trim().to_string())
        .collect()
}

/// The line that claims an invariant: a JSDoc `@invariant` tag, or what [`claim`] reads in every language.
fn claimed_by(doc: &[String]) -> Option<&str> {
    doc.iter()
        .map(String::as_str)
        .find(|line| {
            line.strip_prefix("@invariant")
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
        })
        .or_else(|| claim(doc))
}

/// Whether a call is `assert(..)`, `invariant(..)`, `assert.x(..)` or `schema.parse(..)`.
fn is_check(call: Node, src: &str) -> bool {
    let Some(function) = call.child_by_field_name("function") else {
        return false;
    };
    match function.kind() {
        "identifier" => ASSERTING_CALLS.contains(&text(function, src)),
        "member_expression" => {
            let object = function
                .child_by_field_name("object")
                .map_or("", |n| text(n, src));
            let method = function
                .child_by_field_name("property")
                .map_or("", |n| text(n, src));
            ASSERTING_CALLS.contains(&object)
                || matches!(method, "parse" | "parseAsync") && !NOT_SCHEMAS.contains(&object)
        }
        _ => false,
    }
}

fn enforces(body: Node, src: &str) -> bool {
    let mut stack = vec![body];
    while let Some(node) = stack.pop() {
        match node.kind() {
            kind if CLASS_KINDS.contains(&kind) => continue,
            "throw_statement" => return true,
            "call_expression" if is_check(node, src) => return true,
            _ => {}
        }
        stack.extend(children(node));
    }
    false
}

/// The classes of `src` that claim an invariant and do not enforce one; `None` when the grammar cannot parse it cleanly.
pub(super) fn unenforced(path: &str, src: &str) -> Option<Vec<Claimed>> {
    let mut parser = Parser::new();
    parser.set_language(&language_for(path)).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut out = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        stack.extend(children(node));
        if !CLASS_KINDS.contains(&node.kind()) {
            continue;
        }
        let (Some(name), Some(body)) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("body"),
        ) else {
            continue;
        };
        let doc = doc_comment(node, src);
        let Some(said) = claimed_by(&doc) else {
            continue;
        };
        if !enforces(body, src) {
            out.push(Claimed {
                name: text(name, src).to_string(),
                line: u32::try_from(name.start_position().row + 1).unwrap_or(0),
                claim: said.to_string(),
            });
        }
    }
    out.sort_by_key(|c| c.line);
    Some(out)
}
