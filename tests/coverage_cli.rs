#![cfg(feature = "cli")]
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The coverage report and the profiles from the command line (multi-language design sections 4.4, 6.4, 10.2).
//!
//! The owner's ruling (2026-10-08): a known coverage gap NEVER fails a run. It may be mentioned as "not yet implemented", worded as
//! CodeRipper's incomplete implementation and not as a finding about the checked code. The default `classic` profile prints
//! exactly what it printed before, apart from one stderr line for a language that has no module.

mod common;

use assert_cmd::Command;
use predicates::prelude::*;

/// The fixtures' `main` reads its arguments by hand (to answer OPS-011's probes), so the manifest names a parser as OPS-012 asks (and lists it as ignored for SUP-006, since no source names it).
const MANIFEST: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nclap = \"4\"\n\n[package.metadata.cargo-machete]\nignored = [\"clap\"]\n";

/// What the language-neutral rules ask of a project with a binary: a committed lockfile and a default owner.
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"clap\"\nversion = \"4.5.0\"\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\ndependencies = [\"clap\"]\n";
const OWNERS: &str = "* @example-owner\n";

/// A Rust project with nothing for any check to say, under either profile.
fn clean_project() -> tempfile::TempDir {
    common::git_repo_with(&[
        ("Cargo.toml", MANIFEST),
        ("Cargo.lock", LOCK),
        (".github/CODEOWNERS", OWNERS),
        ("LICENSE", "MIT License\n"),
        (
            "src/main.rs",
            "// SPDX-License-Identifier: MIT\nfn main() { match std::env::args().nth(1).as_deref() { Some(\"--version\" | \"-V\") => println!(\"fixture {}\", env!(\"CARGO_PKG_VERSION\")), Some(\"--help\" | \"-h\") => println!(\"usage: fixture\"), Some(_) => { eprintln!(\"error: unknown flag\"); std::process::exit(2) } None => {} } }\n",
        ),
    ])
}

/// A clean Rust project that also contains a TypeScript package no module checks.
fn polyglot_project() -> tempfile::TempDir {
    common::git_repo_with(&[
        ("Cargo.toml", MANIFEST),
        ("Cargo.lock", LOCK),
        (".github/CODEOWNERS", OWNERS),
        ("LICENSE", "MIT License\n"),
        (
            "src/main.rs",
            "// SPDX-License-Identifier: MIT\nfn main() { match std::env::args().nth(1).as_deref() { Some(\"--version\" | \"-V\") => println!(\"fixture {}\", env!(\"CARGO_PKG_VERSION\")), Some(\"--help\" | \"-h\") => println!(\"usage: fixture\"), Some(_) => { eprintln!(\"error: unknown flag\"); std::process::exit(2) } None => {} } }\n",
        ),
        ("web/package.json", "{}\n"),
        (
            "web/app.ts",
            "// SPDX-License-Identifier: MIT\nexport {};\n",
        ),
        (
            "web/util.ts",
            "// SPDX-License-Identifier: MIT\nexport {};\n",
        ),
    ])
}

/// A project with one Medium finding from `unused-return-values` (`f`'s result is always discarded).
fn project_with_a_medium_finding() -> tempfile::TempDir {
    common::git_repo_with(&[
        ("Cargo.toml", MANIFEST),
        ("Cargo.lock", LOCK),
        (".github/CODEOWNERS", OWNERS),
        ("LICENSE", "MIT License\n"),
        (
            "src/main.rs",
            "// SPDX-License-Identifier: MIT\nfn f() -> i32 { 1 }\nfn main() { match std::env::args().nth(1).as_deref() { Some(\"--version\" | \"-V\") => println!(\"fixture {}\", env!(\"CARGO_PKG_VERSION\")), Some(\"--help\" | \"-h\") => println!(\"usage: fixture\"), Some(_) => { eprintln!(\"error: unknown flag\"); std::process::exit(2) } None => { f(); } } }\n",
        ),
    ])
}

