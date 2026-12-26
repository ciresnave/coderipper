// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command-line program, shared by the `coderipper` and `cargo-coderipper` binaries. Not part of the library API.

use crate::check::{CheckContext, Tier};
use crate::config::{Deny, MessageFormat, Profile};
use crate::finding::Severity;
use clap::{Parser, Subcommand, ValueEnum};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

// Exit codes (a promise to CI, documented in the README):
const EXIT_CLEAN: u8 = 0; // every check ran and no finding is at or above `--deny` (default `info`: no finding at all; `none`: any run that finished)
const EXIT_FINDINGS: u8 = 1; // a finding at or above `--deny`, and no `[[allow]]` entry waives it
const EXIT_USAGE: u8 = 2; // bad arguments (clap exits 2 itself) or a project path that cannot be read
const EXIT_COULD_NOT_RUN: u8 = 3; // a check could not run, so part of the audit did not happen

/// The invocation was wrong (exit 2), as opposed to the audit failing (exit 3).
#[derive(Debug)]
struct UsageError(String);

impl std::fmt::Display for UsageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for UsageError {}

impl Profile {
    fn lib(self) -> crate::Profile {
        match self {
            Profile::Classic => crate::Profile::Classic,
            Profile::Extended => crate::Profile::Extended,
            Profile::Portfolio => crate::Profile::Portfolio,
        }
    }
}

/// `--coverage`'s values: how much of the gap list to print.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CoverageMode {
    /// Counts only (the default for `--coverage` alone).
    Summary,
    /// Counts and the ids of every rule not yet covered.
    Full,
}

impl Deny {
    /// The lowest severity that fails the run; `None` when nothing does.
    fn severity(self) -> Option<Severity> {
        match self {
            Deny::None => None,
            Deny::Info => Some(Severity::Info),
            Deny::Low => Some(Severity::Low),
            Deny::Medium => Some(Severity::Medium),
            Deny::High => Some(Severity::High),
            Deny::Critical => Some(Severity::Critical),
        }
    }
}

#[derive(Parser)]
#[command(
    name = "coderipper",
    version,
    about = "Audits a project for what compilers and linters do not report; run it next to cargo clippy."
)]
struct Cli {
    /// Read exactly this configuration file in place of the system and user files (`/etc/coderipper/.coderipper.toml`,
    /// `/etc/.coderipper.toml`, `~/.coderipper.toml`). It must exist. The repository's own file is read as always.
    /// The variable `CODERIPPER_CONFIG` does the same, and `--no-config` outranks it.
    #[arg(long, global = true, value_name = "PATH")]
    config: Option<PathBuf>,
    /// Read none of the system and user configuration files, so the result does not depend on this machine. The repository's
    /// own `.coderipper.toml` is still read.
    /// The variable `CODERIPPER_NO_CONFIG` (`1`, `true`, `yes` or `on`) does the same.
    #[arg(long, global = true)]
    no_config: bool,
    #[command(subcommand)]
    command: Command,
}

/// What the configuration layers gave this process, and which of the three options that have a built-in default were written on
/// the command line (a flag the user typed outranks every file; a default that was merely there does not).
struct Conf {
    settings: crate::config::Settings,
    given: Given,
}

#[derive(Clone, Copy, Default)]
struct Given {
    deny: bool,
    profile: bool,
    message_format: bool,
}

impl Conf {
    /// The environment variable `key`, else what a configuration file gave for it: the environment always wins.
    fn lookup(&self, key: &str) -> Option<String> {
        std::env::var(key)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .or_else(|| self.settings.env_default(key))
    }

    fn deny(&self, flag: Deny) -> Deny {
        match (self.settings.deny, self.given.deny) {
            (Some(file), false) => file,
            _ => flag,
        }
    }

    fn message_format(&self, flag: MessageFormat) -> MessageFormat {
        match (self.settings.message_format, self.given.message_format) {
            (Some(file), false) => file,
            _ => flag,
        }
    }

    /// `--profile`, else the repository's `profile`, else a wide file's, else the built-in default.
    fn profile(&self, flag: Profile, repository: Option<Profile>) -> Profile {
        if self.given.profile {
            return flag;
        }
        repository.or(self.settings.profile).unwrap_or(flag)
    }

    fn redact(&self, flag: bool) -> bool {
        flag || self.settings.redact == Some(true)
    }

    fn install_tools(&self, flag: bool) -> bool {
        flag || self.settings.install_tools == Some(true)
    }
}

/// What the three run subcommands (`fast`, `sweep`, `check`) share.
#[derive(clap::Args, Clone)]
struct RunOpts {
    /// Project to check. Defaults to the current directory. `reachability`, `unused-return-values` and `unused-parameters`
    /// analyse the committed tree (`HEAD`) in a throwaway worktree: uncommitted changes (tracked or untracked) are not analysed by
    /// them, and the run says so when there are any; `WSP-010` and API-006 read the working tree.
    #[arg(long)]
    project: Option<PathBuf>,
    /// As `cargo --manifest-path`: the `Cargo.toml` of the project to check, in place of `--project` (the directory that holds it).
    #[arg(long, value_name = "PATH", conflicts_with_all = ["project", "scope"])]
    manifest_path: Option<PathBuf>,
    /// Run over every repository listed in FILE instead of one project: one path per line (`#` starts a comment, blank lines are
    /// ignored; a relative path is read from the directory of FILE). Each repository is analysed on its own, under its own
    /// `.coderipper.toml`, exactly as `--project` would; the output is grouped by repository with a marker line before each, a
    /// repository that cannot be read is reported and the others still run, and the exit code is the worst of them (3 over 1 over 0).
    #[arg(long, value_name = "FILE", conflicts_with = "project")]
    scope: Option<PathBuf>,
    /// Check every member of the cargo workspace containing the project, not just the project.
    #[arg(long)]
    workspace: bool,
    /// As `cargo -p`: check only the workspace member with this package name (repeatable); implies `--workspace`. The checks
    /// that judge the repository as a whole (CI protection, say) do not run, and a name that is no member is a usage error.
    #[arg(
        short = 'p',
        long = "package",
        value_name = "NAME",
        conflicts_with = "workspace"
    )]
    package: Vec<String>,
    /// Root of the portfolio, for checks that read sibling projects. Defaults to the parent of `project`.
    #[arg(long)]
    portfolio_root: Option<PathBuf>,
    /// Cargo features to enable when a check builds the crate, comma-separated (repeatable), as `cargo build --features`.
    /// A target whose `required-features` are not enabled is not built and so is not checked; the run says which.
    #[arg(long, value_delimiter = ',')]
    features: Vec<String>,
    /// Enable every cargo feature when a check builds the crate, as `cargo build --all-features`.
    #[arg(long)]
    all_features: bool,
    /// Do not enable the default cargo features when a check builds the crate, as `cargo build --no-default-features`.
    #[arg(long)]
    no_default_features: bool,
    /// Exit 1 when a finding is at least this severe and no `[[allow]]` entry waives it. The default is `info`: any finding
    /// fails the run. `--deny medium` lets Low and Info findings through; `--deny none` never fails on a finding.
    #[arg(long, value_enum, default_value = "info")]
    deny: Deny,
    /// How to write findings to stdout: `human` (default) or `json` (one object per line, like cargo's own
    /// `--message-format json`).
    #[arg(long, value_enum, default_value = "human")]
    message_format: MessageFormat,
    /// Which rules run and what is reported: `extended` (default: every rule, with the coverage report), `classic` (the five original
    /// checks, output unchanged) or `portfolio` (what a pull-request check takes). A rule CodeRipper has not built yet is "not yet implemented": it is reported, never a finding, and
    /// it never fails a run.
    #[arg(long, value_enum, default_value = "extended")]
    profile: Profile,
    /// Print the coverage report even under the `classic` profile. `--coverage=full` also lists every rule not yet covered.
    #[arg(
        long,
        value_enum,
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "summary"
    )]
    coverage: Option<CoverageMode>,
    /// Also print per-rule counts for the run: findings, waivers and declarations (`public_api`, `public_api_crates`), and the opt-outs
    /// they add up to, so a sweep can be tracked from one line per rule. Human: a block after the findings. JSON: a
    /// `coderipper-rule-summary` line before the `coderipper-summary` line. It changes no exit code.
    #[arg(long)]
    summary: bool,
    /// Brief mode: print only the `N` most severe findings (then the most confident, then in report order) and say how many were left out
    /// and at which severities. Human and `short` output end with one `coderipper: N more finding(s) not shown` line; JSON keeps `N`
    /// `coderipper-finding` lines and adds `findings_omitted` to the `coderipper-summary` line, whose `findings` stays the full count.
    /// It changes no exit code, and waived findings are listed as before.
    #[arg(long, value_name = "N")]
    top: Option<usize>,
    /// Say that the tools the delegated rules need (`--profile extended`: gitleaks for SEC-002, osv-scanner for SUP-002 and SEC-006, lychee for DOC-010, zizmor for SUP-008, checkov for SEC-009, cargo-semver-checks for API-001, squawk for API-007, buf for API-006, cargo-deny for SUP-003) may be downloaded into the tool
    /// cache when they are not there. Without it nothing is downloaded or written, in CI or anywhere else, and a rule whose tool is
    /// missing is reported as not run (a gap; it never fails the run).
    #[arg(long)]
    install_tools: bool,
    /// A tools lock to use instead of the one built into this binary.
    #[arg(long)]
    tools_lock: Option<PathBuf>,
    /// Remove known secret shapes (URL passwords, `KEY=value` for token/secret/password keys, `Authorization` headers, well-known
    /// token prefixes, private-key blocks) from what builds and tools wrote and this run prints, and withhold a failed build
    /// script's own output and the stderr of a tool or module that crashed. Off by default: on your own machine that output is
    /// yours. It removes known shapes only; it does not promise that no secret remains, and a compiler message that quotes your
    /// source is shown with its known shapes removed, not withheld.
    #[arg(long)]
    redact: bool,
    /// Do not run a built-in check, and say why: `--skip-rule ID=WHY` (repeatable; `ID` is a check such as
    /// `ci-protection-presence`, not a rule of `--profile extended`). The run prints the reason as a note. For a check that cannot
    /// run where the run is (it needs repository-admin read, say), with the place it does run named in `WHY`; not a way to
    /// silence a finding, which is an `[[allow]]` entry.
    #[arg(long = "skip-rule", value_name = "ID=WHY")]
    skip_rule: Vec<String>,
    /// An opt-in floor on COVERAGE, the share of the catalog CodeRipper can check (not the share of rules that passed): the run
    /// exits 1 when the covered percentage of any language it reports is below `PCT` (0 to 100), and prints which. Turns the
    /// coverage report on. A language found in the repository that no module checks is measured by the language-neutral rules alone. Without it a
    /// known gap never fails a run. A check error (exit 3) or a finding (exit 1) is reported as before.
    #[arg(long, value_name = "PCT", value_parser = parse_percent)]
    min_coverage: Option<f64>,
}

