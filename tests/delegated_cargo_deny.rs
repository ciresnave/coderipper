#![cfg(feature = "cli")]
// SPDX-License-Identifier: MIT OR Apache-2.0
//! SUP-003 against the REAL cargo-deny: the pinned release is downloaded (through the embedded lock, checksum-verified) and run
//! over the fixtures. Their one dependency is a path crate, so no registry is read.
//!
//! The download needs the network once. To run the suite offline set `CODERIPPER_SKIP_NETWORK_TESTS=1`: the tests then print
//! `SKIPPED` and pass, which proves nothing about cargo-deny, and CI must not set it.

#[path = "common/tools_root.rs"]
mod tools_root;

use coderipper::conformance::{run, Options, Verdict};
use coderipper::module::DelegatedModule;
use coderipper::tools::{Consent, ToolEnv};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn offline() -> bool {
    std::env::var("CODERIPPER_SKIP_NETWORK_TESTS").is_ok_and(|v| v == "1")
}

/// A tools directory holding the real cargo-deny, installed once for the whole test binary.
fn tools_dir() -> &'static Path {
    static DIR: OnceLock<tools_root::ToolsRoot> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = tools_root::ToolsRoot::new();
        ToolEnv::from_environment()
            .cache_root(dir.path())
            .consent(Consent::Granted)
            .resolve("cargo-deny")
            .unwrap_or_else(|e| {
                panic!("cannot install the pinned cargo-deny (offline? set CODERIPPER_SKIP_NETWORK_TESTS=1): {e}")
            });
        dir
    })
    .path()
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// `coderipper check SUP-003` over a copy of the defective fixture with `remove` taken out: the JSON output.
fn check_without(remove: Option<&str>) -> String {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&fixtures().join("SUP-003").join("defective"), dir.path());
    if let Some(name) = remove {
        std::fs::remove_file(dir.path().join(name)).unwrap();
    }
    let out = assert_cmd::Command::cargo_bin("coderipper")
        .unwrap()
        .env("CODERIPPER_TOOLS_DIR", tools_dir())
        .args([
            "check",
            "SUP-003",
            "--profile",
            "extended",
            "--deny",
            "none",
            "--message-format",
            "json",
            "--project",
        ])
        .arg(dir.path())
        .output()
        .unwrap();
    if remove == Some("Cargo.lock") {
        assert!(
            !dir.path().join("Cargo.lock").exists(),
            "the project was written to"
        );
    }
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn the_fixtures_prove_the_rule_against_the_real_tool() {
    if offline() {
        eprintln!("SKIPPED: CODERIPPER_SKIP_NETWORK_TESTS=1");
        return;
    }
    let module = DelegatedModule::new(ToolEnv::from_environment().cache_root(tools_dir()));
    let report = run(&module, &Options::new(fixtures()).rule("SUP-003")).expect("the runner works");
    assert_eq!(report.rules.len(), 1);
    assert_eq!(report.rules[0].verdict, Verdict::Proven);
}

#[test]
fn a_rejected_licence_is_named_and_a_project_not_ready_is_a_gap() {
    if offline() {
        eprintln!("SKIPPED: CODERIPPER_SKIP_NETWORK_TESTS=1");
        return;
    }
    let found = check_without(None);
    assert!(
        found.contains("cargo:coderipper-fixture-dep@1.2.3") && found.contains("GPL-3.0-only"),
        "{found}"
    );
    for (remove, says) in [
        ("deny.toml", "declares no licence policy"),
        ("Cargo.lock", "cargo fetch"),
    ] {
        let gap = check_without(Some(remove));
        assert!(
            gap.contains(says) && !gap.contains("\"coderipper-finding\""),
            "without {remove}: {gap}"
        );
    }
}
