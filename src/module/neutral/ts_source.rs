// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which tracked files are TypeScript source and which grammar reads them. A leaf shared by the TypeScript module and the
//! neutral rules that read TypeScript, so that neither has to import the other.

use tree_sitter::Language;

/// File extensions read as TypeScript source (JavaScript joins with its own module row, ROADMAP item 12).
const EXTENSIONS: &[&str] = &["ts", "tsx", "mts", "cts"];

/// A tracked path that is first-party TypeScript source: right extension, not a declaration file, not under a vendored or
/// dependency directory, not a test file (the same carve-outs the Rust rule makes for tests and fixtures).
pub(crate) fn is_source(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    if !EXTENSIONS.contains(&ext) || lower.ends_with(".d.ts") {
        return false;
    }
    let skipped_dir = |seg: &str| {
        matches!(
            seg,
            "node_modules"
                | "vendor"
                | "vendored"
                | "third_party"
                | "dist"
                | "build"
                | "tests"
                | "test"
                | "__tests__"
                | "e2e"
                | "fixtures"
                | "conformance"
        )
    };
    let mut parts = lower.split('/');
    let file = parts.next_back().unwrap_or("");
    if parts.any(skipped_dir) {
        return false;
    }
    !(file.contains(".test.") || file.contains(".spec."))
}

pub(crate) fn language_for(path: &str) -> Language {
    if path.to_ascii_lowercase().ends_with(".tsx") {
        tree_sitter_typescript::LANGUAGE_TSX.into()
    } else {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
    }
}