fn parse_percent(s: &str) -> Result<f64, String> {
    match s.trim().parse::<f64>() {
        Ok(p) if (0.0..=100.0).contains(&p) => Ok(p),
        _ => Err(format!("`{s}` is not a percentage from 0 to 100")),
    }
}

#[derive(Subcommand)]
enum Command {
    /// Run every fast-tier check (local-only: no registry or GitHub API calls). Meant for CI and
    /// on-demand use next to `cargo clippy`.
    Fast {
        #[command(flatten)]
        opts: RunOpts,
    },
    /// Run every check, including network-required ones (registries, GitHub API). Meant for a
    /// periodic or PM-triggered pass, not a per-PR gate.
    Sweep {
        #[command(flatten)]
        opts: RunOpts,
    },
    /// Run exactly one check by id, at any tier.
    Check {
        /// The id of the check (see the list in the README), e.g. `reachability`.
        id: String,
        #[command(flatten)]
        opts: RunOpts,
    },
    /// Run a module's conformance fixtures: which of its claims to cover a rule are earned by a seeded defect and a clean
    /// twin. Exits 1 when a fixture contradicts a claim, 3 when a rule could not run. Meant for a module's own CI.
    /// Fixtures are code that runs (the checks build them): use only fixtures you trust.
    Conformance {
        /// The module to judge: the built-in `rust` module (the default), `typescript` (its fixtures are in
        /// `conformance-typescript`: pass `--fixtures`), `neutral` (the language-neutral rules) or `delegated` (the rules run by
        /// installed tools).
        #[arg(long, default_value = "rust")]
        module: String,
        /// Judge only this rule.
        #[arg(long)]
        rule: Option<String>,
        /// The directory of fixtures: `<rule>/defective` and `<rule>/clean`, each with an `expect.toml`. Relative to the current
        /// directory, so run it from a source checkout (an installed binary does not carry the fixtures).
        #[arg(long, default_value = "conformance")]
        fixtures: PathBuf,
        /// Allow fixtures that need the network to run.
        #[arg(long)]
        network: bool,
        /// Say that the tool a delegated rule runs may be downloaded when it is not installed (without it that rule is unproven).
        #[arg(long)]
        install_tools: bool,
        /// A tools lock to use instead of the one built into this binary.
        #[arg(long)]
        tools_lock: Option<PathBuf>,
        /// Exit 1 unless every judged rule is proven (a claim with no fixture, or one that needs the network without
        /// `--network`, is then a failure instead of a note).
        #[arg(long)]
        require_proven: bool,
        /// How to write the verdicts to stdout: `human` (default) or `json` (one `coderipper-conformance` object per rule).
        #[arg(long, value_enum, default_value = "human")]
        message_format: MessageFormat,
        /// Remove known secret shapes from what builds and tools wrote and the reasons print, as `--redact` does for `check`.
        /// Off by default; it removes known shapes only and changes no verdict and no exit code.
        #[arg(long)]
        redact: bool,
    },
    /// Inspect or trim the build cache (the persistent target directory the checks build in).
    Cache {
        #[command(subcommand)]
        action: CacheAction,
    },
    /// The external tools CodeRipper may install for delegated rules: what is pinned, and installing it (only with your say-so).
    Tools {
        #[command(subcommand)]
        action: ToolsAction,
    },
    /// Run as an HTTP server (not implemented; planned for a hosted instance). Hidden from `--help`.
    #[command(hide = true)]
    Serve {
        #[arg(long, default_value = "8080")]
        port: u16,
    },
}

#[derive(Subcommand)]
enum CacheAction {
    /// List the cache's repository directories with their sizes.
    Status,
    /// Delete least-recently-used repository directories until the cache fits (default: the configured cap).
    Prune {
        /// Cap in GB for this run, instead of `CODERIPPER_CACHE_MAX_GB` (20).
        #[arg(long)]
        max_gb: Option<f64>,
    },
}

#[derive(Subcommand)]
enum ToolsAction {
    /// The ledger: every pinned tool with its version, licence, source and whether it is installed. Installs nothing.
    List {
        /// A tools lock to use instead of the one built into this binary.
        #[arg(long)]
        tools_lock: Option<PathBuf>,
    },
    /// Install pinned tools into the isolated tool cache. Needs `--install-tools`: CodeRipper installs nothing without it.
    Install {
        /// The tools to install; none means every tool the lock has for this platform.
        names: Vec<String>,
        /// Say that installing is allowed. Without it nothing is downloaded or written, in CI or anywhere else.
        #[arg(long)]
        install_tools: bool,
        /// A tools lock to use instead of the one built into this binary.
        #[arg(long)]
        tools_lock: Option<PathBuf>,
    },
}

/// Runs the CLI over `args` (the first is the program name, as in `std::env::args_os`) and returns its exit code.
pub fn run(args: Vec<OsString>) -> ExitCode {
    run_named("coderipper", args)
}

/// [`run`], with `bin_name` as the name the usage line shows (`cargo coderipper` for the cargo subcommand).
fn run_named(bin_name: &str, args: Vec<OsString>) -> ExitCode {
    let matches = <Cli as clap::CommandFactory>::command()
        .bin_name(bin_name)
        .get_matches_from(args);
    let cli = match <Cli as clap::FromArgMatches>::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => e.exit(),
    };
    let on_command_line = |m: &clap::ArgMatches, id: &str| {
        m.try_contains_id(id).unwrap_or(false)
            && m.value_source(id) == Some(clap::parser::ValueSource::CommandLine)
    };
    if on_command_line(&matches, "config") && on_command_line(&matches, "no_config") {
        eprintln!("coderipper: --config and --no-config cannot be used together");
        return ExitCode::from(EXIT_USAGE);
    }
    let sub = matches.subcommand().map(|(_, m)| m);
    let given = Given {
        deny: sub.is_some_and(|m| on_command_line(m, "deny")),
        profile: sub.is_some_and(|m| on_command_line(m, "profile")),
        message_format: sub.is_some_and(|m| on_command_line(m, "message_format")),
    };
    // The wide files, read once. A file that cannot be read or parsed stops the run: a result must never come from settings the
    // reader cannot see.
    let environment = |k: &str| std::env::var(k).ok();
    let no_config = cli.no_config
        || environment("CODERIPPER_NO_CONFIG").is_some_and(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        });
    let config_path = cli.config.clone().or_else(|| {
        environment("CODERIPPER_CONFIG")
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
    });
    let layers = match crate::config::load_wide(&environment, config_path.as_deref(), no_config) {
        Ok(layers) => layers,
        Err(e) => {
            eprintln!("coderipper: {e:#}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let mut settings = crate::config::Settings::from_layers(&layers);
    settings.apply_env_limits(&environment);
    report_wide_configuration(&layers, &settings);
    start_runtime_watchdog(&settings);
    crate::config::install(layers);
    let conf = Conf { settings, given };
    let from_env = crate::build_cache::config_from_env(&|k| conf.lookup(k));
    if let Some(config) = from_env.clone() {
        // `false`: a library caller in this process configured the cache first, and that configuration stays.
        if !crate::build_cache::set_cache_config(config) {
            eprintln!("coderipper: the build cache was already configured in this process; keeping that configuration");
        }
    }

    let result = dispatch(cli, from_env, &conf);
    // What the builds did, once, whichever way the run ended.
    if let Some(text) = crate::build_cache::render_stats(&crate::build_cache::take_stats()) {
        eprintln!("{}", crate::redact::scrub(&text));
    }
    if let Some(text) = crate::result_cache::take_stats_line() {
        eprintln!("{text}");
    }
    ExitCode::from(match result {
        Ok(code) => code,
        Err(e) => {
            // A fixture's own text can reach an error (a `toml` parse error quotes the line); a no-op unless `--redact`.
            eprintln!("coderipper: {}", crate::redact::scrub(&format!("{e:#}")));
            if e.is::<UsageError>() {
                EXIT_USAGE
            } else {
                EXIT_COULD_NOT_RUN
            }
        }
    })
}

/// Enforces `max_runtime_minutes` for the whole process: when the ceiling passes, the run stops with exit 3 (a check could not run).
fn start_runtime_watchdog(settings: &crate::config::Settings) {
    let Some(limit) = settings
        .limits
        .iter()
        .find(|l| l.name == "max_runtime_minutes")
    else {
        return;
    };
    let (minutes, source) = (limit.value, limit.source.clone());
    spawn_watchdog(
        std::time::Duration::from_secs(minutes.saturating_mul(60)),
        move || {
            eprintln!(
            "coderipper: stopped: the run passed max_runtime_minutes = {minutes} (from {source}); part of the audit did not happen"
        );
            std::process::exit(i32::from(EXIT_COULD_NOT_RUN));
        },
    );
}

fn spawn_watchdog(after: std::time::Duration, on_expire: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        std::thread::sleep(after);
        on_expire();
    });
}

