# Running software you can see into: configuration, signals and on-call readiness (OPS)

Informed by the owner's knowledge base v2 (October 2026); paraphrased, not quoted.

## Why it matters

Clean source does not make a system maintainable if nobody can watch it, configure it safely or work out what
went wrong in production. Much of what makes up the real architecture sits in configuration and in the runtime
environment, where source-level analysis hardly reaches. Site-reliability and DevOps practice therefore treats
operability as a design property. The support is broad practitioner consensus, not controlled studies.

## How to apply

**Settings**
- Parse every setting into a typed value once, at startup, with documented defaults; refuse to start on a bad value.
- Offer a single access point, with no ad-hoc environment reads elsewhere, and keep secrets out of ordinary
  configuration and out of committed files.
- Delete feature flags once their rollout ends, and give each one a named owner and an end date while it lives.

**Seeing the system**
- Log through a structured facility with levels and correlation identifiers; keep secrets and personal data out
  of records. Libraries hand records to the application's logger and never print.
- Report the golden signals (latency, traffic, errors, saturation) for each endpoint and dependency, and bound
  the number of distinct label values.
- Carry the trace context over every outbound call so a request can be followed end to end.
- Distinguish a liveness probe from a readiness probe, and let a running artifact state its version and build.

**Being on call**
- Page on symptoms users feel, link alerts to service-level objectives, make them actionable, and keep a runbook
  for each page.

## Background and lineage

The Twelve-Factor App (settings held in the environment, logs treated as event streams, disposable processes,
parity between development and production); distributed tracing in the style of Google's Dapper (technical
report, 2010); the golden signals, the RED method and the USE method; OpenTelemetry (2019, the merger of
OpenTracing and OpenCensus) as the shared standard covering traces, metrics and logs, together with its semantic conventions;
flag lifecycle management; SLO-based alerting and runbooks.

## Measures and numbers

This domain defines no numeric threshold. The only quantity to manage is label cardinality in metrics, which
should stay small enough for the metrics backend to store cheaply.

## Cautions

- Several rules can only be confirmed by running the system (trace propagation, metrics, probes), so any
  automatic check is a presence check on instrumentation, not proof the signal is correct.
- Rules about alerts and objectives (OPS-009) depend on documents and tooling outside the repository; treat
  findings as prompts for a human review.
- Secrets in configuration are covered in depth by the security domain; OPS-006 only points there.

## Where it is checked

Two rules in this domain are run by the current release (OPS-011 and OPS-012, Rust binaries only); every other row below is a catalog record only.

| Rule | Title | Class | Checked by |
| :--- | :--- | :--- | :--- |
| OPS-001 | One typed, validated configuration entry point | P | built, **opt-in** (runs when named): native; one environment variable read in two or more source files; typing, validation and settings files are not judged |
| OPS-002 | Config keys are documented, defaulted and used | P | built in part (Rust and the tracked documentation; each named environment read, `env::var("X")`, `env::var_os("X")` or a clap `env = "X"`, whose name appears in no tracked documentation file, platform and toolchain names left out, Low severity at Medium confidence; opt-in (`check OPS-002`); the defaulted and used halves, run-time names, wrappers and configuration crates, other languages not read) |
| OPS-003 | Structured logging, no raw printing in libraries | P | built in part (Rust, `syn`, library packages outside tests and binaries; `println!`, `print!`, `eprintln!`, `eprint!` and `dbg!` calls, Low; opt-in (`check OPS-003`); hand-written stdout writes, macro-wrapped prints and other languages are not read) |
| OPS-004 | Trace context follows outbound calls | P | catalog record; no check yet (needs a parser and runtime tests that assert propagation) |
| OPS-005 | Golden-signal metrics for endpoints and dependencies | P | catalog record; no check yet (needs a parser and a running service) |
| OPS-006 | No secrets in configuration files | N | built: the gitleaks scan of SEC-002, narrowed to configuration files (YAML, TOML, INI, properties, XML, JSON other than lockfiles, dotenv, docker-compose) and reported under this id; no detection of its own; needs gitleaks installed |
| OPS-007 | Flags need an accountable owner and a sunset date | N | built in part (any language; a tracked flag registry file `flags`, `feature-flags`, `feature_flags` or `toggles` as YAML, JSON or TOML, each flag reported when it records no owner or no sunset key, Low severity at Medium confidence; opt-in (`check OPS-007`); flags in code or a flag service, a registry under another name, dates already past and deleted flags not read) |
| OPS-008 | Liveness and readiness endpoints exist | P | catalog record; no check yet (needs a parser and probe tests) |
| OPS-009 | Alerts are tied to objectives and have runbooks | N | check `OPS-009` (Info): a Prometheus alert with no `annotations.runbook_url`; Helm templates and PrometheusRule resources are not read |
| OPS-010 | Build and version information is exposed | N | built in part (Rust, from the source and manifest: a binary package (`main.rs` or `src/bin`) that names no `CARGO_PKG_VERSION`, clap `version`, `--version`, build-information crate (`vergen`, `built`, `shadow-rs`) or build-script variable is reported once; Info severity, Medium confidence; whether the version carries a source revision is not judged) |
| OPS-011 | A binary answers --version, --help and a bad flag, and does nothing else | N | built in (Rust, `cli-basics` in `src/checks/cli_basics`): builds the package's binaries from the committed tree and runs the five probes in an empty directory with an empty environment |
| OPS-012 | A command-line tool follows the platform's conventions | P | built in (Rust, from the source with `syn`, `src/module/neutral/ops012.rs`): a fixed editor, a home-root dotfile, a hand-rolled argument loop, `-v`/`-V` swapped; and, for a feature the binary itself offers: `--yes`/`--quiet`/`--verbose` without `-y`/`-q`/`-v`, stdin read with no `-` operand, a colour crate that ignores `NO_COLOR` (or a presence-only test of it), a never-ending `loop` or listener with no Ctrl-C handling |

## Further reading

- The Twelve-Factor App, Adam Wiggins
- Site Reliability Engineering, Beyer, Jones, Petoff and Murphy (Google)
- Dapper, a Large-Scale Distributed Systems Tracing Infrastructure, Sigelman et al. (Google, 2010)
- OpenTelemetry specification and semantic conventions
