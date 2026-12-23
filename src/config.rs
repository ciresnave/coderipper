// SPDX-License-Identifier: MIT OR Apache-2.0
//! Configuration layers (`docs/superpowers/plans/2026-10-13-configuration-layers.md`).
//!
//! One file name, `.coderipper.toml`, is read from up to four places and combined, weakest first:
//!
//! 1. built-in defaults;
//! 2. the **wide files**: `/etc/coderipper/coderipper.toml` (dotless), `/etc/coderipper/.coderipper.toml`, `/etc/.coderipper.toml`, then `~/.coderipper.toml` (on Windows
//!    `%ProgramData%\coderipper\`, `%ProgramData%\` and `%USERPROFILE%`). Every file found is read; a later one overrides an
//!    earlier one. They may set everything;
//! 3. the **repository's file**, which may set only [`REPOSITORY_MAY_SET`]: a known key outside that list warns and is
//!    skipped (fail closed: the repository is untrusted input in the hosted service), an unknown key is an error;
//! 4. the environment (`CODERIPPER_CACHE`, ...), which wins over every file;
//! 5. command-line flags, which win over everything.
//!
//! **Limits are the one exception**: the effective value of a `[limits]` key is the *minimum* every layer gave, so a later layer
//! can lower a ceiling and never raise it. CodeRipper reports the ceilings it was given; the process that runs it enforces them
//! (a limit read from a file inside the job's own container is a request, not a boundary).
//!
//! The wide files are read once by the command-line program and installed for the process ([`install`]). A library caller
//! that never calls it sees no wide file at all, so a library run is exactly as hermetic as before.

use crate::allowlist::{
    AllowEntry, BufSettings, CliWaiver, InterfaceEntry, ReachabilitySettings, SkipMemberEntry,
    TrackEntry,
};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The one file name, in every place it is searched.
pub(crate) const FILE_NAME: &str = ".coderipper.toml";
/// The dotless spelling accepted in `/etc/coderipper/` only (a system directory has no reason to hide its file).
#[cfg(any(feature = "cli", test))]
const SYSTEM_FILE_NAME: &str = "coderipper.toml";

#[cfg(feature = "cli")]
/// What a repository's own file may set. Everything else is skipped with a warning. Adding a key here is a deliberate act and a
/// CHANGELOG line: a key wrongly added cannot be taken back.
pub(crate) const REPOSITORY_MAY_SET: &str =
    "[[allow]], [[tracks]], [[internal_library]], [[sibling_repository]], [[interface]], [[skip_member]], [[cli_waiver]], [buf], [reachability], [architecture], [sup016], [perf], [api], [tiers], [ai_assistance], [sup013], [[audited_dependency]], [[isolated_dependency]], [[invariant]] and profile";

/// How findings are written to stdout (`--message-format`, and the key of the same name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
#[serde(rename_all = "kebab-case")]
pub(crate) enum MessageFormat {
    /// Human-readable lines (the default).
    Human,
    /// One JSON object per line, each with a `"reason"`: `coderipper-finding` per finding, then one
    /// `coderipper-summary` with the finding count, the errors and the exit code.
    Json,
    /// One line per finding, `file:line: severity: summary [check id]` (a finding with no place leads with its package), and
    /// nothing else on stdout: no waivers, coverage or summary. Errors and notes stay on stderr.
    Short,
}

/// Which rules run and what is reported (`--profile`, and the key of the same name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Profile {
    /// The five original checks, plus `conflict-marker` (the one rule every profile takes), and the output they have always had (the default).
    Classic,
    /// `classic`, plus the coverage report and the language-neutral rules (SUP-001, SUP-011, DOC-005, DOC-009, WSP-001, lint-suppression, conflict-marker); the
    /// rules of the language modules join it as they arrive.
    Extended,
    /// What a repository's pull-request check takes: the five original checks and every language-neutral rule, but none of the
    /// rules delegated to a tool (no network, no tool to install), judged against a per-rule blocking floor instead of one `--deny`:
    /// a rule that finds a mechanical violation fails the run, an expectation-class rule only reports (see `portfolio_floor`).
    Portfolio,
}

/// The severity at which a finding fails the run, or `none` for never (`--deny`, and the key of the same name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Deny {
    None,
    Info,
    Low,
    Medium,
    High,
    Critical,
}

#[cfg(any(feature = "cli", test))]
/// The limit keys, in the order they are reported.
const LIMIT_NAMES: &[&str] = &[
    "max_runtime_minutes",
    "max_memory_mb",
    "max_disk_mb",
    "max_processes",
];

