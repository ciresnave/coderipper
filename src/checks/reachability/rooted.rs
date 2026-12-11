// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rooted mode of `MOD-011`: reachability from a **declared** set of entry points, over the path-resolved edges of a SCIP
//! index the repository supplies. Opt-in through the repository's own `.coderipper.toml`, at the package or, when the package's
//! declares nothing rooted, at its workspace root (`scip_index` is relative to the directory of the file that says it):
//!
//! ```toml
//! [reachability]
//! scip_index = "target/index.scip"     # `rust-analyzer scip .` at the workspace root
//! [reachability.roots.realize]
//! items = ["my_crate::engine::realize"]
//! ```
//!
//! A root set may also say `expects = ["my_crate::opt::fixpoint"]`: a function it should reach and does not is reported with the
//! sets that do reach it. `--message-format json` prints one `coderipper-item` line per function, with `reached_from`.
//!
//! A function of this package that no root reaches is reported at Info. `pub` is not a root, and nothing in test code is an
//! edge. The graph is the whole workspace, so a root or a caller may be in any member; the findings are this package's own.
//!
//! **Errors, never an empty answer:** roots without an index, an empty root set, a root that names nothing in the index, an
//! index with no document of this package, and an index that no longer matches the source.
//!
//! **Over-approximations** (they hide, they do not invent): a method of a trait implementation is live once its type is reached;
//! what an item-level macro invocation names is live. Trait declarations and trait implementations are never reported.
//! **What the index cannot see:** code the indexed features do not compile, and names written only in strings
//! (`#[serde(default = "f")]`). Both can make a live function look unreached.

mod scip;

use crate::allowlist::ReachabilitySettings;
use crate::checks::size_coupling::is_cfg_test;
use crate::finding::{Confidence, Finding, Location, Severity};
use scip::{Document, Occurrence};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use syn::spanned::Spanned;
use syn::visit::Visit;

/// A symbol as the analysis needs it.
#[derive(Debug, Default)]
struct Symbol {
    /// `crate::module::Type::item`: what a root is written as.
    path: String,
    /// The self type, for an item of an `impl` block.
    self_type: Option<String>,
    trait_impl: bool,
}

/// Drops generic arguments and the backticks SCIP puts around a name that holds them.
fn bare(name: &str) -> String {
    let name = name.trim_matches('`');
    let name = name.split('<').next().unwrap_or(name);
    name.trim_start_matches('&')
        .rsplit("::")
        .next()
        .unwrap_or(name)
        .trim()
        .to_string()
}

/// `rust-analyzer cargo <package> <version> <descriptors>`.
fn symbol(text: &str) -> Option<Symbol> {
    let mut parts = text.splitn(5, ' ');
    let (_scheme, _manager, package, _version) =
        (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let mut rest = parts.next()?;
    let mut out = Symbol::default();
    let mut names = vec![package.replace('-', "_")];
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("impl#[") {
            let (self_type, mut after) = bracketed(after)?;
            if let Some(trait_part) = after.strip_prefix('[') {
                after = bracketed(trait_part)?.1;
                out.trait_impl = true;
            }
            let self_type = bare(self_type);
            names.push(self_type.clone());
            out.self_type = Some(self_type);
            rest = after;
            continue;
        }
        let end = if let Some(quoted) = rest.strip_prefix('`') {
            quoted.find('`')? + 2
        } else {
            rest.find(['/', '#', '.', '(', '!', ':'])?
        };
        let (name, after) = rest.split_at(end);
        names.push(bare(name));
        // the suffix: `/`, `#`, `.`, `!`, `:`, or `(disambiguator).`
        rest = match after.strip_prefix('(') {
            Some(method) => &method[method.find(").")? + 2..],
            None => after.get(1..)?,
        };
    }
    out.path = names.join("::");
    Some(out)
}

/// What stands before the `]` that closes an already opened `[`, and what stands after it.
fn bracketed(text: &str) -> Option<(&str, &str)> {
    let (mut depth, mut quoted) = (0usize, false);
    for (i, c) in text.char_indices() {
        match c {
            '`' => quoted = !quoted,
            '[' if !quoted => depth += 1,
            ']' if !quoted && depth == 0 => return Some((&text[..i], &text[i + 1..])),
            ']' if !quoted => depth -= 1,
            _ => {}
        }
    }
    None
}

