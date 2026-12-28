// SPDX-License-Identifier: MIT OR Apache-2.0
//! EXT-005: bounded inheritance (TypeScript and Python).
//!
//! **What this judges:** tracked TypeScript and Python source outside tests, fixtures and vendored or development directories is parsed
//! with `tree-sitter`. Two things are reported:
//!
//! 1. a class whose chain of base classes *declared in this repository* is longer than `MAX_ANCESTORS`, once per chain, at the first
//!    class past the limit;
//! 2. an exported TypeScript class with a `protected` field that is not `readonly`: any subclass, in any module, can change it.
//!
//! **How a base is found:** only a bare class name is followed, to a class of the same file or to the one class of that name in the file
//! the name is imported from (matched on the module's last segment). A dotted base (`models.Model`), an imported name from another
//! package and an ambiguous name end the chain, so the count can be low and not high. Mixins and multiple bases follow the longest chain.
//!
//! **Not judged:** subclassing across module borders, Python attributes (the language has no `protected`), and a `protected` field in JavaScript (the language has no such modifier). Inheritance chains are read in `.js`, `.jsx`, `.mjs` and `.cjs` files as in TypeScript.
//!
//! A file the grammar cannot parse cleanly is counted in a note, never read as clean.

use super::efx003::is_dev_path;
use super::global_state::vendored;
use super::ts_source::{is_source as is_typescript, language_for};
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

const ID: &str = "EXT-005";
/// The longest chain of in-repository ancestors that is not reported.
const MAX_ANCESTORS: usize = 3;
/// Larger files are generated or bundled.
const MAX_BYTES: usize = 1_000_000;

#[derive(Debug, Clone)]
struct Class {
    name: String,
    line: u32,
    bases: Vec<String>,
    /// TypeScript only: exported, with these mutable `protected` fields (name and line).
    exposed: Vec<(String, u32)>,
}

#[derive(Default)]
struct File {
    classes: Vec<Class>,
    /// A local name to (the module's last segment, the name it has there).
    imports: BTreeMap<String, (String, String)>,
}

fn text<'a>(node: Node, src: &'a str) -> &'a str {
    src.get(node.byte_range()).unwrap_or("")
}

fn line(node: Node) -> u32 {
    u32::try_from(node.start_position().row + 1).unwrap_or(0)
}

fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

fn has_token(node: Node, kind: &str) -> bool {
    let mut cursor = node.walk();
    let found = node.children(&mut cursor).any(|c| c.kind() == kind);
    found
}

fn is_protected_and_mutable(member: Node, src: &str) -> bool {
    children(member)
        .iter()
        .any(|c| c.kind() == "accessibility_modifier" && text(*c, src) == "protected")
        && !has_token(member, "readonly")
}

