// SPDX-License-Identifier: MIT OR Apache-2.0
//! PRF-004's TypeScript half, on `tree-sitter`: inside a tagged `for`, `for .. of`, `for .. in`, `while` or `do`, an array or
//! object literal, `new X(..)`, a template literal with a substitution, a spread argument, `.map`/`.filter`/`.slice`/`.concat`
//! and a function expression. What a `for` iterates and what a `for` initializes run once, so they are not read.

use super::{marker_above, Read, Region};
use crate::module::neutral::ts_source::language_for;
use tree_sitter::{Node, Parser};

const LOOPS: &[&str] = &[
    "for_statement",
    "for_in_statement",
    "while_statement",
    "do_statement",
];
/// The fields of a loop that run on every iteration.
const PER_ITERATION: &[&str] = &["condition", "increment", "body"];
const METHODS: &[&str] = &["map", "filter", "slice", "concat"];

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

/// How an allocating node is reported, and the line it is reported on.
fn site(node: Node, src: &str) -> Option<(u32, String)> {
    let what = match node.kind() {
        "array" => "[..]".to_string(),
        "object" => "{..}".to_string(),
        "new_expression" => {
            let class = node.child_by_field_name("constructor")?;
            format!("new {}", text(class, src))
        }
        "template_string"
            if children(node)
                .iter()
                .any(|c| c.kind() == "template_substitution") =>
        {
            "`${..}`".to_string()
        }
        // inside a literal, the literal is the site
        "spread_element" if node.parent().is_some_and(|p| p.kind() == "arguments") => {
            "...spread".to_string()
        }
        "arrow_function" | "function_expression" | "generator_function" => "a closure".to_string(),
        "call_expression" => {
            let function = node.child_by_field_name("function")?;
            let property = function.child_by_field_name("property")?;
            let name = text(property, src);
            if function.kind() != "member_expression" || !METHODS.contains(&name) {
                return None;
            }
            return Some((line(property), format!(".{name}()")));
        }
        _ => return None,
    };
    Some((line(node), what))
}

/// The name of the function or method `node` declares, with its class for a method.
fn function_name(node: Node, src: &str) -> Option<String> {
    let name = match node.kind() {
        "function_declaration" | "generator_function_declaration" | "method_definition" => {
            node.child_by_field_name("name")?
        }
        "arrow_function" | "function_expression" => node
            .parent()
            .filter(|p| p.kind() == "variable_declarator")?
            .child_by_field_name("name")?,
        _ => return None,
    };
    let name = text(name, src);
    if node.kind() != "method_definition" {
        return Some(name.to_string());
    }
    let class = node
        .parent()
        .and_then(|body| body.parent())
        .and_then(|class| class.child_by_field_name("name"));
    Some(match class {
        Some(class) => format!("{}.{name}", text(class, src)),
        None => name.to_string(),
    })
}

struct Walk<'a> {
    src: &'a str,
    lines: &'a [&'a str],
    out: Read,
}

impl Walk<'_> {
    /// `open` is the index of the tagged loop `node` is in, if it is in one.
    fn visit(&mut self, node: Node, function: &str, open: Option<usize>) {
        if let (Some(region), Some(found)) = (open, site(node, self.src)) {
            self.out.regions[region].sites.push(found);
        }
        let named = function_name(node, self.src);
        let function = named.as_deref().unwrap_or(function);
        if !LOOPS.contains(&node.kind()) {
            for child in children(node) {
                self.visit(child, function, open);
            }
            return;
        }
        let marker = marker_above(self.lines, line(node));
        self.out.used.extend(marker);
        let tagged = marker.filter(|_| open.is_none()).map(|_| {
            self.out.regions.push(Region {
                function: function.to_string(),
                sites: Vec::new(),
            });
            self.out.regions.len() - 1
        });
        let mut cursor = node.walk();
        if !cursor.goto_first_child() {
            return;
        }
        loop {
            let per_iteration = cursor
                .field_name()
                .is_some_and(|f| PER_ITERATION.contains(&f));
            if cursor.node().is_named() {
                let inside = if per_iteration { open.or(tagged) } else { open };
                self.visit(cursor.node(), function, inside);
            }
            if !cursor.goto_next_sibling() {
                break;
            }
        }
    }
}

/// The tagged loops of `src`; `None` when the grammar cannot parse it cleanly.
pub(super) fn read(path: &str, src: &str, lines: &[&str]) -> Option<Read> {
    let mut parser = Parser::new();
    parser.set_language(&language_for(path)).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut walk = Walk {
        src,
        lines,
        out: Read::default(),
    };
    walk.visit(tree.root_node(), "", None);
    Some(walk.out)
}