/// One `.coderipper.toml`, as written. `deny_unknown_fields`: a misspelt key is an error, never a silent absence.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigFile {
    #[serde(rename = "allow", default)]
    pub allow: Vec<AllowEntry>,
    #[serde(default)]
    pub tracks: Vec<TrackEntry>,
    /// `[[internal_library]]`: the dependencies `WSP-003` holds to a version-skew policy (see [`InternalLibrary`]).
    #[serde(default)]
    pub internal_library: Vec<InternalLibrary>,
    /// `[[sibling_repository]]`: the checkouts `WSP-006` looks for copied code in and `WSP-008` compares conventions with (see [`SiblingRepository`]).
    #[serde(default)]
    pub sibling_repository: Vec<SiblingRepository>,
    /// `[[interface]]`: packages that version by their own interface (see [`InterfaceEntry`]).
    #[serde(default)]
    pub interface: Vec<InterfaceEntry>,
    /// `[[skip_member]]`: workspace members this repository does not build (see [`SkipMemberEntry`]).
    #[serde(default)]
    pub skip_member: Vec<SkipMemberEntry>,
    #[serde(default)]
    pub buf: Option<BufSettings>,
    /// `[[cli_waiver]]`: probes of `OPS-011` a binary is not held to (see [`crate::allowlist::CliWaiver`]).
    #[serde(default)]
    pub cli_waiver: Vec<CliWaiver>,
    /// `[reachability] public_api`: declared public API (see [`crate::allowlist::PublicApiEntry`]).
    #[serde(default)]
    pub reachability: Option<ReachabilitySettings>,
    /// `[architecture]`: the components, layers and exceptions the A-class rules judge the code against (see [`crate::architecture`]).
    #[serde(default)]
    pub architecture: Option<crate::architecture::ArchitectureConfig>,
    /// `[rdb008] commented_out_code = true`: also report runs of commented-out code (see [`Rdb008Settings`]).
    #[serde(default)]
    pub rdb008: Option<Rdb008Settings>,
    /// `[mod010] inferred = true`: also report public structs that look invariant-bearing without being declared (see [`Mod010Settings`]).
    #[serde(default)]
    pub mod010: Option<Mod010Settings>,
    /// `[arc005] min_margin`: how much less stable the depended-on component must be before `ARC-005` reports the edge (see [`Arc005Settings`]).
    #[serde(default)]
    pub arc005: Option<Arc005Settings>,
    /// `[mod006]`: the window and thresholds of `MOD-006`, divergent change (see [`Mod006Settings`]).
    #[serde(default)]
    pub mod006: Option<Mod006Settings>,
    /// `[sup016]`: the opt-in per-file licence gate of `SUP-016` (see [`Sup016Settings`]).
    #[serde(default)]
    pub sup016: Option<Sup016Settings>,
    /// `[perf]`: what the performance rules are told about the repository (see [`PerfSettings`]).
    #[serde(default)]
    pub perf: Option<PerfSettings>,
    /// `[api]`: what the API rules are told about the repository (see [`ApiSettings`]).
    #[serde(default)]
    pub api: Option<ApiSettings>,
    /// `[tiers]`: the order of repository tiers and this repository's own, read by `WSP-002` (see [`TierSettings`]).
    #[serde(default)]
    pub tiers: Option<TierSettings>,
    /// `[ai_assistance]`: the trailer key that marks an AI-assisted commit, read by `AIH-007` (see [`AiAssistanceSettings`]).
    #[serde(default)]
    pub ai_assistance: Option<AiAssistanceSettings>,
    /// `[sup013]`: the package directories designated sensitive, read by `SUP-013` (see [`Sup013Settings`]).
    #[serde(default)]
    pub sup013: Option<Sup013Settings>,
    /// `[[audited_dependency]]`: the dependency versions a person has audited, read by `SUP-013` (see [`AuditedDependency`]).
    #[serde(default)]
    pub audited_dependency: Vec<AuditedDependency>,
    /// `[[isolated_dependency]]`: crates whose calls must go through a declared breaker or bulkhead, read by `REL-011` (see [`IsolatedDependency`]).
    #[serde(default)]
    pub isolated_dependency: Vec<IsolatedDependency>,
    /// `[[invariant]]`: the invariants a repository says it has written down and enforced, read by `TYP-008` (see [`Invariant`]).
    #[serde(default)]
    pub invariant: Vec<Invariant>,
    /// `[arc009]`: the base revision and the budget of `ARC-009`, architectural drift (see [`Arc009Settings`]).
    #[serde(default)]
    pub arc009: Option<Arc009Settings>,
    /// `[arc011]`: the window and thresholds of `ARC-011`, signs of a distributed monolith (see [`Arc011Settings`]).
    #[serde(default)]
    pub arc011: Option<Arc011Settings>,
    /// `[mod009] min_hops`: how many struct-to-struct links in a row make a chain worth reporting (see [`Mod009Settings`]).
    #[serde(default)]
    pub mod009: Option<Mod009Settings>,
    /// `[arc004] patterns`: more infrastructure types `ARC-004` looks for in policy signatures (see [`Arc004Settings`]).
    #[serde(default)]
    pub arc004: Option<Arc004Settings>,
    /// A default for `--profile`.
    #[cfg_attr(
        not(any(feature = "cli", test)),
        expect(
            dead_code,
            reason = "parsed so a wrong value is an error in every build; only the command-line program uses it"
        )
    )]
    pub profile: Option<Profile>,
    /// `blocking = [..]`: rules this repository has made blocking under `--profile portfolio` (see `portfolio_floor`), by rule id; every finding of
    /// such a rule at Low or above fails the run. A repository that is clean for a rule flips it here; it never lowers a default floor.
    #[cfg_attr(
        not(any(feature = "cli", test)),
        expect(
            dead_code,
            reason = "parsed so a wrong value is an error in every build; only the command-line program uses it"
        )
    )]
    #[serde(default)]
    pub blocking: Vec<String>,
    /// A default for `--deny`.
    #[cfg_attr(
        not(any(feature = "cli", test)),
        expect(
            dead_code,
            reason = "parsed so a wrong value is an error in every build; only the command-line program uses it"
        )
    )]
    pub deny: Option<Deny>,
    /// A default for `--message-format`.
    #[serde(rename = "message-format")]
    #[cfg_attr(
        not(any(feature = "cli", test)),
        expect(
            dead_code,
            reason = "parsed so a wrong value is an error in every build; only the command-line program uses it"
        )
    )]
    pub message_format: Option<MessageFormat>,
    #[cfg(any(feature = "cli", test))]
    /// A default for `--redact`.
    pub redact: Option<bool>,
    #[cfg(any(feature = "cli", test))]
    /// A default for `--install-tools`.
    #[serde(rename = "install-tools")]
    pub install_tools: Option<bool>,
    #[cfg(any(feature = "cli", test))]
    pub cache: Option<CacheSection>,
    #[cfg(any(feature = "cli", test))]
    pub tools: Option<ToolsSection>,
    #[cfg(any(feature = "cli", test))]
    pub limits: Option<LimitsSection>,
    /// Without the command-line program the keys only it reads are accepted, whatever their value, and not looked at; any other
    /// key is still an error. `tests/config_cli_only_keys.rs` pins both builds.
    #[cfg(not(any(feature = "cli", test)))]
    #[serde(rename = "redact")]
    _redact: Option<toml::Value>,
    #[cfg(not(any(feature = "cli", test)))]
    #[serde(rename = "install-tools")]
    _install_tools: Option<toml::Value>,
    #[cfg(not(any(feature = "cli", test)))]
    #[serde(rename = "cache")]
    _cache: Option<toml::Value>,
    #[cfg(not(any(feature = "cli", test)))]
    #[serde(rename = "tools")]
    _tools: Option<toml::Value>,
    #[cfg(not(any(feature = "cli", test)))]
    #[serde(rename = "limits")]
    _limits: Option<toml::Value>,
}