fn is_function(symbol: &str) -> bool {
    symbol.ends_with(").")
}

fn is_module(symbol: &str) -> bool {
    symbol.ends_with('/')
}

/// A field or a variant: what it names is named by the type that holds it.
fn is_member(symbol: &str) -> bool {
    symbol.ends_with('.')
        && !is_function(symbol)
        && symbol
            .rsplit_once('#')
            .is_some_and(|(_, tail)| !tail.contains([']', '/']))
}

/// The line spans (zero-based, inclusive) of a source file that the analysis treats differently.
#[derive(Debug, Default)]
struct Spans {
    test: Vec<(u32, u32)>,
    traits: Vec<(u32, u32)>,
    item_macros: Vec<(u32, u32)>,
    /// `#[cfg(test)] mod name;`: that module's file is test code.
    test_modules: Vec<String>,
}

fn lines_of(node: &impl Spanned) -> (u32, u32) {
    let span = node.span();
    let line = |n: usize| u32::try_from(n.saturating_sub(1)).unwrap_or(u32::MAX);
    (line(span.start().line), line(span.end().line))
}

fn within(spans: &[(u32, u32)], line: u32) -> bool {
    spans.iter().any(|(a, b)| (*a..=*b).contains(&line))
}

impl<'ast> Visit<'ast> for Spans {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if is_cfg_test(&m.attrs) {
            self.test.push(lines_of(m));
            if m.content.is_none() {
                self.test_modules.push(m.ident.to_string());
            }
        }
        syn::visit::visit_item_mod(self, m);
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if is_cfg_test(&f.attrs) {
            self.test.push(lines_of(f));
        }
        syn::visit::visit_item_fn(self, f);
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if is_cfg_test(&i.attrs) {
            self.test.push(lines_of(i));
        }
        syn::visit::visit_item_impl(self, i);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if is_cfg_test(&f.attrs) {
            self.test.push(lines_of(f));
        }
        syn::visit::visit_impl_item_fn(self, f);
    }
    fn visit_item_trait(&mut self, t: &'ast syn::ItemTrait) {
        self.traits.push(lines_of(t));
        syn::visit::visit_item_trait(self, t);
    }
    fn visit_item_macro(&mut self, m: &'ast syn::ItemMacro) {
        if m.ident.is_none() {
            self.item_macros.push(lines_of(m));
        }
    }
}

/// The nearest ancestor of `dir` (itself included) whose `Cargo.toml` declares a workspace, else `dir`: what `rust-analyzer scip`
/// was run on, and so what the index's paths are relative to.
fn workspace_root(dir: &Path) -> PathBuf {
    dir.ancestors()
        .find(|d| {
            std::fs::read_to_string(d.join("Cargo.toml"))
                .ok()
                .and_then(|t| t.parse::<toml::Table>().ok())
                .is_some_and(|t| t.contains_key("workspace"))
        })
        .unwrap_or(dir)
        .to_path_buf()
}

/// The rooted settings of the package at `package`, with the directory of the file that declares them: its own, else its
/// workspace root's. The two are never merged.
pub(crate) fn declared(package: &Path) -> anyhow::Result<Option<(ReachabilitySettings, PathBuf)>> {
    let package = std::path::absolute(package)?;
    let root = workspace_root(&package);
    for dir in [package, root] {
        let found = crate::config::read_file(&dir.join(crate::config::FILE_NAME), false)?
            .and_then(|file| file.reachability)
            .filter(|r| !r.roots.is_empty() || r.scip_index.is_some());
        if let Some(settings) = found {
            return Ok(Some((settings, dir)));
        }
    }
    Ok(None)
}

/// The last index read, so that a run over several members parses it once. Keyed on the file's path, length and time.
type Parsed = ((PathBuf, u64, std::time::SystemTime), Vec<Document>);
static LAST_INDEX: std::sync::Mutex<Option<Parsed>> = std::sync::Mutex::new(None);

