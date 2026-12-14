#![cfg(feature = "cli")]
// SPDX-License-Identifier: MIT OR Apache-2.0
//! RDB-001 against the REAL rustfmt of the toolchain that runs the tests (`rustup component add rustfmt`).

use coderipper::conformance::{run, Options, Verdict};
use coderipper::module::DelegatedModule;
use std::path::Path;

#[test]
fn the_fixtures_prove_the_rule_against_the_real_tool() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance");
    let report = run(
        &DelegatedModule::default(),
        &Options::new(fixtures).rule("RDB-001"),
    )
    .expect("the runner works");
    assert_eq!(report.rules.len(), 1);
    assert_eq!(report.rules[0].verdict, Verdict::Proven);
}