#[cfg(any(feature = "cli", test))]
/// `[cache]`: what `CODERIPPER_CACHE`, `CODERIPPER_CACHE_DIR`, `CODERIPPER_CACHE_MAX_GB` and `CODERIPPER_CACHE_WAIT_SECS` set.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CacheSection {
    pub enabled: Option<bool>,
    pub dir: Option<String>,
    pub max_gb: Option<f64>,
    pub wait_secs: Option<f64>,
}

#[cfg(any(feature = "cli", test))]
/// `[tools]`: what `CODERIPPER_TOOLS_DIR` sets.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ToolsSection {
    pub dir: Option<String>,
}

#[cfg(any(feature = "cli", test))]
/// `[limits]`: ceilings (see the module documentation).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LimitsSection {
    pub max_runtime_minutes: Option<u64>,
    pub max_memory_mb: Option<u64>,
    pub max_disk_mb: Option<u64>,
    pub max_processes: Option<u64>,
}

#[cfg(any(feature = "cli", test))]
impl LimitsSection {
    fn get(&self, name: &str) -> Option<u64> {
        match name {
            "max_runtime_minutes" => self.max_runtime_minutes,
            "max_memory_mb" => self.max_memory_mb,
            "max_disk_mb" => self.max_disk_mb,
            "max_processes" => self.max_processes,
            _ => None,
        }
    }
}

/// `[rdb008]`: the second half of `RDB-008`, commented-out code, is opt-in. Read from the repository's own file only.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rdb008Settings {
    /// Report runs of three or more commented-out code lines. Off unless set: on the corpus read for the rule, about 63% of what the
    /// heuristic flagged was documentation (layout notation, pseudo-code explaining optimized code).
    #[serde(default)]
    pub commented_out_code: bool,
}

/// `[mod010]`: the inferred half of `MOD-010` (a public struct with a validating-looking constructor and a public field) is opt-in.
/// Read from the repository's own file only.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mod010Settings {
    /// Report the inferred half. Off unless set: on three of our repositories the heuristic flagged 14 types, of which 6 read as guarding an
    /// invariant, 4 as wire-format parsers whose invariant is debatable and 4 as plain data records.
    #[serde(default)]
    pub inferred: bool,
}

/// `[arc005]`: the margin of `ARC-005`. Read from the repository's own file only.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arc005Settings {
    /// The least difference `I(depended-on) - I(dependent)` that is reported, in `(0, 1]`. Default 0.3.
    #[serde(default)]
    pub min_margin: Option<f64>,
}

/// The `[arc005] min_margin` the repository's `.coderipper.toml` text sets, `Ok(None)` when it sets none, an error when the value is not in
/// `(0, 1]` (a margin of 0 would report every edge toward an equally unstable component). A file that does not parse is `Ok(None)` here (the
/// run's own configuration load reports the error).
pub(crate) fn arc005_min_margin(text: &str) -> anyhow::Result<Option<f64>> {
    let Some(m) = ConfigFile::parse(text, Path::new(FILE_NAME))
        .ok()
        .and_then(|f| f.arc005)
        .and_then(|s| s.min_margin)
    else {
        return Ok(None);
    };
    anyhow::ensure!(
        m > 0.0 && m <= 1.0,
        "{FILE_NAME}: [arc005] min_margin = {m} is outside (0, 1]"
    );
    Ok(Some(m))
}

/// One `[[internal_library]]` entry of `WSP-003`: a dependency the repository calls its own. It carries `checkout` with
/// `max_behind`, or `retired`, or all three. Read from the repository's own file only.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InternalLibrary {
    /// The dependency's package name, as `Cargo.lock` writes it.
    pub package: String,
    /// A local checkout of the library's repository, relative to this repository's root; its `v<version>` tags are the releases.
    #[serde(default)]
    pub checkout: Option<String>,
    /// How many releases the version in use may trail the newest.
    #[serde(default)]
    pub max_behind: Option<usize>,
    /// `YYYY-MM-DD`: depending on the library from this date on is a finding.
    #[serde(default)]
    pub retired: Option<String>,
    /// Why the entry is here.
    pub reason: String,
}

/// The `[[internal_library]]` entries of a `.coderipper.toml` text, or an error message when the file does not parse.
pub(crate) fn internal_libraries(text: &str) -> Result<Vec<InternalLibrary>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.internal_library)
        .map_err(|e| e.to_string())
}

/// One `[[sibling_repository]]` entry of `WSP-006` and `WSP-008`. Read from the repository's own file only.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SiblingRepository {
    /// A local checkout of another repository, relative to this repository's root.
    pub checkout: String,
    /// Why the entry is here.
    pub reason: String,
    /// The sibling's tier, one of `[tiers] order` (`WSP-002`; the other rules that read the entry ignore it).
    #[serde(default)]
    pub tier: Option<String>,
}

/// The `[[sibling_repository]]` entries of a `.coderipper.toml` text, or an error message when the file does not parse.
pub(crate) fn sibling_repositories(text: &str) -> Result<Vec<SiblingRepository>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.sibling_repository)
        .map_err(|e| e.to_string())
}