fn documents(path: &Path, index: &str) -> anyhow::Result<Vec<Document>> {
    let unreadable =
        |e: std::io::Error| anyhow::anyhow!("cannot read the SCIP index `{index}`: {e}");
    let meta = std::fs::metadata(path).map_err(unreadable)?;
    let key = (
        std::path::absolute(path)?,
        meta.len(),
        meta.modified().map_err(unreadable)?,
    );
    let mut last = LAST_INDEX
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, docs)) = last.as_ref().filter(|(k, _)| *k == key) {
        return Ok(docs.clone());
    }
    let bytes = std::fs::read(path).map_err(unreadable)?;
    let docs = scip::parse(&bytes)
        .map_err(|e| anyhow::anyhow!("`{index}` is not a readable SCIP index: {e}"))?;
    *last = Some((key, docs.clone()));
    Ok(docs)
}

/// The directory of the nearest `Cargo.toml` above `file`, when `file` is inside the workspace at `root`.
fn owner<'a>(root: &Path, file: &'a Path) -> Option<&'a Path> {
    file.ancestors()
        .skip(1)
        .take_while(|d| d.starts_with(root))
        .find(|d| d.join("Cargo.toml").is_file())
}

/// `dir` relative to `root`, as a prefix: empty, or ending in `/`.
fn prefix(root: &Path, dir: &Path) -> String {
    match dir.strip_prefix(root) {
        Ok(r) if !r.as_os_str().is_empty() => {
            format!("{}/", r.to_string_lossy().replace('\\', "/"))
        }
        _ => String::new(),
    }
}

struct SourceDocument {
    /// Relative to the workspace root.
    path: String,
    /// The owning package's directory, as a prefix of `path`.
    package: String,
    /// Of the package being judged: only its items are reported.
    own: bool,
    spans: Spans,
    lines: Vec<String>,
    occurrences: Arc<[Occurrence]>,
}

fn read_workspace(package: &Path, docs: Vec<Document>) -> anyhow::Result<Vec<SourceDocument>> {
    let root = workspace_root(package);
    let mut files = Vec::new();
    for doc in docs {
        let full = root.join(&doc.path);
        let Some(owner) = owner(&root, &full) else {
            continue;
        };
        let text = std::fs::read_to_string(&full).map_err(|e| {
            anyhow::anyhow!(
                "the SCIP index is stale: it holds `{}`, which cannot be read: {e}",
                doc.path
            )
        })?;
        let parsed = syn::parse_file(&text)
            .map_err(|e| anyhow::anyhow!("could not parse {} with syn ({e})", doc.path))?;
        let mut spans = Spans::default();
        spans.visit_file(&parsed);
        files.push(SourceDocument {
            package: prefix(&root, owner),
            own: owner == package,
            path: doc.path,
            spans,
            lines: text.lines().map(str::to_string).collect(),
            occurrences: doc.occurrences,
        });
    }
    // whole files of test code: the test and bench targets, and the file of a `#[cfg(test)] mod name;`
    let mut test_prefixes = Vec::new();
    for f in &files {
        test_prefixes.push(format!("{}tests/", f.package));
        test_prefixes.push(format!("{}benches/", f.package));
        let (dir, name) = f.path.rsplit_once('/').unwrap_or(("", &f.path));
        let stem = name.trim_end_matches(".rs");
        let base = match stem {
            "lib" | "main" | "mod" => dir.to_string(),
            _ => format!("{dir}/{stem}"),
        };
        let base = base.trim_start_matches('/');
        for module in &f.spans.test_modules {
            let at = if base.is_empty() {
                module.clone()
            } else {
                format!("{base}/{module}")
            };
            test_prefixes.push(format!("{at}.rs"));
            test_prefixes.push(format!("{at}/"));
        }
    }
    for f in &mut files {
        if test_prefixes.iter().any(|p| f.path.starts_with(p.as_str())) {
            f.spans.test = vec![(0, u32::MAX)];
        }
    }
    Ok(files)
}

struct Definition<'a> {
    /// Relative to its own package.
    file: &'a str,
    own: bool,
    line: u32,
    test: bool,
    in_trait: bool,
}

#[derive(Default)]
struct Graph<'a> {
    definitions: HashMap<&'a str, Definition<'a>>,
    edges: HashMap<&'a str, Vec<&'a str>>,
    /// Named by an item-level macro invocation.
    always: Vec<&'a str>,
}

