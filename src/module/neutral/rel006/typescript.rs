// SPDX-License-Identifier: MIT OR Apache-2.0
//! REL-006's TypeScript half, on `tree-sitter`: the lines of `.listen(..)` calls whose first argument names a port.

use crate::module::neutral::ts_source::language_for;
use tree_sitter::{Node, Parser};

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

/// A number, a name or expression that mentions a port, or an object with a `port` property.
fn names_a_port(arg: Node, src: &str) -> bool {
    match arg.kind() {
        "number" => true,
        "identifier"
        | "member_expression"
        | "subscript_expression"
        | "binary_expression"
        | "call_expression" => text(arg, src).to_ascii_lowercase().contains("port"),
        "object" => {
            let mut cursor = arg.walk();
            let found = arg.named_children(&mut cursor).any(|c| match c.kind() {
                "shorthand_property_identifier" => text(c, src) == "port",
                "pair" => c
                    .child_by_field_name("key")
                    .is_some_and(|k| text(k, src) == "port"),
                _ => false,
            });
            found
        }
        _ => false,
    }
}

fn is_listen_on_a_port(node: Node, src: &str) -> bool {
    node.kind() == "call_expression"
        && node.child_by_field_name("function").is_some_and(|f| {
            f.kind() == "member_expression"
                && f.child_by_field_name("property")
                    .is_some_and(|p| text(p, src) == "listen")
        })
        && node
            .child_by_field_name("arguments")
            .and_then(|a| a.named_child(0))
            .is_some_and(|a| names_a_port(a, src))
}

fn walk(node: Node, src: &str, out: &mut Vec<u32>) {
    if is_listen_on_a_port(node, src) {
        let line = node
            .child_by_field_name("function")
            .and_then(|f| f.child_by_field_name("property"))
            .map_or(node.start_position().row, |p| p.start_position().row);
        out.push(u32::try_from(line + 1).unwrap_or(0));
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        walk(child, src, out);
    }
}

/// The lines in `src`; `None` when the grammar cannot parse it cleanly.
pub(super) fn read(path: &str, src: &str) -> Option<Vec<u32>> {
    let mut parser = Parser::new();
    parser.set_language(&language_for(path)).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut out = Vec::new();
    walk(tree.root_node(), src, &mut out);
    out.sort_unstable();
    Some(out)
}
