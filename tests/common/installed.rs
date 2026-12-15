// SPDX-License-Identifier: MIT OR Apache-2.0
//! The real pinned tool of a delegated-tool test binary, installed once. A failed install is remembered: a download on a bad
//! connection can take an hour and a half to give up, and every test of the binary would otherwise wait that out in turn.

#[path = "tools_root.rs"]
mod tools_root;

use coderipper::tools::{Consent, ToolEnv};
use std::path::PathBuf;
use std::sync::OnceLock;

/// The tools directory holding `tool`, and the tool's path in it. One tool per test binary.
pub fn installed(tool: &str) -> (&'static std::path::Path, &'static std::path::Path) {
    type Install = Result<(tools_root::ToolsRoot, PathBuf), String>;
    static INSTALL: OnceLock<Install> = OnceLock::new();
    let install = INSTALL.get_or_init(|| {
        let dir = tools_root::ToolsRoot::new();
        let path = ToolEnv::from_environment()
            .cache_root(dir.path())
            .consent(Consent::Granted)
            .resolve(tool)
            .map_err(|e| e.to_string())?;
        Ok((dir, path))
    });
    match install {
        Ok((dir, path)) => {
            assert!(path.is_file(), "{path:?}");
            (dir.path(), path)
        }
        Err(e) => panic!(
            "cannot install the pinned {tool} (offline? set CODERIPPER_SKIP_NETWORK_TESTS=1): {e}"
        ),
    }
}
