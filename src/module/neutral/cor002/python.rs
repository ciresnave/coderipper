// SPDX-License-Identifier: MIT OR Apache-2.0
//! COR-002's Python half, on `tree-sitter`: a class whose docstring claims an invariant while its body has no `raise`, no
//! `assert`, no `@validator`, `@field_validator` or `@model_validator` (or attrs `@x.validator`) and no `validator=` argument.
//! A nested class's body is that class's, not the outer one's.

use super::{claim, Claimed};
use tree_sitter::{Node, Parser};

const VALIDATOR_DECORATORS: &[&str] = &["validator", "field_validator", "model_validator"];

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

/// The lines of the class's docstring: the string that is the first statement of its body.
fn docstring(body: Node, src: &str) -> Vec<String> {
    let Some(mut first) = children(body).into_iter().find(|n| n.kind() != "comment") else {
        return Vec::new();
    };
    if first.kind() == "expression_statement" {
        match first.named_child(0) {
            Some(inner) => first = inner,
            None => return Vec::new(),
        }
    }
    if first.kind() != "string" {
        return Vec::new();
    }
    let content: String = children(first)
        .into_iter()
        .filter(|n| n.kind() == "string_content")
        .map(|n| text(n, src))
        .collect();
    content.split('\n').map(|l| l.trim().to_string()).collect()
}

/// Whether a decorator's name, without its arguments, ends in one of the validator names.
fn is_validator_decorator(decorator: Node, src: &str) -> bool {
    let written = text(decorator, src).trim_start_matches('@');
    let name = written.split('(').next().unwrap_or("").trim();
    let last = name.rsplit('.').next().unwrap_or("");
    VALIDATOR_DECORATORS.contains(&last)
}

fn enforces(body: Node, src: &str) -> bool {
    let mut stack = vec![body];
    while let Some(node) = stack.pop() {
        match node.kind() {
            "class_definition" => continue,
            "raise_statement" | "assert_statement" => return true,
            "decorator" if is_validator_decorator(node, src) => return true,
            "keyword_argument"
                if node
                    .child_by_field_name("name")
                    .is_some_and(|n| text(n, src) == "validator") =>
            {
                return true
            }
            _ => {}
        }
        stack.extend(children(node));
    }
    false
}

/// The classes of `src` that claim an invariant and do not enforce one; `None` when the grammar cannot parse it cleanly.
pub(super) fn unenforced(_path: &str, src: &str) -> Option<Vec<Claimed>> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut out = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        stack.extend(children(node));
        if node.kind() != "class_definition" {
            continue;
        }
        let (Some(name), Some(body)) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("body"),
        ) else {
            continue;
        };
        let doc = docstring(body, src);
        let Some(said) = claim(&doc) else { continue };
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