fn graph(files: &[SourceDocument]) -> anyhow::Result<Graph<'_>> {
    let mut out = Graph::default();
    for f in files {
        // `(first, last, symbol)` of the items of this file that can be the source of an edge
        let mut items: Vec<(u32, u32, &str)> = Vec::new();
        for o in f.occurrences.iter().filter(|o| o.definition) {
            let Some(parsed) = symbol(&o.symbol) else {
                continue;
            };
            let name = parsed.path.rsplit("::").next().unwrap_or_default();
            if is_function(&o.symbol) {
                // a stale index puts a definition on a line that no longer names it (a derived one names its trait instead)
                let line = f.lines.get(o.line as usize);
                anyhow::ensure!(
                    parsed.trait_impl || line.is_some_and(|l| l.contains(name) || l.contains('!')),
                    "the SCIP index is stale: it defines `{}` at {}:{}, which does not name it. Build the index again",
                    parsed.path,
                    f.path,
                    o.line + 1
                );
            }
            out.definitions.insert(
                &o.symbol,
                Definition {
                    file: &f.path[f.package.len()..],
                    own: f.own,
                    line: o.line,
                    test: within(&f.spans.test, o.line),
                    in_trait: within(&f.spans.traits, o.line),
                },
            );
            if let Some((first, last)) = o.enclosing {
                if !is_module(&o.symbol) && !is_member(&o.symbol) {
                    items.push((first, last, &o.symbol));
                }
            }
        }
        for o in f.occurrences.iter().filter(|o| !o.definition) {
            if within(&f.spans.test, o.line) {
                continue;
            }
            let source = items
                .iter()
                .filter(|(first, last, _)| (*first..=*last).contains(&o.line))
                .min_by_key(|(first, last, _)| last - first);
            match source {
                Some((_, _, from)) => out.edges.entry(from).or_default().push(&o.symbol),
                None if within(&f.spans.item_macros, o.line) => out.always.push(&o.symbol),
                None => {}
            }
        }
    }
    Ok(out)
}

/// The symbols reached from `roots`.
fn reach<'a>(g: &Graph<'a>, roots: &[&'a str]) -> HashSet<&'a str> {
    let parsed: HashMap<&str, Symbol> = g
        .definitions
        .keys()
        .filter_map(|s| Some((*s, symbol(s)?)))
        .collect();
    let type_name = |s: &str| {
        s.ends_with('#')
            .then(|| parsed.get(s)?.path.rsplit("::").next().map(str::to_string))
            .flatten()
    };
    // the methods of trait implementations, by the type they are of: they wait for that type to be reached
    let local_types: BTreeSet<String> = g.definitions.keys().filter_map(|s| type_name(s)).collect();
    let mut waiting: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut queue: Vec<&str> = roots.to_vec();
    queue.extend(&g.always);
    for (s, p) in &parsed {
        if let (true, true, Some(of)) = (p.trait_impl, is_function(s), &p.self_type) {
            if g.definitions[s].test {
                continue;
            }
            if local_types.contains(of) {
                waiting.entry(of.as_str()).or_default().push(s);
            } else {
                queue.push(s);
            }
        }
    }
    let mut seen = HashSet::new();
    let mut reached_types: HashSet<String> = HashSet::new();
    while let Some(next) = queue.pop() {
        if !seen.insert(next) {
            continue;
        }
        queue.extend(g.edges.get(next).into_iter().flatten());
        let of = type_name(next).or_else(|| parsed.get(next)?.self_type.clone());
        if let Some(of) = of {
            if reached_types.insert(of.clone()) {
                queue.extend(waiting.get(of.as_str()).into_iter().flatten());
            }
        }
    }
    seen
}

/// The symbols outside test code, by the path a configuration writes.
fn by_path<'a>(g: &Graph<'a>) -> BTreeMap<String, Vec<&'a str>> {
    let mut out: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (s, d) in &g.definitions {
        if let (false, Some(p)) = (d.test, symbol(s)) {
            out.entry(p.path).or_default().push(s);
        }
    }
    out
}