/// Says, once and on stderr, which wide files were read, the ceilings in force and (one warning per file) the waivers a wide
/// file holds: those belong in each repository, where they are reviewed with the code, and they are applied anyway.
fn report_wide_configuration(layers: &[crate::config::Layer], settings: &crate::config::Settings) {
    if layers.is_empty() {
        return;
    }
    let files: Vec<String> = layers
        .iter()
        .map(|l| l.path.display().to_string())
        .collect();
    eprintln!("coderipper: configuration: {}", files.join(", "));
    for layer in layers {
        let n = layer.file.allow.len();
        if n > 0 {
            let noun = if n == 1 { "entry" } else { "entries" };
            eprintln!(
                "coderipper: warning: {} holds {n} [[allow]] {noun}; waivers belong in each repository's .coderipper.toml, where they are reviewed with the code. Applied anyway: a finding waived here is printed with this file's name.",
                layer.path.display()
            );
        }
        let p = layer
            .file
            .reachability
            .as_ref()
            .map_or(0, |r| r.public_api.len() + r.public_api_crates.len());
        if p > 0 {
            let noun = if p == 1 { "entry" } else { "entries" };
            eprintln!(
                "coderipper: warning: {} holds {p} [reachability] public_api {noun}; what a project declares public belongs in that project's .coderipper.toml, where it is reviewed with the code. Applied anyway: an item declared here is printed with this file's name.",
                layer.path.display()
            );
        }
    }
    for limit in &settings.limits {
        eprintln!(
            "coderipper: configuration: {} = {} (from {}; CodeRipper stops the run at max_runtime_minutes; the process that runs it enforces the rest)",
            limit.name, limit.value, limit.source
        );
    }
}

fn tools_command(action: ToolsAction, conf: &Conf) -> anyhow::Result<u8> {
    use crate::tools::{
        current_platform, tools_dir_from_env, Consent, DefaultFetcher, ToolCache, ToolError,
        ToolStatus, ToolsLock,
    };
    let (lock_path, names, install) = match action {
        ToolsAction::List { tools_lock } => (tools_lock, Vec::new(), None),
        ToolsAction::Install {
            names,
            install_tools,
            tools_lock,
        } => (tools_lock, names, Some(conf.install_tools(install_tools))),
    };
    let lock = match &lock_path {
        Some(path) => ToolsLock::parse(&std::fs::read_to_string(path).map_err(|e| {
            anyhow::anyhow!("tools_lock_invalid: cannot read {}: {e}", path.display())
        })?)?,
        None => ToolsLock::embedded(),
    };
    let root = tools_dir_from_env(&|k| conf.lookup(k)).ok_or_else(|| {
        anyhow::anyhow!("no tools directory could be derived; set CODERIPPER_TOOLS_DIR")
    })?;
    let cache = ToolCache::new(root);
    let platform = current_platform();
    let Some(install_tools) = install else {
        println!("tool cache: {}", cache.root().display());
        if lock.entries().is_empty() {
            println!("no tools are pinned yet (the delegated rules add theirs as they land)");
        }
        for entry in lock.entries() {
            let status = if entry.platform != platform {
                "other platform"
            } else {
                match cache.status(entry) {
                    ToolStatus::Installed => "installed",
                    ToolStatus::NotInstalled => "not installed",
                    ToolStatus::Corrupt => "corrupt (checksum differs from the lock)",
                }
            };
            println!(
                "{} {}  {}  {}  {}  {}",
                entry.name, entry.version, entry.platform, entry.licence, status, entry.source
            );
        }
        return Ok(EXIT_CLEAN);
    };
    let names: Vec<String> = if names.is_empty() {
        lock.entries()
            .iter()
            .filter(|e| e.platform == platform)
            .map(|e| e.name.clone())
            .collect()
    } else {
        names
    };
    if names.is_empty() {
        println!("nothing to install: the lock has no tools for {platform}");
    }
    // A name the lock does not have is a typo in the command line, not a tool that could not be had: check them all before
    // installing any, so a typo beside a valid name installs nothing.
    if let Some(unknown) = names.iter().find(|n| !lock.knows(n)) {
        return Err(
            UsageError(crate::tools::ToolError::Missing(unknown.clone()).to_string()).into(),
        );
    }
    let consent = if install_tools {
        Consent::Granted
    } else {
        Consent::NotGiven
    };
    for name in names {
        let path = cache
            .ensure(&lock, &name, &platform, consent, &DefaultFetcher)
            .map_err(|e| match (&lock_path, &e) {
                // The printed command must work: it has to name the same lock.
                (Some(lock), ToolError::ConsentNotGiven { .. }) => {
                    anyhow::anyhow!("{e} --tools-lock {}", lock.display())
                }
                _ => anyhow::Error::from(e),
            })?;
        let version = lock
            .for_platform(&name, &platform)
            .map_or("", |e| e.version.as_str());
        println!("{name} {version} at {}", path.display());
    }
    Ok(EXIT_CLEAN)
}

fn cache_command(
    action: CacheAction,
    config: Option<crate::build_cache::CacheConfig>,
) -> anyhow::Result<u8> {
    use crate::build_cache::{prune_to_cap, status};
    let config = config.ok_or_else(|| {
        anyhow::anyhow!(
            "the build cache is off (CODERIPPER_CACHE=off, or no cache directory could be derived)"
        )
    })?;
    match action {
        CacheAction::Status => {
            let dirs = status(&config.root)?;
            if dirs.is_empty() {
                println!("(empty)");
            }
            for dir in dirs {
                let ago = std::time::SystemTime::now()
                    .duration_since(dir.last_used)
                    .map_or(0, |d| d.as_secs());
                println!(
                    "{} bytes  last used {ago}s ago  {}",
                    dir.bytes,
                    dir.path.display()
                );
            }
        }
        CacheAction::Prune { max_gb } => {
            let cap = max_gb.map_or(config.max_bytes, |gb| (gb * (1u64 << 30) as f64) as u64);
            let removed = prune_to_cap(&config.root, cap, None)?;
            println!("removed {} directories", removed.len());
        }
    }
    Ok(EXIT_CLEAN)
}

/// The tools the delegated rules may use: the lock (the built-in one, or `--tools-lock`), the environment's tools directory, and
/// consent to install only when `--install-tools` was passed.
fn tool_env(
    install_tools: bool,
    lock_path: Option<&Path>,
    conf: &Conf,
) -> anyhow::Result<crate::tools::ToolEnv> {
    use crate::tools::{Consent, ToolEnv, ToolsLock};
    let mut env = ToolEnv::from_environment().consent(if conf.install_tools(install_tools) {
        Consent::Granted
    } else {
        Consent::NotGiven
    });
    // the tools directory a wide file named, when the environment did not
    if let Some(dir) = crate::tools::tools_dir_from_env(&|k| conf.lookup(k)) {
        env = env.cache_root(dir);
    }
    if let Some(path) = lock_path {
        let text = std::fs::read_to_string(path).map_err(|e| {
            UsageError(format!(
                "tools_lock_invalid: cannot read {}: {e}",
                path.display()
            ))
        })?;
        env = env.lock(ToolsLock::parse(&text)?);
    }
    Ok(env)
}

