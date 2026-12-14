// SPDX-License-Identifier: MIT OR Apache-2.0
//! EFX-005's TypeScript half, on `tree-sitter`. There is no `&mut self`, so the body is read: a class method that changes a field
//! of `this` (assigns it, compound-assigns it, `++` or `--`, or calls `push`, `pop`, `set`, `delete` or `splice` on it) **and**
//! returns a value that is not `this`.
//!
//! **Not reported:** constructors, getters and setters; the classes of a React component (they extend `..Component`); the
//! accepted idiom names of the Rust half (`pop`, `take`, `next`, .., alone or before `_` or a capital); a method annotated
//! `void`, `Promise<void>`, `never` or `this`; `return;` and `return undefined`; `??=` (a cache filled once is not a change).
//!
//! **Not seen:** a change through a local alias of a field, by a method this one calls, or deeper than `this.<field>`
//! (`this.a.b = 1`); object literals and functions that are not class methods.

use crate::module::neutral::ts_source::language_for;
use tree_sitter::{Node, Parser};

const MUTATORS: &[&str] = &["push", "pop", "set", "delete", "splice"];
/// A function written with `function` has its own `this`; an arrow keeps the method's.
const OWN_THIS: &[&str] = &[
    "function_expression",
    "function_declaration",
    "generator_function",
    "generator_function_declaration",
    "method_definition",
    "class_body",
];

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|c| c.kind() != "comment")
        .collect()
}

/// Whether `node` is `this.<field>` or `this.<field>[..]`.
fn is_field(node: Node, src: &str) -> bool {
    match node.kind() {
        "member_expression" => node
            .child_by_field_name("object")
            .is_some_and(|o| text(o, src) == "this"),
        "subscript_expression" => node
            .child_by_field_name("object")
            .is_some_and(|o| is_field(o, src)),
        _ => false,
    }
}

fn changes(node: Node, src: &str) -> bool {
    let target = |field| {
        node.child_by_field_name(field)
            .is_some_and(|n| is_field(n, src))
    };
    match node.kind() {
        "assignment_expression" => target("left"),
        "augmented_assignment_expression" => {
            target("left")
                && node
                    .child_by_field_name("operator")
                    .is_none_or(|o| text(o, src) != "??=")
        }
        "update_expression" => target("argument"),
        "call_expression" => node.child_by_field_name("function").is_some_and(|f| {
            f.kind() == "member_expression"
                && f.child_by_field_name("property")
                    .is_some_and(|p| MUTATORS.contains(&text(p, src)))
                && f.child_by_field_name("object")
                    .is_some_and(|o| is_field(o, src))
        }),
        _ => false,
    }
}

fn mutates(node: Node, src: &str) -> bool {
    !OWN_THIS.contains(&node.kind())
        && (changes(node, src) || children(node).into_iter().any(|c| mutates(c, src)))
}

/// Whether a `return` of the method itself hands back a value. A return in any nested function is not the method's.
fn answers(node: Node, src: &str) -> bool {
    match node.kind() {
        "arrow_function" => false,
        kind if OWN_THIS.contains(&kind) => false,
        "return_statement" => children(node)
            .first()
            .is_some_and(|v| !matches!(text(*v, src), "this" | "undefined")),
        _ => children(node).into_iter().any(|c| answers(c, src)),
    }
}

fn returns_nothing_by_type(method: Node, src: &str) -> bool {
    method.child_by_field_name("return_type").is_some_and(|t| {
        let ty = text(t, src).trim_start_matches(':').trim();
        matches!(ty, "void" | "Promise<void>" | "never" | "this")
    })
}

fn is_accessor_or_constructor(method: Node, src: &str) -> bool {
    let mut cursor = method.walk();
    let accessor = method
        .children(&mut cursor)
        .any(|c| matches!(c.kind(), "get" | "set"));
    accessor
        || method
            .child_by_field_name("name")
            .is_some_and(|n| text(n, src) == "constructor")
}

fn is_component(class: Node, src: &str) -> bool {
    children(class)
        .into_iter()
        .filter(|c| c.kind() == "class_heritage")
        .any(|c| text(c, src).contains("Component"))
}

/// One method that changes a field and returns a value.
pub(super) struct Site {
    pub(super) line: u32,
    pub(super) name: String,
}

fn walk(node: Node, src: &str, is_idiom: fn(&str) -> bool, out: &mut Vec<Site>) {
    if matches!(
        node.kind(),
        "class_declaration" | "abstract_class_declaration" | "class"
    ) && !is_component(node, src)
    {
        let owner = node
            .child_by_field_name("name")
            .map_or("<class>", |n| text(n, src));
        let methods = node
            .child_by_field_name("body")
            .map(children)
            .unwrap_or_default();
        for method in methods {
            if method.kind() != "method_definition" || is_accessor_or_constructor(method, src) {
                continue;
            }
            let (Some(name), Some(body)) = (
                method.child_by_field_name("name"),
                method.child_by_field_name("body"),
            ) else {
                continue;
            };
            let written = text(name, src);
            if !is_idiom(written)
                && !returns_nothing_by_type(method, src)
                && mutates(body, src)
                && answers(body, src)
            {
                out.push(Site {
                    line: u32::try_from(name.start_position().row + 1).unwrap_or(0),
                    name: format!("{owner}::{written}"),
                });
            }
        }
    }
    for child in children(node) {
        walk(child, src, is_idiom, out);
    }
}

/// The sites of `src`; `None` when the grammar cannot parse it cleanly.
pub(super) fn read(path: &str, src: &str, is_idiom: fn(&str) -> bool) -> Option<Vec<Site>> {
    let mut parser = Parser::new();
    parser.set_language(&language_for(path)).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut out = Vec::new();
    walk(tree.root_node(), src, is_idiom, &mut out);
    Some(out)
}