/// The sibling's directory, when it is the root of another repository.
pub(crate) fn sibling_root(
    root: &std::path::Path,
    checkout: &str,
) -> Result<std::path::PathBuf, String> {
    let dir = root.join(checkout);
    // without its own `.git`, git would walk up and list an enclosing repository
    if !dir.join(".git").exists() {
        return Err("it is not the root of a git checkout".into());
    }
    match (dir.canonicalize(), root.canonicalize()) {
        (Ok(a), Ok(b)) if a == b => Err("it is this repository".into()),
        _ => Ok(dir),
    }
}

/// `[sup016]`: the opt-in per-file licence gate of `SUP-016`, the same contract as the portfolio's `spdx_gate.py`: every tracked source file
/// of a stamped extension declares one named licence, and the population the gate reads is itself checked. Read from the repository's own
/// file only. Off unless `gate = true`.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sup016Settings {
    /// Turn the gate on.
    #[serde(default)]
    pub gate: bool,
    /// The one SPDX expression every stamped file must declare (compared without regard to the order of `OR` operands).
    #[serde(default)]
    pub licence: Option<String>,
    /// The extensions that must carry the header, with their dot (`".rs"`), matched without regard to case.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// The fewest stamped files the tree may hold before the gate calls its own query broken (default 20).
    #[serde(default)]
    pub min_files: Option<usize>,
    /// How many lines at the top of a file the header may sit in (default 10).
    #[serde(default)]
    pub header_window: Option<usize>,
    /// Tracked paths whose licence is someone else's decision, each with the reason. An entry matching no tracked file is a finding.
    #[serde(default)]
    pub holdout: std::collections::BTreeMap<String, String>,
    /// Source extensions present and deliberately not stamped, each with the reason. An entry no tracked file has is a finding.
    #[serde(default)]
    pub not_stamped: std::collections::BTreeMap<String, String>,
    /// File-name fragments whose files may contain the word "copyright" (licence texts, changelogs); the built-in list is always kept.
    #[serde(default)]
    pub copyright_expected: Vec<String>,
}

/// The `[sup016]` table of a `.coderipper.toml` text: `Ok(None)` when there is none, an error message when the file does not parse.
pub(crate) fn sup016_settings(text: &str) -> Result<Option<Sup016Settings>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.sup016)
        .map_err(|e| e.to_string())
}

/// `[api]`: a third-party type the repository's public API deliberately names. Read from the repository's own file only.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ApiSettings {
    /// Types of other libraries the public API may name (`API-008`), each with the reason.
    #[serde(default)]
    pub allowed_external: Vec<AllowedExternal>,
}

/// One `[[api.allowed_external]]` entry: a dependency's types that the public API names on purpose.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AllowedExternal {
    /// The dependency's name as in `Cargo.toml` (a hyphen and an underscore are the same).
    #[serde(rename = "crate")]
    pub krate: String,
    /// The type names (the last path segment, `"Value"` for `serde_json::Value`) that are allowed. Never empty: an entry allows
    /// named types, not a whole crate.
    pub types: Vec<String>,
    /// Why the exposure is deliberate. Required, and not blank.
    pub reason: String,
}

/// The `[api]` table of a `.coderipper.toml` text: `Ok(None)` when there is none, an error message when the file does not parse or an
/// entry has no type or a blank reason (an allowance with no reason is not a declaration).
pub(crate) fn api_settings(text: &str) -> Result<Option<ApiSettings>, String> {
    let settings = ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.api)
        .map_err(|e| e.to_string())?;
    if let Some(s) = &settings {
        for e in &s.allowed_external {
            if e.types.is_empty() || e.types.iter().any(|t| t.trim().is_empty()) {
                return Err(format!(
                    "[[api.allowed_external]] for `{}` names no type",
                    e.krate
                ));
            }
            if e.reason.trim().is_empty() {
                return Err(format!(
                    "[[api.allowed_external]] for `{}` has no reason",
                    e.krate
                ));
            }
        }
    }
    Ok(settings)
}

/// `[tiers]`: how the repositories of a portfolio are layered, for `WSP-002`. Read from the repository's own file only.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TierSettings {
    /// This repository's tier, one of `order`.
    #[serde(default)]
    pub own: Option<String>,
    /// The tiers, lowest first: a repository may depend on a repository of its own tier or of one listed before it, never on one listed
    /// after it. Names are compared as written.
    #[serde(default)]
    pub order: Vec<String>,
}

/// The `[tiers]` table of a `.coderipper.toml` text: `Ok(None)` when there is none, an error message when the file does not parse.
pub(crate) fn tier_settings(text: &str) -> Result<Option<TierSettings>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.tiers)
        .map_err(|e| e.to_string())
}

/// `[ai_assistance]`: the commit-message trailer a repository's policy asks every commit on a branch to carry, for `AIH-007`.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AiAssistanceSettings {
    /// The trailer key, for example `Assisted-by` or `Co-Authored-By`. Compared without regard to case; any value satisfies it.
    #[serde(default)]
    pub trailer: Option<String>,
}

/// The `[ai_assistance]` table of a `.coderipper.toml` text: `Ok(None)` when there is none, an error message when the file does not parse.
pub(crate) fn ai_assistance_settings(text: &str) -> Result<Option<AiAssistanceSettings>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.ai_assistance)
        .map_err(|e| e.to_string())
}

/// `[sup013]`: which parts of the repository are designated sensitive, for `SUP-013`. Read from the repository's own file only.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sup013Settings {
    /// Cargo package directories, relative to the repository root (`"."` is the root package): every dependency version these
    /// packages declare needs an `[[audited_dependency]]` entry.
    #[serde(default)]
    pub sensitive: Vec<String>,
}

/// One `[[audited_dependency]]` entry of `SUP-013`: a version of a crate that a person audited. Read from the repository's own file only.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AuditedDependency {
    /// The crate's name (a hyphen and an underscore are the same).
    pub name: String,
    /// The exact version audited, as `Cargo.lock` writes it.
    pub version: String,
    /// Who audited it. An entry with no name does not count: the rule asks for a recorded human audit.
    #[serde(default)]
    pub by: String,
}