/// The symbols `item` names, or the error that says `key` of root set `name` names none.
fn lookup<'m, 'a>(
    by_path: &'m BTreeMap<String, Vec<&'a str>>,
    name: &str,
    key: &str,
    item: &str,
) -> anyhow::Result<&'m [&'a str]> {
    if let Some(found) = by_path.get(item) {
        return Ok(found);
    }
    let last = item.rsplit("::").next().unwrap_or(item);
    let close: Vec<&str> = by_path
        .keys()
        .filter(|p| p.rsplit("::").next() == Some(last))
        .take(5)
        .map(String::as_str)
        .collect();
    anyhow::bail!(
        "`[reachability.roots.{name}] {key}` names `{item}`, which is no item of this workspace in the SCIP index (outside \
         test code). {} A re-export is not a path here: name the item where it is defined. An item behind a feature the index \
         was not built with is absent from it",
        if close.is_empty() {
            "Nothing there has that name.".to_string()
        } else {
            format!("Same name: {}.", close.join(", "))
        }
    )
}

/// One declared root set, resolved against the index.
struct Resolved<'s, 'a> {
    name: &'s str,
    roots: usize,
    reached: HashSet<&'a str>,
    /// The functions it is expected to reach.
    expects: HashSet<&'a str>,
}

fn root_sets<'s, 'a>(
    g: &Graph<'a>,
    settings: &'s ReachabilitySettings,
) -> anyhow::Result<Vec<Resolved<'s, 'a>>> {
    let by_path = by_path(g);
    let mut out = Vec::new();
    for (name, declared) in &settings.roots {
        anyhow::ensure!(
            !declared.items.is_empty(),
            "`[reachability.roots.{name}]` has no `items`: an empty root set would report everything"
        );
        let mut roots = Vec::new();
        for item in &declared.items {
            roots.extend(lookup(&by_path, name, "items", item)?);
        }
        let mut expects = HashSet::new();
        for item in &declared.expects {
            let found = lookup(&by_path, name, "expects", item)?;
            anyhow::ensure!(
                found.iter().any(|s| is_function(s)),
                "`[reachability.roots.{name}] expects` names `{item}`, which is not a function"
            );
            expects.extend(found.iter().filter(|s| is_function(s)));
        }
        out.push(Resolved {
            name,
            roots: roots.len(),
            reached: reach(g, &roots),
            expects,
        });
    }
    Ok(out)
}

/// Which declared root sets reach one function of the package: `--message-format json` prints it as `coderipper-item`.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ItemFact {
    pub reason: &'static str,
    pub project: String,
    /// `crate::module::Type::item`.
    pub path: String,
    pub file: String,
    pub line: u32,
    pub reached_from: Vec<String>,
}

/// The note that names the source files the index does not hold: they were not analysed, in either direction.
fn not_analysed(sources: &[String], files: &[SourceDocument]) -> Option<String> {
    let indexed: HashSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let missing: Vec<&str> = sources
        .iter()
        .map(String::as_str)
        .filter(|s| !indexed.contains(s))
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "reachability: {} source file(s) are not in the SCIP index (a feature it was not built with, or no module includes them) and were NOT analysed: nothing in them is reported, and calls made there are not seen, so an item only they call is listed as unreached: {}",
            missing.len(),
            missing.join(", ")
        )
    })
}

