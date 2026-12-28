// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which tracked files are TypeScript source and which grammar reads them. A leaf shared by the TypeScript module and the
//! neutral rules that read TypeScript, so that neither has to import the other.

use tree_sitter::Language;

/// File extensions read as TypeScript source, JavaScript's included (ROADMAP item 12: one module and one parser for both, so the rules
/// that read TypeScript read `.js`, `.jsx`, `.mjs` and `.cjs` too; the language the report names stays `typescript`).
const EXTENSIONS: &[&str] = &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// A tracked path that is first-party TypeScript source: right extension, not a declaration file, not under a vendored or
/// dependency directory, not a test file (the same carve-outs the Rust rule makes for tests and fixtures).
pub(crate) fn is_source(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    // a declaration file holds no code, and a minified or bundled file is generated, not written
    let name = lower.rsplit('/').next().unwrap_or("");
    if !EXTENSIONS.contains(&ext)
        || lower.ends_with(".d.ts")
        || name.contains(".min.")
        || name.contains(".bundle.")
    {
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
    // the TSX grammar reads JavaScript and JSX as well (a `.js` file may hold JSX; plain JavaScript is a subset of it)
    let lower = path.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    if matches!(ext, "tsx" | "js" | "jsx" | "mjs" | "cjs") {
        tree_sitter_typescript::LANGUAGE_TSX.into()
    } else {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minified_and_bundled_files_are_generated_in_every_javascript_spelling() {
        for generated in [
            "public/vendor.min.js",
            "public/vendor.min.cjs",
            "public/vendor.min.mjs",
            "web/widget.min.jsx",
            "public/app.bundle.js",
            "public/app.bundle.mjs",
            "public/app.bundle.cjs",
        ] {
            assert!(!is_source(generated), "{generated}");
        }
        // controls: the plain names of the same extensions are first-party source, and a directory named `min` is not a marker
        for written in [
            "src/vendor.js",
            "src/vendor.cjs",
            "src/widget.jsx",
            "min/a.js",
            "src/admin.mjs",
        ] {
            assert!(is_source(written), "{written}");
        }
    }

    #[test]
    fn jsx_in_a_javascript_file_parses_with_the_grammar_chosen_for_it() {
        let source = "const view = <div className=\"a\">{name}</div>;\n";
        for path in [
            "src/a.js",
            "src/a.jsx",
            "src/a.mjs",
            "src/a.cjs",
            "src/a.tsx",
        ] {
            let mut parser = tree_sitter::Parser::new();
            parser.set_language(&language_for(path)).unwrap();
            let tree = parser.parse(source, None).unwrap();
            assert!(!tree.root_node().has_error(), "{path}");
        }
        // control (the grammar-swap mutant): the plain TypeScript grammar cannot read the same text
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&language_for("src/a.ts")).unwrap();
        assert!(parser.parse(source, None).unwrap().root_node().has_error());
    }
}