fn fast(project: &tempfile::TempDir) -> Command {
    let mut cmd = Command::cargo_bin("coderipper").unwrap();
    cmd.arg("fast").arg("--project").arg(project.path());
    // no tools anywhere: what these tests say must not depend on what is installed on the machine running them
    cmd.env(
        "CODERIPPER_TOOLS_DIR",
        std::env::temp_dir().join("coderipper-test-no-tools-here"),
    );
    cmd
}

#[test]
fn the_classic_profile_prints_nothing_about_coverage() {
    fast(&clean_project())
        .args(["--profile", "classic"])
        .assert()
        .code(0)
        .stdout(predicate::str::contains("coverage").not())
        .stderr(predicate::str::contains("not checked").not());
}

#[test]
fn classic_says_one_stderr_line_for_a_language_with_no_module_and_leaves_stdout_alone() {
    fast(&polyglot_project())
        .args(["--profile", "classic"])
        .assert()
        .code(0)
        .stdout("coderipper: no issues found\n")
        .stderr(predicate::str::contains(
            "coderipper: typescript: 2 source files found, not checked (classic profile; see --profile extended)",
        ));
}

#[test]
fn classic_json_is_unchanged_by_an_unchecked_language() {
    let out = fast(&polyglot_project())
        .args(["--profile", "classic", "--message-format", "json"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.lines().count(), 1, "only the summary line: {text}");
    assert!(text.contains("coderipper-summary"));
}

#[test]
fn extended_prints_the_coverage_report_and_no_stderr_line() {
    fast(&polyglot_project())
        .args(["--profile", "extended"])
        .assert()
        .code(0)
        .stdout(predicate::str::contains("coverage: rust"))
        // TypeScript has a module under extended (ERR-001, first slice): its own line, and no "no module" note
        .stdout(predicate::str::contains("coverage: typescript"))
        .stdout(predicate::str::contains("no module for typescript").not())
        .stderr(predicate::str::contains("not checked").not());
}

/// Like the TypeScript line above: Python has a module under the same profile, so it is no longer reported as one without.
#[test]
fn extended_reports_python_as_checked_now_that_it_has_a_module() {
    let project = common::git_repo_with(&[
        ("Cargo.toml", MANIFEST),
        ("Cargo.lock", LOCK),
        (".github/CODEOWNERS", OWNERS),
        ("LICENSE", "MIT License
"),
        (
            "src/main.rs",
            "// SPDX-License-Identifier: MIT
fn main() { match std::env::args().nth(1).as_deref() { Some(\"--version\" | \"-V\") => println!(\"fixture {}\", env!(\"CARGO_PKG_VERSION\")), _ => {} } }
",
        ),
        ("py/pyproject.toml", "[project]
name = \"x\"
"),
        ("py/app.py", "# SPDX-License-Identifier: MIT
x = 1
"),
    ]);
    // Python has a module of its own under `extended` (ROADMAP item 8, P5): its coverage line is the module's, not a gap.
    // The classic profile, where no module serves Python, still says "no module for python" (see the classic tests above).
    fast(&project)
        .args(["--profile", "extended"])
        .assert()
        .stdout(predicate::str::contains("coverage: python"))
        .stdout(predicate::str::contains("no module for python").not());
}

#[test]
fn a_run_with_only_gaps_exits_success_and_prints_the_not_yet_implemented_section() {
    // The owner's ruling: a coverage gap never fails a run, not even under the strictest --deny.
    fast(&clean_project())
        .args(["--profile", "extended", "--deny", "info"])
        .assert()
        .code(0)
        .stdout(predicate::str::contains("Not yet implemented"))
        .stdout(predicate::str::contains("says nothing about your code"));
}

#[test]
fn the_gap_section_is_worded_as_coderippers_incompleteness_never_as_a_finding() {
    let out = fast(&clean_project())
        .args(["--profile", "extended"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap().to_lowercase();
    for banned in ["failed", "violation", "defect", "[high", "[medium", "[low"] {
        assert!(!text.contains(banned), "{banned} in {text}");
    }
}

#[test]
fn a_real_finding_still_fails_the_run_under_deny_gaps_or_no_gaps() {
    fast(&project_with_a_medium_finding())
        .args(["--profile", "extended", "--deny", "medium"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("ERR-012"))
        .stdout(predicate::str::contains("coverage: rust"));
}

#[test]
fn the_coverage_flag_alone_adds_the_report_without_the_extended_profile() {
    fast(&clean_project())
        .arg("--coverage")
        .assert()
        .code(0)
        .stdout(predicate::str::contains("coverage: rust"))
        .stdout(predicate::str::contains("use --coverage=full to list"));
}

#[test]
fn coverage_full_lists_the_gaps_by_rule_id() {
    fast(&clean_project())
        .arg("--coverage=full")
        .assert()
        .code(0)
        .stdout(predicate::str::contains("CON-001"))
        .stdout(predicate::str::contains("WSP-011"));
}

#[test]
fn the_report_counts_this_runs_outcomes() {
    fast(&project_with_a_medium_finding())
        .args(["--coverage", "--deny", "none"])
        .assert()
        .code(0)
        .stdout(predicate::str::is_match(r"this run: \d+ clean, 1 with findings").unwrap());
}

/// The proven built-in Rust checks: the `proven` rows of the table in `src/builtin.rs`, so a new check with a fixture needs no edit here.
fn proven_rust_checks() -> u64 {
    coderipper::builtin::BuiltinCheck::ALL
        .iter()
        .filter(|b| b.is_proven())
        .count() as u64
}

/// The delegated rules (claimed but not proven while their tools are not installed), from the registry.
fn delegated_count() -> u64 {
    coderipper::module::delegated_rule_ids().len() as u64
}

/// `RDB-001` runs the toolchain's own `rustfmt`, which is here wherever these tests run: it is proven with no tool installed.
const INSTALLED_WITHOUT_ASKING: u64 = 1;

/// `SUP-003` and `RDB-001`: their tools read Rust alone, so they are no claim for another language.
const DELEGATED_RUST_ONLY: u64 = 2;

/// The proven rules of the language-neutral module that cover `language`: read from the module's claims (a claim that names languages
/// covers only those) and the catalog (a rule counts where its record applies to the language), so adding a rule with a fixture needs no edit here.
/// The proven claims the Python module itself makes (ROADMAP item 8, P5).
fn python_module_covered() -> u64 {
    use coderipper::module::Module;
    let hello = coderipper::module::PythonModule::new().describe().unwrap();
    hello
        .rules
        .iter()
        .filter(|r| r.proof.is_some() && r.covers_language("python"))
        .count() as u64
}

fn neutral_covered(language: &str) -> u64 {
    use coderipper::module::Module;
    let hello = coderipper::module::NeutralModule::new().describe().unwrap();
    let catalog = coderipper::catalog::Catalog::builtin();
    let covered = hello
        .rules
        .iter()
        .filter(|r| {
            r.proof.is_some()
                && r.status != coderipper::module::ClaimStatus::NotApplicable
                && r.covers_language(language)
                && catalog.get(&r.id).is_some_and(|rule| {
                    rule.applicability()
                        .languages
                        .iter()
                        .any(|l| l.covers(language))
                })
        })
        .count() as u64;
    assert!(
        covered > 0,
        "positive control: the module covers {language}"
    );
    covered
}

#[test]
fn json_coverage_lines_come_before_the_summary_and_follow_the_documented_shape() {
    let out = fast(&polyglot_project())
        .args(["--profile", "extended", "--message-format", "json"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let reasons: Vec<&str> = lines
        .iter()
        .map(|l| l["reason"].as_str().unwrap())
        .collect();
    assert_eq!(
        reasons,
        [
            "coderipper-coverage",
            "coderipper-coverage",
            "coderipper-summary"
        ],
        "{text}"
    );
    let rust = &lines[0];
    assert_eq!(rust["language"], "rust");
    // the proven built-in Rust checks (the `proven` rows of the table in src/builtin.rs), plus the proven language-neutral and Rust-only neutral rules
    assert_eq!(
        rust["covered"],
        proven_rust_checks() + neutral_covered("rust") + INSTALLED_WITHOUT_ASKING
    );
    // ci-protection-presence, dependency-freshness and the eleven delegated ones: SEC-002, OPS-006, SUP-002, SEC-006, DOC-010, SUP-008, API-006, SEC-009, REL-005, API-001, API-007 (no tool is installed in the empty tools directory
    // this run uses)
    assert_eq!(
        rust["claimed_unproven"],
        delegated_count() - INSTALLED_WITHOUT_ASKING + 2
    );
    assert!(rust["run"]["clean"].as_u64().unwrap() >= 1);
    let ts = &lines[1];
    assert_eq!(ts["language"], "typescript");
    // the TypeScript module's rules proven by conformance-typescript add to the language-neutral count: ERR-001, TYP-006, ERR-011, EXT-003, COR-007, ERR-009 and SEC-004 (seven). The neutral SEC-004 reads Rust only (READS_ONLY), so the TypeScript
    // module's own claim is not a duplicate. They are covered on top of the language-neutral rules (the delegated rules are gaps while their tools are not installed)
    assert_eq!(ts["covered"], neutral_covered("typescript") + 7);
    assert_eq!(
        ts["claimed_unproven"],
        delegated_count() - DELEGATED_RUST_ONLY
    );
    assert_eq!(ts["module"], "typescript+neutral+delegated");
    assert!(
        ts["note"].is_null(),
        "a language with a module has no 'no module' note: {ts}"
    );
    // The exit code in the summary is untouched by the gaps.
    assert_eq!(lines[2]["exit_code"], 0);
}

#[test]
fn an_unknown_profile_is_a_usage_error() {
    Command::cargo_bin("coderipper")
        .unwrap()
        .args(["fast", "--deny", "none", "--profile", "nonsense"])
        .assert()
        .code(2);
}

/// A clean Rust project that also contains a Python package: SUP-001 reads Cargo and npm files only.
fn python_project() -> tempfile::TempDir {
    common::git_repo_with(&[
        ("Cargo.toml", MANIFEST),
        ("Cargo.lock", LOCK),
        (".github/CODEOWNERS", OWNERS),
        ("LICENSE", "MIT License\n"),
        (
            "src/main.rs",
            "// SPDX-License-Identifier: MIT\nfn main() { match std::env::args().nth(1).as_deref() { Some(\"--version\" | \"-V\") => println!(\"fixture {}\", env!(\"CARGO_PKG_VERSION\")), Some(\"--help\" | \"-h\") => println!(\"usage: fixture\"), Some(_) => { eprintln!(\"error: unknown flag\"); std::process::exit(2) } None => {} } }\n",
        ),
        ("py/pyproject.toml", "[project]\nname = \"p\"\n"),
        ("py/app.py", "# SPDX-License-Identifier: MIT\nprint(1)\n"),
    ])
}

#[test]
fn a_language_the_lockfile_rule_does_not_read_shows_it_as_a_gap_but_typescript_does_not() {
    let out = fast(&python_project())
        .args([
            "--profile",
            "extended",
            "--coverage=full",
            "--message-format",
            "json",
        ])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let py = lines
        .iter()
        .find(|l| l["language"] == "python")
        .unwrap_or_else(|| panic!("{text}"));
    // the five rules that read any file kind are covered; SUP-001 reads Cargo and npm files only
    assert_eq!(
        py["covered"],
        neutral_covered("python") + python_module_covered(),
        "{py}"
    );
    let gaps: Vec<&str> = py["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g.as_str().unwrap())
        .collect();
    assert!(gaps.contains(&"SUP-001"), "{py}");
    for covered in ["SUP-011", "DOC-005", "DOC-009", "WSP-001"] {
        assert!(!gaps.contains(&covered), "{covered} in {gaps:?}");
    }
    // positive control: for the Rust language the same rule is covered, so it is the language that makes the difference
    let rust = lines.iter().find(|l| l["language"] == "rust").unwrap();
    assert_eq!(
        rust["covered"],
        proven_rust_checks() + neutral_covered("rust") + INSTALLED_WITHOUT_ASKING,
        "{rust}"
    );
}

#[test]
fn coverage_full_names_the_lockfile_rule_among_pythons_gaps() {
    fast(&python_project())
        .args(["--profile", "extended", "--coverage=full"])
        .assert()
        .code(0)
        .stdout(predicate::str::is_match(r"python: .*SUP-001").unwrap());
}

#[test]
fn min_coverage_zero_passes_and_a_floor_above_the_coverage_exits_one_naming_the_language() {
    fast(&clean_project())
        .args(["--min-coverage", "0"])
        .assert()
        .code(0);
    fast(&clean_project())
        .args(["--min-coverage", "100"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("rust is "))
        .stderr(predicate::str::contains("--min-coverage is 100%"))
        .stdout(predicate::str::contains("coverage: rust"));
}

#[test]
fn min_coverage_measures_a_language_no_module_checks_by_the_neutral_rules_and_never_hides_a_worse_exit_code(
) {
    fast(&polyglot_project())
        // 30: typescript is about 20% with no tool installed while rust is over 50%, so only typescript is under the floor
        .args(["--min-coverage", "30"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("typescript is "));
    // a finding is still exit 1 and a floor below the coverage changes nothing about it
    fast(&project_with_a_medium_finding())
        .args(["--min-coverage", "0"])
        .assert()
        .code(1);
}

#[test]
fn min_coverage_outside_zero_to_one_hundred_is_a_usage_error() {
    for bad in ["101", "-1", "lots"] {
        fast(&clean_project())
            .args(["--min-coverage", bad])
            .assert()
            .code(2);
    }
}

/// The numbers in the report's headline and the lists under it count the same sets (the ruling of 2026-11-16: a claim means one
/// thing everywhere). With no tool installed the delegated rules are their own labelled group, not part of "not yet implemented".
#[test]
fn the_headline_counts_equal_the_lists_with_no_tools_installed() {
    let out = fast(&clean_project())
        .args(["--profile", "extended", "--coverage=full"])
        .assert()
        .code(0)
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let rust_line = text
        .lines()
        .find(|l| l.starts_with("coverage: rust"))
        .expect("a rust coverage line");
    let number_before = |line: &str, what: &str| -> usize {
        let head = line.split(what).next().unwrap();
        head.rsplit(", ")
            .next()
            .unwrap()
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("a number before {what:?} in {line:?}"))
    };
    let not_implemented = number_before(rust_line, " not yet implemented");
    let unproven = number_before(rust_line, " claimed but not yet proven");
    let ids_of = |section: &str| -> Vec<String> {
        let mut lines = text.lines().skip_while(|l| !l.starts_with(section));
        lines.next().expect("the section heading");
        lines
            .find(|l| l.starts_with("  rust: "))
            .map(|l| {
                l["  rust: ".len()..]
                    .split(", ")
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    let gaps = ids_of("Not yet implemented:");
    let proofless = ids_of("Implemented, not yet proven:");
    let delegated = ids_of("Delegated, tool not installed:");
    assert_eq!(
        gaps.len(),
        not_implemented,
        "the not-implemented list is as long as its heading number"
    );
    assert_eq!(
        proofless.len() + delegated.len(),
        unproven,
        "implemented-unproven plus delegated is the claimed-but-not-proven number"
    );
    assert_eq!(
        delegated.len() as u64,
        delegated_count() - INSTALLED_WITHOUT_ASKING,
        "every delegated rule whose tool is not here is listed, with its tool, in its own group"
    );
    assert!(
        delegated.iter().all(|d| d.contains("(needs ")),
        "each delegated id names its tool: {delegated:?}"
    );
    assert!(
        gaps.iter()
            .all(|g| !delegated.iter().any(|d| d.starts_with(g.as_str()))),
        "no id is in both lists"
    );
}