/// The `src` files of every member of the workspace holding `dir`, relative to the workspace root.
fn workspace_sources(dir: &std::path::Path) -> anyhow::Result<Vec<String>> {
    let (root, members) = crate::package::workspace_members(dir)?;
    let mut out = Vec::new();
    for member in members {
        let prefix = member
            .dir
            .strip_prefix(&root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        for file in crate::checks::rust_sources::read_sources(&member.dir)? {
            out.push(match prefix.as_str() {
                "" => file.path,
                p => format!("{p}/{}", file.path),
            });
        }
    }
    Ok(out)
}

/// What the rooted mode says about one package.
#[derive(Debug, Default)]
pub(super) struct Analysis {
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    pub items: Vec<ItemFact>,
}

/// The rooted mode as the check runs it: nothing unless the repository file declares roots or an index.
pub(super) fn run(project_root: &std::path::Path) -> anyhow::Result<Analysis> {
    let Some((settings, base)) = declared(project_root)? else {
        return Ok(Default::default());
    };
    let project = project_root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let sources = workspace_sources(project_root)?;
    findings(project_root, &base, &settings, &project, &sources)
}

/// The rooted findings, notes and item facts of the package at `package`, in a workspace whose members' `src` files are `sources` (relative
/// to the workspace root); nothing when the settings declare no root set. `base` is the directory `scip_index` is relative to.
pub(super) fn findings(
    package: &Path,
    base: &Path,
    settings: &ReachabilitySettings,
    project: &str,
    sources: &[String],
) -> anyhow::Result<Analysis> {
    if settings.roots.is_empty() {
        anyhow::ensure!(
            settings.scip_index.is_none(),
            "`[reachability] scip_index` is set but no `[reachability.roots.<name>]` is declared, so nothing would be analysed"
        );
        return Ok(Default::default());
    }
    let index = settings.scip_index.as_deref().ok_or_else(|| {
        anyhow::anyhow!(
            "`[reachability.roots]` is declared but `[reachability] scip_index` is not: name the index (`rust-analyzer scip .`)"
        )
    })?;
    let package = std::path::absolute(package)?;
    let docs = documents(&base.join(index), index)?;
    let files = read_workspace(&package, docs)?;
    anyhow::ensure!(
        files.iter().any(|f| f.own),
        "the SCIP index `{index}` holds no document of the package at {}",
        package.display()
    );
    let g = graph(&files)?;
    let sets = root_sets(&g, settings)?;
    let reached: HashSet<&str> = sets.iter().flat_map(|s| &s.reached).copied().collect();
    let names = sets.iter().map(|s| s.name).collect::<Vec<_>>().join(", ");
    let control = format!(
        "all {} declared root symbol(s) resolved in `{index}`, and {} of {} indexed definitions are reached from them",
        sets.iter().map(|s| s.roots).sum::<usize>(),
        reached.len(),
        g.definitions.len()
    );
    let detail = format!(
        "Rooted analysis of this workspace over the path-resolved edges of `{index}`: `pub` is not a root and nothing in \
         test code is an edge. Callers outside the workspace, code the indexed features do not compile and names written \
         only in strings are not seen. The index records no features: check it was built with the ones the roots need."
    );
    let mut out = Analysis::default();
    for (s, d) in &g.definitions {
        if !is_function(s) || !d.own || d.test || d.in_trait {
            continue;
        }
        let Some(p) = symbol(s) else {
            continue;
        };
        let from: Vec<&str> = sets
            .iter()
            .filter(|r| r.reached.contains(s))
            .map(|r| r.name)
            .collect();
        out.items.push(ItemFact {
            reason: "coderipper-item",
            project: project.to_string(),
            path: p.path.clone(),
            file: d.file.to_string(),
            line: d.line + 1,
            reached_from: from.iter().map(|s| s.to_string()).collect(),
        });
        let missed: Vec<&str> = sets
            .iter()
            .filter(|r| r.expects.contains(s) && !r.reached.contains(s))
            .map(|r| r.name)
            .collect();
        let summary = if !missed.is_empty() {
            let instead = if from.is_empty() {
                "no declared root set reaches it".to_string()
            } else {
                format!("it is reachable only from: {}", from.join(", "))
            };
            format!(
                "`{}` is expected from root set(s) {} and is not reachable from there; {instead}",
                p.path,
                missed.join(", ")
            )
        } else if from.is_empty() && !p.trait_impl {
            format!(
                "`{}` is not reachable from any declared root set ({names})",
                p.path
            )
        } else {
            continue;
        };
        let name = p.path.rsplit("::").next().unwrap_or_default();
        out.findings.push(Finding {
            check_id: "MOD-011".into(),
            claim: crate::finding::Claim::Absence,
            severity: Severity::Info,
            confidence: Confidence::Medium,
            project: project.to_string(),
            location: Some(Location {
                file: d.file.to_string(),
                line: Some(d.line + 1),
            }),
            subject: Some(match &p.self_type {
                Some(of) => format!("{of}::{name}"),
                None => name.to_string(),
            }),
            summary,
            detail: detail.clone(),
            positive_control: Some(control.clone()),
            member: None,
        });
    }
    out.findings.sort_by(|a, b| {
        let at = |f: &Finding| f.location.as_ref().map(|l| (l.file.clone(), l.line));
        at(a).cmp(&at(b))
    });
    out.items
        .sort_by(|a, b| (&a.file, a.line, &a.path).cmp(&(&b.file, b.line, &b.path)));
    out.notes.extend(not_analysed(sources, &files));
    Ok(out)
}

#[cfg(test)]
mod tests;
