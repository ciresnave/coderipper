// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which tracked files are first-party Python source. A leaf shared by the Python module and the neutral rules that read Python,
//! the twin of `ts_source`.

/// A tracked path that is first-party Python source: a `.py` file, not a stub (`.pyi`), not under a virtual environment, a
/// vendored or a build directory, and not a test file (the same carve-outs as the TypeScript and Rust readers).
pub(crate) fn is_source(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    if !lower.ends_with(".py") {
        return false;
    }
    // a directory named for conformance (`conformance`, `conformance-python`, ...) holds seeded defects, not first-party code
    let skipped_dir = |seg: &str| {
        seg.starts_with("conformance")
            || matches!(
                seg,
                "venv"
                    | ".venv"
                    | "site-packages"
                    | "__pycache__"
                    | "node_modules"
                    | "vendor"
                    | "vendored"
                    | "third_party"
                    | "dist"
                    | "build"
                    | "tests"
                    | "test"
                    | "fixtures"
            )
    };
    let mut parts = lower.split('/');
    let file = parts.next_back().unwrap_or("");
    if parts.any(skipped_dir) {
        return false;
    }
    !(file.starts_with("test_") || file.ends_with("_test.py") || file == "conftest.py")
}

#[cfg(test)]
mod tests {
    use super::is_source;

    #[test]
    fn first_party_python_is_source_and_tests_stubs_and_environments_are_not() {
        for yes in ["app.py", "src/pkg/util.py", "setup.py", "tools/gen.py"] {
            assert!(is_source(yes), "{yes}");
        }
        for no in [
            "app.pyi",
            "tests/test_app.py",
            "src/test_x.py",
            "src/x_test.py",
            "conftest.py",
            ".venv/lib/site-packages/a.py",
            "venv/a.py",
            "build/lib/a.py",
            "third_party/a.py",
            "conformance-python/SEC-004/defective/src/app.py",
            "conformance/ERR-001/defective/a.py",
            "README.md",
        ] {
            assert!(!is_source(no), "{no}");
        }
    }
}
