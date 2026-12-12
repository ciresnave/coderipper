// SPDX-License-Identifier: MIT OR Apache-2.0
//! COR-002: a type documented as upholding an invariant enforces it in code (the Rust, syntactic half; **opt-in**).
//!
//! **What this judges:** every `struct` and `enum` of a tracked production `.rs` file whose own doc comment claims an invariant: a
//! heading `# Invariant` or `# Invariants` (any level), or a paragraph that **starts** with `Invariant:` or `Invariants:`, bold or
//! not. The word elsewhere in prose is not a claim. A claiming type with no enforcement in the same file is one **Medium** finding
//! at low confidence.
//!
//! **Enforcement, any one of:** in any `impl` block of the type, an `assert!`, `assert_eq!`, `assert_ne!` or `debug_` form,
//! `panic!`, `bail!`, `ensure!`, an `Err(..)`, or a `None` in a function that returns an `Option`; an `impl TryFrom` or
//! `FromStr` for it; a `const` assertion that names it.
//!
//! **Not the same rule as MOD-010:** MOD-010 asks whether a caller can go around a check; this asks whether there is a check at all.
//!
//! **What it cannot see:** enforcement in another file; a field type that carries the invariant (`NonZeroU32`); whether a check that
//! exists matches the documented invariant. It errs toward silence: an `Err` in an unrelated method passes the type. Design:
//! `docs/rules/design-cor-002.md`.

use super::rust_src::{is_test_item, line_of, production_files, MAX_BYTES};
use super::{RepoView, Verdict};
use crate::finding::{Confidence, Finding, Location, Severity};
use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::{Attribute, Expr, ImplItem, Item, ItemImpl, Lit, Meta};

const ID: &str = crate::rule_id::COR_002;

/// The macros whose use inside an `impl` of the type counts as a check.
const CHECKING_MACROS: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "panic",
    "bail",
    "ensure",
];

fn doc_lines(attrs: &[Attribute]) -> Vec<String> {
    let mut out = Vec::new();
    for a in attrs.iter().filter(|a| a.path().is_ident("doc")) {
        let Meta::NameValue(nv) = &a.meta else {
            continue;
        };
        let Expr::Lit(l) = &nv.value else { continue };
        let Lit::Str(s) = &l.lit else { continue };
        // a `/** .. */` comment is one attribute of several lines
        let text = s.value();
        out.extend(
            text.split('\n')
                .map(|line| line.trim().trim_start_matches("* ").to_string()),
        );
    }
    out
}