fn conformance_command(
    module: &str,
    rule: Option<String>,
    fixtures: PathBuf,
    network: bool,
    tools: crate::tools::ToolEnv,
    require_proven: bool,
    message_format: MessageFormat,
) -> anyhow::Result<u8> {
    use crate::conformance::{run, Options, Verdict};
    if !matches!(
        module,
        "rust" | "typescript" | "python" | "neutral" | "delegated"
    ) {
        return Err(UsageError(format!(
            "no module named \"{module}\"; the built-in modules are \"rust\", \"typescript\", \"python\", \"neutral\" and \"delegated\""
        ))
        .into());
    }
    let checks = crate::registered_checks();
    let known: Vec<&str> = match module {
        "neutral" => crate::module::neutral_rule_ids(),
        "delegated" => crate::module::delegated_rule_ids(),
        "typescript" => crate::module::typescript_rule_ids(),
        "python" => crate::module::python_rule_ids(),
        _ => checks.iter().map(|c| c.id()).collect(),
    };
    if let Some(wanted) = &rule {
        if !known.contains(&wanted.as_str()) {
            return Err(UsageError(format!(
                "the module claims no rule \"{wanted}\"; it claims: {}",
                known.join(", ")
            ))
            .into());
        }
    }
    if !fixtures.is_dir() {
        return Err(UsageError(format!(
            "the fixtures directory {} does not exist; run this from a source checkout of the module, or pass --fixtures",
            fixtures.display()
        ))
        .into());
    }
    let rust = crate::module::RustModule::new(&checks);
    let neutral = crate::module::NeutralModule::new();
    let delegated = crate::module::DelegatedModule::new(tools);
    let typescript = crate::module::TypeScriptModule::new();
    let python = crate::module::PythonModule::new();
    let module: &dyn crate::module::Module = match module {
        "typescript" => &typescript,
        "python" => &python,
        "neutral" => &neutral,
        "delegated" => &delegated,
        _ => &rust,
    };
    let mut options = Options::new(fixtures).network(network);
    if let Some(rule) = rule {
        options = options.rule(rule);
    }
    let result = run(module, &options)?;
    let mut failed = result.any_failed();
    let errored = result.any_errored();
    for proof in &result.rules {
        let (word, notes): (&str, Vec<String>) = match &proof.verdict {
            Verdict::Proven => ("proven", Vec::new()),
            Verdict::Failed(reasons) => ("FAILED", reasons.clone()),
            Verdict::Errored(problems) => ("ERROR", problems.clone()),
            Verdict::Unproven(why) => ("unproven", vec![why.clone()]),
            Verdict::NoFixture => ("no fixture", Vec::new()),
        };
        if require_proven && proof.verdict != Verdict::Proven {
            failed = true;
        }
        // A reason can carry what a fixture's build or tool wrote; most are already cleaned where they were made, and this is
        // the last place a reason passes (a no-op unless `--redact`).
        let notes: Vec<String> = notes.iter().map(|n| crate::redact::scrub(n)).collect();
        match message_format {
            MessageFormat::Human | MessageFormat::Short => {
                println!("{}: {word}", proof.rule);
                for note in notes {
                    println!("  {note}");
                }
            }
            MessageFormat::Json => println!(
                "{}",
                serde_json::json!({
                    "reason": "coderipper-conformance",
                    "rule": proof.rule,
                    "verdict": match &proof.verdict {
                        Verdict::Proven => "proven",
                        Verdict::Failed(_) => "failed",
                        Verdict::Errored(_) => "error",
                        Verdict::Unproven(_) => "unproven",
                        Verdict::NoFixture => "no-fixture",
                    },
                    "notes": notes,
                })
            ),
        }
    }
    // A rule that could not run outranks a contradiction, as an error outranks a finding in a normal run.
    Ok(if errored {
        EXIT_COULD_NOT_RUN
    } else if failed {
        EXIT_FINDINGS
    } else {
        EXIT_CLEAN
    })
}

/// A run: what `fast`, `sweep` and `check` each add to the shared options.
struct RunArgs {
    opts: RunOpts,
    tier: Tier,
    only_check_id: Option<String>,
}

fn dispatch(
    cli: Cli,
    cache_config: Option<crate::build_cache::CacheConfig>,
    conf: &Conf,
) -> anyhow::Result<u8> {
    match cli.command {
        Command::Fast { opts } => run_scoped(Tier::Fast, None, opts, conf),
        Command::Sweep { opts } => run_scoped(Tier::Sweep, None, opts, conf),
        Command::Check { id, opts } => run_scoped(Tier::Fast, Some(id), opts, conf),
        Command::Conformance {
            module,
            rule,
            fixtures,
            network,
            install_tools,
            tools_lock,
            require_proven,
            message_format,
            redact,
        } => {
            if conf.redact(redact) {
                crate::redact::set_policy(crate::redact::RedactionPolicy::On);
            }
            conformance_command(
                &module,
                rule,
                fixtures,
                network,
                tool_env(install_tools, tools_lock.as_deref(), conf)?,
                require_proven,
                conf.message_format(message_format),
            )
        }
        Command::Cache { action } => cache_command(action, cache_config),
        Command::Tools { action } => tools_command(action, conf),
        Command::Serve { port } => {
            anyhow::bail!("server mode is not implemented yet (port {port} requested)")
        }
    }
}

/// What to tell the user when `project` has changes git has not committed (tracked edits or untracked files): `reachability`,
/// `unused-return-values` and `unused-parameters` read `HEAD` in a throwaway worktree, so a fix that is only in the working
/// tree changes nothing for them (`WSP-010` and API-006 do read the working tree). `None` when the tree is clean
/// or git cannot say.
fn uncommitted_note(project: &Path) -> Option<String> {
    let output = crate::github::git_command(
        project,
        &["status", "--porcelain", "--untracked-files=all", "--", "."],
    )
    .output()
    .ok()?;
    if !output.status.success() {
        return None;
    }
    let changed = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .count();
    (changed > 0).then(|| {
        format!(
            "{changed} file(s) under {} have uncommitted changes (tracked edits or untracked files); MOD-011, ERR-012 and RDB-014 analyse the committed tree (HEAD) in a throwaway worktree, so those changes are not analysed by them: commit them to see their effect (WSP-010 and API-006 read the working tree)",
            project.display()
        )
    })
}

/// The repositories a `--scope` file lists, as paths: one per line, `#` comments and blank lines ignored, a relative path read from
/// the directory of the file, a repeated one once. A file that lists none is a usage error (a typo must not pass for a clean run).
fn read_scope(file: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let text = std::fs::read_to_string(file)
        .map_err(|e| UsageError(format!("--scope: cannot read {}: {e}", file.display())))?;
    let base = file.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut repos: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        let line = line.split(" #").next().unwrap_or(line).trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let path = Path::new(line);
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            base.join(path)
        };
        if !repos.contains(&path) {
            repos.push(path);
        }
    }
    if repos.is_empty() {
        return Err(UsageError(format!(
            "--scope: {} lists no repository (one path per line)",
            file.display()
        ))
        .into());
    }
    Ok(repos)
}

/// A run over one project (`--project`, or the current directory), or, with `--scope FILE`, over each repository the file lists.
fn run_scoped(
    tier: Tier,
    only_check_id: Option<String>,
    mut opts: RunOpts,
    conf: &Conf,
) -> anyhow::Result<u8> {
    let Some(list) = opts.scope.take() else {
        return run_and_report(
            RunArgs {
                opts,
                tier,
                only_check_id,
            },
            conf,
        );
    };
    let repos = read_scope(&list)?;
    let json = conf.message_format(opts.message_format) == MessageFormat::Json;
    let total = repos.len();
    let (mut clean, mut with_findings, mut could_not_run) = (0usize, 0usize, 0usize);
    let mut worst = EXIT_CLEAN;
    for (i, repo) in repos.into_iter().enumerate() {
        let shown = crate::redact::scrub(&repo.display().to_string());
        if json {
            println!(
                "{}",
                serde_json::json!({
                    "reason": "coderipper-scope",
                    "repository": shown,
                    "index": i + 1,
                    "of": total,
                })
            );
        } else {
            println!("== scope: {shown} ({} of {total}) ==", i + 1);
        }
        let mut one = opts.clone();
        one.project = Some(repo);
        let code = match run_and_report(
            RunArgs {
                opts: one,
                tier,
                only_check_id: only_check_id.clone(),
            },
            conf,
        ) {
            Ok(code) => code,
            // this repository could not be read or run: say so, and go on with the others
            Err(e) => {
                eprintln!(
                    "coderipper: {shown}: {}",
                    crate::redact::scrub(&format!("{e:#}"))
                );
                EXIT_COULD_NOT_RUN
            }
        };
        match code {
            EXIT_CLEAN => clean += 1,
            EXIT_FINDINGS => with_findings += 1,
            _ => could_not_run += 1,
        }
        worst = worst.max(code);
    }
    if json {
        println!(
            "{}",
            serde_json::json!({
                "reason": "coderipper-scope-summary",
                "repositories": total,
                "clean": clean,
                "with_findings": with_findings,
                "could_not_run": could_not_run,
                "exit_code": worst,
            })
        );
    } else {
        println!(
            "coderipper: scope: {total} repositories, {clean} clean, {with_findings} with findings, {could_not_run} could not be run"
        );
    }
    Ok(worst)
}

