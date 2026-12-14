// SPDX-License-Identifier: MIT OR Apache-2.0
//! ERR-007's TypeScript half, on `tree-sitter`: in one block, `const x = ..` (or `let`, `var`), a later statement that releases it
//! by hand (`x.close()`, `end()`, `release()`, `unlock()`, `destroy()`, `disconnect()`, `dispose()`, or `clearInterval(x)` /
//! `clearTimeout(x)`, optionally awaited), and between them a statement that can skip it: an `await`, a `throw` or a `return`.
//! A release in a `finally` is in another block, so it is never a site.
//!
//! **Not counted as skipping:** what a nested function does, an `await` of a `.catch(..)` call, and an `await` or `throw` inside a
//! `try` whose `catch` takes it (its `return`, and what the `catch` itself does, still count).
//!
//! **Not seen:** a release in another block or function, `break` and `continue`, a call that throws without `await`, and
//! `using` declarations.

use crate::module::neutral::ts_source::language_for;
use tree_sitter::{Node, Parser};

const RELEASE_METHODS: &[&str] = &[
    "close",
    "end",
    "release",
    "unlock",
    "destroy",
    "disconnect",
    "dispose",
];
const TIMER_FNS: &[&str] = &["clearInterval", "clearTimeout"];
const FUNCTIONS: &[&str] = &[
    "arrow_function",
    "function_expression",
    "function_declaration",
    "generator_function",
    "generator_function_declaration",
    "method_definition",
];

/// Whether `src` holds any call that could be a release, so that other files need no parse.
pub(super) fn may_release(src: &str) -> bool {
    RELEASE_METHODS
        .iter()
        .chain(TIMER_FNS)
        .any(|name| src.contains(&format!("{name}(")))
}

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|c| c.kind() != "comment")
        .collect()
}

fn field_text<'a>(node: Node, field: &str, src: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field).map(|n| text(n, src))
}

/// The resource a statement releases by hand, and the line of the call.
fn release<'a>(statement: Node, src: &'a str) -> Option<(&'a str, u32)> {
    if statement.kind() != "expression_statement" {
        return None;
    }
    let mut call = *children(statement).first()?;
    if call.kind() == "await_expression" {
        call = *children(call).first()?;
    }
    if call.kind() != "call_expression" {
        return None;
    }
    let function = call.child_by_field_name("function")?;
    let (name, at) = match function.kind() {
        "member_expression" => {
            let property = function.child_by_field_name("property")?;
            if !RELEASE_METHODS.contains(&text(property, src)) {
                return None;
            }
            (function.child_by_field_name("object")?, property)
        }
        "identifier" if TIMER_FNS.contains(&text(function, src)) => {
            let arguments = call.child_by_field_name("arguments")?;
            (*children(arguments).first()?, function)
        }
        _ => return None,
    };
    (name.kind() == "identifier").then(|| {
        let line = u32::try_from(at.start_position().row + 1).unwrap_or(0);
        (text(name, src), line)
    })
}

fn binds(statement: Node, name: &str, src: &str) -> bool {
    matches!(
        statement.kind(),
        "lexical_declaration" | "variable_declaration"
    ) && children(statement)
        .iter()
        .any(|d| field_text(*d, "name", src) == Some(name))
}

/// Whether `await` is applied to a call of `.catch(..)`, which does not reject.
fn awaits_a_catch(node: Node, src: &str) -> bool {
    children(node).first().is_some_and(|call| {
        call.kind() == "call_expression"
            && call
                .child_by_field_name("function")
                .and_then(|f| field_text(f, "property", src))
                == Some("catch")
    })
}

/// Whether `node` can leave the block early. `caught` is set inside a `try` whose `catch` takes what is thrown.
fn exits_early(node: Node, src: &str, caught: bool) -> bool {
    match node.kind() {
        kind if FUNCTIONS.contains(&kind) => return false,
        "return_statement" => return true,
        "throw_statement" if !caught => return true,
        "await_expression" if !caught && !awaits_a_catch(node, src) => return true,
        "try_statement" => {
            let handled = node.child_by_field_name("handler").is_some();
            let body = node.child_by_field_name("body");
            return children(node).into_iter().any(|child| {
                let inside = if Some(child) == body {
                    caught || handled
                } else {
                    caught
                };
                exits_early(child, src, inside)
            });
        }
        _ => {}
    }
    children(node)
        .into_iter()
        .any(|child| exits_early(child, src, caught))
}

/// One release that an early exit skips.
pub(super) struct Site {
    pub(super) line: u32,
    pub(super) function: String,
    pub(super) resource: String,
}

fn walk(node: Node, src: &str, function: &str, out: &mut Vec<Site>) {
    let named = match node.kind() {
        "function_declaration" | "generator_function_declaration" | "method_definition" => {
            field_text(node, "name", src)
        }
        "variable_declarator"
            if node
                .child_by_field_name("value")
                .is_some_and(|v| FUNCTIONS.contains(&v.kind())) =>
        {
            field_text(node, "name", src)
        }
        _ => None,
    };
    let function = named.unwrap_or(function);
    if matches!(node.kind(), "statement_block" | "program") {
        let statements = children(node);
        for (j, statement) in statements.iter().enumerate() {
            let Some((name, line)) = release(*statement, src) else {
                continue;
            };
            let Some(i) = statements[..j].iter().rposition(|s| binds(*s, name, src)) else {
                continue;
            };
            if statements[i + 1..j]
                .iter()
                .any(|s| exits_early(*s, src, false))
            {
                out.push(Site {
                    line,
                    function: function.to_string(),
                    resource: name.to_string(),
                });
            }
        }
    }
    for child in children(node) {
        walk(child, src, function, out);
    }
}

/// The sites of `src`; `None` when the grammar cannot parse it cleanly.
pub(super) fn read(path: &str, src: &str) -> Option<Vec<Site>> {
    let mut parser = Parser::new();
    parser.set_language(&language_for(path)).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut out = Vec::new();
    walk(tree.root_node(), src, "<module>", &mut out);
    Some(out)
}