/// The `[sup013]` table and the `[[audited_dependency]]` entries of a `.coderipper.toml` text, or an error message when it does not parse.
pub(crate) fn sup013_inputs(
    text: &str,
) -> Result<(Option<Sup013Settings>, Vec<AuditedDependency>), String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| (f.sup013, f.audited_dependency))
        .map_err(|e| e.to_string())
}

/// One `[[isolated_dependency]]` entry of `REL-011`: a shared dependency the specification says must be isolated. Read from the
/// repository's own file only.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IsolatedDependency {
    /// The crate whose use must be isolated (a hyphen and an underscore are the same).
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The declared breaker or bulkhead, as a path (`resilience::guarded`): a file that uses the crate must name its last segment.
    pub through: String,
    /// Tracked files that may use the crate directly: the wrapper that implements the breaker.
    #[serde(default)]
    pub exempt: Vec<String>,
}

/// The `[[isolated_dependency]]` entries of a `.coderipper.toml` text, or an error message when the file does not parse.
pub(crate) fn isolated_dependencies(text: &str) -> Result<Vec<IsolatedDependency>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.isolated_dependency)
        .map_err(|e| e.to_string())
}

/// One `[[invariant]]` entry of `TYP-008`: an invariant that is written down in one place and enforced in another. Read from the
/// repository's own file only.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Invariant {
    /// The invariant's name, as the document and the code say it (matched as written, case included).
    pub name: String,
    /// The tracked file that states it.
    pub written: String,
    /// Tracked Rust files that enforce it: one must name the invariant and hold an assertion or a property test.
    #[serde(default)]
    pub enforced_in: Vec<String>,
}

/// The `[[invariant]]` entries of a `.coderipper.toml` text, or an error message when the file does not parse.
pub(crate) fn invariants(text: &str) -> Result<Vec<Invariant>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.invariant)
        .map_err(|e| e.to_string())
}

/// `[perf]`: read from the repository's own file only.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PerfSettings {
    /// Benchmarks kept outside the package whose code they measure, each as `"<package name>: <tracked path>"` (`PRF-020`).
    #[serde(default)]
    pub benchmarks: Vec<String>,
}

/// The `[perf]` table of a `.coderipper.toml` text: `Ok(None)` when there is none, an error message when the file does not parse.
pub(crate) fn perf_settings(text: &str) -> Result<Option<PerfSettings>, String> {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .map(|f| f.perf)
        .map_err(|e| e.to_string())
}

/// `[mod006]`: the window and thresholds of `MOD-006`. Every key is optional; read from the repository's own file only.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mod006Settings {
    /// How many of the newest non-merge commits to read (default 500).
    pub window: Option<usize>,
    /// The fewest commits a group of changes needs to count as its own group (default 3).
    pub min_commits: Option<usize>,
    /// A commit that touches more files than this is a bulk change (a rename, a format run, a release) and is left out (default 25).
    pub max_files: Option<usize>,
}

/// `[arc009]`: the revision `ARC-009` compares with and its budget. Every key is optional; read from the repository's own file only.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arc009Settings {
    /// The revision to compare with (a tag, a branch or a commit). Left out, the newest `v<version>` tag reachable from `HEAD`.
    pub base: Option<String>,
    /// How much the public surface may grow, in percent of the base's, before it is reported (default 25).
    pub surface_growth_percent: Option<usize>,
    /// The fewest items the surface must also have grown by (default 10).
    pub surface_min_items: Option<usize>,
}

/// The `[arc009]` table of the repository's `.coderipper.toml` text; the defaults when the file does not parse or has no table.
pub(crate) fn arc009_settings(text: &str) -> Arc009Settings {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .ok()
        .and_then(|f| f.arc009)
        .unwrap_or_default()
}

/// `[arc011]`: the window and thresholds of `ARC-011`. Every key is optional; read from the repository's own file only.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arc011Settings {
    /// How many of the newest non-merge commits to read (default 500).
    pub window: Option<usize>,
    /// The fewest commits that must have touched both modules (default 3).
    pub min_commits: Option<usize>,
    /// The share, in percent, of the commits that touched either module that must have touched both (default 60).
    pub min_share_percent: Option<usize>,
    /// A commit that touches more files than this is a bulk change and is left out (default 25).
    pub max_files: Option<usize>,
}

/// The `[arc011]` table of the repository's `.coderipper.toml` text; the defaults when the file does not parse or has no table.
pub(crate) fn arc011_settings(text: &str) -> Arc011Settings {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .ok()
        .and_then(|f| f.arc011)
        .unwrap_or_default()
}

/// The `[mod006]` table of the repository's `.coderipper.toml` text; the defaults when the file does not parse or has no table.
pub(crate) fn mod006_settings(text: &str) -> Mod006Settings {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .ok()
        .and_then(|f| f.mod006)
        .unwrap_or_default()
}

/// `[mod009]`: the depth of `MOD-009`. Read from the repository's own file only.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Mod009Settings {
    /// The fewest struct-to-struct links in a row that are reported, at least 2.
    #[serde(default)]
    pub min_hops: Option<usize>,
}

/// The `[mod009] min_hops` the repository's `.coderipper.toml` text sets, `Ok(None)` when it sets none, an error when the value is below 2 (one
/// hop is any field access). A file that does not parse is `Ok(None)` here (the run's own configuration load reports the error).
pub(crate) fn mod009_min_hops(text: &str) -> anyhow::Result<Option<usize>> {
    let Some(n) = ConfigFile::parse(text, Path::new(FILE_NAME))
        .ok()
        .and_then(|f| f.mod009)
        .and_then(|s| s.min_hops)
    else {
        return Ok(None);
    };
    anyhow::ensure!(
        n >= 2,
        "{FILE_NAME}: [mod009] min_hops = {n} is below 2 (one hop is any field access)"
    );
    Ok(Some(n))
}

