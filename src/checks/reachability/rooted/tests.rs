// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{declared, findings, symbol};
use crate::allowlist::ReachabilitySettings;

fn varint(mut v: u64, out: &mut Vec<u8>) {
    while v >= 0x80 {
        out.push((v as u8 & 0x7f) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn bytes(number: u64, value: &[u8], out: &mut Vec<u8>) {
    varint(number << 3 | 2, out);
    varint(value.len() as u64, out);
    out.extend_from_slice(value);
}

fn packed(values: &[u32]) -> Vec<u8> {
    let mut out = Vec::new();
    for v in values {
        varint(u64::from(*v), &mut out);
    }
    out
}

/// `(line, symbol, whole item when this is its definition)`
type Occ<'a> = (u32, &'a str, Option<(u32, u32)>);

fn index(occurrences: &[Occ]) -> Vec<u8> {
    let mut out = Vec::new();
    document("src\\lib.rs", "my-crate", occurrences, &mut out);
    out
}

fn document(path: &str, package: &str, occurrences: &[Occ], out: &mut Vec<u8>) {
    let mut doc = Vec::new();
    bytes(1, path.as_bytes(), &mut doc);
    for (line, name, definition) in occurrences {
        let mut o = Vec::new();
        bytes(1, &packed(&[*line, 0, 1]), &mut o);
        // a name that says its package is a reference into another one
        let full = match name.split_once(' ') {
            Some(_) => format!("rust-analyzer cargo {name}"),
            None => format!("rust-analyzer cargo {package} 1.0.0 {name}"),
        };
        bytes(2, full.as_bytes(), &mut o);
        if let Some((first, last)) = definition {
            varint(3 << 3, &mut o);
            varint(1, &mut o);
            bytes(7, &packed(&[*first, 0, *last, 1]), &mut o);
        }
        bytes(2, &o, &mut doc);
    }
    bytes(2, &doc, out);
}

const SOURCE: &str = "pub struct Cache;
impl Cache {
    pub fn resolve(&self) { pick() }
}
fn pick() {}
pub fn realize() {}
#[cfg(test)]
mod tests {
    fn calls() { super::Cache.resolve() }
}
";

const TYPE: &str = "Cache#";
const RESOLVE: &str = "impl#[Cache]resolve().";
const PICK: &str = "pick().";
const REALIZE: &str = "realize().";
const CALLS: &str = "tests/calls().";

fn base() -> Vec<Occ<'static>> {
    vec![
        (0, TYPE, Some((0, 0))),
        (2, RESOLVE, Some((2, 2))),
        (2, PICK, None),
        (4, PICK, Some((4, 4))),
        (5, REALIZE, Some((5, 5))),
        (8, CALLS, Some((8, 8))),
        (8, RESOLVE, None),
    ]
}

fn run(occurrences: &[Occ], config: &str) -> anyhow::Result<Vec<String>> {
    let dir = tempfile::tempdir()?;
    std::fs::create_dir(dir.path().join("src"))?;
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"my-crate\"\n",
    )?;
    std::fs::write(dir.path().join("src/lib.rs"), SOURCE)?;
    std::fs::write(dir.path().join("index.scip"), index(occurrences))?;
    let settings: ReachabilitySettings = toml::from_str(config)?;
    let sources = ["src/lib.rs".to_string(), "src/jit.rs".to_string()];
    let analysis = findings(dir.path(), dir.path(), &settings, "p", &sources)?;
    let (found, notes) = (analysis.findings, analysis.notes);
    assert!(
        notes
            .iter()
            .all(|n| n.contains("1 source file") && n.ends_with(": src/jit.rs")),
        "{notes:?}"
    );
    assert_eq!(notes.len(), usize::from(!settings.roots.is_empty()));
    Ok(found.into_iter().filter_map(|f| f.subject).collect())
}

const ROOTED: &str = "scip_index = \"index.scip\"\n[roots.run]\nitems = [\"my_crate::realize\"]\n";

#[test]
fn a_call_from_test_code_rescues_nothing() {
    assert_eq!(run(&base(), ROOTED).unwrap(), ["Cache::resolve", "pick"]);
}

#[test]
fn a_call_from_a_root_keeps_the_chain_live() {
    let mut occurrences = base();
    occurrences.push((5, RESOLVE, None));
    assert_eq!(run(&occurrences, ROOTED).unwrap(), Vec::<String>::new());
}

#[test]
fn a_declared_method_is_a_root() {
    let config = ROOTED.replace("\"my_crate::realize\"", "\"my_crate::Cache::resolve\"");
    assert_eq!(run(&base(), &config).unwrap(), ["realize"]);
}

#[test]
fn a_misspelt_root_fails_by_name() {
    let config = ROOTED.replace("my_crate::realize", "my_crate::realise");
    let error = run(&base(), &config).unwrap_err().to_string();
    assert!(error.contains("my_crate::realise"), "{error}");
}

#[test]
fn half_a_configuration_is_an_error() {
    for config in [
        "scip_index = \"index.scip\"\n",
        "[roots.run]\nitems = [\"my_crate::realize\"]\n",
        "scip_index = \"index.scip\"\n[roots.run]\nitems = []\n",
    ] {
        assert!(run(&base(), config).is_err(), "{config}");
    }
}

#[test]
fn a_stale_index_is_an_error() {
    let mut occurrences = base();
    occurrences.push((0, "gone().", Some((0, 0))));
    let error = run(&occurrences, ROOTED).unwrap_err().to_string();
    assert!(error.contains("stale"), "{error}");
}

