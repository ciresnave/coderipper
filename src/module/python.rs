// SPDX-License-Identifier: MIT OR Apache-2.0
//! [`PythonModule`]: the Python checks behind the module interface (ROADMAP item 8, P5), in process, on `tree-sitter` with the
//! `tree-sitter-python` grammar (the PM's parser ruling of 2026-11-21: tree-sitter for every language module).
//!
//! It reads the files git tracks at `HEAD` (never the disk), parses each Python source file and judges it. A file the grammar cannot
//! parse cleanly is never read as clean: its rule says so in a note. The first four rules are the ones the TypeScript module has
//! answered since 0.52, read for Python: `ERR-001` (an `except` clause whose body is only `pass` or `...`, with no comment in it),
//! `SEC-004` (TLS verification switched off, or a broken cipher mode named), `ERR-009` (an exception message that interpolates a
//! value named for a secret) and `COR-007` (exact equality with a fractional float literal). The module runs nothing of the project.

use tree_sitter::{Node, Parser};

use super::neutral::py_source::is_source;
use super::neutral::RepoView;
use super::{
    Capabilities, ErrorKind, Event, Hello, Module, ModuleOutput, ModuleSummary, Request, RuleClaim,
    RuleResult,
};
use crate::finding::{Confidence, Finding, Location, Severity};

/// Errors are not swallowed: an `except` clause with nothing in it.
const ERR_001: &str = "ERR-001";
/// TLS verification switched off, or a broken cipher mode named.
const SEC_004: &str = "SEC-004";
/// An exception message that interpolates a value named for a secret.
const ERR_009: &str = "ERR-009";
/// Exact equality with a fractional float literal.
const COR_007: &str = "COR-007";

/// The rules this module claims, by id.
pub fn rule_ids() -> Vec<&'static str> {
    vec![ERR_001, SEC_004, ERR_009, COR_007]
}

/// Words that name a secret when they appear in the name of an interpolated value: the TypeScript module's list. `token` is left
/// out on purpose: lexers and parsers are full of tokens.
const SECRET_WORDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "credential",
    "apikey",
    "api_key",
    "privatekey",
    "private_key",
];

/// The Python module: stateless, so it can be shared.
#[derive(Debug, Default, Clone, Copy)]
pub struct PythonModule;

impl PythonModule {
    /// A module over the tracked files of whatever project it is asked about.
    pub fn new() -> Self {
        Self
    }
}

fn line_of(node: Node<'_>) -> u32 {
    u32::try_from(node.start_position().row + 1).unwrap_or(u32::MAX)
}

/// Every node of the tree, parents first.
fn nodes(root: Node<'_>) -> Vec<Node<'_>> {
    let mut all = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        all.push(node);
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    all
}

/// The 1-based lines of every `except` clause whose body holds only `pass` or `...` and no comment anywhere in the clause. A
/// comment is the "record why dropping is safe" the rule's remediation allows.
fn empty_excepts(root: Node<'_>) -> Vec<u32> {
    let mut found = Vec::new();
    for node in nodes(root) {
        if !matches!(node.kind(), "except_clause" | "except_group_clause") {
            continue;
        }
        let has_comment = nodes(node).iter().any(|n| n.kind() == "comment");
        if has_comment {
            continue;
        }
        let Some(body) = node
            .children(&mut node.walk())
            .find(|c| c.kind() == "block")
        else {
            continue;
        };
        let mut cursor = body.walk();
        let mut statements = body.named_children(&mut cursor).peekable();
        let only_nothing = statements.peek().is_some()
            && statements.all(|s| {
                s.kind() == "pass_statement"
                    || (s.kind() == "expression_statement"
                        && s.named_child(0).is_some_and(|e| e.kind() == "ellipsis"))
            });
        if only_nothing {
            found.push(line_of(node));
        }
    }
    found.sort_unstable();
    found
}

/// Names that are a finding wherever they are read: each means nothing but unverified TLS or the ECB mode.
const UNSAFE_NAMES: &[&str] = &["_create_unverified_context", "CERT_NONE", "MODE_ECB"];

/// HTTP clients whose `verify` argument and attribute switch certificate verification off.
const VERIFY_CLIENTS: &[&str] = &["requests", "httpx"];

/// The first segment of every module the file imports, and every name a `from ... import` brings in unrenamed.
fn imports<'a>(root: Node<'_>, text: &'a str) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut modules, mut names) = (Vec::new(), Vec::new());
    let first = |n: Node<'_>| text[n.byte_range()].split('.').next().unwrap_or("");
    for node in nodes(root) {
        let mut cursor = node.walk();
        match node.kind() {
            "import_statement" => {
                for n in node.children_by_field_name("name", &mut cursor) {
                    modules.push(first(n.child_by_field_name("name").unwrap_or(n)));
                }
            }
            "import_from_statement" => {
                if let Some(m) = node.child_by_field_name("module_name") {
                    modules.push(first(m));
                }
                for n in node.children_by_field_name("name", &mut cursor) {
                    if n.kind() == "dotted_name" {
                        names.push(&text[n.byte_range()]);
                    }
                }
            }
            _ => {}
        }
    }
    (modules, names)
}