/// `[arc004]`: what `ARC-004` treats as infrastructure besides `[architecture.volatile]` and the volatile components. Read from the
/// repository's own file only.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arc004Settings {
    /// An entry with `::` is a path prefix (`sqlx::`, `axum::extract`); an entry without is a type name (`DbConn`), matched against the last
    /// segment of the path a signature names after `use` paths are resolved.
    #[serde(default)]
    pub patterns: Vec<String>,
}

/// The `[arc004] patterns` of the repository's own `.coderipper.toml` (empty when there are none).
pub(crate) fn arc004_patterns(root: &Path) -> anyhow::Result<Vec<String>> {
    Ok(read_file(&root.join(FILE_NAME), false)?
        .and_then(|f| f.arc004)
        .map(|s| s.patterns)
        .unwrap_or_default())
}

/// Whether the repository's `.coderipper.toml` text turns on the inferred half of `MOD-010`. A file that does not parse is `false` here.
pub(crate) fn mod010_inferred(text: &str) -> bool {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .ok()
        .and_then(|f| f.mod010)
        .is_some_and(|s| s.inferred)
}

/// Whether the repository's `.coderipper.toml` text turns on the commented-out-code half of `RDB-008`. A file that does not parse is
/// `false` here (the run's own configuration load reports the error).
pub(crate) fn rdb008_commented_out_code(text: &str) -> bool {
    ConfigFile::parse(text, Path::new(FILE_NAME))
        .ok()
        .and_then(|f| f.rdb008)
        .is_some_and(|s| s.commented_out_code)
}

impl ConfigFile {
    /// Parses `text`, and checks the enumerated values so that a wrong value is an error naming the key and the file.
    pub(crate) fn parse(text: &str, path: &Path) -> anyhow::Result<Self> {
        let file: ConfigFile =
            toml::from_str(text).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        Ok(file)
    }

    #[cfg(any(feature = "cli", test))]
    /// The keys this file sets that a repository's file may not (see [`REPOSITORY_MAY_SET`]), by their written names.
    pub(crate) fn skipped_for_a_repository(&self) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        let mut note = |set: bool, key: &str| {
            if set {
                keys.push(key.to_string());
            }
        };
        note(self.deny.is_some(), "deny");
        note(self.message_format.is_some(), "message-format");
        note(self.redact.is_some(), "redact");
        note(self.install_tools.is_some(), "install-tools");
        if let Some(c) = &self.cache {
            note(c.enabled.is_some(), "cache.enabled");
            note(c.dir.is_some(), "cache.dir");
            note(c.max_gb.is_some(), "cache.max_gb");
            note(c.wait_secs.is_some(), "cache.wait_secs");
        }
        if let Some(t) = &self.tools {
            note(t.dir.is_some(), "tools.dir");
        }
        if let Some(l) = &self.limits {
            for name in LIMIT_NAMES {
                note(l.get(name).is_some(), &format!("limits.{name}"));
            }
        }
        keys
    }
}

/// A file that was read, with where it came from.
#[derive(Debug)]
pub(crate) struct Layer {
    pub path: PathBuf,
    pub file: ConfigFile,
}

/// Reads `path` as a configuration file. `Ok(None)` when it is not there (and `required` is false).
pub(crate) fn read_file(path: &Path, required: bool) -> anyhow::Result<Option<ConfigFile>> {
    match std::fs::read_to_string(path) {
        Ok(text) => ConfigFile::parse(&text, path).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !required => Ok(None),
        Err(e) => Err(anyhow::anyhow!("cannot read {}: {e}", path.display())),
    }
}

#[cfg(any(feature = "cli", test))]
/// The places a wide file is looked for, weakest first. `get` is the environment lookup (tests pass their own).
pub(crate) fn search_paths(get: &dyn Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    let present = |k: &str| get(k).filter(|v| !v.trim().is_empty());
    let mut paths = Vec::new();
    if cfg!(windows) {
        if let Some(base) = present("ProgramData") {
            let base = PathBuf::from(base);
            paths.push(base.join("coderipper").join(FILE_NAME));
            paths.push(base.join(FILE_NAME));
        }
    } else {
        paths.push(PathBuf::from("/etc/coderipper").join(SYSTEM_FILE_NAME));
        paths.push(PathBuf::from("/etc/coderipper").join(FILE_NAME));
        paths.push(PathBuf::from("/etc").join(FILE_NAME));
    }
    if let Some(home) = present("HOME").or_else(|| present("USERPROFILE")) {
        paths.push(PathBuf::from(home).join(FILE_NAME));
    }
    paths
}

#[cfg(any(feature = "cli", test))]
/// Reads the wide files. `explicit` (`--config`) is read in place of the search, and must exist; `no_config` reads none.
pub(crate) fn load_wide(
    get: &dyn Fn(&str) -> Option<String>,
    explicit: Option<&Path>,
    no_config: bool,
) -> anyhow::Result<Vec<Layer>> {
    if no_config {
        return Ok(Vec::new());
    }
    let candidates: Vec<(PathBuf, bool)> = match explicit {
        Some(path) => vec![(path.to_path_buf(), true)],
        None => search_paths(get).into_iter().map(|p| (p, false)).collect(),
    };
    let mut layers: Vec<Layer> = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    for (path, required) in candidates {
        // two spellings of one file (HOME=/etc) are one layer: its entries and its warning are not doubled
        let identity = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if seen.contains(&identity) {
            continue;
        }
        if let Some(file) = read_file(&path, required)? {
            seen.push(identity);
            layers.push(Layer { path, file });
        }
    }
    Ok(layers)
}

static WIDE: OnceLock<Vec<Layer>> = OnceLock::new();