#[test]
fn symbols_read_as_paths() {
    let read = |d: &str| symbol(&format!("rust-analyzer cargo a-b 1.0.0 {d}")).unwrap();
    assert_eq!(read("m/n/f().").path, "a_b::m::n::f");
    let generic = read("m/impl#[`Map<K, V>`][`From<Vec<[u8; 4]>>`]from().");
    assert_eq!(generic.path, "a_b::m::Map::from");
    assert!(generic.trait_impl);
}

/// `app::main` calls `lib::used`; without that edge `used` is unreached. Only `lib`'s own items are reported.
#[test]
fn a_root_in_another_member_reaches_across_the_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
        let full = dir.path().join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    write("Cargo.toml", "[workspace]\n");
    write("app/Cargo.toml", "[package]\nname = \"app\"\n");
    write("lib/Cargo.toml", "[package]\nname = \"lib\"\n");
    write(
        "app/src/main.rs",
        "fn main() { lib::used() }\nfn idle() {}\n",
    );
    write("lib/src/lib.rs", "pub fn used() {}\n");
    let settings: ReachabilitySettings =
        toml::from_str("scip_index = \"../index.scip\"\n[roots.run]\nitems = [\"app::main\"]\n")
            .unwrap();
    for (call, expected) in [(true, &[][..]), (false, &["used"][..])] {
        let mut app: Vec<Occ> = vec![(0, "main().", Some((0, 0))), (1, "idle().", Some((1, 1)))];
        if call {
            app.push((0, "lib 1.0.0 used().", None));
        }
        let mut out = Vec::new();
        document("app/src/main.rs", "app", &app, &mut out);
        document(
            "lib/src/lib.rs",
            "lib",
            &[(0, "used().", Some((0, 0)))],
            &mut out,
        );
        std::fs::write(dir.path().join("index.scip"), out).unwrap();
        let analysis = findings(
            &dir.path().join("lib"),
            &dir.path().join("lib"),
            &settings,
            "p",
            &[],
        )
        .unwrap();
        let (found, notes) = (analysis.findings, analysis.notes);
        let found: Vec<String> = found.into_iter().filter_map(|f| f.subject).collect();
        assert_eq!(found, expected, "call: {call}");
        assert!(notes.is_empty(), "{notes:?}");
    }
}

/// `realize` is expected to reach `fixpoint`, which only `jit` does; one `realize` edge removes the finding. The two `matches`
/// are two items, and only the called one is reached.
#[test]
fn two_root_sets_are_compared_and_items_are_path_qualified() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"my-crate\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("src/lib.rs"),
        "fn realize() {}\nfn jit() { fixpoint(); a::matches() }\nfn fixpoint() {}\nmod a { pub fn matches() {} }\nmod b { pub fn matches() {} }\n",
    )
    .unwrap();
    let settings: ReachabilitySettings = toml::from_str(
        "scip_index = \"index.scip\"\n[roots.jit]\nitems = [\"my_crate::jit\"]\n[roots.realize]\n\
         items = [\"my_crate::realize\"]\nexpects = [\"my_crate::fixpoint\"]\n",
    )
    .unwrap();
    for edge in [false, true] {
        let mut occurrences: Vec<Occ> = vec![
            (0, "realize().", Some((0, 0))),
            (1, "jit().", Some((1, 1))),
            (1, "fixpoint().", None),
            (1, "a/matches().", None),
            (2, "fixpoint().", Some((2, 2))),
            (3, "a/matches().", Some((3, 3))),
            (4, "b/matches().", Some((4, 4))),
        ];
        if edge {
            occurrences.push((0, "fixpoint().", None));
        }
        std::fs::write(dir.path().join("index.scip"), index(&occurrences)).unwrap();
        let analysis = findings(dir.path(), dir.path(), &settings, "p", &[]).unwrap();
        let summaries: Vec<&str> = analysis.findings.iter().map(|f| &*f.summary).collect();
        let expected = "`my_crate::fixpoint` is expected from root set(s) realize";
        assert_eq!(
            summaries
                .iter()
                .any(|s| s.contains(expected) && s.ends_with("only from: jit")),
            !edge,
            "{summaries:?}"
        );
        assert_eq!(summaries.len(), if edge { 1 } else { 2 }, "{summaries:?}");
        let reached = |path: &str| {
            let item = analysis.items.iter().find(|i| i.path == path).unwrap();
            item.reached_from.join(",")
        };
        assert_eq!(reached("my_crate::a::matches"), "jit");
        assert_eq!(reached("my_crate::b::matches"), "");
    }
    let misspelt: ReachabilitySettings = toml::from_str(
        "scip_index = \"index.scip\"\n[roots.jit]\nitems = [\"my_crate::jit\"]\nexpects = [\"my_crate::fixpont\"]\n",
    )
    .unwrap();
    let error = findings(dir.path(), dir.path(), &misspelt, "p", &[]).unwrap_err();
    assert!(error.to_string().contains("my_crate::fixpont"), "{error}");
}

#[test]
fn the_workspace_file_serves_a_member_that_declares_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let member = dir.path().join("lib");
    std::fs::create_dir(&member).unwrap();
    std::fs::write(dir.path().join("Cargo.toml"), "[workspace]\n").unwrap();
    assert!(declared(&member).unwrap().is_none());
    let file = |index: &str| format!("[reachability]\nscip_index = \"{index}\"\n");
    std::fs::write(dir.path().join(".coderipper.toml"), file("root.scip")).unwrap();
    let (settings, base) = declared(&member).unwrap().unwrap();
    assert_eq!(settings.scip_index.as_deref(), Some("root.scip"));
    assert_eq!(base, std::path::absolute(dir.path()).unwrap());
    std::fs::write(member.join(".coderipper.toml"), file("own.scip")).unwrap();
    let (settings, base) = declared(&member).unwrap().unwrap();
    assert_eq!(settings.scip_index.as_deref(), Some("own.scip"));
    assert_eq!(base, std::path::absolute(&member).unwrap());
}