/// Whether `rest` follows the word `Invariant` or `Invariants` at the start of `text`; returns what comes after the word.
fn after_word(text: &str) -> Option<&str> {
    let rest = text.strip_prefix("Invariant")?;
    let rest = rest.strip_prefix('s').unwrap_or(rest);
    (!rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')).then_some(rest)
}

/// The first line of the doc comment that claims an invariant.
fn claim(doc: &[String]) -> Option<&str> {
    let mut paragraph_start = true;
    let mut fenced = false;
    for line in doc {
        let line = line.trim();
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if !fenced {
            let heading = line.trim_start_matches('#');
            if heading.len() < line.len()
                && heading.starts_with(' ')
                && after_word(heading.trim_start()).is_some()
            {
                return Some(line);
            }
            if paragraph_start {
                let label = line.strip_prefix("**").unwrap_or(line);
                if after_word(label)
                    .is_some_and(|r| r.strip_prefix("**").unwrap_or(r).starts_with(':'))
                {
                    return Some(line);
                }
            }
        }
        paragraph_start = line.is_empty();
    }
    None
}

/// Whether the tokens use a checking macro or build an `Err(..)`; `none_rejects` makes a bare `None` count too.
fn tokens_check(ts: TokenStream, none_rejects: bool) -> bool {
    let tokens: Vec<TokenTree> = ts.into_iter().collect();
    tokens.iter().enumerate().any(|(i, t)| match t {
        TokenTree::Ident(name) => {
            let name = name.to_string();
            let next = tokens.get(i + 1);
            (CHECKING_MACROS.contains(&name.as_str())
                && matches!(next, Some(TokenTree::Punct(p)) if p.as_char() == '!'))
                || (name == "Err" && matches!(next, Some(TokenTree::Group(_))))
                || (none_rejects && name == "None")
        }
        TokenTree::Group(g) => tokens_check(g.stream(), none_rejects),
        _ => false,
    })
}

fn impl_enforces(im: &ItemImpl) -> bool {
    let converts = im.trait_.as_ref().is_some_and(|(path, _)| {
        path.segments
            .last()
            .is_some_and(|s| s.ident == "TryFrom" || s.ident == "FromStr")
    });
    converts
        || im.items.iter().any(|item| match item {
            ImplItem::Fn(f) if !is_test_item(&f.attrs) => {
                let returns_option = f
                    .sig
                    .output
                    .to_token_stream()
                    .into_iter()
                    .any(|t| matches!(&t, TokenTree::Ident(i) if i == "Option"));
                tokens_check(f.block.to_token_stream(), returns_option)
            }
            ImplItem::Const(c) => tokens_check(c.expr.to_token_stream(), false),
            ImplItem::Macro(m) => tokens_check(m.to_token_stream(), false),
            _ => false,
        })
}

fn names(ts: TokenStream, name: &str) -> bool {
    ts.into_iter().any(|t| match t {
        TokenTree::Ident(i) => i == name,
        TokenTree::Group(g) => names(g.stream(), name),
        _ => false,
    })
}

/// A type that claims an invariant.
struct Claimed {
    name: String,
    line: u32,
    claim: String,
}

#[derive(Default)]
struct FileFacts {
    claimed: Vec<Claimed>,
    /// Types with an `impl` block that checks.
    enforced: Vec<String>,
    /// The tokens of each `const` item that asserts.
    const_assertions: Vec<TokenStream>,
}

fn walk(items: &[Item], facts: &mut FileFacts) {
    for item in items {
        match item {
            Item::Struct(s) if !is_test_item(&s.attrs) => note(&s.ident, &s.attrs, facts),
            Item::Enum(e) if !is_test_item(&e.attrs) => note(&e.ident, &e.attrs, facts),
            Item::Impl(im) if !is_test_item(&im.attrs) => {
                if let syn::Type::Path(p) = &*im.self_ty {
                    if let Some(last) = p.path.segments.last() {
                        if impl_enforces(im) {
                            facts.enforced.push(last.ident.to_string());
                        }
                    }
                }
            }
            Item::Const(c) if !is_test_item(&c.attrs) => {
                if tokens_check(c.expr.to_token_stream(), false) {
                    facts.const_assertions.push(c.to_token_stream());
                }
            }
            Item::Mod(m) if !is_test_item(&m.attrs) => {
                if let Some((_, inner)) = &m.content {
                    walk(inner, facts);
                }
            }
            _ => {}
        }
    }
}

fn note(ident: &syn::Ident, attrs: &[Attribute], facts: &mut FileFacts) {
    if let Some(line) = claim(&doc_lines(attrs)) {
        facts.claimed.push(Claimed {
            name: ident.to_string(),
            line: line_of(ident.span()),
            claim: line.to_string(),
        });
    }
}

pub(super) fn judge(view: &RepoView) -> Verdict {
    let files = production_files(view);
    if files.is_empty() {
        return Verdict::NotApplicable(
            "the repository tracks no Rust source outside tests, tooling and vendored trees".into(),
        );
    }
    let total = files.len();
    let mut out: Vec<Finding> = Vec::new();
    let mut unparsed: Vec<&str> = Vec::new();
    for path in &files {
        let Some(text) = view.read(path) else {
            unparsed.push(path);
            continue;
        };
        if text.len() > MAX_BYTES || !text.contains("Invariant") {
            continue;
        }
        let Ok(file) = syn::parse_file(&text) else {
            unparsed.push(path);
            continue;
        };
        let mut facts = FileFacts::default();
        walk(&file.items, &mut facts);
        for t in &facts.claimed {
            if facts.enforced.contains(&t.name)
                || facts
                    .const_assertions
                    .iter()
                    .any(|c| names(c.clone(), &t.name))
            {
                continue;
            }
            let (name, line, said) = (&t.name, t.line, &t.claim);
            out.push(
                Finding::new(
                    ID,
                    Severity::Medium,
                    Confidence::Low,
                    view.name(),
                    format!(
                        "{path}:{line}: `{name}` documents an invariant, and this file has no code that enforces it"
                    ),
                    format!(
                        "The doc comment says: {said}\nValidate in the constructor so an invalid value cannot be built, or assert where a later change could break it. A check in another file is not seen: allowlist the type with that place as the reason."
                    ),
                )
                .location(Location::new(path.as_str(), Some(line)))
                .subject(name.as_str())
                .positive_control(format!(
                    "{total} production Rust file(s) tracked; {path} was parsed, found `{name}` and its claim, and found no check in an `impl` of it"
                )),
            );
        }
    }
    if unparsed.is_empty() {
        Verdict::Findings(out)
    } else {
        let note = format!(
            "{} Rust file(s) could not be read or parsed: {}",
            unparsed.len(),
            unparsed
                .iter()
                .take(5)
                .copied()
                .collect::<Vec<_>>()
                .join(", ")
        );
        Verdict::Noted(out, vec![note])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> Vec<Finding> {
        match judge(&RepoView::from_files(&[("src/lib.rs", src)])) {
            Verdict::Findings(f) | Verdict::Noted(f, _) => f,
            Verdict::NotApplicable(why) => panic!("not applicable: {why}"),
        }
    }

    #[test]
    fn a_claim_with_no_check_is_one_finding_at_the_type() {
        for doc in [
            "/// Invariant: low <= high.\n",
            "/// A range.\n///\n/// **Invariants:** low <= high.\n",
            "/// A range.\n///\n/// **Invariant**: low <= high.\n",
            "/// A range.\n/// ## Invariants of a range\n/// low <= high\n",
            "/**\n * Invariant: low <= high.\n */\n",
        ] {
            let src = format!(
                "{doc}pub struct Range {{ low: u8, high: u8 }}\nimpl Range {{ fn low(&self) -> u8 {{ self.low }} }}\n"
            );
            let f = run(&src);
            assert_eq!(f.len(), 1, "{doc}: {f:?}");
            assert_eq!(f[0].subject.as_deref(), Some("Range"));
        }
    }

    #[test]
    fn the_word_in_prose_is_not_a_claim() {
        for doc in [
            "/// A scale-invariant transform.\n",
            "/// The count is not an\n/// invariant: it can be exceeded.\n",
            "/// The count is not an\n/// Invariant: this line continues a sentence.\n",
            "/// Invariantly: no.\n",
            "/// ```\n/// # Invariant\n/// ```\n",
        ] {
            let src = format!("{doc}pub struct S;\n");
            assert!(run(&src).is_empty(), "{doc}");
        }
    }

    #[test]
    fn each_kind_of_enforcement_passes_the_type() {
        for code in [
            "impl R { fn new(a: u8) -> Self { assert!(a > 0); R(a) } }",
            "impl R { fn set(&mut self, a: u8) { debug_assert_ne!(a, 0); self.0 = a } }",
            "impl R { fn new(a: u8) -> Result<Self, ()> { if a == 0 { return Err(()) } Ok(R(a)) } }",
            "impl R { fn new(a: u8) -> Option<Self> { if a == 0 { None } else { Some(R(a)) } } }",
            "impl TryFrom<u8> for R { type Error = (); fn try_from(a: u8) -> Result<Self, ()> { check(a) } }",
            "impl std::str::FromStr for R { type Err = (); fn from_str(s: &str) -> Result<Self, ()> { check(s) } }",
            "const _: () = assert!(size_of::<R>() == 1);",
            "mod inner { impl super::R { fn f(&self) { panic!(\"broken\") } } }",
        ] {
            let src = format!("/// Invariant: never zero.\npub struct R(u8);\n{code}\n");
            assert!(run(&src).is_empty(), "{code}");
        }
    }

    #[test]
    fn a_check_on_another_type_or_in_a_test_does_not_pass_it() {
        for code in [
            "pub struct Other; impl Other { fn f() { assert!(true) } }",
            "impl R { #[cfg(test)] fn f() { assert!(true) } }",
            "impl R { fn f(&self) -> u8 { let x: Option<u8> = None; self.0 } }",
        ] {
            let src = format!("/// Invariant: never zero.\npub struct R(u8);\n{code}\n");
            assert_eq!(run(&src).len(), 1, "{code}");
        }
    }

    #[test]
    fn an_enum_is_judged_and_a_test_type_is_not() {
        assert_eq!(run("/// Invariant: x.\npub enum E { A }\n").len(), 1);
        assert!(run("#[cfg(test)]\nmod t { /// Invariant: x.\n struct S; }\n").is_empty());
    }
}