#[cfg(feature = "cli")]
/// Installs the wide files for this process. When some were installed already the first stay: the command-line program calls
/// this once, before anything reads them.
pub(crate) fn install(layers: Vec<Layer>) {
    WIDE.get_or_init(|| layers);
}

/// The wide files of this process, weakest first; none unless the command-line program installed some.
pub(crate) fn wide_layers() -> &'static [Layer] {
    WIDE.get().map_or(&[], Vec::as_slice)
}

#[cfg(any(feature = "cli", test))]
/// One effective ceiling and the file or variable that gave the lowest value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Limit {
    pub name: &'static str,
    pub value: u64,
    pub source: String,
}

#[cfg(any(feature = "cli", test))]
/// The settings the wide files and the environment give, before flags and the repository's file are applied.
#[derive(Debug, Default, Clone)]
pub(crate) struct Settings {
    pub profile: Option<Profile>,
    pub deny: Option<Deny>,
    pub message_format: Option<MessageFormat>,
    pub redact: Option<bool>,
    pub install_tools: Option<bool>,
    pub cache_enabled: Option<bool>,
    pub cache_dir: Option<String>,
    pub cache_max_gb: Option<f64>,
    pub cache_wait_secs: Option<f64>,
    pub tools_dir: Option<String>,
    pub limits: Vec<Limit>,
}

#[cfg(any(feature = "cli", test))]
impl Settings {
    /// Combines `layers`, weakest first: a later layer's value replaces an earlier one's; limits take the minimum.
    pub(crate) fn from_layers(layers: &[Layer]) -> Self {
        let mut s = Settings::default();
        for layer in layers {
            let f = &layer.file;
            let take = |slot: &mut Option<String>, v: &Option<String>| {
                if v.is_some() {
                    slot.clone_from(v);
                }
            };
            s.profile = f.profile.or(s.profile);
            s.deny = f.deny.or(s.deny);
            s.message_format = f.message_format.or(s.message_format);
            if f.redact.is_some() {
                s.redact = f.redact;
            }
            if f.install_tools.is_some() {
                s.install_tools = f.install_tools;
            }
            if let Some(c) = &f.cache {
                if c.enabled.is_some() {
                    s.cache_enabled = c.enabled;
                }
                take(&mut s.cache_dir, &c.dir);
                if c.max_gb.is_some() {
                    s.cache_max_gb = c.max_gb;
                }
                if c.wait_secs.is_some() {
                    s.cache_wait_secs = c.wait_secs;
                }
            }
            if let Some(t) = &f.tools {
                take(&mut s.tools_dir, &t.dir);
            }
            if let Some(l) = &f.limits {
                for name in LIMIT_NAMES {
                    if let Some(v) = l.get(name) {
                        s.lower(name, v, layer.path.display().to_string());
                    }
                }
            }
        }
        s
    }

    /// Takes a ceiling from the environment (`CODERIPPER_MAX_RUNTIME_MINUTES`, ...): it can only lower what the files gave.
    pub(crate) fn apply_env_limits(&mut self, get: &dyn Fn(&str) -> Option<String>) {
        for name in LIMIT_NAMES {
            let var = format!("CODERIPPER_{}", name.to_ascii_uppercase());
            if let Some(v) = get(&var).and_then(|v| v.trim().parse::<u64>().ok()) {
                self.lower(name, v, var);
            }
        }
    }

    fn lower(&mut self, name: &'static str, value: u64, source: String) {
        match self.limits.iter_mut().find(|l| l.name == name) {
            Some(existing) if existing.value <= value => {}
            Some(existing) => {
                existing.value = value;
                existing.source = source;
            }
            None => self.limits.push(Limit {
                name,
                value,
                source,
            }),
        }
    }