/// Mutable `protected` fields of a class body, constructor parameter properties included.
fn protected_fields(body: Node, src: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for member in children(body) {
        match member.kind() {
            "public_field_definition" if is_protected_and_mutable(member, src) => {
                if let Some(name) = member.child_by_field_name("name") {
                    out.push((text(name, src).to_string(), line(name)));
                }
            }
            "method_definition"
                if member
                    .child_by_field_name("name")
                    .is_some_and(|n| text(n, src) == "constructor") =>
            {
                let params = member.child_by_field_name("parameters");
                for p in params.map(children).unwrap_or_default() {
                    if is_protected_and_mutable(p, src) {
                        if let Some(name) = p.child_by_field_name("pattern") {
                            out.push((text(name, src).to_string(), line(name)));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn typescript_class(node: Node, src: &str, exported: &BTreeSet<String>) -> Option<Class> {
    let name = node.child_by_field_name("name")?;
    let mut bases = Vec::new();
    for heritage in children(node)
        .into_iter()
        .filter(|c| c.kind() == "class_heritage")
    {
        for clause in children(heritage)
            .into_iter()
            .filter(|c| c.kind() == "extends_clause")
        {
            if let Some(value) = clause.child_by_field_name("value") {
                if value.kind() == "identifier" {
                    bases.push(text(value, src).to_string());
                }
            }
        }
    }
    let name_text = text(name, src).to_string();
    let is_exported = node
        .parent()
        .is_some_and(|p| p.kind() == "export_statement")
        || exported.contains(&name_text);
    let exposed = match node.child_by_field_name("body") {
        Some(body) if is_exported => protected_fields(body, src),
        _ => Vec::new(),
    };
    Some(Class {
        name: name_text,
        line: line(name),
        bases,
        exposed,
    })
}

/// `import { A, B as C } from "./m"` and `import D from "./m"`, relative modules only.
fn typescript_import(node: Node, src: &str, file: &mut File) {
    let Some(source) = node.child_by_field_name("source") else {
        return;
    };
    let module = text(source, src).trim_matches(['"', '\'']);
    if !module.starts_with('.') {
        return;
    }
    let stem = module
        .trim_end_matches(".js")
        .trim_end_matches(".ts")
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
    let mut stack = children(node);
    while let Some(n) = stack.pop() {
        match n.kind() {
            "import_specifier" => {
                if let Some(name) = n.child_by_field_name("name") {
                    let local = n.child_by_field_name("alias").unwrap_or(name);
                    file.imports.insert(
                        text(local, src).to_string(),
                        (stem.clone(), text(name, src).to_string()),
                    );
                }
            }
            "identifier" if n.parent().is_some_and(|p| p.kind() == "import_clause") => {
                let local = text(n, src).to_string();
                file.imports.insert(local.clone(), (stem.clone(), local));
            }
            _ => stack.extend(children(n)),
        }
    }
}

/// Names listed in `export { .. }` and `export default Name`.
fn exported_names(root: Node, src: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for statement in children(root)
        .into_iter()
        .filter(|n| n.kind() == "export_statement")
    {
        if let Some(value) = statement.child_by_field_name("value") {
            out.insert(text(value, src).to_string());
        }
        for clause in children(statement)
            .into_iter()
            .filter(|c| c.kind() == "export_clause")
        {
            for spec in children(clause) {
                if let Some(name) = spec.child_by_field_name("name") {
                    out.insert(text(name, src).to_string());
                }
            }
        }
    }
    out
}

fn python_class(node: Node, src: &str) -> Option<Class> {
    let name = node.child_by_field_name("name")?;
    let bases = node
        .child_by_field_name("superclasses")
        .map(children)
        .unwrap_or_default()
        .into_iter()
        // `Base[T]` names `Base`; keywords (`metaclass=`) and dotted names are not followed
        .filter_map(|b| match b.kind() {
            "identifier" => Some(text(b, src).to_string()),
            "subscript" => b
                .child_by_field_name("value")
                .filter(|v| v.kind() == "identifier")
                .map(|v| text(v, src).to_string()),
            _ => None,
        })
        .collect();
    Some(Class {
        name: text(name, src).to_string(),
        line: line(name),
        bases,
        exposed: Vec::new(),
    })
}

/// `from a.b import C, D as E`.
fn python_import(node: Node, src: &str, file: &mut File) {
    let Some(module) = node.child_by_field_name("module_name") else {
        return;
    };
    let stem = text(module, src)
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_string();
    let mut cursor = node.walk();
    for imported in node.children_by_field_name("name", &mut cursor) {
        let (name, local) = match imported.kind() {
            "aliased_import" => match (
                imported.child_by_field_name("name"),
                imported.child_by_field_name("alias"),
            ) {
                (Some(n), Some(a)) => (n, a),
                _ => continue,
            },
            _ => (imported, imported),
        };
        file.imports.insert(
            text(local, src).to_string(),
            (stem.clone(), text(name, src).to_string()),
        );
    }
}

/// The classes and imports of one file; `None` when the grammar cannot parse it cleanly.
fn read(path: &str, src: &str) -> Option<File> {
    let python = path.ends_with(".py");
    let mut parser = Parser::new();
    let language = if python {
        tree_sitter_python::LANGUAGE.into()
    } else {
        language_for(path)
    };
    parser.set_language(&language).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let mut file = File::default();
    let exported = if python {
        BTreeSet::new()
    } else {
        exported_names(tree.root_node(), src)
    };
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        match (python, node.kind()) {
            (true, "class_definition") => file.classes.extend(python_class(node, src)),
            (true, "import_from_statement") => python_import(node, src, &mut file),
            (false, "class_declaration" | "abstract_class_declaration") => {
                file.classes.extend(typescript_class(node, src, &exported));
            }
            (false, "import_statement") => typescript_import(node, src, &mut file),
            _ => {}
        }
        stack.extend(children(node));
    }
    file.classes.sort_by_key(|c| c.line);
    Some(file)
}

/// The name a module path is imported by: the file's stem, or its directory for `index.ts` and `__init__.py`.
fn module_stem(path: &str) -> &str {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let stem = file.split('.').next().unwrap_or("");
    if stem == "index" || stem == "__init__" {
        dir.rsplit('/').next().unwrap_or("")
    } else {
        stem
    }
}

type Key<'a> = (&'a str, usize);

/// The class a base name of `path` refers to, when exactly one does.
fn resolve<'a>(
    files: &'a BTreeMap<String, File>,
    path: &str,
    name: &str,
    own: Key<'a>,
) -> Option<Key<'a>> {
    let file = files.get(path)?;
    let local: Vec<Key> = files
        .get_key_value(path)
        .into_iter()
        .flat_map(|(p, f)| {
            f.classes
                .iter()
                .enumerate()
                .filter(|(_, c)| c.name == name)
                .map(move |(i, _)| (p.as_str(), i))
        })
        .filter(|k| *k != own)
        .collect();
    if let Some(found) = local.first() {
        return Some(*found);
    }
    let (stem, original) = file.imports.get(name)?;
    let python = path.ends_with(".py");
    let mut found = files
        .iter()
        .filter(|(p, _)| p.ends_with(".py") == python && module_stem(p) == stem)
        .flat_map(|(p, f)| {
            f.classes
                .iter()
                .enumerate()
                .filter(|(_, c)| &c.name == original)
                .map(move |(i, _)| (p.as_str(), i))
        });
    match (found.next(), found.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    }
}

/// The longest chain of ancestors above `key`, nearest first; `seen` stops a cycle.
fn ancestors<'a>(
    files: &'a BTreeMap<String, File>,
    key: Key<'a>,
    seen: &mut Vec<Key<'a>>,
) -> Vec<String> {
    let Some(class) = files.get(key.0).and_then(|f| f.classes.get(key.1)) else {
        return Vec::new();
    };
    seen.push(key);
    let mut longest = Vec::new();
    for base in &class.bases {
        let Some(next) = resolve(files, key.0, base, key) else {
            continue;
        };
        if seen.contains(&next) || seen.len() > 32 {
            continue;
        }
        let mut chain = vec![base.clone()];
        chain.extend(ancestors(files, next, seen));
        if chain.len() > longest.len() {
            longest = chain;
        }
    }
    seen.pop();
    longest
}

fn finding(view: &RepoView, path: &str, at: u32, message: String, name: &str) -> Finding {
    Finding::new(
        ID,
        Severity::Low,
        Confidence::Medium,
        view.name(),
        message,
        "Prefer composition, keep shared state private, and offer protected methods where a subclass must change it.",
    )
    .location(Location::new(path, Some(at)))
    .subject(name.to_string())
}

fn is_python(path: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or(path);
    path.ends_with(".py")
        && !is_dev_path(path)
        && !vendored(path)
        && !file.starts_with("test_")
        && !file.ends_with("_test.py")
        && file != "conftest.py"
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let paths: Vec<&String> = view
        .paths()
        .iter()
        .filter(|p| is_typescript(p) || is_python(p))
        .collect();
    if paths.is_empty() {
        return Verdict::NotApplicable(
            "the repository tracks no TypeScript or Python source outside tests and vendored trees"
                .into(),
        );
    }
    let mut files = BTreeMap::new();
    let mut unparsed: Vec<&str> = Vec::new();
    for path in &paths {
        match view.read(path) {
            Some(src) if src.len() > MAX_BYTES => {}
            Some(src) => match read(path, &src) {
                Some(file) => {
                    files.insert((*path).clone(), file);
                }
                None => unparsed.push(path),
            },
            None => unparsed.push(path),
        }
    }
    let mut findings = Vec::new();
    for (path, file) in &files {
        for (i, class) in file.classes.iter().enumerate() {
            let chain = ancestors(&files, (path, i), &mut Vec::new());
            // one finding per chain: only the first class past the limit
            if chain.len() == MAX_ANCESTORS + 1 {
                findings.push(
                    finding(
                        view,
                        path,
                        class.line,
                        format!(
                            "`{}` sits {} classes deep ({}): a change in any of them can break it",
                            class.name,
                            chain.len(),
                            chain.join(" < ")
                        ),
                        &class.name,
                    )
                    .positive_control(format!(
                        "{} source file(s) were parsed for class declarations",
                        files.len()
                    )),
                );
            }
            for (field, at) in &class.exposed {
                findings.push(
                    finding(
                        view,
                        path,
                        *at,
                        format!(
                            "exported class `{}` has a mutable `protected` field `{field}`: a subclass in any module can change it",
                            class.name
                        ),
                        &format!("{}.{field}", class.name),
                    )
                    .positive_control(format!(
                        "{} source file(s) were parsed for class declarations",
                        files.len()
                    )),
                );
            }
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
    if unparsed.is_empty() {
        Verdict::Findings(findings)
    } else {
        let note = format!(
            "{ID}: {} file(s) could not be parsed and were not read: {}",
            unparsed.len(),
            unparsed
                .iter()
                .take(5)
                .copied()
                .collect::<Vec<_>>()
                .join(", ")
        );
        Verdict::Noted(findings, vec![note])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(files: &[(&str, &str)]) -> Vec<(String, u32)> {
        match judge(&RepoView::from_files(files)) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f
                .iter()
                .filter_map(|f| f.location.as_ref())
                .map(|l| (l.file.clone(), l.line.unwrap_or(0)))
                .collect(),
            Verdict::NotApplicable(r) => panic!("not applicable: {r}"),
        }
    }

    #[test]
    fn a_python_chain_past_the_limit_is_reported_once_across_files() {
        let base = "class A:\n    pass\nclass B(A):\n    pass\n";
        let more = "from pkg.base import B\nclass C(B):\n    pass\nclass D(C):\n    pass\nclass E(D):\n    pass\nclass F(E):\n    pass\n";
        assert_eq!(
            found(&[("pkg/base.py", base), ("pkg/more.py", more)]),
            vec![("pkg/more.py".to_string(), 6)]
        );
    }

    #[test]
    fn dotted_external_and_self_named_bases_end_the_chain() {
        let src = "from django.db import models\nfrom ext import Base\nclass A(models.Model):\n    pass\nclass Base(Base):\n    pass\nclass B(Base):\n    pass\nclass C(B):\n    pass\n";
        assert!(found(&[("app/models.py", src)]).is_empty());
    }

    #[test]
    fn a_typescript_chain_follows_relative_imports_only() {
        let a = "export class A {}\nexport class B extends A {}\nexport class C extends B {}\n";
        let b = "import { C } from './a';\nclass D extends C {}\nclass E extends D {}\n";
        assert_eq!(
            found(&[("src/a.ts", a), ("src/b.ts", b)]),
            vec![("src/b.ts".to_string(), 3)]
        );
        let outside = b.replace("./a", "a-library");
        assert!(found(&[("src/a.ts", a), ("src/b.ts", &outside)]).is_empty());
    }

    #[test]
    fn a_mutable_protected_field_of_an_exported_class_is_reported() {
        let src = "export class A {\n  protected count = 0;\n  protected readonly id = 1;\n  private x = 2;\n  constructor(protected name: string, protected readonly n: number) {}\n}\nclass Hidden {\n  protected y = 1;\n}\nclass Later {\n  protected z = 1;\n}\nexport { Later };\n";
        assert_eq!(
            found(&[("src/a.ts", src)]),
            vec![
                ("src/a.ts".to_string(), 2),
                ("src/a.ts".to_string(), 5),
                ("src/a.ts".to_string(), 11)
            ]
        );
    }

    #[test]
    fn test_files_are_not_read() {
        let src = "export class A { protected x = 1; }\n";
        assert!(found(&[("src/a.ts", "export const k = 1;\n"), ("tests/a.ts", src)]).is_empty());
    }
}