fn run_and_report(args: RunArgs, conf: &Conf) -> anyhow::Result<u8> {
    let RunArgs {
        opts:
            RunOpts {
                scope: _,
                project,
                manifest_path,
                workspace,
                package,
                portfolio_root,
                features,
                all_features,
                no_default_features,
                deny,
                message_format,
                profile,
                coverage,
                summary,
                top,
                install_tools,
                tools_lock,
                redact,
                skip_rule,
                min_coverage,
            },
        tier,
        only_check_id,
    } = args;
    // a rule named by an alias is the rule the alias names
    let only_check_id = only_check_id.map(|id| crate::catalog::canonical_name(&id));
    let project = match manifest_path {
        Some(m) if m.is_file() && m.file_name().is_some_and(|n| n == "Cargo.toml") => Some(
            m.parent()
                .filter(|d| !d.as_os_str().is_empty())
                .map_or_else(|| PathBuf::from("."), PathBuf::from),
        ),
        Some(m) => {
            return Err(UsageError(format!(
                "--manifest-path: {:?} is not an existing Cargo.toml",
                m
            ))
            .into());
        }
        None => project,
    };
    let skip = skip_rule
        .iter()
        .map(|s| match s.split_once('=') {
            Some((id, why)) if !id.trim().is_empty() && !why.trim().is_empty() => Ok((
                crate::catalog::canonical_name(id.trim()),
                why.trim().to_string(),
            )),
            _ => Err(UsageError(format!(
                "--skip-rule takes ID=WHY, and a skip says why; got \"{s}\""
            ))),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let project = project.unwrap_or(std::env::current_dir()?);
    let project_root = project
        .canonicalize()
        .map(without_verbatim_prefix)
        .map_err(|e| {
            UsageError(format!(
                "cannot read the project {}: {e}",
                project.display()
            ))
        })?;
    // The repository's own file: its `profile` applies, and any other known key it sets is named and skipped. An error in it
    // (an unknown key) is reported by the run itself, as an allowlist error.
    let repository_file = project_root.join(crate::config::FILE_NAME);
    let repository = crate::config::read_file(&repository_file, false)
        .ok()
        .flatten();
    // a repository at the user's home (or at the file `--config` names): its file is a wide file, whose keys apply as such
    let is_a_wide_file = std::fs::canonicalize(&repository_file).is_ok_and(|own| {
        crate::config::wide_layers()
            .iter()
            .any(|l| std::fs::canonicalize(&l.path).ok().as_ref() == Some(&own))
    });
    if let Some(file) = repository.as_ref().filter(|_| !is_a_wide_file) {
        let skipped = file.skipped_for_a_repository();
        if !skipped.is_empty() {
            eprintln!(
                "coderipper: warning: {} sets {}, which a repository's file may not set (it may set {}); skipped",
                repository_file.display(),
                skipped
                    .iter()
                    .map(|k| format!("`{k}`"))
                    .collect::<Vec<_>>()
                    .join(", "),
                crate::config::REPOSITORY_MAY_SET
            );
        }
    }
    let deny = conf.deny(deny);
    let message_format = conf.message_format(message_format);
    let profile = conf.profile(profile, repository.as_ref().and_then(|f| f.profile));
    // `blocking = [..]` in the repository's file: rules it has made blocking under `--profile portfolio`; a name that is no rule is an error
    let blocking: Vec<String> = repository
        .as_ref()
        .map(|f| {
            f.blocking
                .iter()
                .map(|n| crate::catalog::canonical_name(n))
                .collect()
        })
        .unwrap_or_default();
    if !blocking.is_empty() {
        let checks = crate::registered_checks();
        let mut known: Vec<&str> = checks.iter().map(|c| c.id()).collect();
        known.extend(crate::module::neutral_rule_ids());
        if let Some(bad) = blocking.iter().find(|id| !known.contains(&id.as_str())) {
            return Err(UsageError(format!(
                "{}: blocking names \"{bad}\", which is no rule of --profile portfolio; the rules are: {}",
                crate::config::FILE_NAME,
                known.join(", ")
            ))
            .into());
        }
    }
    if conf.redact(redact) {
        crate::redact::set_policy(crate::redact::RedactionPolicy::On);
    }
    let tools = tool_env(install_tools, tools_lock.as_deref(), conf)?;
    if let Some(id) = &only_check_id {
        let checks = crate::registered_checks();
        let mut known: Vec<&str> = checks.iter().map(|c| c.id()).collect();
        let mut neutral = crate::module::neutral_rule_ids();
        neutral.extend(crate::module::delegated_rule_ids());
        if profile == Profile::Portfolio {
            known.extend(crate::module::neutral_rule_ids());
        } else if profile == Profile::Extended {
            known.extend(&neutral);
        } else {
            // the one rule every profile takes
            known.push("GOV-011");
        }
        if !known.contains(&id.as_str()) {
            let hint = if neutral.contains(&id.as_str()) {
                " (that rule belongs to --profile extended)"
            } else {
                ""
            };
            return Err(UsageError(format!(
                "no check named \"{id}\"{hint}; the checks are: {}",
                known.join(", ")
            ))
            .into());
        }
    }
    let portfolio_root = portfolio_root
        .or_else(|| project_root.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| project_root.clone());

    if let Some(note) = uncommitted_note(&project_root) {
        eprintln!("coderipper: note: {note}");
    }
    let mut cargo_features = crate::check::CargoFeatures::default().with_features(features);
    if all_features {
        cargo_features = cargo_features.all_features();
    }
    if no_default_features {
        cargo_features = cargo_features.no_default_features();
    }
    let workspace = workspace || !package.is_empty();
    let ctx = CheckContext::new(project_root)
        .portfolio_root(portfolio_root)
        .cargo_features(cargo_features)
        .packages(package);

    let result = if workspace {
        let run = crate::run_workspace_in_with_tools_skipping(
            profile.lib(),
            &tools,
            &ctx,
            tier,
            only_check_id.as_deref(),
            &skip,
            &mut |name, index, total| eprintln!("coderipper: member {name} ({index}/{total})"),
        );
        eprintln!(
            "coderipper: workspace: {} members analysed, {} with errors, {} skipped by [[skip_member]]",
            run.members, run.members_with_errors, run.members_skipped.len()
        );
        // a member that could not be built or run says nothing about its code: name each, so it is never mistaken for a clean one
        if !run.members_failed.is_empty() {
            eprintln!(
                "coderipper: note: not judged (the member could not be built or run; see the errors above): {}",
                run.members_failed.join(", ")
            );
        }
        run.result
    } else {
        crate::run_checks_in_with_tools_skipping(
            profile.lib(),
            &tools,
            &ctx,
            tier,
            only_check_id.as_deref(),
            &skip,
        )
    };

    // A check error outranks a finding: a run that could not judge everything must not look like a complete one
    // that found something (review finding: errors used to be printed but the process still exited 0).
    let denied = deny.severity();
    let mut code = if !result.errors.is_empty() {
        EXIT_COULD_NOT_RUN
    } else if profile == Profile::Portfolio {
        // a floor per rule instead of one `--deny`; `--deny none` still never fails on a finding
        let blocked = deny != Deny::None
            && result.findings.iter().any(|f| {
                let opted_in = blocking.contains(&f.check_id);
                crate::portfolio_floor(&f.check_id)
                    .or(opted_in.then_some(crate::finding::Severity::Low))
                    .is_some_and(|floor| f.severity >= floor)
            });
        if blocked {
            EXIT_FINDINGS
        } else {
            EXIT_CLEAN
        }
    } else if denied.is_some_and(|level| result.findings.iter().any(|f| f.severity >= level)) {
        EXIT_FINDINGS
    } else {
        EXIT_CLEAN
    };

    // The coverage report: computed from the catalog joined with what the Rust module claims and has proven, and with this run's
    // outcomes. A gap in it never touches `code` above.
    // Under `extended` the TypeScript module is part of what runs, so TypeScript is checked, not unchecked: it gets its own coverage
    // line. Under `classic` no module runs for it, and it stays an unchecked language (the stderr line and the `--coverage` gap).
    let typescript_served = profile == Profile::Extended;
    let found_languages = crate::coverage::unchecked_languages(&ctx.project_root);
    let typescript_present =
        typescript_served && found_languages.iter().any(|u| u.language == "typescript");
    // the Python module is served under `extended` as well (ROADMAP item 8, P5)
    let python_present =
        typescript_served && found_languages.iter().any(|u| u.language == "python");
    let unchecked: Vec<_> = found_languages
        .into_iter()
        .filter(|u| !(typescript_served && (u.language == "typescript" || u.language == "python")))
        .collect();
    let summary_project = ctx
        .project_root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let shown = ranked(&result.findings, top);
    let show_coverage =
        profile == Profile::Extended || coverage.is_some() || min_coverage.is_some();
    let reports = show_coverage.then(|| {
        coverage_reports(
            &result,
            &unchecked,
            typescript_present,
            python_present,
            profile == Profile::Extended,
            &tools,
        )
    });
    // The opt-in floor: the one way a coverage gap fails a run. It never lowers a worse code (3 over 1 over 0).
    if let (Some(floor), Some(reports)) = (min_coverage, &reports) {
        let covered: Vec<(&str, f64)> = reports
            .iter()
            .map(|r| (r.language.as_str(), r.percent_covered()))
            .collect();
        for message in below_the_floor(floor, &covered) {
            eprintln!("coderipper: coverage below the floor: {message}");
            code = code.max(EXIT_FINDINGS);
        }
    }

    match message_format {
        MessageFormat::Human => {
            // Review finding: this used to print "no checks registered yet" whenever BOTH findings and
            // errors were empty -- which is what a genuinely clean run also looks like. Distinguish the real cases.
            if result.findings.is_empty() && result.errors.is_empty() && !result.waived.is_empty() {
                println!(
                    "coderipper: no findings ({} waived, shown above)",
                    result.waived.len()
                );
            } else if result.findings.is_empty() && result.errors.is_empty() {
                if result.notes.is_empty() {
                    println!("coderipper: no issues found");
                } else {
                    println!(
                        "coderipper: no issues found by the rules that ran (see the {} note(s) on stderr)",
                        result.notes.len()
                    );
                }
            }
            for w in &result.waived {
                let f = &w.finding;
                println!(
                    "[{}/{:?}] {} — {}{} ({}) -- reason: {}",
                    if w.declared_public {
                        "declared-public"
                    } else {
                        "waived"
                    },
                    f.severity,
                    f.member.as_deref().unwrap_or(&f.project),
                    f.summary,
                    place(f),
                    f.check_id,
                    // one line, printable: the reason comes from a file the project edits
                    w.reason
                        .chars()
                        .map(|c| if c.is_control() { ' ' } else { c })
                        .collect::<String>()
                );
                // a waiver from a wide file is one nobody in the repository reviewed: say which file
                if let Some(source) = &w.source {
                    println!(
                        "  ({} by {source})",
                        if w.declared_public {
                            "declared"
                        } else {
                            "waived"
                        }
                    );
                }
            }
            for f in &shown {
                println!(
                    "[{:?}/{:?}] {} — {}{} ({})",
                    f.severity,
                    f.confidence,
                    // a `--workspace` finding leads with its package (two members can share a directory name)
                    f.member.as_deref().unwrap_or(&f.project),
                    f.summary,
                    place(f),
                    f.check_id
                );
            }
            if let Some(line) = omitted_line(&result.findings, shown.len()) {
                println!("{line}");
            }
            // On every run, whatever the profile: the share of the rules that ran that found nothing.
            let ran = crate::coverage::RunCounts::of(&result.outcomes);
            // `classic` keeps its stdout exactly as it was (a contract), so there the line goes to stderr.
            let line = match ran.passed_percent() {
                Some(p) => format!(
                    "coderipper: rules passed: {} of {} that ran ({p:.1}%)",
                    ran.clean,
                    ran.ran()
                ),
                None => "coderipper: rules passed: no rule ran to a verdict".to_string(),
            };
            let line = match could_not_run_ids(&result.outcomes) {
                ids if ids.is_empty() => line,
                ids => format!(
                    "{line}
coderipper: {} rule(s) COULD NOT RUN, which is not \"no findings\": {}",
                    ids.len(),
                    ids.join(", ")
                ),
            };
            if reports.is_some() {
                println!("{line}");
            } else {
                eprintln!("{line}");
            }
            if let Some(reports) = &reports {
                print_coverage_human(reports, coverage == Some(CoverageMode::Full));
            }
            if summary {
                crate::rule_summary::print_human(
                    &summary_project,
                    &crate::rule_summary::rows(&result),
                    result.errors.len(),
                );
                // A rule that ran clean has no row above, so name it here: absence needs a positive control.
                let clean = ran_clean_ids(&result.outcomes);
                println!(
                    "  rules that ran and found nothing ({}): {}",
                    clean.len(),
                    clean.join(", ")
                );
            }
        }
        MessageFormat::Short => {
            for f in &shown {
                println!("{}", short_line(f));
            }
            if let Some(line) = omitted_line(&result.findings, shown.len()) {
                println!("{line}");
            }
        }
        MessageFormat::Json => {
            for f in &shown {
                let mut line = serde_json::to_value(f)?;
                let object = line
                    .as_object_mut()
                    .expect("a Finding serializes to an object");
                object.insert("reason".into(), "coderipper-finding".into());
                println!("{line}");
            }
            for w in &result.waived {
                let mut line = serde_json::to_value(&w.finding)?;
                let object = line
                    .as_object_mut()
                    .expect("a Finding serializes to an object");
                object.insert("reason".into(), "coderipper-waived".into());
                object.insert("waiver_reason".into(), w.reason.clone().into());
                if let Some(source) = &w.source {
                    object.insert("waived_by".into(), source.clone().into());
                }
                println!("{line}");
            }
            for item in crate::checks::reachability::take_item_facts() {
                println!("{}", serde_json::to_string(&item)?);
            }
            for report in reports.iter().flatten() {
                let limit = if coverage == Some(CoverageMode::Full) {
                    usize::MAX
                } else {
                    crate::coverage::GAP_LIST_LIMIT
                };
                println!("{}", report.to_json_with_gap_limit(limit));
            }
            if summary {
                println!(
                    "{}",
                    crate::rule_summary::to_json(
                        &summary_project,
                        &crate::rule_summary::rows(&result),
                        result.errors.len()
                    )
                );
            }
            let ran = crate::coverage::RunCounts::of(&result.outcomes);
            let mut summary = serde_json::json!({
                "reason": "coderipper-summary",
                "findings": result.findings.len(),
                "waived": result.waived.len(),
                "errors": result.errors,
                "exit_code": code,
                "rules_ran": ran.ran(),
                "rules_passed": ran.clean,
                "rules_passed_percent": ran.passed_percent(),
            });
            // Only when a rule could not run: it is named here, so a consumer cannot read the run as "no findings".
            let could_not_run = could_not_run_ids(&result.outcomes);
            if !could_not_run.is_empty() {
                summary["rules_could_not_run"] = serde_json::json!(could_not_run);
            }
            if shown.len() < result.findings.len() {
                summary["findings_omitted"] = (result.findings.len() - shown.len()).into();
            }
            // Only when the run has a note (a rule not run for want of its tool, a count a rule set aside): the summary of every
            // other run keeps exactly its keys.
            if !result.notes.is_empty() {
                summary["notes"] = serde_json::json!(result.notes);
            }
            println!("{summary}");
        }
    }
    for e in &result.errors {
        eprintln!("coderipper: check error: {e}");
    }
    // A rule that did not run because its tool is not available: a gap, said once, with what to do. It never changes `code`.
    for note in &result.notes {
        eprintln!("coderipper: note: {note}");
    }
    // Under `classic` nothing else says that part of the repository was not looked at, so one stderr line does (design 10.2).
    if reports.is_none() {
        for u in &unchecked {
            let s = if u.source_files == 1 { "" } else { "s" };
            eprintln!(
                "coderipper: {}: {} source file{s} found, not checked (classic profile; see --profile extended)",
                u.language, u.source_files
            );
        }
    }
    if !result.errors.is_empty() {
        eprintln!(
            "coderipper: {} error(s) during the run (see above)",
            result.errors.len()
        );
    }
    Ok(code)
}

/// The ids of the rules that ran to a clean verdict, sorted, once each: the positive control for a rule with no finding.
fn ran_clean_ids(outcomes: &[crate::coverage::RuleRun]) -> Vec<&str> {
    let mut ids: Vec<&str> = outcomes
        .iter()
        .filter(|r| matches!(r.outcome, crate::coverage::RunOutcome::Clean))
        .map(|r| r.rule.as_str())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// The ids of the rules that did not run to a verdict, sorted: a rule that failed is not a rule that found nothing.
fn could_not_run_ids(outcomes: &[crate::coverage::RuleRun]) -> Vec<&str> {
    let mut ids: Vec<&str> = outcomes
        .iter()
        .filter(|r| matches!(r.outcome, crate::coverage::RunOutcome::CouldNotRun))
        .map(|r| r.rule.as_str())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// `--message-format short`: `file:line: severity: summary [check id]`, the place first so an editor can jump to it. A finding
/// with no place leads with its package. The file and summary are third-party text: control characters are replaced.
/// The findings to print: all of them in report order, or with `top` the `N` most severe (ties: most confident first, then report
/// order, so the choice is deterministic).
fn ranked(
    findings: &[crate::finding::Finding],
    top: Option<usize>,
) -> Vec<&crate::finding::Finding> {
    let mut all: Vec<&crate::finding::Finding> = findings.iter().collect();
    if let Some(n) = top {
        all.sort_by_key(|f| std::cmp::Reverse((f.severity, f.confidence)));
        all.truncate(n);
    }
    all
}

/// The line that says what brief mode left out: how many, and at which severities (the whole set is still counted in the run).
fn omitted_line(findings: &[crate::finding::Finding], shown: usize) -> Option<String> {
    let left = findings.len().checked_sub(shown).filter(|n| *n > 0)?;
    // The omitted are the findings that rank below the shown ones, so count by severity what the full set has beyond what is shown.
    let mut by_severity: std::collections::BTreeMap<
        std::cmp::Reverse<crate::finding::Severity>,
        usize,
    > = std::collections::BTreeMap::new();
    for f in findings {
        *by_severity
            .entry(std::cmp::Reverse(f.severity))
            .or_default() += 1;
    }
    let mut shown_left = findings.len() - left;
    for count in by_severity.values_mut() {
        let take = shown_left.min(*count);
        *count -= take;
        shown_left -= take;
    }
    let parts: Vec<String> = by_severity
        .into_iter()
        .filter(|(_, c)| *c > 0)
        .map(|(sev, c)| format!("{c} {}", format!("{:?}", sev.0).to_lowercase()))
        .collect();
    Some(format!(
        "coderipper: {left} more finding(s) not shown ({}); rerun without --top to list them",
        parts.join(", ")
    ))
}

fn short_line(f: &crate::finding::Finding) -> String {
    let clean = |s: &str| -> String {
        s.chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect()
    };
    let lead = match &f.location {
        Some(l) => match l.line {
            Some(line) => format!("{}:{line}", clean(&l.file)),
            None => clean(&l.file),
        },
        None => clean(f.member.as_deref().unwrap_or(&f.project)),
    };
    format!(
        "{lead}: {}: {} [{}]",
        format!("{:?}", f.severity).to_lowercase(),
        clean(&f.summary),
        f.check_id
    )
}

/// ` at <file>:<line>` (or ` at <file>`) for a finding that has a location, printed before the check id so a line still ends in
/// `(<check id>)`. Several findings of one rule in one repository read the same without it (eight "actions/checkout@v4 is not
/// pinned" lines), and the JSON had the place all along. The file is third-party text: control characters are replaced.
fn place(f: &crate::finding::Finding) -> String {
    let Some(location) = &f.location else {
        return String::new();
    };
    let file: String = location
        .file
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    match location.line {
        Some(line) => format!(" at {file}:{line}"),
        None => format!(" at {file}"),
    }
}

/// What `--min-coverage` objects to: each language covered below `floor` percent, or, when no language was reported at all, that
/// the floor cannot be met (an empty report is a failure to say so, never a silent pass).
fn below_the_floor(floor: f64, covered: &[(&str, f64)]) -> Vec<String> {
    if covered.is_empty() {
        return vec![format!(
            "no language was reported, so --min-coverage {floor}% cannot be met"
        )];
    }
    covered
        .iter()
        .filter(|(_, pct)| *pct < floor)
        .map(|(language, pct)| {
            format!("{language} is {pct:.1}% covered, --min-coverage is {floor}%")
        })
        .collect()
}

/// The coverage of the Rust module for this run, then one entry per language found that no module checks.
fn coverage_reports(
    result: &crate::RunResult,
    unchecked: &[crate::coverage::UncheckedLanguage],
    typescript_present: bool,
    python_present: bool,
    with_neutral: bool,
    tools: &crate::tools::ToolEnv,
) -> Vec<crate::coverage::LanguageCoverage> {
    use crate::coverage::{for_missing_module_with, for_module};
    use crate::module::{
        Composite, DelegatedModule, Module, NeutralModule, PythonModule, RustModule,
        TypeScriptModule,
    };
    let catalog = crate::catalog::Catalog::builtin();
    let checks = crate::registered_checks();
    let rust = RustModule::new(&checks);
    let neutral = NeutralModule::new();
    // Under `extended` the language-neutral rules are part of what runs, so they count for every language.
    // ... and so do the delegated rules, for the tools that are installed here (a claim without its tool is a gap, not coverage).
    let delegated = DelegatedModule::new(tools.clone());
    let typescript = TypeScriptModule::new();
    let python = PythonModule::new();
    let composite = Composite::new(vec![&rust, &typescript, &python, &neutral, &delegated]);
    let serving: &dyn Module = if with_neutral { &composite } else { &rust };
    let mut reports = Vec::new();
    if let Ok(hello) = serving.describe() {
        reports.push(for_module(catalog, &hello, "rust", Some(&result.outcomes)));
    }
    let others: Vec<_> = if with_neutral {
        neutral
            .describe()
            .into_iter()
            .chain(delegated.describe())
            .collect()
    } else {
        Vec::new()
    };
    if typescript_present {
        // the TypeScript module's own claims first, so its line counts what it checks; the neutral and delegated rules join under extended
        let ts_view = Composite::new(vec![&typescript, &neutral, &delegated]);
        let ts_serving: &dyn Module = if with_neutral { &ts_view } else { &typescript };
        if let Ok(hello) = ts_serving.describe() {
            reports.push(for_module(
                catalog,
                &hello,
                "typescript",
                Some(&result.outcomes),
            ));
        }
    }
    if python_present {
        let py_view = Composite::new(vec![&python, &neutral, &delegated]);
        let py_serving: &dyn Module = if with_neutral { &py_view } else { &python };
        if let Ok(hello) = py_serving.describe() {
            reports.push(for_module(
                catalog,
                &hello,
                "python",
                Some(&result.outcomes),
            ));
        }
    }
    for u in unchecked {
        reports.push(for_missing_module_with(
            catalog,
            &u.language,
            u.source_files,
            &others,
        ));
    }
    reports
}

/// The coverage lines, then (when anything is not covered) the "not yet implemented" section. The wording is deliberate: a gap is
/// CodeRipper's own incomplete coverage, not a finding about the code that was checked, and it never fails a run.
fn print_coverage_human(reports: &[crate::coverage::LanguageCoverage], full: bool) {
    for report in reports {
        println!("{}", report.human_line());
    }
    // A rule the module has built but has no conformance fixture for yet is not "not yet implemented": it runs, and it is
    // simply not counted as covered. The two lists are kept apart so neither wording is false.
    let not_built = |r: &crate::coverage::LanguageCoverage| -> Vec<String> {
        r.gaps
            .iter()
            .filter(|g| !r.claimed_unproven_ids.contains(g))
            .filter(|g| !r.delegated_unproven.iter().any(|(id, _)| id == *g))
            .cloned()
            .collect()
    };
    if reports.iter().any(|r| !not_built(r).is_empty()) {
        println!(
            "Not yet implemented: CodeRipper has not built these checks yet. This says nothing about your code and never fails a run."
        );
        if full {
            for report in reports.iter().filter(|r| !not_built(r).is_empty()) {
                println!("  {}: {}", report.language, not_built(report).join(", "));
            }
        } else {
            println!("  (use --coverage=full to list them)");
        }
    }
    if reports.iter().any(|r| !r.claimed_unproven_ids.is_empty()) {
        println!(
            "Implemented, not yet proven: these checks run, but have no conformance fixture yet, so they are not counted as covered. This says nothing about your code and never fails a run."
        );
        if full {
            for report in reports
                .iter()
                .filter(|r| !r.claimed_unproven_ids.is_empty())
            {
                println!(
                    "  {}: {}",
                    report.language,
                    report.claimed_unproven_ids.join(", ")
                );
            }
        } else {
            println!("  (use --coverage=full to list them)");
        }
    }
    if reports.iter().any(|r| !r.delegated_unproven.is_empty()) {
        println!(
            "Delegated, tool not installed: these rules are implemented by an outside tool that is not installed here, so they did not run. This says nothing about your code and never fails a run."
        );
        if full {
            for report in reports.iter().filter(|r| !r.delegated_unproven.is_empty()) {
                let each: Vec<String> = report
                    .delegated_unproven
                    .iter()
                    .map(|(id, tool)| {
                        if tool.is_empty() {
                            id.clone()
                        } else {
                            format!("{id} (needs {tool})")
                        }
                    })
                    .collect();
                println!("  {}: {}", report.language, each.join(", "));
            }
        } else {
            println!("  (use --coverage=full to list them)");
        }
    }
}

/// Runs the CLI as the cargo subcommand `cargo coderipper`. Cargo runs `cargo-coderipper coderipper <args>` (it passes
/// the subcommand's own name first), and a bare `cargo coderipper` (nothing, or only options) means `fast`.
pub fn run_as_cargo_subcommand(mut args: Vec<OsString>) -> ExitCode {
    if args.get(1).is_some_and(|a| a == "coderipper") {
        args.remove(1);
    }
    let names_a_subcommand = args.get(1).is_some_and(|a| {
        matches!(
            a.to_str(),
            Some(
                "fast"
                    | "sweep"
                    | "check"
                    | "conformance"
                    | "cache"
                    | "serve"
                    | "help"
                    | "-h"
                    | "--help"
                    | "-V"
                    | "--version"
            )
        )
    });
    if !names_a_subcommand {
        match subcommand_from_flags(&mut args) {
            Ok(subcommand) => {
                for (offset, word) in subcommand.into_iter().enumerate() {
                    args.insert(1 + offset, word);
                }
            }
            Err(message) => {
                eprintln!("coderipper: {message}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    run_named("cargo coderipper", args)
}

/// `cargo coderipper --sweep` and `cargo coderipper --check <id>` (also `--check=<id>`) as flags, the way cargo spells its
/// own modes: removes the flag from `args` and returns the subcommand words to put first (`fast` when neither is given).
fn subcommand_from_flags(args: &mut Vec<OsString>) -> Result<Vec<OsString>, String> {
    let mut sweep = false;
    let mut check: Option<OsString> = None;
    let mut kept: Vec<OsString> = Vec::new();
    let mut rest = std::mem::take(args).into_iter();
    kept.extend(rest.next());
    while let Some(arg) = rest.next() {
        match arg.to_str() {
            Some("--") => {
                kept.push(arg);
                kept.extend(rest.by_ref());
            }
            Some("--sweep") => sweep = true,
            Some("--check") => match rest.next() {
                Some(id) => check = Some(id),
                None => return Err("--check needs a check id".to_string()),
            },
            Some(a) if a.starts_with("--check=") => {
                check = Some(OsString::from(&a["--check=".len()..]))
            }
            _ => kept.push(arg),
        }
    }
    *args = kept;
    match (sweep, check) {
        (true, Some(_)) => Err("--sweep and --check cannot be used together".to_string()),
        (true, None) => Ok(vec!["sweep".into()]),
        (false, Some(id)) => Ok(vec!["check".into(), id]),
        (false, None) => Ok(vec!["fast".into()]),
    }
}

/// `canonicalize` on Windows returns the verbatim form `\\?\C:\dir`, which is noise in a message and in the JSON a CI job
/// parses. Strips the prefix from a drive path (a `\\?\UNC\server\share` path keeps it: it has no shorter spelling).
fn without_verbatim_prefix(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(strip_verbatim_drive) {
        Some(plain) => PathBuf::from(plain),
        None => path,
    }
}

fn strip_verbatim_drive(path: &str) -> Option<&str> {
    let rest = path.strip_prefix(r"\\?\")?;
    let mut chars = rest.chars();
    let drive = chars.next()?;
    (drive.is_ascii_alphabetic() && chars.next() == Some(':')).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::{could_not_run_ids, strip_verbatim_drive};
    use crate::coverage::{RuleRun, RunOutcome};

    #[test]
    fn a_rule_that_could_not_run_is_named_and_a_clean_or_firing_one_is_not() {
        let runs = vec![
            RuleRun::new("OPS-011", RunOutcome::CouldNotRun),
            RuleRun::new("SEC-001", RunOutcome::Clean),
            RuleRun::new("MOD-011", RunOutcome::CouldNotRun),
            RuleRun::new("ERR-001", RunOutcome::Findings(2)),
            RuleRun::new("TST-001", RunOutcome::Skipped),
        ];
        assert_eq!(could_not_run_ids(&runs), ["MOD-011", "OPS-011"]);
        // control: with none failing the list is empty, so the summary line and the JSON key are absent
        assert!(could_not_run_ids(&runs[1..2]).is_empty());
    }

    #[test]
    fn a_verbatim_drive_path_loses_its_prefix() {
        assert_eq!(
            strip_verbatim_drive(r"\\?\C:\Users\me\proj"),
            Some(r"C:\Users\me\proj")
        );
    }

    #[test]
    fn other_paths_are_left_alone() {
        assert_eq!(strip_verbatim_drive(r"C:\Users\me"), None);
        assert_eq!(strip_verbatim_drive("/home/me/proj"), None);
        assert_eq!(
            strip_verbatim_drive(r"\\?\UNC\server\share\x"),
            None,
            "a UNC path has no shorter spelling"
        );
        assert_eq!(strip_verbatim_drive(r"\\?\Volume{1234}\x"), None);
    }
}

#[cfg(test)]
mod min_coverage_tests {
    use super::below_the_floor;

    #[test]
    fn a_language_below_the_floor_is_named_and_one_at_or_above_is_not() {
        let covered = [("rust", 60.0), ("typescript", 0.0)];
        assert_eq!(below_the_floor(60.0, &covered).len(), 1);
        assert!(below_the_floor(60.0, &covered)[0].starts_with("typescript is 0.0%"));
        assert!(below_the_floor(0.0, &covered).is_empty());
        assert_eq!(below_the_floor(60.1, &covered).len(), 2);
    }

    #[test]
    fn no_language_reported_is_an_explicit_failure() {
        let messages = below_the_floor(10.0, &[]);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("no language was reported"));
    }
}

#[cfg(test)]
mod cargo_flag_tests {
    use super::subcommand_from_flags;
    use std::ffi::OsString;

    fn split(words: &[&str]) -> (Result<Vec<String>, String>, Vec<String>) {
        let mut args: Vec<OsString> = words.iter().map(OsString::from).collect();
        let got = subcommand_from_flags(&mut args)
            .map(|v| v.iter().map(|w| w.to_string_lossy().into_owned()).collect());
        (
            got,
            args.iter()
                .map(|w| w.to_string_lossy().into_owned())
                .collect(),
        )
    }

    #[test]
    fn the_flags_become_the_subcommand_and_leave_the_other_arguments() {
        assert_eq!(
            split(&["bin", "--deny", "none"]),
            (
                Ok(vec!["fast".into()]),
                vec!["bin".into(), "--deny".into(), "none".into()]
            )
        );
        assert_eq!(
            split(&["bin", "--sweep", "-p", "a"]),
            (
                Ok(vec!["sweep".into()]),
                vec!["bin".into(), "-p".into(), "a".into()]
            )
        );
        assert_eq!(
            split(&["bin", "--check", "reachability"]).0,
            Ok(vec!["check".into(), "reachability".into()])
        );
        assert_eq!(
            split(&["bin", "--check=reachability", "--redact"]).0,
            Ok(vec!["check".into(), "reachability".into()])
        );
    }

    #[test]
    fn contradictory_or_incomplete_flags_are_usage_errors() {
        assert!(split(&["bin", "--sweep", "--check", "x"]).0.is_err());
        assert!(split(&["bin", "--check"]).0.is_err());
    }

    #[test]
    fn nothing_after_a_double_dash_is_a_flag() {
        assert_eq!(split(&["bin", "--", "--sweep"]).0, Ok(vec!["fast".into()]));
    }
}

#[cfg(test)]
mod watchdog_tests {
    use super::spawn_watchdog;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn the_watchdog_fires_after_its_delay() {
        let (tx, rx) = mpsc::channel();
        spawn_watchdog(Duration::from_millis(50), move || tx.send(()).unwrap());
        assert!(rx.recv_timeout(Duration::from_secs(10)).is_ok());
    }
}

#[cfg(test)]
mod brief_mode_tests {
    use super::{omitted_line, ranked};
    use crate::finding::{Confidence, Finding, Severity};

    fn f(sev: Severity, conf: Confidence, title: &str) -> Finding {
        Finding::new("X-001", sev, conf, "p", title, "why")
    }

    fn sample() -> Vec<Finding> {
        vec![
            f(Severity::Low, Confidence::High, "a"),
            f(Severity::High, Confidence::Low, "b"),
            f(Severity::High, Confidence::High, "c"),
            f(Severity::Info, Confidence::High, "d"),
            f(Severity::Low, Confidence::Medium, "e"),
        ]
    }

    #[test]
    fn the_top_n_are_the_most_severe_then_the_most_confident() {
        let all = sample();
        let titles: Vec<&str> = ranked(&all, Some(3))
            .iter()
            .map(|x| x.summary.as_str())
            .collect();
        assert_eq!(titles, ["c", "b", "a"]);
    }

    #[test]
    fn without_a_limit_or_with_a_big_one_everything_is_shown_in_report_order() {
        let all = sample();
        let order = |top| -> Vec<String> {
            ranked(&all, top)
                .iter()
                .map(|x| x.summary.clone())
                .collect()
        };
        assert_eq!(order(None), ["a", "b", "c", "d", "e"]);
        assert_eq!(order(Some(0)).len(), 0);
        assert_eq!(ranked(&all, Some(99)).len(), 5);
    }

    #[test]
    fn the_omitted_line_counts_what_was_left_out_by_severity() {
        let all = sample();
        let line = omitted_line(&all, 3).expect("two are left out");
        assert!(
            line.contains("2 more finding(s) not shown (1 low, 1 info)"),
            "{line}"
        );
        assert!(omitted_line(&all, 5).is_none());
        let none: Vec<Finding> = Vec::new();
        assert!(omitted_line(&none, 0).is_none());
    }
}