    /// What a file gave for an environment variable the program already reads, so that variable's own reader needs no second
    /// code path: the environment is asked first, and this answers when it is silent.
    pub(crate) fn env_default(&self, key: &str) -> Option<String> {
        match key {
            "CODERIPPER_CACHE" => (self.cache_enabled == Some(false)).then(|| "off".to_string()),
            "CODERIPPER_CACHE_DIR" => self.cache_dir.clone(),
            "CODERIPPER_CACHE_MAX_GB" => self.cache_max_gb.map(|v| v.to_string()),
            "CODERIPPER_CACHE_WAIT_SECS" => self.cache_wait_secs.map(|v| v.to_string()),
            "CODERIPPER_TOOLS_DIR" => self.tools_dir.clone(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(path: &str, toml: &str) -> Layer {
        Layer {
            path: PathBuf::from(path),
            file: ConfigFile::parse(toml, Path::new(path)).unwrap(),
        }
    }

    #[test]
    fn a_later_layer_overrides_an_earlier_one_for_a_setting() {
        let s = Settings::from_layers(&[
            layer(
                "/etc/coderipper/.coderipper.toml",
                "deny = \"high\"\nprofile = \"extended\"\n",
            ),
            layer("/home/u/.coderipper.toml", "deny = \"low\"\n"),
        ]);
        assert_eq!(s.deny, Some(Deny::Low));
        assert_eq!(
            s.profile,
            Some(Profile::Extended),
            "a key the later file does not set keeps the earlier value"
        );
    }

    #[test]
    fn a_limit_is_the_minimum_of_every_layer_and_never_raised() {
        let mut s = Settings::from_layers(&[
            layer(
                "/etc/c.toml",
                "[limits]\nmax_runtime_minutes = 30\nmax_memory_mb = 4096\n",
            ),
            layer(
                "/home/u/c.toml",
                "[limits]\nmax_runtime_minutes = 120\nmax_memory_mb = 1024\n",
            ),
        ]);
        let get = |k: &str| match k {
            "CODERIPPER_MAX_RUNTIME_MINUTES" => Some("999".to_string()),
            "CODERIPPER_MAX_MEMORY_MB" => Some("512".to_string()),
            _ => None,
        };
        s.apply_env_limits(&get);
        let limit = |n: &str| s.limits.iter().find(|l| l.name == n).cloned().unwrap();
        assert_eq!(
            limit("max_runtime_minutes").value,
            30,
            "the home file and the environment asked for more"
        );
        assert_eq!(limit("max_runtime_minutes").source, "/etc/c.toml");
        assert_eq!(
            limit("max_memory_mb").value,
            512,
            "the environment may lower it"
        );
        assert_eq!(limit("max_memory_mb").source, "CODERIPPER_MAX_MEMORY_MB");
    }

    #[test]
    fn the_cache_and_tools_keys_stand_in_for_the_variables_they_replace() {
        let s = Settings::from_layers(&[layer(
            "/h/c.toml",
            "[cache]\nenabled = false\ndir = \"/c\"\nmax_gb = 2\nwait_secs = 9\n[tools]\ndir = \"/t\"\n",
        )]);
        assert_eq!(s.env_default("CODERIPPER_CACHE").as_deref(), Some("off"));
        assert_eq!(s.env_default("CODERIPPER_CACHE_DIR").as_deref(), Some("/c"));
        assert_eq!(
            s.env_default("CODERIPPER_CACHE_MAX_GB").as_deref(),
            Some("2")
        );
        assert_eq!(
            s.env_default("CODERIPPER_CACHE_WAIT_SECS").as_deref(),
            Some("9")
        );
        assert_eq!(s.env_default("CODERIPPER_TOOLS_DIR").as_deref(), Some("/t"));
        assert_eq!(s.env_default("HOME"), None);
        let on = Settings::from_layers(&[layer("/h/c.toml", "[cache]\nenabled = true\n")]);
        assert_eq!(
            on.env_default("CODERIPPER_CACHE"),
            None,
            "`enabled = true` is the default: nothing to say"
        );
    }

    #[test]
    fn a_repository_may_not_set_anything_but_its_allowlist() {
        let f = ConfigFile::parse(
            "profile = \"extended\"\ndeny = \"none\"\nredact = false\ninstall-tools = true\nmessage-format = \"json\"\n\
             [cache]\nenabled = false\ndir = \"x\"\nmax_gb = 1\nwait_secs = 1\n[tools]\ndir = \"y\"\n\
             [limits]\nmax_runtime_minutes = 1\nmax_memory_mb = 1\nmax_disk_mb = 1\nmax_processes = 1\n",
            Path::new("r"),
        )
        .unwrap();
        let skipped = f.skipped_for_a_repository();
        assert_eq!(
            skipped,
            [
                "deny",
                "message-format",
                "redact",
                "install-tools",
                "cache.enabled",
                "cache.dir",
                "cache.max_gb",
                "cache.wait_secs",
                "tools.dir",
                "limits.max_runtime_minutes",
                "limits.max_memory_mb",
                "limits.max_disk_mb",
                "limits.max_processes"
            ]
        );
        assert!(
            !skipped.contains(&"profile".to_string()),
            "profile is on the allowlist"
        );
    }

    #[test]
    fn an_unknown_key_or_a_wrong_value_is_an_error_naming_the_file() {
        let e =
            ConfigFile::parse("dney = \"none\"\n", Path::new("/x/.coderipper.toml")).unwrap_err();
        assert!(
            e.to_string().contains("/x/.coderipper.toml") && e.to_string().contains("dney"),
            "{e}"
        );
        let e = ConfigFile::parse("deny = \"sometimes\"\n", Path::new("/x/c.toml")).unwrap_err();
        assert!(
            e.to_string().contains("deny") && e.to_string().contains("/x/c.toml"),
            "{e}"
        );
        assert!(
            ConfigFile::parse("[limits]\nmax_cpus = 1\n", Path::new("c")).is_err(),
            "an unknown limit is an error"
        );
        assert!(ConfigFile::parse("profile = 3\n", Path::new("c")).is_err());
    }

    #[test]
    fn blocking_names_are_read_from_the_file() {
        let f = ConfigFile::parse("blocking = [\"SUP-004\"]\n", Path::new("c")).unwrap();
        assert_eq!(f.blocking, vec!["SUP-004".to_string()]);
        assert!(ConfigFile::parse("blocking = 3\n", Path::new("c")).is_err());
    }

    #[test]
    fn the_search_order_is_wide_first_and_home_last() {
        let get = |k: &str| match k {
            "HOME" => Some("/home/u".to_string()),
            "ProgramData" => Some("/pd".to_string()),
            _ => None,
        };
        let paths = search_paths(&get);
        assert_eq!(
            paths.last().unwrap(),
            &PathBuf::from("/home/u").join(FILE_NAME)
        );
        if cfg!(windows) {
            assert_eq!(paths.len(), 3);
        } else {
            assert_eq!(paths.len(), 4);
            assert_eq!(
                paths[0],
                PathBuf::from("/etc/coderipper").join(SYSTEM_FILE_NAME)
            );
            assert_eq!(paths[1], PathBuf::from("/etc/coderipper").join(FILE_NAME));
            assert_eq!(paths[2], PathBuf::from("/etc").join(FILE_NAME));
        }
    }

    #[test]
    fn no_config_reads_nothing_and_config_replaces_the_search() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().to_path_buf();
        std::fs::write(home.join(FILE_NAME), "deny = \"low\"\n").unwrap();
        let h = home.display().to_string();
        let get = move |k: &str| (k == "HOME").then(|| h.clone());
        assert_eq!(load_wide(&get, None, false).unwrap().len(), 1);
        assert!(load_wide(&get, None, true).unwrap().is_empty());
        let other = home.join("other.toml");
        std::fs::write(&other, "deny = \"high\"\n").unwrap();
        let layers = load_wide(&get, Some(&other), false).unwrap();
        assert_eq!(layers.len(), 1);
        assert_eq!(layers[0].file.deny, Some(Deny::High));
        assert!(load_wide(&get, Some(&home.join("absent.toml")), false).is_err());
    }
}