/// The 1-based lines of TLS verification switched off (`ssl._create_unverified_context`, `ssl.CERT_NONE`,
/// `check_hostname = False`, and `verify=False` or `.verify = False` in a file that imports one of [`VERIFY_CLIENTS`]) and of a
/// broken cipher mode named (`MODE_ECB`). The unsafe names are read bare too when a `from ... import` brought them in. Names
/// inside strings or comments are never read: only syntax nodes count.
fn crypto_misuse(root: Node<'_>, text: &str) -> Vec<u32> {
    let (modules, names) = imports(root, text);
    let http_client = modules.iter().any(|m| VERIFY_CLIENTS.contains(m));
    let mut found = Vec::new();
    for node in nodes(root) {
        let src = |n: Node<'_>| &text[n.byte_range()];
        let hit = match node.kind() {
            "keyword_argument" => {
                let name = node.child_by_field_name("name").map(src);
                let value = node.child_by_field_name("value").map(src);
                http_client && name == Some("verify") && value == Some("False")
            }
            "attribute" => {
                let attr = node.child_by_field_name("attribute").map(src);
                attr.is_some_and(|a| UNSAFE_NAMES.contains(&a))
            }
            // the name itself, imported bare; the `import` line is not a use of it
            "identifier" => {
                UNSAFE_NAMES.contains(&src(node))
                    && names.contains(&src(node))
                    && node.parent().is_some_and(|p| {
                        !matches!(p.kind(), "attribute" | "dotted_name" | "aliased_import")
                    })
            }
            "assignment" => {
                let left = node.child_by_field_name("left").map(src);
                let right = node.child_by_field_name("right").map(src);
                right == Some("False")
                    && left.is_some_and(|l| {
                        l.ends_with(".check_hostname") || (http_client && l.ends_with(".verify"))
                    })
            }
            _ => false,
        };
        if hit {
            found.push(line_of(node));
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// The 1-based lines of every `raise` whose exception message holds an f-string interpolating a value named for a secret.
fn secrets_in_errors(root: Node<'_>, text: &str) -> Vec<u32> {
    let mut found = Vec::new();
    for node in nodes(root) {
        if node.kind() != "raise_statement" {
            continue;
        }
        let hit = nodes(node).iter().any(|n| {
            if n.kind() != "interpolation" {
                return false;
            }
            let Some(expr) = n.child_by_field_name("expression") else {
                return false;
            };
            let name = match expr.kind() {
                "identifier" => &text[expr.byte_range()],
                "attribute" => expr
                    .child_by_field_name("attribute")
                    .map_or("", |a| &text[a.byte_range()]),
                _ => return false,
            };
            let lower = name.to_ascii_lowercase();
            SECRET_WORDS.iter().any(|w| lower.contains(w))
        });
        if hit {
            found.push(line_of(node));
        }
    }
    found.sort_unstable();
    found
}

/// The 1-based lines of every `==` or `!=` comparison with a fractional float literal on either side.
fn float_equalities(root: Node<'_>, text: &str) -> Vec<u32> {
    let fractional = |n: Node<'_>| {
        let mut n = n;
        // look through parentheses and a unary minus or plus
        while matches!(n.kind(), "parenthesized_expression" | "unary_operator") {
            match n.named_child(0) {
                Some(inner) => n = inner,
                None => return false,
            }
        }
        if n.kind() != "float" {
            return false;
        }
        text[n.byte_range()]
            .replace('_', "")
            .parse::<f64>()
            .is_ok_and(|v| v.is_finite() && v.fract() != 0.0)
    };
    let mut found = Vec::new();
    for node in nodes(root) {
        if node.kind() != "comparison_operator" {
            continue;
        }
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
        let has_equality = children
            .iter()
            .any(|c| !c.is_named() && matches!(&text[c.byte_range()], "==" | "!="));
        if has_equality
            && children
                .iter()
                .filter(|c| c.is_named())
                .any(|c| fractional(*c))
        {
            found.push(line_of(node));
        }
    }
    found.sort_unstable();
    found
}

/// What reading one repository for one rule found.
struct Read {
    findings: Vec<Finding>,
    files: usize,
    /// Files tree-sitter could not parse without an error node: read as far as they parse, and said so.
    unparsable: Vec<String>,
}

fn read_rule(view: &RepoView, rule: &str) -> Read {
    let mut out = Read {
        findings: Vec::new(),
        files: 0,
        unparsable: Vec::new(),
    };
    let language: tree_sitter::Language = tree_sitter_python::LANGUAGE.into();
    for path in view.paths().iter().filter(|p| is_source(p)) {
        let Some(text) = view.read(path) else {
            continue;
        };
        out.files += 1;
        let mut parser = Parser::new();
        if parser.set_language(&language).is_err() {
            out.unparsable.push(path.clone());
            continue;
        }
        let Some(tree) = parser.parse(&text, None) else {
            out.unparsable.push(path.clone());
            continue;
        };
        if tree.root_node().has_error() {
            out.unparsable.push(path.clone());
        }
        let root = tree.root_node();
        let (lines, severity, confidence, what, fix) = match rule {
            ERR_009 => (
                secrets_in_errors(root, &text),
                Severity::High,
                Confidence::Low,
                "An exception message interpolates a value named for a secret",
                "Leave the secret out of the message: name the account or the field, never the value.",
            ),
            SEC_004 => (
                crypto_misuse(root, &text),
                Severity::High,
                Confidence::High,
                "TLS verification is switched off, or a broken cipher mode (ECB) is named",
                "Leave certificate verification on (fix the trust store instead), and use an authenticated mode such as AES-GCM.",
            ),
            COR_007 => (
                float_equalities(root, &text),
                Severity::Medium,
                Confidence::High,
                "a number compared for exact equality with a fractional literal",
                "Compare with an explicit tolerance (`math.isclose(a, b)`), or compare integers (scaled or rounded) instead.",
            ),
            _ => (
                empty_excepts(root),
                Severity::Medium,
                Confidence::High,
                "an `except` clause whose body is only `pass` or `...` swallows the error",
                "Handle the failure, re-raise it, or write a comment in the clause saying why dropping it is safe here.",
            ),
        };
        for line in lines {
            out.findings.push(
                Finding::new(
                    match rule {
                        ERR_009 => ERR_009,
                        SEC_004 => SEC_004,
                        COR_007 => COR_007,
                        _ => ERR_001,
                    },
                    severity,
                    confidence,
                    view.name(),
                    what,
                    fix,
                )
                .location(Location::new(path.clone(), Some(line)))
                .subject(path.clone()),
            );
        }
    }
    out
}

impl Module for PythonModule {
    fn describe(&self) -> anyhow::Result<Hello> {
        Ok(Hello::new(
            "python",
            env!("CARGO_PKG_VERSION"),
            vec!["python".into()],
            vec![
                "pyproject.toml".into(),
                "setup.cfg".into(),
                "setup.py".into(),
            ],
            // reads tracked files and runs nothing of the project's
            Capabilities::new(false, false, false, false),
            rule_ids()
                .into_iter()
                .map(|id| {
                    let mut claim = RuleClaim::native(id).only_languages(&["python"]);
                    claim.proof = Some(format!("conformance-python/{id}"));
                    claim
                })
                .collect(),
        ))
    }

    fn check(&self, request: &Request) -> ModuleOutput {
        let mut events = Vec::new();
        let mut summary = ModuleSummary {
            rules_requested: request.rules.len(),
            ..ModuleSummary::default()
        };
        let view = RepoView::from_git(&request.project_root);
        for rule in &request.rules {
            if !rule_ids().contains(&rule.as_str()) {
                events.push(Event::RuleResult(RuleResult::error(
                    rule,
                    ErrorKind::Internal,
                    "the Python module has no such rule",
                )));
                summary.rules_errored += 1;
                continue;
            }
            let view = match &view {
                Ok(view) => view,
                Err(e) => {
                    events.push(Event::RuleResult(RuleResult::error(
                        rule,
                        ErrorKind::Internal,
                        e.to_string(),
                    )));
                    summary.rules_errored += 1;
                    continue;
                }
            };
            let read = read_rule(view, rule);
            if read.files == 0 {
                events.push(Event::RuleResult(RuleResult::not_applicable(
                    rule,
                    "the repository tracks no first-party Python source file",
                )));
                summary.rules_skipped += 1;
                continue;
            }
            let count = read.findings.len();
            let mut notes = vec![format!(
                "{} Python file(s) read with tree-sitter",
                read.files
            )];
            if !read.unparsable.is_empty() {
                notes.push(format!(
                    "{} file(s) did not parse cleanly and were read only as far as they parse: {}",
                    read.unparsable.len(),
                    read.unparsable.join(", ")
                ));
            }
            summary.rules_ran += 1;
            summary.findings += count;
            events.extend(
                read.findings
                    .into_iter()
                    .map(|f| Event::Finding(Box::new(f))),
            );
            events.push(Event::RuleResult(RuleResult::ran_noted(
                rule, count, &notes,
            )));
        }
        events.push(Event::Summary(summary));
        ModuleOutput {
            in_process: true,
            ..ModuleOutput::from_events(events)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(rule: &str, files: &[(&str, &str)]) -> Read {
        read_rule(&RepoView::from_files(files), rule)
    }

    fn lines(r: &Read) -> Vec<u32> {
        r.findings
            .iter()
            .filter_map(|f| f.location.as_ref().and_then(|l| l.line))
            .collect()
    }

    #[test]
    fn an_except_with_only_pass_is_reported_and_a_comment_or_a_statement_is_not() {
        let src = "try:\n    f()\nexcept ValueError:\n    pass\n\ntry:\n    f()\nexcept OSError:\n    ...\n\ntry:\n    f()\nexcept KeyError:\n    # the key is optional\n    pass\n\ntry:\n    f()\nexcept Exception:\n    log()\n";
        let r = read(ERR_001, &[("a.py", src)]);
        assert_eq!(lines(&r), vec![3, 8], "{:?}", r.findings);
    }

    #[test]
    fn tls_off_and_ecb_are_reported_but_strings_and_comments_are_not() {
        let src = "import requests, ssl\nrequests.get(u, verify=False)\nctx = ssl._create_unverified_context()\nctx.check_hostname = False\nctx.verify_mode = ssl.CERT_NONE\nm = AES.MODE_ECB\nnote = 'verify=False'\n# verify=False\nrequests.get(u, verify=True)\n";
        let r = read(SEC_004, &[("a.py", src)]);
        assert_eq!(lines(&r), vec![2, 3, 4, 5, 6], "{:?}", r.findings);
    }

    #[test]
    fn verify_is_read_only_beside_an_http_client_and_bare_imported_names_are_read() {
        let helper = "digest(data, verify=False)\njob.verify = False\n";
        assert!(lines(&read(SEC_004, &[("a.py", helper)])).is_empty());
        let session = "from requests import Session\ns = Session()\ns.verify = False\n";
        assert_eq!(lines(&read(SEC_004, &[("a.py", session)])), vec![3]);
        let bare = "from ssl import CERT_NONE\nfrom Crypto.Cipher.AES import MODE_ECB\nctx.verify_mode = CERT_NONE\nAES.new(key, MODE_ECB)\n";
        assert_eq!(lines(&read(SEC_004, &[("a.py", bare)])), vec![3, 4]);
        // the same words as the file's own names are not the imported ones
        assert!(lines(&read(SEC_004, &[("a.py", "MODE_ECB = 1\nuse(MODE_ECB)\n")])).is_empty());
    }

    #[test]
    fn a_token_is_not_a_secret_name() {
        let src = "def f(next_token):\n    raise ValueError(f\"bad token {next_token}\")\n";
        assert!(lines(&read(ERR_009, &[("a.py", src)])).is_empty());
    }

    #[test]
    fn a_secret_in_an_exception_f_string_is_reported_but_plain_text_is_not() {
        let src = "def f(user, password):\n    raise ValueError(f\"bad login for {user} with {password}\")\n\ndef g(user):\n    raise ValueError(f\"bad login for {user}\")\n\ndef h():\n    raise ValueError(\"password is too short\")\n";
        let r = read(ERR_009, &[("a.py", src)]);
        assert_eq!(lines(&r), vec![2], "{:?}", r.findings);
    }

    #[test]
    fn a_fractional_float_equality_is_reported_but_ints_ordering_and_whole_floats_are_not() {
        let src = "if x == 0.1:\n    pass\nif y != -0.5:\n    pass\nif z == 1.0:\n    pass\nif w < 0.1:\n    pass\nif n == 3:\n    pass\n";
        let r = read(COR_007, &[("a.py", src)]);
        assert_eq!(lines(&r), vec![1, 3], "{:?}", r.findings);
    }

    #[test]
    fn tests_and_unparsable_files_are_named_not_read_as_clean() {
        assert_eq!(
            read(
                ERR_001,
                &[("tests/test_a.py", "try:\n    f()\nexcept E:\n    pass\n")]
            )
            .files,
            0
        );
        let r = read(ERR_001, &[("a.py", "def ( {\n")]);
        assert_eq!(r.unparsable, vec!["a.py"]);
    }

    #[test]
    fn the_module_claims_python_only() {
        let hello = PythonModule::new().describe().unwrap();
        assert_eq!(hello.rules.len(), 4);
        assert!(hello.rules[0].covers_language("python"));
        assert!(!hello.rules[0].covers_language("rust"));
    }
}
