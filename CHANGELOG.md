# Changelog

All notable changes to CodeRipper. Versions follow the portfolio rule: **every pushed change changes the version;
a breaking change changes the major version, and before 1.0 the major is the second number** (0.n.x). **0.6.3 was published
to crates.io on 2026-10-12** (the PM read `yanked=false` back); crates.io also lists 0.6.9, 0.6.11 and 0.6.14, none
yanked (read from the registry API on 2026-10-14), though their entries below still say "proposed"; 0.3.0 - 0.6.2 were not published, and none of these is
recorded here as tagged on GitHub: the earlier ones are the versions of `main` at each merge.

## 0.55.0 - 2026-12-28 (proposed, Breaking: Python is checked under the extended profile)

**Dependencies at their latest compatible versions** (the lockfile only; no requirement changed): anyhow 1.0.105, clap 4.6.10, sha2 0.11.3, tar 0.4.47, thiserror 2.0.24, toml 1.2.3, tree-sitter 0.27.3 and zip 9.10.1. `ureq` 3.6.0 is taken with its provider-free TLS (`rustls-no-provider`, `rustls-webpki-roots`) and the pure-Rust `ring` provider selected through `rustls`, so the lockfile holds no `aws-lc-rs` or `aws-lc-sys` and the build needs no cmake (`ring` still needs a C compiler, as it did before). 27 transitive crates are brought to their latest too. The older pins in the `conformance/` fixtures are seeded on purpose and stay.

**JavaScript reading, review fixes (ROADMAP item 12).** A minified or bundled file is now skipped in every JavaScript spelling, not only three (`.min.cjs`, `.min.jsx`, `.bundle.mjs` and `.bundle.cjs` join `.min.js`, `.min.mjs` and `.bundle.js`): any `.min.` or `.bundle.` infix in the file name marks it as generated. REL-006 credits a shutdown handler written in a `.jsx` file. EXT-005's header no longer says JavaScript is not judged: inheritance chains are read in `.js`, `.jsx`, `.mjs` and `.cjs`; only the `protected` half has nothing to read there. A unit test pins that JSX inside a `.js` file parses with the grammar chosen for it.

**A Python module, on tree-sitter (ROADMAP item 8, P5, first slice).** `coderipper check <ID>` and the `extended` profile now read the tracked first-party `.py` files (not tests, stubs, protoc output, virtual environments or vendored code) with the `tree-sitter-python` grammar, for four rules the TypeScript module has answered since 0.52: `ERR-001` (an `except` clause whose body is only `pass` or `...`, with no comment), `SEC-004` (`ssl._create_unverified_context`, `CERT_NONE`, `check_hostname = False`, `MODE_ECB`, and `verify=False` or `.verify = False` in a file that imports `requests` or `httpx`), `ERR-009` (an exception message f-string that interpolates a secret-named value) and `COR-007` (`==` or `!=` against a fractional float literal). Each is proven by a pair in `conformance-python/` (`coderipper conformance --module python --fixtures conformance-python`). A Python project now has its own coverage line instead of "python: no module"; under `extended` a repository with `except: pass` sees `ERR-001` findings it did not see before, and the other three are opt-in, as their Rust and TypeScript twins are. A file that does not parse is named in a note, never read as clean. Not built: the install policy (P6) and the other rules' Python readings.

## 0.54.2 - 2026-12-27 (proposed, Fix)

**The reusable portfolio workflow installs CodeRipper 0.54.1 (was 0.52.3).** 0.54.1 is on crates.io (tag `v0.54.1`); its embedded secrets waivers and the rules added since 0.52.3 reach callers only through this pin.

## 0.54.1 - 2026-12-27 (proposed, CI)

A secrets waiver for one AlarmAnt test literal (`src/pcclient.rs` line 305 at b908e825, rule `generic-api-key`), reviewed by the PM; same shape as the 07a8ff29 entry, expires 2027-03-27.

## 0.54.0 - 2026-12-23 (proposed, Breaking: rules that read TypeScript now read JavaScript)

**JavaScript is first-party source (ROADMAP item 12, first slice).** `.js`, `.jsx`, `.mjs` and `.cjs` files are read by every rule that reads TypeScript (the TypeScript module's six rules and the neutral rules with a TypeScript reading), using the same tree-sitter grammar as `.tsx`. Minified and bundled files (`.min.js`, `.bundle.js`), `dist/`, `build/`, `node_modules/` and test files are skipped, as for TypeScript. A repository with JavaScript can now see findings from default-on rules that it did not see before; waive one with an `[[allow]]` entry. The coverage report still names the family `typescript`; a separate `javascript` language entry in the catalog is not built yet.

## 0.53.2 - 2026-12-22 (proposed, Change)

**REL-011 is built, opt-in: breakers and bulkheads where required.** With `[[isolated_dependency]]` entries (`crate`, `through`, optional `exempt`) in `.coderipper.toml`, a first-party Rust file that uses the crate and never names the declared breaker (the last segment of `through`) is a Low finding at its first use of the crate. It reads the file, not the call graph, so it is low confidence, skips vendored code and tests, takes the wrapper itself in `exempt`, and runs only when asked for by id (`check REL-011`).

**SUP-013 is built, opt-in: only audited versions in sensitive tiers.** With `[sup013] sensitive = ["<package dir>"]` and `[[audited_dependency]]` entries (`name`, `version`, `by`) in `.coderipper.toml`, every registry or git version of a dependency that a sensitive Cargo package declares directly needs an entry naming that exact version and an auditor; a version without one is a Medium finding at its dependency line. It trusts the list (it cannot see an audit), skips dev-dependencies and transitive dependencies, and runs only when asked for by id (`check SUP-013`).

**TYP-008 is built, opt-in: invariants are written down and checked.** With `[[invariant]]` entries (`name`, `written`, `enforced_in`) in `.coderipper.toml`, an invariant whose `written` file never names it is a Low finding, and so is one that none of its `enforced_in` Rust files both names and enforces with an assertion (`assert!` family, `debug_assert!`) or a property test (`proptest!`, `quickcheck!`). It does not read the condition, so it is low confidence; enforcement by a type alone is not seen; it runs only when asked for by id (`check TYP-008`).

## 0.53.1 - 2026-12-20 (proposed, Change)

**AIH-007 is built, opt-in: AI-assisted commits are marked in their trailers.** With `[ai_assistance] trailer = "Assisted-by"` (any key) in `.coderipper.toml`, each commit of the branch since the merge-base must end with a `<key>: <value>` trailer line; a commit without one is Info. It never reads the value, never judges whether an assistant was used, and runs only when asked for by id (`check AIH-007`). The conformance fixtures can now set the message of the commit that holds them (`commit_message` in `expect.toml`).

## 0.53.0 - 2026-12-19 (proposed, Breaking: a new default-on rule)

`DOC-008` becomes an alias of `WSP-012` (`version-and-changelog`): the name still works in `--only` and `[[allow]]` and is read as `WSP-012`, and its catalog record is removed.

**WSP-002 is built.** With a `[tiers]` table (`own`, and `order`, lowest first) and a `tier` on each `[[sibling_repository]]`, it reports a repository that depends on a sibling of a higher tier, a lower-tier sibling that depends on it, and same-tier repositories that depend on each other in a cycle (Medium). A repository with no `[tiers]` is not affected: the rule is not applicable there. `[tiers]` is a key a repository's own file may set.

## 0.52.8 - 2026-12-19 (proposed, Docs)

ROADMAP E6 is closed as answered (an `[[allow]]` entry with no `symbol` already waives a finding with no `subject`, read at `main@28e8dec6`), and `docs/rules/design-item11-next-2.md` ranks the 83 catalog ids with no code reference by what each reads.

## 0.52.7 - 2026-12-16 (proposed, Fix)

**The cargo-deny composite action takes the Docker action's defaults and argument order.** `arguments` defaults to `--all-features` (it was empty, which narrowed a repository's check to the default feature graph), the arguments go before the command as in the Docker action's entrypoint, and `command-arguments` is supported. A repository that passed `arguments: ""` or `--all-features` is unchanged.

## 0.52.6 - 2026-12-16 (proposed, Additive)

**A composite action runs cargo-deny from its release binary, checked against a pinned SHA-256** (`.github/actions/cargo-deny`), so a repository need not pull the EmbarkStudios Docker image from Docker Hub, which throttles. Same inputs as the Docker action (`command`, `arguments`, `manifest-path`, `log-level`); Linux x64 and arm64 are pinned, any other runner fails loudly. The hashes are the ones in `src/tools/tools.lock`, from the publisher's own `.sha256` files. This repository's `deny` job uses it with its name and `deny.toml` unchanged.

— lane: coderipper

## 0.52.5 - 2026-12-16 (proposed, Additive)

**`API-008` reads a declaration key (ROADMAP M17, ruling 2026-11-13).** A repository declares the third-party types its public API names on purpose in its own `.coderipper.toml`: `[[api.allowed_external]]` with `crate`, `types` (the last path segment, `"Value"` for `serde_json::Value`, matched under the name before any `as`) and a required `reason`. A declared type is left out of the finding (a note says how many sites), the rest of the crate is still reported, and an entry with no type or a blank reason is not applied and is named in a note. `[api]` joins the keys a repository may set. API-008 stays opt-in: the flip to default-on waits for the sampled false-positive rate with the key, which this PR does not measure.

— lane: coderipper

## 0.52.4 - 2026-12-16 (proposed)

**The reusable workflow now runs the 0.52.3 tool.** `CODERIPPER_VERSION` in `portfolio.yml` moves from 0.52.0 to 0.52.3, now that 0.52.3 is on crates.io (tagged `v0.52.3`); consumers that call the workflow get the 0.52.3 rules from their next run.

## 0.52.3 - 2026-12-16 (proposed, Additive)

**`--summary` names the rules that ran and found nothing, and WSP-011 names its token.** A clean rule has no row in `--summary`, so a consumer could not tell a rule that ran from one that never did; the human summary now ends with the sorted ids of the rules that ran clean. WSP-011's Info finding (settings unverifiable) now says the token is the account `gh` has active (GH_TOKEN/GITHUB_TOKEN override) and the missing permission is repository admin (Administration: read). Reported by configurant against 0.52.0.

— lane: coderipper

## 0.52.2 - 2026-12-16 (proposed, additive)

**DOC-007 is built, and it is opt-in** (runs when named: `coderipper check DOC-007`). It reports a plain arrow in a Mermaid flowchart between two packages of the repository (Cargo or npm) when neither depends on the other and the same diagram draws at least one real dependency.

**EXT-005: bounded inheritance (opt-in).** TypeScript and Python: a class with more than three ancestors declared in the repository, and an exported TypeScript class with a mutable `protected` field, are reported.

**OPS-001 is built for environment variables, and it is opt-in** (runs when named: `coderipper check OPS-001`). It reports a variable that is read by name in two or more source files. Whether the reader types and validates it, and settings read from files, are not judged.

**REL-006: a server with no shutdown handling (opt-in).** Rust and TypeScript: a server started in a package whose source shows no signal handler and no graceful-shutdown call is reported.

## 0.52.1 - 2026-12-16 (proposed)

**The reusable workflow now runs the 0.52.0 tool.** `CODERIPPER_VERSION` in `portfolio.yml` moves from 0.48.27 to 0.52.0, now that 0.52.0 is on crates.io (tagged `v0.52.0`); consumers that call the workflow get the 0.52.0 rules, including the WSP-013 inversion, from their next run.

## 0.52.0 - 2026-12-16 (proposed, Breaking)

**A failed build's cause says why, not what cargo ran.** Two lines of cargo's stderr stood in for the cause when they said nothing: the trailer `build failed, waiting for other jobs to finish...` (now skipped), and a failed `rustc`'s whole command line (hundreds of `-L` flags on a big dependency tree), whose first 400 characters were all flags while the reason, `(exit code: ...)`, sits at its end. A line over 300 characters is now kept as its first 100 and last 150 characters, so the exit status survives. A wrapper that cannot start `rustc` (sccache: `The filename or extension is too long. (os error 206)`, Windows' command-line limit, hit when the build cache path is long and the crate has many dependencies) is now named as the cause, with the remedy: set `CODERIPPER_CACHE_DIR` to a short path such as `C:\cb`. Cargo's stderr is also cut after its huge lines are shortened, so the reason is no longer pushed out by one command line. This is why MOD-011, RDB-014 and OPS-011 on `configurant-gui` with a non-default feature reported no usable cause.

— lane: coderipper

**On Windows the build cache now defaults to `%SystemDrive%\crc`** (was `%LOCALAPPDATA%\coderipper\build`), a short path, so a crate with many dependencies no longer exceeds Windows' command-line limit under a wrapper such as sccache (`os error 206`). `CODERIPPER_CACHE_DIR` still wins; the old directory is no longer used and can be deleted.

— lane: coderipper

**WSP-013 is inverted: a tracked patent sweep record is now the finding** (CireSnave, 2026-12-13, board 635 A: patent records are private). A repository whose root manifest declares a publishable version and that tracks `docs/PATENT-SWEEP.md` (or a root `PATENT-SWEEP.md`) is reported at Medium, whatever the file holds; a repository that tracks none is clean, and the old checks (version line, headings, unread hits) are gone. A private repository opts out with an `[[allow]]` entry and a reason.

— lane: coderipper

## 0.51.0 - 2026-12-14 (proposed, Breaking: two new default-on rules)

**ERR-002 reads TypeScript too.** A `catch` that neither narrows nor rethrows, outside a boundary function, is reported. Still opt-in.

**Portfolio workflow: a 403 from Microsoft's apt repositories no longer fails the protoc install.** On GitHub-hosted Linux runners the sources naming `packages.microsoft.com` are removed before `apt-get update`. Callers get it by moving their pin.

**RDB-001 is built for Rust, opt-in.** `coderipper check RDB-001` gives each tracked `.rs` file to the toolchain's `rustfmt` in check mode, with the project's own settings; one Low finding per file it would change.

**SUP-003 is built for Rust.** `cargo deny check licenses` runs against the project's own `deny.toml`, offline; `tools.lock` pins cargo-deny 0.20.2.

**WSP-008 is built for Rust.** Minimum Rust, formatter settings, lint levels and the pinned toolchain are compared with each `[[sibling_repository]]`.

## 0.50.0 - 2026-12-14 (proposed, Breaking: a new default-on rule)

**EFX-005 reads TypeScript too.** A class method that changes a field of `this` and returns a value is reported. Still opt-in.

**ERR-005 reads TypeScript too.** A `throw new ..Error(..)` inside a `catch` that passes on nothing of the caught error is reported. Still opt-in.

**ERR-007 reads TypeScript too.** A release by hand (`close()`, `end()`, `clearTimeout(x)` and the like) that an `await`, `throw` or `return` after the binding can skip is reported. Still opt-in.

**PRF-004 is built for Rust and TypeScript: a loop tagged hot writes no allocation.** Tag a loop with a comment beginning `PERF-HOT:`. Nothing is reported where nothing is tagged.

## 0.49.0 - 2026-12-13 (proposed, Breaking: four new default-on rules)

**PRF-020 is built: performance claims have a benchmark.** A Rust file with `#[inline(always)]`, a `*_unchecked` call or an `unsafe`
commented as for speed, in a package with no benchmark, is one Low, advisory finding. It is on in `extended` and `portfolio`. Declare a
benchmark kept elsewhere with `[perf] benchmarks = ["<package name>: <tracked path>"]`; turn the rule off as any other. A new refusal:
an `[[allow]]` of PRF-020 whose `reason` names no benchmark link or path is a configuration error.
**PRF-009, PRF-015 and PRF-019 are built** (default on, Low, advisory, Rust): a regex compiled inside a loop, a vector collected only to be
iterated, and a padded `repr(C)` struct of primitive fields. An `[[allow]]` of PRF-009 or PRF-015 also needs a benchmark link or path.

**SUP-018 is built: a copyright holder named in a file header is credited.** A `Copyright (c) YEAR Holder` or `SPDX-FileCopyrightText`
line in the first 15 lines of a source file, whose holder appears in no notice-like file of the repository, is one High, advisory
finding per holder. Default on in `extended` and `portfolio`.

**SUP-019 is built: a provenance record's licence is compared with the one its source publishes.** Records that name a Hugging Face
or GitHub source and a licence (a `*.provenance` file, a table, or prose with exactly one of each) are checked against the source's
public API; a mismatch is High, and a source that cannot be compared is a gap, never a pass. Opt-in, network: `check SUP-019`.

## 0.48.28 - 2026-12-12 (proposed, CI)

**The portfolio workflow installs 0.48.27** (from 0.48.21). Callers pick it up by moving their workflow SHA.

## 0.48.27 - 2026-12-12 (proposed, Additive: an opt-in rule reads a second language)

**COR-002 now reads Python.** `coderipper check COR-002` reports a class whose docstring has an `Invariants:` section (or a paragraph
that starts `Invariant:`) while its body has no `raise`, no `assert`, no pydantic or attrs validator decorator and no `validator=`
argument. A file the grammar cannot parse is named in a note. This adds the `tree-sitter-python` dependency (MIT).

**COR-002 now reads TypeScript.** `coderipper check COR-002` reports a class whose `/** .. */` comment has an `@invariant` tag (or an
`Invariants:` section) while its body has no `throw`, no `assert(..)` or `invariant(..)` call and no schema `.parse(..)` call.
A file the grammar cannot parse is named in a note.

**WSP-013 no longer reports a repository that tracks no patent sweep record.** It is now not applicable there, so a public project can keep
such records outside the repository. A tracked `docs/PATENT-SWEEP.md` is judged as before. The rule therefore no longer shows that a sweep was done.

## 0.48.26 - 2026-12-11 (proposed, Additive: a new opt-in rule)

**COR-002 is built for Rust (opt-in).** It reports a `struct` or `enum` whose own doc comment claims an invariant (a `# Invariants`
heading or a paragraph that starts `Invariant:`) while its file holds no code that enforces it. It runs only when named
(`coderipper check COR-002`). It is a different question from MOD-010, which asks whether a caller can go around a check that exists.
Expected yield on our own code is about one finding (`docs/rules/design-cor-002.md`). TypeScript and Python are not built.

**WSP-003 is built for Rust: internal library version skew.** Declare a dependency with `[[internal_library]]` in `.coderipper.toml`: with `checkout` and `max_behind`, a `Cargo.lock` version trailing that checkout's `v<version>` tags by more releases is reported (Medium); with `retired = "YYYY-MM-DD"`, depending on it from that date is reported (High). With no entry the rule is not applicable.

**WSP-006 is built: code copied across repositories.** Declare another repository's local checkout with `[[sibling_repository]]` (`checkout`, `reason`) in `.coderipper.toml`, and blocks of at least 30 lines that the two share are reported, one finding per pair of files (Low), for Rust, TypeScript and Python. It runs jscpd 5.4.3, pinned like the other delegated tools. With no entry nothing is compared.

## 0.48.25 - 2026-12-10 (proposed, Feature: a new opt-in rule)

**ERR-003 is built in part: Rust, command-line and stdin input, opt-in.** `coderipper check ERR-003` reports an `unwrap`, `expect` or index, within one function, of a value read from `env::args` or `stdin`. It is in no profile, so nothing changes for a default run. Input that crosses a function boundary, network and file input, and other languages are not judged.

**ERR-005 is built in part (Rust, opt-in).** `coderipper check ERR-005` reports `.map_err(|_| ..)`, where the original error is dropped and the new one cannot carry it as its cause (Low severity, Low confidence). A comment beside the site silences it, and so does a receiver whose error carries nothing (conversions, channel sends, lock poison, timeouts, random fill, unset environment variables, literal regexes, C-string NUL checks). In no profile.

**`MOD-011` rooted mode compares root sets.** `[reachability.roots.<name>] expects = ["crate_name::path::function"]` names what that
set should reach; a function it does not reach is reported with the sets that do. `--message-format json` also prints one
`coderipper-item` line per function of the package (`path`, `file`, `line`, `reached_from`).

**MOD-011 runs on crates with `#[napi]` methods.** The visibility rewrite made them `pub(crate)`, which the macro refuses ("only pub method supported by #[napi]"), so the check ended as could-not-run (exit 3). An item marked `#[napi]` now stays `pub`, as a proc-macro entry point does.

**SEC-001 has a first, partial check (Rust, opt-in).** `coderipper check SEC-001` reports a shell script built from values (`Command::new("sh").arg("-c").arg(format!(..))` and its like) and an archive entry name joined to a path with no traversal check (High severity, Low confidence). It is a syntactic floor, not taint analysis. In no profile.

## 0.48.24 - 2026-12-09 (proposed, Additive: SEC-002 precision fix)

**`SEC-002` and `OPS-006` no longer report a Rust field access as a Vault token** (#394). In a `.rs` file, a `vault-service-token`
match shaped like a camelCase field access is not a finding. The one waiver for such a line (vulkane) is removed.

## 0.48.23 - 2026-12-08 (proposed, Additive: MOD-011 rooted mode (opt-in))

**`MOD-011` can judge reachability from declared entry points.** With `[reachability] scip_index` (a `rust-analyzer scip` index of the
workspace) and `[reachability.roots.<name>] items = ["crate_name::path::item"]` in the repository's `.coderipper.toml`, a function of the
package that no root reaches is reported at Info: `pub` is not a root, calls from test code are not edges, and edges are path-resolved, so
two unrelated `resolve` methods are two items. A root that names nothing, an empty root set, a missing index or a stale one is an error.
Source files the index does not hold are named in a note as not analysed.
The graph is the whole workspace: a root or a caller may be in any member, and each package reports its own items. Without these keys
nothing changes.

**`Cargo.lock` takes serde 1.0.230**: 1.0.229 was yanked.

## 0.48.22 - 2026-12-08 (proposed, Fix)

**Portfolio installs 0.48.21.** `CODERIPPER_VERSION` in `.github/workflows/portfolio.yml` moves from 0.48.18 to 0.48.21, which carries the serde_json 1.0.157 update (RUSTSEC-2026-0649/0650).

## 0.48.21 - 2026-12-07 (proposed, Fix)

**`serde_json` 1.0.154 -> 1.0.157 in `Cargo.lock`**, the patched release for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.48.20 - 2026-12-06 (proposed, Fix)

**The real-osv-scanner tests retry when osv.dev is unreachable.** `tests/delegated_osv.rs` runs each scan up to three times, with a pause, but only while the tool's output says osv.dev or the network could not be reached; a wrong answer from a reachable osv.dev fails at once, and after the third try the failure stands (no skip, no `#[ignore]`). Test-only; no change to the shipped crate.

## 0.48.19 - 2026-12-06 (proposed, Fix)

**Portfolio installs 0.48.18.** `CODERIPPER_VERSION` in `.github/workflows/portfolio.yml` moves from 0.48.16 to 0.48.18, the first release that carries the second auth-framework SEC-002 waiver (commit 4d5a2b61, coderipper#392); the waiver list is compiled into the binary. Unblocks auth-framework#525.

## 0.48.18 - 2026-12-06 (proposed, Fix)

**One more reviewed SEC-002 waiver for the auth-framework RFC 9635 example token.** The same line (tests/gnap_rs_first.rs:18) is reported at the squash commit 4d5a2b61 on auth-framework main; line bytes are identical to the already-waived bc718a35. Same value, reviewer pm, expiry 2027-03-06.

## 0.48.17 - 2026-12-05 (proposed, Fix)

**Portfolio installs 0.48.16.** `CODERIPPER_VERSION` in `.github/workflows/portfolio.yml` moves from 0.48.12 to 0.48.16, so callers pinned to a current commit install the current CodeRipper; unblocks auth-framework#524.

## 0.48.16 - 2026-12-05 (proposed, Fix)

**One reviewed SEC-002 waiver for an RFC 9635 example token.** `ciresnave/auth-framework` commit `bc718a35`, `tests/gnap_rs_first.rs` line 18, rule `generic-api-key`: the RFC 9635 section 9.1 example access token, confirmed against the RFC by the PM 2026-12-06. Reviewer `pm`, expires 2027-03-06. Unblocks auth-framework#524.

— lane: coderipper

## 0.48.15 - 2026-12-05 (proposed, additive)

One reviewed SEC-002 waiver for a made-up test literal in ThinkersJournal/AlarmAnt (`src/pcclient.rs`, commit 07a8ff29).

## 0.48.14 - 2026-11-27 (proposed, Additive: own portfolio gate pinned to 25097bf)

**This repository's own portfolio check now runs the 0.48.12 workflow.** `ci.yml` calls `portfolio.yml` at 25097bf (#386, installs 0.48.12) instead of ab618d4 (0.48.9). CI only; no rule, option or exit code changes.

— lane: coderipper

## 0.48.13 - 2026-11-27 (proposed, Additive: the portfolio workflow installs 0.48.12)

**The portfolio workflow installs 0.48.12.** `CODERIPPER_VERSION` in `portfolio.yml` goes from 0.48.9 to 0.48.12 (published 2026-11-27; crates.io `max_version` read 0.48.12; tag `v0.48.12` is 219803b and carries the reviewed auth-framework waiver for the squash commit d9b3937c, `src/tokens/keyring.rs` line 67, #385). Auth-framework's main sweep needs it. Workflow only; no rule, option or exit code changes. `tests/portfolio_version.rs` is the guard. The own `ci.yml` pin moves to this change's merge commit in a follow-up.

— lane: coderipper

## 0.48.12 - 2026-11-27 (proposed, Fixed (additive): one reviewed SEC-002 waiver for auth-framework's squash commit d9b3937c)

**One `[[waiver]]` entry: `private-key`, `src/tokens/keyring.rs` line 67, auth-framework commit d9b3937c7c454a3e92935924327977472a73c322 (the squash merge of #512).** The 55137e13 entry covers the branch history; once #512 was squash-merged the same line is reported at the squash commit, which that entry cannot match. `pkcs8_pem` is a PEM encoder, so the label is armour text and no key material is committed. A local gitleaks 8.30.1 scan of d9b3937c (89 findings in the history) reports exactly one finding in that commit: this one; none at line 72. Same reviewer (pm), evidence route and one-year expiry as the 55137e13 entry, which stays (a sweep of a branch still names it). The embedded-list test and the on/off control cover it; line 72 at the squash commit stays open. Waivers are compiled in: it reaches a sweep after the next publish.

— lane: coderipper

## 0.48.11 - 2026-11-27 (proposed, Additive: own portfolio gate pinned to ab618d4)

**This repository's own portfolio check now runs the 0.48.9 workflow.** `ci.yml` calls `portfolio.yml` at ab618d4 (#383, installs 0.48.9) instead of 881713c (0.48.6). CI only; no rule, option or exit code changes.

— lane: coderipper

## 0.48.10 - 2026-11-27 (proposed, Additive: the portfolio workflow installs 0.48.9)

**The portfolio workflow installs 0.48.9.** `CODERIPPER_VERSION` in `portfolio.yml` goes from 0.48.6 to 0.48.9 (published 2026-11-27; crates.io `max_version` read 0.48.9). 0.48.9 carries the one reviewed SEC-002 waiver for auth-framework (`private-key`, `src/tokens/keyring.rs` line 67, commit 55137e13; #382, f806c77), which 0.48.6 keyed to the wrong commit; auth-framework#512 waits on it. Workflow only; no rule, option or exit code changes. `tests/portfolio_version.rs` is the guard. The own `ci.yml` pin moves to this change's merge commit in a follow-up.

— lane: coderipper

## 0.48.9 - 2026-11-27 (proposed, Fixed (additive): the auth-framework keyring.rs waiver is keyed to the commit gitleaks reports)

**The two reviewed SEC-002 `private-key` waivers for `src/tokens/keyring.rs` (lines 67 and 72, commit ed51577a) are replaced by one: line 67, commit 55137e13b0e919945149a3ff53832735cf7724c1.** The 0.48.6 sweep on auth-framework#512 reported the old pair unmatched (each is itself a Medium) and the finding unwaived. A local gitleaks 8.30.1 scan of the #512 head (878d10dd, `origin/work/day-2026-11-26`; 429 commits, 89 findings in all) reports exactly one finding in that file: `private-key`, line 67, commit 55137e13; none at line 72. Same reviewer, evidence and expiry; replaced, not added. The embedded-list test and the on/off control use the new key, and line 72 and the old commit stay open as controls. Waivers are compiled in, so the fix reaches a sweep only after the next publish.

— lane: coderipper

## 0.48.8 - 2026-11-27 (proposed, Additive: own portfolio gate pinned to 881713c)

**This repository's own portfolio check now runs the 0.48.6 workflow.** `ci.yml` calls `portfolio.yml` at 881713c (#380, installs 0.48.6) instead of 467fd25 (0.48.1). CI only; no rule, option or exit code changes.

— lane: coderipper

## 0.48.7 - 2026-11-27 (proposed, Additive: the portfolio workflow installs 0.48.6)

**The portfolio workflow installs 0.48.6.** `CODERIPPER_VERSION` in `portfolio.yml` goes from 0.48.1 to 0.48.6 (published 2026-11-27; crates.io `max_version` read 0.48.6). 0.48.6 carries the reviewed SEC-002 waivers for the keyring.rs history that auth-framework#512 waits on, which 0.48.1 cannot apply. Workflow only; no rule, option or exit code changes. `tests/portfolio_version.rs` is the guard. The own `ci.yml` pin moves to this change's merge commit in a follow-up (a SHA exists only after the merge).

— lane: coderipper

## 0.48.6 - 2026-11-26 (proposed, Fixed (additive): two reviewed SEC-002 waivers for auth-framework#512)

Two `[[waiver]]` entries (`private-key`, `src/tokens/keyring.rs` lines 67 and 72, commit ed51577a): `pkcs8_pem` is a PEM encoder, so the label is armour text and no key material is committed. Reviewer pm, one-year expiry, CireSnave board 510 A route. A squash-commit pair follows once #512 merges.

— lane: coderipper

## 0.48.5 - 2026-11-26 (proposed, Added: TypeScript COR-007 (additive))

**TypeScript `COR-007`: exact equality against a fractional float literal** (ROADMAP items 8 and 12, fifth rule of the TypeScript module). `==`, `===`, `!=` and `!==` with a literal such as `0.1` or `2.5` as one operand are reported, Medium, one finding per comparison; opt-in (`check COR-007`). Whole-valued literals (`0`, `1.0`, `100`, `1e3`), strings, ordering operators and tolerance comparisons are exact or unaffected and not reported; two variables whose type only a checker knows are not judged. Proof: `conformance-typescript/COR-007` (two seeded defects, a clean twin). Measured false-positive check at `main@60ad815`: 0 findings over 12 portfolio repositories (ThinkersJournal-Community, fam, HumboldtUnifiedKidTracker, ThinkersJournal.com, auth-framework, authframework-site, easyants, ThinkersFoundation, coderipper, surfaceant, SafeImage, OverMind; the TypeScript files each run read: 295, 94, 24, 3, 13, 6, 7, 2, 8, 4, 0 (SafeImage ran no TypeScript module), 2); the seeded fixture finds both planted sites, so the zero is not a dead query.

— lane: coderipper

**TypeScript `ERR-009`: a secret-named value interpolated into an error message** (ROADMAP items 8 and 12, seventh rule of the TypeScript module). `new XError(`...`)` (any constructor whose name ends in `Error`) whose first argument is a template string with a `${...}` substitution that is a plain identifier or a property whose name holds `password`, `passwd`, `secret`, `credential`, `apikey` or `privatekey` is reported. High severity, Low confidence (a name reading, no data flow), one finding per site; opt-in (`check ERR-009`). `token` is deliberately not a secret word (lexers and parsers); calls, literals, plain strings, comments and non-error constructors are not judged. Proof: `conformance-typescript/ERR-009` (one seeded defect, a clean twin that names the user only). Measured false-positive check at `main@60ad815` plus this branch: 0 TypeScript findings over the same 11 portfolio repositories as SEC-004 (ThinkersJournal-Community 295 files, fam 94, HumboldtUnifiedKidTracker 24, ThinkersJournal.com 3, auth-framework 13, authframework-site 6, easyants 7, ThinkersFoundation 2, coderipper 8, surfaceant 4, OverMind 2), each run reporting the rule clean. The unit test was written with the code, so no red run was observed before it; the fixture pair is the proof.

— lane: coderipper

**TypeScript `SEC-004`: TLS verification switched off, or a broken cipher named** (ROADMAP items 8 and 12, sixth rule of the TypeScript module). An object property `rejectUnauthorized: false` is reported, and so is a `createCipheriv`, `createDecipheriv` or `createCipher` call whose first argument is a string literal naming DES, RC4, Blowfish or any ECB mode. High, one finding per site; opt-in (`check SEC-004`). Names inside strings and comments are never read (syntax nodes only); a computed option or cipher name is not judged. Proof: `conformance-typescript/SEC-004` (two seeded defects, a clean twin with `rejectUnauthorized: true`, `aes-256-gcm` and the option named inside a string). Measured false-positive check at `main@60ad815` plus this branch: 0 TypeScript findings over 11 portfolio repositories (ThinkersJournal-Community 295 files, fam 94, HumboldtUnifiedKidTracker 24, ThinkersJournal.com 3, auth-framework 13, authframework-site 6, easyants 7, ThinkersFoundation 2, coderipper 8, surfaceant 4, OverMind 2); the findings that run reports in auth-framework are the existing Rust SEC-004 and are not this rule's. The seeded fixture finds both planted sites.

— lane: coderipper

## 0.48.4 - 2026-11-26 (proposed, Fix)

**One reviewed SEC-002 waiver for vulkane (additive).** `waivers/secrets.toml` waives gitleaks finding `vault-service-token` at `ThinkersJournal/vulkane` commit 9ac77dcb, `vulkane/src/safe/physical.rs:680`: a one-letter closure variable reading the Vulkan field `storageBuffer16BitAccess`, not a credential. CireSnave board 510, verbatim "510: A". Reviewer pm, expires 2027-11-26; renew by 2027-11-01 with new `reviewed` and `evidence`. Reported as Info (waived), not hidden.

— lane: coderipper

## 0.48.3 - 2026-11-25 (proposed, Docs)

**Own portfolio pin moved to 467fd25** (the commit that installs 0.48.1 for the portfolio gate): additive, CI-only, no rule or output change.

— lane: coderipper

## 0.48.2 - 2026-11-24 (proposed, Docs)

**The portfolio workflow installs 0.48.1, and this repository's own pin moves to 56b8982.** `CODERIPPER_VERSION` in `portfolio.yml` goes from 0.48.0 to 0.48.1 (published 2026-11-24, tag `v0.48.1` on 56b8982); the CHANGELOG heading of 0.48.1 is now a dated release heading (0.48.0 already was). Workflow and docs only; additive, no rule, option or exit code changes. `tests/portfolio_version.rs` is the guard.

— lane: coderipper

## 0.48.1 - 2026-11-24 (Fixed; published to crates.io, tag v0.48.1)

**`MOD-011` no longer reports a documented `pub` associated const of a public type as code nothing calls.** The reachability check graded the methods of a public type as interface but not its associated consts, so the status codes of a binding crate (`impl cublasStatus_t { pub const SUCCESS: Self = ..; }`, reached through `pub mod status` and `pub use`) came out Medium "zero callers" while the same type's documented methods came out Info. The surface walk now records them (`const_sites`, `const_documented_sites`; a `pub use` out of a private module reaches them through the existing re-export sets), kept apart from `public_sites`, so the API budget does not change. Graded as a method is: documented is library API (Info), undocumented is exported (Info); a const of a type in a private module nothing re-exports stays Medium. **Output change: findings can only drop in severity; no new finding is produced; additive, no rule id, option or exit code changes.** **Measured by the coderipper lane on baracuda@5aeda2921 from the findings of its CI run 45205066007 (coderipper 0.47.15):** 322 Medium MOD-011 findings, all `pub const`, in 21 `-sys` crates (`baracuda-cuda-sys` 149, `baracuda-nvml-sys` 13, others); 0 named in the crate's own tests, examples or benches, 0 in any dependent crate's code, 0 in a doc example (3 bare-name hits are doc-comment prose); control: 186 of the 1763 `pub const`s in the 27 `-sys` crates are named by their wrapper crates and none is among the 322. Fixture crate at this change: a documented `pub const` on a type in `pub mod status` went Medium to Info, the documented method beside it stayed Info, and a const on a type in a private module nothing re-exports stayed Medium. Tests: `a_pub_associated_const_of_a_public_type_is_recorded_apart_from_the_budget`, `an_associated_const_of_a_type_in_a_private_module_nothing_re_exports_is_not_recorded`, `an_associated_const_of_a_type_a_pub_use_names_out_of_a_private_module_is_re_exported`. Not re-run on the full baracuda sweep. (Tell the PM: baracuda's remaining Medium after this is SUP-004 and SUP-016.)

**`SUP-016` per-file licence gate, opt-in (ROADMAP row 18; decided by pm-platform 2026-11-22: opt-in settings on the one id, no new id).** A repository that sets `[sup016] gate = true` in its own `.coderipper.toml`, with `licence = "<SPDX expression>"` and `extensions = [".rs", ..]`, gets the contract of the portfolio's `spdx_gate.py`, so it can retire the script: every tracked file of a listed extension declares the SPDX identifier tag in its first `header_window` lines (default 10) and the identifier equals `licence` (the order of `OR` operands does not matter); fewer than `min_files` (default 20) stamped files is one finding and nothing else is judged (an empty population is not a pass); a tracked source extension in neither `extensions` nor `[sup016.not_stamped]` is a blind spot, and a `not_stamped` entry the tree no longer has is stale; `[sup016.holdout]` paths (a file whose licence is someone else's decision, with the reason) that are not tracked stamped files are stale; and a tracked file containing the word copyright that is not a licence file, a changelog, a notice, a holdout or a `copyright_expected` fragment is reported. Each finding is High with High confidence, so an opted-in repository reads red. Without the opt-in nothing changes. **Measured against the script** on a clone of `consent` at b5b8c41 (37 tracked source files; the script passes it): with the same six seeded defects the script and the rule name the same three files with no header, the same one with another licence, the same uncovered extension and the same copyright notice, and both pass it unseeded once the script's own five prose files are listed in `copyright_expected` (`tests/sup016_gate.rs` carries the seeded case). Differences kept on purpose: a file git takes for binary is skipped by the copyright survey; the repository's own `.coderipper.toml` is an expected copyright match (its key is named `copyright_expected`). Not built: a gate on files outside git, writing headers (the gate never writes).

## 0.48.0 - 2026-11-24 (BREAKING: MSRV 1.90, a C compiler to build, TypeScript module)

**A rule claimed by several modules is now asked of every one of them (library: `Composite`).** It used to go to the first claiming module only, so a rule that applies to two languages could not be served by a Rust module and a TypeScript module at once. The merge: the rule ran when any part ran it; findings are all the parts'; notes keep the name of the part that wrote them (`[typescript] ...`); a part that reports an error, or sends no result for the rule, makes the rule an error that no other part's `ran` can hide (its other findings are withheld and counted in the detail); a rule every part skipped stays skipped, naming each reason; a rule claimed by one part is passed through unchanged. The coverage report reads the claim that covers the language it is reporting, and two claims of one rule for different languages are no longer a "claimed twice" problem. No change to the module protocol or the hello contract. Mutations of the three merge rules (ran = any, summed counts, the erroring part) are each caught by a test.

**TypeScript `ERR-011`: a number parse whose failure is replaced on the spot by a literal** (ROADMAP items 8 and 12, third rule of the TypeScript module). `parseInt(..)`, `parseFloat(..)`, `Number(..)`, `Number.parseInt(..)` or `Number.parseFloat(..)` as the left operand of `||` with a literal on the right (`parseInt(s, 10) || 0`) is one Medium finding at Medium confidence per site, because a failed parse (`NaN`) quietly becomes the literal; a comment on the line or the line above saying the fallback is meant (default, fallback, lenient, best effort, on purpose, deliberate, intentional) silences it. Opt-in (named), as for Rust. Proven by a seeded defect and a clean twin in `conformance-typescript/ERR-011`. Measured at the commit that adds it on the committed trees of four of our own TypeScript repositories (295, 94, 24 and 3 files read): 1 site in all (a version-segment `parseInt(n, 10) || 0` in `fam`, a real parse fallback with no comment), 0 in the other three. No false-positive rate is claimed from one site.

**TypeScript `EXT-003`: a method of an implementing class that only throws "not implemented"** (ROADMAP items 8 and 12, fourth rule of the TypeScript module). In a class declaration with an `implements` clause, a method whose body has at most three statements and holds a `throw` of a string or template saying not implemented, not supported or unimplemented is one Medium finding at Medium confidence, the same shape as the Rust rule. Opt-in (named). Classes that only `extend`, and stubs in classes that implement nothing, are not read. Proven by a seeded defect and a clean twin in `conformance-typescript/EXT-003`. Measured at the commit that adds it on four of our own TypeScript repositories (295, 94, 24 and 3 files read): 0 findings in all four, with the same binary finding the seeded defect (control). Only 3 of those files declare an `implements` class (all in one repository), so this shows no false positive on them and says little about how often the rule finds a real stub.

**A TypeScript module, on tree-sitter (ROADMAP items 8 and 12, first slice).** `coderipper check ERR-001` now reads the tracked `.ts`, `.tsx`, `.mts` and `.cts` files (not `.d.ts`, tests, fixtures, `node_modules`, `dist`, `vendor`) with `tree-sitter` 0.27 and `tree-sitter-typescript` 0.23 and reports a `catch` block whose body is only braces, Medium severity at High confidence (the catalog default for ERR-001), at the line of the `catch`; a block holding a comment is the "say why dropping it is safe" the rule allows and is not reported. A file the grammar cannot parse cleanly is named in a note, never read as clean. ERR-001 stays opt-in (named, as before). The coverage report gets a `typescript` line served by the module (43 of 219 covered, 176 not yet implemented, measured at this change on a one-file TypeScript repository; ERR-001 is proven by a seeded defect and a clean twin in `conformance-typescript/ERR-001`, run with `coderipper conformance --module typescript --fixtures conformance-typescript`), and TypeScript is no longer listed as an unchecked language. **The minimum Rust version is now 1.90** (tree-sitter 0.27 requires it; CireSnave permitted raising it, 2026-10-08; breaking for a consumer on 1.89). **Building from source now needs a C compiler** (the grammars are generated C parsers compiled by `cc`; prebuilt binaries need none; PM ruling 2026-11-21). Not built: the other TypeScript rules and JavaScript files. Measured at ac6c6a7 on the committed trees of four of our own TypeScript repositories (295, 94, 24 and 3 files read): 3 findings in all, 0 in three of the four repositories; each of the 3 is a one-line `try { cleanup() } catch {}` around a best-effort call (a socket close, a chmod) with no comment saying why, so all 3 are the pattern the rule names, and none is a bug (the remediation is a comment). No false-positive rate is claimed from 3 sites.

**TypeScript `TYP-006`: a non-null assertion (`value!`) with no stated invariant** (ROADMAP items 8 and 12, second rule of the TypeScript module). One Medium finding per file at high confidence, naming the first site and the count; a `// INVARIANT`, `// SAFETY` or `// UNWRAP-OK` comment on the same line or the line above justifies a site, as in the Rust rule. `!==` and a definite-assignment `value!: T` are not sites. Opt-in (named), as for Rust, because it fires widely. Proven by a seeded defect and a clean twin in `conformance-typescript/TYP-006`. Measured at 8c52ed5 on the committed trees of four of our own TypeScript repositories (files read, files flagged): 295 and 33, 94 and 24, 24 and 1, 3 and 0. Of five flagged sites read by hand, all five are real `!` assertions on an indexed or looked-up value (`rows[0]!`, `map.get(k)!`); `bytes[i]!` inside a bounded loop is the pattern the rule names and an owner may call it justified, which is why the rule stays opt-in. No false-positive rate is claimed from five sites. Not built: the other TypeScript rules and JavaScript files.

**WSP-011 reads a permission wall as "unverifiable with this token", not as a failure to run.** With a token that has push but not admin, the branch document shows the required checks, but `GET branches/<branch>/protection` answers 404 "Not Found" (or 403): the 0.47.18 sweep on auditant exited 3 on that alone, while the owner's token read 7 required contexts. A 403 or 404 on that call is now one Info finding saying the settings are unverifiable with this token, naming what was not checked (enforce_admins, force-push, deletion) and still judging the required-checks presence; a gateway error or any other failure stays an error, and a repository whose settings are readable is audited as before. Found by the PM, decided by this lane. Red-first tests for 404 and 403 and a control that readable settings are still audited; the mutation "404 is an error again" is caught.

**WSP-012 reads one or more added changelog fragments as the version bump.** It read exactly one, and reported "still has version" for a pull request with two or more, against `changelog.d/README.md` (several fragments are stamped together under one version) and the one-PR-per-group rule. No fragment and no bump still fires; a fragment the base already had does not count. Found by coderipper-c on #370 and decided by this lane: the rule was wrong, not the README.

## 0.47.21 - 2026-11-23 (proposed, Fix)

**SUP-004 reports the line where the dependency is a key.** A finding for a git or path dependency named `g` pointed at the first line that contained the letter `g` (usually line 1 of `Cargo.toml` or `package.json`); it now points at the line where the name is a key, so a line-scoped `[[allow]]` waiver (`check`, `file`, `lines`) lands on the right dependency. Pinned by a test.

**DOC-009 text corrected (claims audit):** the catalog and rules page now state the ten-page minimum, `docs/` or `doc/`, the glossary filename rule and the term forms the rule reads. Behaviour unchanged.

**ERR-001 catalog severity is Medium**, which is what the rule emits (the catalog said high). The OPS-010 module note lists every directory it skips (`fixtures`, `fixture`, `bench`, `benches`, `benchmarks`, `measure`, `xtask`, `testdata`, `*-bench`, `*_bench`), with a test for two more. New tests name the claims six audit rows had rested on a probe for (TYP-007 `bool` alias, EXT-007 `pub(crate)` and `#[automock]`, SEC-004 int array, `UnboundKey` and `const`); all held. The audit table's counts are corrected (follows #370, from its review).

## 0.47.20 - 2026-11-22 (proposed, Changed)

**ROADMAP refreshed at `main@1bf86b2` (0.47.17).** A new "since 2026-10-20" bullet carries the re-measured Rust coverage (228 rules apply, 114 covered with no tool installed, 101 not yet implemented, 13 claimed but not yet proven; debug build, `--coverage=full`, one-file Rust repository) and marks the two October bullets it supersedes ("Rules that run", "the default ruleset is still the five classic checks": the default became `extended` in 0.9.0). Item 8 now says it is unblocked and not started (no TypeScript module under `src/module`). A queue note keeps rows 12-16 in order behind item 8 and the parser choice, not behind demand (CireSnave 6.31), and retires the stale note that the census and language-options documents were not on `main`. Not re-measured: TypeScript, the language-neutral count, crates.io (last read 2026-10-14), the 2026-10-20 bar.

## 0.47.19 - 2026-11-21 (proposed, Fix)

**API-004 and OPS-010 claims audit:** the API-004 finding read "carries no the version it began in (`since`) and no a note"; it now reads "lacks the version it began in (`since`) and a note (...)". OPS-010 has always skipped binaries under fixtures, testdata, measure, xtask and bench directories; its catalog text now says so. Behaviour unchanged, both pinned by tests.

**ERR-001 text corrected (claims audit):** the rule and its catalog entry said the `if let Ok(..)` form covers "read, write and flush methods". The list is `read_to_string`, `read_to_end`, `write_all` and `flush`; a bare `read` or `write` (a lock has them too) is not read. The behaviour is unchanged and now pinned by a test. Opt-in rule, so no run changes.

**SEC-009 and the claims audit:** SEC-009 now pins its 37 checkov checks (and REL-005 its 4) with a test; no text or behaviour change. The audit of 11 more rules (CON-002, CON-006, SEC-004, TYP-007, TST-003, SEC-012, MOD-009, EXT-007, TYP-001, MOD-001 and the delegated tools' wiring) found them proven; the table is `docs/rules/AUDIT-TABLE-0.47.17.md`.

**OPS-012 text corrected (claims audit):** the stdin-without-`-` form is read only for a binary that takes arguments and only when stdin is read as data (a stdin that only feeds `read_line` is a prompt); the catalog text now says so. Behaviour unchanged, already pinned by a test. The other nine OPS-012 forms were probed on 20 scratch crates and behave as documented.

## 0.47.18 - 2026-11-21 (proposed, Fixed)

ARC-002 no longer reads `pub(crate)`, `pub(super)` or `pub(in path)` as a reference to the module the path names: a visibility restriction is not a dependency, so it no longer closes a false cycle (reported from auditant, `pub(crate) fn check_hash`).

**SUP-022 to SUP-026 are built: the licence and attribution check, over `LICENCE-MANIFEST.toml`** (default on in `extended` and `portfolio`, advisory **Low** (SUP-026: **Medium**, see below); not applicable in a repository that does not track the file). One schema, shared with licence-tools (`docs/MANIFEST-SCHEMA.md`, a REUSE.toml superset with `origin-*` keys and a separate `[[snippet]]` table for line ranges), and the same checks as its reference validator `tools/licence_manifest.py`: **SUP-022 (LM-001)** the manifest does not parse or breaks the schema (an unknown key is an error); **SUP-023 (LM-002)** a required file, the notice that names `origin-copyright` on a line with `copyright`, `(c)` or the copyright sign, or the licence text is not tracked (a credit in prose is not a notice); **SUP-024 (LM-003)** a tracked file says `Origin:`, `derived from`, `ported from` or `vendored` in its first 60 lines and no entry covers it (licence texts are never read; a marker in `.md`, `.markdown`, `.rst`, `.txt` or `.tsv` is an info note; a `[[snippet]]` covers only marker lines inside its inclusive 1-based range); **SUP-025 (LM-004)** an entry's path matches nothing git tracks; **SUP-026 (LM-005)** an entry's `SPDX-License-Identifier` holds a licence its `origin-licence` forbids (a compatibility table ported from licence-tools, advisory data and not legal advice; **a conflict is Medium** because any incompatibility blocks, CireSnave 2026-11-21; an id the table lacks is an info note. Apache-2.0 into GPL-2.0-or-later conflicts; MPL-2.0 into GPL-3.0/LGPL-3.0 and LGPL-2.1-only into GPL-3.0/AGPL-3.0 are allowed; an MPL-2.0 Exhibit B notice in a covered or `requires` file limits the code to MPL-2.0). Files are enumerated from the index and read as committed at `HEAD`. Run it with `coderipper check SUP-023 --project <repo>` (any of the five ids). Not seen: copied code that carries neither a marker nor an entry. The ids are permanent (allocated 2026-11-19, `docs/DESIGN-LICENCE-ATTRIBUTION.md` section 4). Evidence: unit fixtures in the shapes of the validator's own tests, a seeded-defect and clean-twin conformance pair per rule, and a run over a clean export of Baracuda `origin/main` with a hand-written entry for `crates/baracuda-ozimmu-sys/**` (SUP-023 fires for the missing RIKEN notice).

## 0.47.17 - 2026-11-20 (proposed, Fix)

**Every Rust rule now says so when the only Rust file it was given could not be parsed, instead of answering "the repository tracks no Rust package source".** A repository whose Rust source did not parse (a syntax error, a file `syn` cannot read) was reported by the 21 rules below as not applicable, which said that there was nothing to check when one file had not been read. The 0.47.14 batch (RDB-002, REL-002, ERR-002, TYP-004, ERR-007, OPS-002) already answered with a note that names the file; this change gives the other Rust rules the same answer through one shared helper (`rust_package::nothing_to_read`), which keeps each rule's own not-applicable sentence for the repository that really has no Rust source: CON-005, CON-010, CON-012, COR-003, COR-006, COR-007, COR-012, CON-008, REL-001, EFX-005, ERR-011, EXT-001, EXT-003, EXT-007, RDB-003, RDB-004, SEC-005, ERR-009, TST-009, TYP-005 and TYP-007. A finding is never added or removed by this: only a repository whose Rust source is entirely unparsable changes, from "not applicable" to "noted, naming the file". One table-driven test runs every rule of the registry over such a repository, lists the 52 rules that name the file, and fails if any rule answers "tracks no Rust package source", so a rule added later cannot skip it. Found by the claims audit of 2026-11-17 (the sole-unparsable-file row).

**The throwaway checkout is cut off from a stray `Cargo.toml` above the temp directory, and a rule that could not run is named in the summary instead of reading as "no findings".** `cargo metadata` looks for a workspace root by walking up from the package, past the checkout into the temp directory and beyond. A stray `Cargo.toml` there (an orphan `[workspace]` whose member did not exist) made it fail in the checkout of a repository that is not itself a workspace root, so MOD-011, ERR-012, RDB-014 and OPS-011 "failed to run" on the portfolio sweep of humboldt (exit 3). The checkout's scratch directory now holds a `[workspace]` manifest naming the package being analysed, which ends the search there (tested with a decoy manifest above the temp root, for a package at the checkout root and for one below it; `exclude` does not stop the search and a `members` list that names only `wt` fails for a nested package, so the member is the analysed package's own directory; listing every tracked package was tried and failed on this repository's own conformance fixtures, which are defective on purpose: a missing path dependency, no target, a duplicate package name). The `--workspace` session has no single package and lists the top-most tracked manifests; nothing is written when the checkout's own root is a workspace. Separately, the human summary now ends its "rules passed" line with the rules that could not run, by id, and the JSON summary line carries them as `rules_could_not_run` (present only when one failed); both say that a rule that failed is not a rule that found nothing. The exit code is unchanged.

## 0.47.16 - 2026-11-19 (proposed, Fix: the portfolio workflow installs CodeRipper 0.47.15)

**The reusable portfolio workflow now pins `CODERIPPER_VERSION` to 0.47.15 (was 0.47.13).** 0.47.15 is published (tag `v0.47.15`, crates.io), and it carries the reviewed SEC-002 waivers for commy-sdk-rust history that 0.47.13 does not have, so a repository calling this workflow at a commit with the old pin installed a binary that could not apply them. No code change; `tests/portfolio_version.rs` is the guard (the pin must equal the newest published version).

## 0.47.15 - 2026-11-19 (proposed, Fix: MOD-011 missed every item rustc reports in a large group)

**MOD-011 (`reachability`) reported nothing for a dead item that rustc reports as part of a large group, and big impls will now show more findings.** When rustc finds many unused items at once it writes ONE warning ("multiple methods are never used", also "multiple associated items|associated functions|associated constants|variants|fields are never used") that names none of them and gives each its own span. The check paired names from the message with the spans, so a group with no names produced no hits: a crate with ten unused private methods in one `impl` got zero findings where rustc printed one warning. The name of each item is now read from the text rustc highlights at its span (the `text` of the span in the compiler's JSON), and an item whose span lies in macro-expanded code and cannot be named is counted in a note instead of vanishing. **Published behaviour corrected; findings only appear, none disappear.** Rule id, severity, confidence, advisory lifecycle and the grading (Info for library API, exported, test-only; Medium otherwise) are unchanged. The catalog text and the module documentation said each item the lint reports is a finding; that is now true, and says what is still not read.
**Evidence.** A seeded crate with ten unused private methods: before the fix 0 findings, now ten (test `ten_unused_methods_in_one_impl_are_ten_findings_not_silence`; the unit test `ten_unused_methods_that_rustc_groups_without_names_are_all_reported` fails with 0 hits when the fix is reverted); a real rustc JSON line for such a group is the fixture of `a_span_keeps_the_text_rustc_highlights_and_a_group_names_none_in_its_message`. On Fuel (`origin/main`): see the PR body for the finding counts before and after.

**SEC-002 now waives seven history-only false positives of `ciresnave/commy-sdk-rust`, visibly (Info, never silent).** Each entry names one gitleaks finding by repository, full commit SHA, file, rule and line, and nothing else; expiry 2027-02-17. Each commit was read by the lane before its entry was written, and none holds a credential or key material. Three kinds: `generic-api-key` on a made-up password in a unit test that checks `Debug` output hides secrets (`src/message.rs`: `c6722fca` line 479 on main, its pre-squash branch commit `3946acc2` line 464, and `4e7b7b09` line 479 on `refs/pull/5/head`); `private-key` on placeholder text between PEM markers in a demo helper that never held a key (`src/examples_support.rs`: `c17d127d` line 142 and `80ab969f` line 145 on main, `debf24bb` line 142 on a pull-request ref), removed from the tree in 0.19.2; and `generic-api-key` on a roadmap row that quotes that test fixture while recording that it is not a secret (`ROADMAP.md`, `54422f26` line 17, a pull-request ref). Pull-request refs are history and stay scanned; they cannot be deleted, so they are waived instead. The scan on a single-branch clone of main went from three Critical findings to three waived Info findings. A test proves the entries match exactly these seven fingerprints and that the next or previous line, another file, another rule, another commit or another repository stays reported.
**Corrected in the same change (a flaw in 0.47.13's stale-waiver check):** an entry whose commit is in the repository but is reachable from no ref (an object left behind after a branch was deleted, not yet garbage-collected) is not scanned by gitleaks, so its waiver names nothing to find; the check treated it as present and reported a Medium "waiver names a finding that no longer exists". It now counts a commit as scanned only if a ref or `HEAD` reaches it. Test `a_commit_left_over_after_its_branch_was_deleted_is_not_scanned` (reverting to the object-exists test fails it).

**SEC-012 (`no-debug-on-secrets`) read any mention of a secret field in a hand-written `Debug` as printing it.** A `Debug` that prints `<set>` or `<none>` from `self.credentials.is_some()` shows whether the secret exists and never what it is, yet it was reported (HumboldtUnifiedKidTracker `SmtpConfig`). A field used only in a presence test (`is_some`, `is_none`, `is_empty`, `is_ok`, `is_err`) is now not read; any other read that prints the value still is, and `self.token_type` no longer counts as a read of `self.token` (the whole field name is matched). **Findings only disappear for impls that print nothing of the value; rule id, severity and the derived-`Debug` case are unchanged.** The second shape of that report, a field whose type is a newtype whose hand-written `Debug` prints a hidden marker (`Passphrase(<hidden>)`), was already read as redacted since 0.47.9 (#360, nested types); a test now pins the exact humboldt shape. Evidence: three tests with the humboldt code, two of which fail when the change is reverted; a plain `Option<String>` passphrase under a derived `Debug` still fires.

## 0.47.14 - 2026-11-18 (proposed, Fix)

**Claims audit of the six Rust rules added in 0.47.12 (RDB-002, REL-002, ERR-002, TYP-004, ERR-007, OPS-007) and the MOD-011 extern-block change: four wrong claims corrected, every other documented claim now has a named test.** Each claim of a rule's module documentation, catalog `checked_today` and changelog entry was probed with a test; the four that failed are fixed. **(1)** `RDB-002` did not honour an inner `#![allow(non_snake_case)]`, `non_camel_case_types` or `non_upper_case_globals` on a file or module (see the entry above; the allow covers its own lint and its own scope). **(2)** `RDB-002` did not recognise `#[unsafe(no_mangle)]` and `#[unsafe(export_name = "..")]`, the edition-2024 spelling, so FFI exports written that way were reported; they are now left alone like `#[no_mangle]`. **(3)** `REL-002` read any call of a function with fixed or no arguments as a fixed delay, so `sleep(delay())` was reported as "no backoff" although the documentation says a fixed delay is one written out in the call; only a constructor path (`Duration::from_millis(100)`, `time::Duration::from_secs(1)`) with literal arguments, a literal or a `SCREAMING_CASE` name is fixed now. **(4)** A repository whose only Rust source file did not parse got "not applicable: tracks no Rust package source" from `RDB-002`, `REL-002`, `ERR-002`, `TYP-004`, `ERR-007` and `OPS-002`, which is false and names no file, while the documentation says an unparsable file is named in a note and never read as clean; it is now a note naming the file (`rust_package::nothing_to_read`; the other Rust rules that call `load` have the same pattern and are not changed here). Also: the `ERR-002` documentation said a bare `catch_unwind` counts when the file imports it; the code (and now the documentation) counts any call whose path ends in `catch_unwind`. Tests: the `claims` module of each of the six rules, `extern_block_*` tests for MOD-011 and the batch tests in `module::neutral::tests`. **Stated, not proved:** the `MOD-011` extern-block change's end-to-end effect (a finding at an extern symbol is graded Info, not Medium) is covered by classifier unit tests and by the coderipper lane's measurement on five `-sys` crates (Medium 2855 to 4, prototype build, `--no-config`), not by an end-to-end test; the full table of claims, proving tests and verdicts is `docs/rules/AUDIT-TABLE-0.47.12.md`.

**OPS-002 is built, for one of its three halves: an environment variable that the code reads is documented (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and collects each named read of the process environment: a call of `env::var("NAME")` or `env::var_os("NAME")` (`std::env` included) with a string literal, and a clap `#[arg(env = "NAME")]` (or `#[clap(..)]`). A name is reported when it looks like an environment key (upper-case letters, digits and `_`, three characters or more), is not one the platform or toolchain provides (`HOME`, `PATH`, `USER`, `USERPROFILE`, `SHELL`, `TMP`, `TEMP`, `TERM`, `LANG`, `CI`, `NO_COLOR` and the like, and any name starting `CARGO_`, `RUST_`, `XDG_`, `LC_`, `GITHUB_` or `RUNNER_`) and appears as a whole word in no tracked documentation file (`.md`, `.markdown`, `.txt`, `.rst`, `.adoc`, a file named `.env*`, `*.example` or `*.sample`, outside vendored, test, fixture and conformance directories; a `CHANGELOG` is not documentation). One finding per name at Low severity and Medium confidence, at its first read, subject the name. It is opt-in (`coderipper check OPS-002`): the record also asks that a key has a default and is used, which this does not read; a name built at run time, a read through a wrapper or a configuration crate (`config`, `figment`, `envy`), a clap builder's `.env("NAME")` and the other languages are not seen. Fixtures `conformance/OPS-002/{defective,clean}`. **Measured on the working trees of four of our repositories (2026-11-19, a debug build of this change, `check OPS-002`):** 59 names in 2 repositories (auth-framework 57, PersistAnt 2; Unpopped and agent-loop read clean; on 2026-11-16 PersistAnt gave 3, the repository's documentation has changed since), and coderipper itself reads clean after `PATHEXT` and the other platform names were added. The sample found one platform variable read as configuration (`PROCESSOR_IDENTIFIER`, now left out); how many of the 60 are real gaps was not measured beyond a spot read of five, so the rule's precision is not claimed.

**RDB-002 now honours an inner `#![allow(non_snake_case)]`, `non_camel_case_types` or `non_upper_case_globals` on a file or a module, as its documentation said.** In 0.47.12 the module and file level only read `nonstandard_style`, so a file or module that allowed one naming lint still had every name of that kind reported, contradicting the rule's module documentation, its catalog `checked_today` and its changelog entry. Found by a claims audit of the rule's own documents against its code. The allow now covers its own lint (a file that allows snake case still has a lower-case type name reported) and only the scope it is written in (a module's inner allow does not reach code after the module). `nonstandard_style` still covers all three. Test: `an_inner_allow_of_a_file_or_module_covers_only_its_own_lint_and_its_scope`.

## 0.47.13 - 2026-11-17 (proposed, Feature: SEC-002 reviewed waivers (CodeRipper-side, visible))

**SEC-002 can now waive a verified false positive from outside the repository.** A repository cannot silence its own secret scan, so a false positive in
history that no commit can fix (ThinkersJournal/secretant: gitleaks `generic-api-key` reading a cipher name in changelog prose as a key, in two CHANGELOG commits)
kept SEC-002 red. `waivers/secrets.toml` in this repository, shipped inside the binary, now lists the exact finding (repo, commit, file, rule, line), the
reviewer (`pm`), the date, the evidence and an expiry (at most 365 days). A waived finding is reported as **Info**, not dropped, and does not gate. An expired
entry returns the finding as **Medium** ("waiver expired"); an entry whose commit is in the scanned history but which names no finding any more is **Medium**
too ("names a finding that no longer exists"). Matching is exact: another line, commit, file, rule or repository is not waived, and a repository's own
`.gitleaksignore` still has no effect. Two entries added (secretant, the two commits). Rule ids and aliases untouched. **Cargo.lock refreshed** (lock-only, two commits; SUP-015 reported 22 then 3 locked-behind crates): `zip` 9.4.1 to 9.7.0 (a minor bump of a direct dependency; it brings `nix` 0.32.0 on Unix targets, `constant_time_eq` and `zeroize_derive`), `clap` 4.6.7 to 4.6.8, `flate2` 1.1.10 to 1.1.11, `ureq` 3.5.1 to 3.5.2, `syn` 3.0.9 to 3.0.10 (plus `syn` 2.0.119 as a new transitive dependency), the `regex` trio and 15 more patch releases; nothing held back by a pin. Release notes read for `zip` (nothing on zip64, name encoding or path handling; coderipper only reads one member of an in-memory archive), `syn` (a patch on the 3.x line, a failure-path scanning change), `nix` (Unix-only, via `zip`) and `regex` (dev-dependency only); the other patch bumps were not read. The full suite and `cargo deny check` pass on the result. **Also corrects the 0.47.12 documentation** (RDB-002 inner allows and `unsafe(no_mangle)`, REL-002 computed delays, the unparseable-only-file note of five Rust rules): see the "Corrections 2026-11-17" paragraph at the top of the 0.47.12 entry; the behaviour fixes are in 0.47.14 (#363). Measured, not shipped: an anchored
algorithm-name allowlist on `generic-api-key` (3/0, 5/5, 15/15 findings on three repositories) would make those two entries stale; see
`docs/secret-waivers-design.md`. Evidence: secretant's full history scanned with the old and the new binary, three Critical before, two Info plus the unrelated
lane-branch hit after.

## 0.47.12 - 2026-11-16 (proposed, Feature: a new opt-in rule)

**Corrections 2026-11-17 to what 0.47.12 documented.** A claims audit by the coderipper-c lane found four places where this release's documentation does not match its behaviour; each was checked again here against main 2c7a08d with a seeded repository, except where it says otherwise. The fixes are in 0.47.14 (#363, not on main yet); 0.47.13 corrects the documentation, the catalog text and this entry. 0.47.12 is not yanked. **Two of the four are false findings in the published behaviour (2 and 3), not only wrong words.**

1. **RDB-002, an inner allow (wrong claim).** The entry below, the rule's documentation and its catalog `checked_today` said an allow of a naming lint is honoured "also as an inner attribute". What 0.47.12 does: an allow (or expect) on the item itself of `non_snake_case`, `non_camel_case_types`, `non_upper_case_globals` or `nonstandard_style`, and, for a whole file or module (an inner attribute), `nonstandard_style` only. An inner `#![allow(non_snake_case)]` (or either other lint) does **not** silence the names under it, so a file that relies on one still gets findings. Fixed in 0.47.14. Checked: an inner `non_snake_case` allow, the name was reported; an inner `nonstandard_style` allow and an outer `non_snake_case` allow, it was not.
2. **RDB-002, `#[unsafe(no_mangle)]` (false findings, and the docs said such items are not read).** The rule recognises `#[no_mangle]` and `#[export_name]` but not the edition-2024 spelling `#[unsafe(no_mangle)]`, so the name of an FFI export written that way is reported as not snake_case. Fixed in 0.47.14. Checked: `#[unsafe(no_mangle)] pub extern "C" fn BadFfi()` was reported and `#[no_mangle]` on the same shape was not; the `#[unsafe(export_name = ..)]` spelling goes through the same code and was not run separately.
3. **REL-002, a computed delay (false findings, and the docs said a fixed delay is written out in the call).** A sleep whose argument is a call with no arguments, `sleep(next_delay())`, was read as a fixed delay, so a loop whose delay is computed got a "no backoff" finding. Fixed in 0.47.14. Checked: `sleep(next_delay())` was reported and `sleep(delay(n))` was not. A call with fixed arguments (`sleep(delay(100))`) is also read as fixed, which the audit counts as the same defect; whether 0.47.14 changes it was not run here.
4. **RDB-002, REL-002, ERR-002, TYP-004 and ERR-007, an unparseable only Rust file (wrong claim).** Their documentation says a file `syn` cannot parse is named in a note. That holds when other Rust files are read, but when it is the repository's only Rust file the run says "not applicable: the repository tracks no Rust package source" and does not name it. Fixed in 0.47.14. Checked on all five; OPS-007 reads flag registries, not Rust, and does not have this defect.

The audit also reports a wording fault in ERR-002's module documentation (behaviour unchanged); it is not identified or changed here and is left to 0.47.14.

**ERR-002 is built: a catch-all handler sits only at a boundary (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and reports a call of `catch_unwind` (`std::panic::catch_unwind`, `panic::catch_unwind`, a bare `catch_unwind`, or a `.catch_unwind()` method) in a function that is not a boundary: not `main`, not a function of a binary target (`src/main.rs`, `src/bin/..`), not a function with a boundary word among its `_`-separated words (`run`, `serve`, `handle`, `handler`, `dispatch`, `worker`, `listener`, `supervise`, `supervisor`, `boundary`, `entry`, `entrypoint`, `extern`, `ffi`, `callback`, `trampoline`: `run_server` is one, `truncate` is not), and not under a `//` comment on the call's line or in the three lines above that says why (`boundary`, `outermost`, `top-level`, `ffi`, `isolate`, `supervis`, `must not unwind`, `across the`). One finding per call at Medium severity and confidence, subject `<file>:<function>`. It is opt-in (`coderipper check ERR-002`): the panic catcher is the only catch-all Rust has, so a swallowing `Err(_)` arm is `ERR-001`'s and is not read here, and a boundary the project declares elsewhere is not seen (allowlist it with the reason). Fixtures `conformance/ERR-002/{defective,clean}`. Not measured on a corpus, so its precision is not claimed.

**ERR-007 is built: a resource is released on the error path too (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn`. In one block it pairs a `let x = ..` with a later statement that releases `x` by hand (`x.close()`, `.unlock()`, `.release()`, `.free()`, `.disconnect()`, or a call of `close`, `fclose`, `free`, `dealloc`, `CloseHandle`, `unlock` or `release` with `x`, `&x` or `&mut x` as an argument, optionally unwrapped, `?`-ed or awaited) and reports the release when a statement between the two holds a `?` or a `return` (outside a nested closure), because that early exit skips it. One finding per release at Medium severity and Low confidence, at the release call, subject `<file>:<function>:<resource>`. Low confidence because most Rust types release on drop, so the manual call is then redundant and not missing; the finding is the prompt to tie the release to scope exit. It is opt-in (`coderipper check ERR-007`): it does not see a guard or a `defer`-style crate, a release in another block or function, or a `break` that skips it. Fixtures `conformance/ERR-007/{defective,clean}`. Not measured on a corpus, so its precision is not claimed.

**MOD-011 no longer reports a `-sys` crate's `pub` extern-block symbols as code nothing calls.** The reachability check read `pub` functions, statics and types declared in an `extern "C" { .. }` block as nothing, so a binding crate's whole interface looked unreferenced. The surface walk now records them (`foreign_sites`, `foreign_documented_sites`) when the block sits in a module reachable through `pub` modules, and the classifier treats them as exported (library API when documented), so a finding at one is the Info "exported" class and not Medium dead code. The API budget is unchanged (the new sets are kept apart from `public_sites`). **Output change: findings can only drop in severity or disappear; no new finding is produced.** **Measured by the coderipper lane (reported to coderipper-c by message, not re-run here) on five of our `-sys` crates (baracuda@a043b93), release builds of the prototype commit 239bbb8 (not of this PR's 99737f8) against `main`@be75c71, `--no-config` so baracuda's own `.coderipper.toml` was not applied:** Medium/Info findings old to new: kernels-sys 2844/12 to 0/2856, transformer-engine-sys 7/0 to 0/7, tensorrt-sys 2/0 to 2/0, nvshmem-sys 1/0 to 1/0, cusparse-sys 1/1 to 1/1; total Medium 2855 to 4, matching baracuda run 43854272890 (2855). **A separate finding:** the four that stay Medium (tensorrt `SUCCESS` and `FAILURE`, nvshmem `Success`, cusparse `DEFAULT`) are public constants of a `-sys` crate's API, not extern-block functions, and are deliberately not regraded. Tests: `a_pub_symbol_of_an_extern_block_is_exported_and_a_private_one_is_not`, `extern_block_symbols_are_kept_apart_from_the_budget`.

**OPS-007 is built: every flag of a flag registry has an owner and a sunset date (any language, opt-in).** The rule reads tracked files named `flags`, `feature-flags`, `feature_flags`, `featureflags`, `feature-toggles`, `feature_toggles` or `toggles` as `.yml`, `.yaml`, `.json` or `.toml` (outside vendored, test, fixture and example directories). Its entries are the items of the list or map under a top-level `flags`, `feature_flags`, `features` or `toggles` key, or else of the file's own top-level list or map; a map entry that is not itself a map (`new_ui: true`) is a flag with nothing recorded. A flag is reported when it records no non-empty owner (`owner`, `owners`, `maintainer`, `team`, `responsible`, `contact`, `assignee`) or no non-empty sunset (`sunset`, `expires`, `expiry`, `expiration`, `expire`, `remove_by`, `removal_date`, `end_date`, `retire_by`, `delete_by`, `remove_after`). One finding per flag at Low severity and Medium confidence, at the line that names it, subject `<file>:<flag>`. A registry that does not parse is named in a note; a repository with no registry file is not applicable. It is opt-in (`coderipper check OPS-007`): it does not see flags declared in code or in a flag service, a registry under another name, whether a date is already past (that needs a clock) or whether a finished flag was deleted. Fixtures `conformance/OPS-007/{defective,clean}`. Not measured on a corpus, so its precision is not claimed.

**RDB-002 is built: names follow the Rust naming conventions (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and reports a function, method, `let` binding or parameter name with an upper-case letter, a struct, enum, union, trait, type alias or enum variant name that starts in lower case or has a `__` or an underscore beside a letter, and a `const` or `static` name with a lower-case letter. A leading `_` and `r#` are ignored. Items carrying an outer `#[allow(..)]` of `non_snake_case`, `non_camel_case_types`, `non_upper_case_globals` or `nonstandard_style`, and a file or module carrying an inner `#![allow(nonstandard_style)]` (an inner allow of one of the other three lints is not read; see correction 1 above), `#[no_mangle]` and `#[export_name]` items (not the `#[unsafe(no_mangle)]` spelling; see correction 2), `extern` blocks, trait declarations and trait-impl methods, and code inside macro invocations are not read. One finding per name at Low severity and High confidence, at the name, subject `<file>:<kind>:<name>`. It is opt-in (`coderipper check RDB-002`): rustc's `non_snake_case`, `non_camel_case_types` and `non_upper_case_globals` lints are the same idea at type-checker precision and warn by default, so the rule's use is a repository that has silenced them or a tree read without a build; it does not read a project's own conventions or an acronym style. Fixtures `conformance/RDB-002/{defective,clean}`.

**REL-002 is built: a retry loop has a cap and a delay that grows (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn`. A retry loop is a `loop`, `while` or `for` whose own body (a nested loop, closure or function is another unit) calls a function whose path ends in `sleep` and looks at a failure (an `Err(..)` match arm, an `if let Err(..)`, an `.is_err()` call). It reports one finding per loop at Medium severity and Low confidence, for either or both of: **no cap**, a `loop`, a `while` or a `for` over an endless iterator (`0..`, `repeat`, `cycle`) in which no comparison names an attempt counter or limit (an identifier holding `attempt`, `retr`, `tries`, `try`, `count`, `max`, `limit`, `budget`, `deadline`, `elapsed` or `timeout`); and **no backoff**, every sleep waiting a time written out in the call (literals and `SCREAMING_CASE` names only; a call with no arguments was also read as fixed, see correction 3). Subject `<file>:<function>:<loop>@<line>`. It is opt-in (`coderipper check REL-002`): it does not know whether the operation is safe to repeat, does not read jitter, a shared retry budget, retries stacked across layers or a retry crate, and a fixed delay held in a variable reads as growing. Fixtures `conformance/REL-002/{defective,clean}`. Not measured on a corpus, so its precision is not claimed.

**TYP-004 is built, in a narrow form: outside data becomes a domain type where it enters (Rust, opt-in).** A real check needs data-flow analysis, so this one is a syntactic approximation. It reads the tracked `.rs` files outside tests with `syn` and reports a `pub` function or inherent method (not a trait-impl method) with a parameter that is a bare string (`String`, `&str`, `&String`, `Cow<str>`, `impl AsRef<str>`, `impl Into<String>`) whose name has a domain word among its `_`-separated words (`email`, `url`, `uri`, `hostname`, `uuid`, `ip`, `phone`, `iban`, `currency`, `locale`, `timezone`, `isbn`, `postcode`, `zipcode`), unless the function's own name says it is the entry (a word `parse`, `from`, `try`, `new`, `validate`, `is`, `check`, `verify`, `normalize`, `sanitize`, `deserialize`, `decode`, `read`, `load`, `lookup`, `find`, `get`, `with`, `set`). One finding per parameter at Medium severity and Low confidence, at the function, subject `<file>:<function>:<parameter>`. The catalog marks the rule contested, and the finding is a prompt, not a proof. It is opt-in (`coderipper check TYP-004`): it does not see where data really enters, a domain type that is a `String` alias, other shapes (a bare integer id), or names outside the word list. Fixtures `conformance/TYP-004/{defective,clean}`. Not measured on a corpus, so its precision is not claimed.

## 0.47.11 - 2026-11-16 (proposed, Docs)

Internal records only. No behaviour changes.

## 0.47.10 - 2026-11-16 (proposed, Changed)

**Rule ids and aliases are permanent (CireSnave 2026-11-16).** The old rule names (`reachability`, `version-consistency`, ...) and the merged-duplicate ids keep working for good: the "accepted for this release only" warning now says they are never removed, `tools/migrate-rule-ids.py` is optional, and CONTRIBUTING states the rule (never rename a rule, never reuse an id, never remove an alias). `tests/catalog.rs` pins all 23 aliases that ever shipped and fails when one stops resolving (checked by removing `TYP-003`) or when a new alias is not added to the pin.

— lane: coderipper

**SEC-012 clears a field whose type already masks its `Debug`, and takes a reasoned marker for a field that is public by design.** A field whose type is a type of the repository with a hand-written masking `Debug` (one impl per declaration, none deriving `Debug`, every declaration masking when the name is declared twice) is no longer reported. `// sec012: public - <reason>` on the field's line or directly above it turns its finding into an Info `waived: <reason>` that stays in the report; a marker with no reason is a Medium finding and waives nothing; a marker on a field SEC-012 does not flag is an Info (stale). Measured on auth-framework main `1c9758d` with the #359 binary against this one: 21 findings to 17 (PendingAuth, GnapManage, UsernameToken, TimestampedToken cleared, and EnhancedTokenStorage.authorization_codes). Names declared twice were skipped for the struct being judged and still are; as a nested type a twice-declared name is now trusted when all its declarations mask (CibaTokenResponse).

— lane: coderipper

## 0.47.9 - 2026-11-16 (proposed, Fix)

**SEC-012 reads the field's type as well as its name.** A numeric field or collection (a `Vec`/set of non-byte numbers, a map with numeric values), the companions `names`/`num`/`number`, and a lexer `token` (a vocabulary-prefixed name such as `bos_token`, or a `token` in a struct or file whose name says vocab, tokeniz or lexer) are no longer reported as secrets. `Vec<u8>`, `Vec<String>` and string maps still are, and a `password` beside a vocabulary `token` is still reported. Measured with the new binary on checkouts of `main`: baracuda 2 findings to 0; auth-framework 79 findings, unchanged (those are `String` tokens a type cannot clear); the other repos are listed in the PR. A `String` that holds a secret's name (a field called `secret`) is still flagged: rename it `secret_name`.

— lane: coderipper

## 0.47.8 - 2026-11-16 (proposed, Feature: a new opt-in rule)

**ERR-011 is built: no parse whose failure is silently replaced by a default (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and reports `text.parse()` (any turbofish, no arguments) or `T::from_str(text)`, with or without `.ok()` after it, whose failure is replaced on the spot by `.unwrap_or_default()`, `.unwrap_or(..)` or `.unwrap_or_else(..)`: the failure signal is thrown away, so a malformed input flows onward as if it were real data. A comment on the line, or in the comment block directly above it, that says why (`default`, `fall back`, `fallback`, `lenient`, `best effort`, `on purpose`, `deliberate`, `intentional`) silences the site, and functions under `#[cfg(test)]` or any `#[..::test]` attribute are skipped. One finding per site at Medium severity and confidence, subject `<file>:<function>:<parse or from_str>`. It is opt-in (`coderipper check ERR-011`): `syn` has no types, so a zero-argument `.parse()` is read as `str::parse`, a parse that is `.ok()`-ed and tested later, one wrapped in a function of the project, and a default that is the right answer for an optional setting are not told apart. Fixtures `conformance/ERR-011/{defective,clean}`. Measured on committed trees of eight of our repositories (2026-11-16, `main@c72a6e0` plus this change; the same run of `ERR-001` on coderipper reads its recorded 22 sites): 18 sites in 4 repositories (auth-framework 13, configurant 2, PersistAnt 2, synapse 1; the other four read clean). Sampled sites are mostly optional settings and permission-string parses that fall back to a default without a reason written beside them, which is what the rule asks to be written; how many of the 18 are defects was not measured, so the rule's precision is not claimed.

## 0.47.7 - 2026-11-16 (proposed, Fix)

The shared `portfolio.yml` (and this repository's own `ci.yml` and `scheduled-audits.yml`) named rules by their pre-0.46.0 kebab-case names: `--skip-rule "ci-protection-presence=..."` and `check dependency-freshness`. They now use `WSP-011` and `SUP-015`, so a caller that moves its workflow SHA no longer prints "the old name is accepted for this release only" on every run. The old names are aliases for one release; once they are removed, an unknown `--skip-rule` name is an error (`cannot skip "<name>": it is no built-in check`, exit 3), which would fail every caller still on the old workflow.

## 0.47.6 - 2026-11-16 (proposed, Fix)

portfolio.yml now installs the published 0.47.5 (`CODERIPPER_VERSION` was 0.43.77): the change the file asks for after each publish, so a caller that moves its workflow SHA gets every fix since 0.43.77.

## 0.47.5 - 2026-11-16 (proposed, Docs)

Internal records only. No behaviour changes.

## 0.47.4 - 2026-11-15 (proposed, Docs)

Internal records only. No behaviour changes.

## 0.47.3 - 2026-11-15 (proposed, Documentation)

`tools/migrate-rule-ids.py` now says the slug-to-numbered-id rename shipped in 0.46.0 (its docstring said 0.44.0).

## 0.47.2 - 2026-11-15 (proposed, Fix: the coverage report's headline and lists count the same sets)

**The coverage report no longer mixes two categories under "not yet implemented"** (PM ruling 2026-11-16, CireSnave: a claim means one thing in every project). With no tool installed the Rust list under "Not yet implemented" held 131 ids while the headline said 120: the extra 11 are delegated rules that exist but did not run because their tool is missing. The list is now split in three, each as long as its headline number: **Not yet implemented** (the headline's `not yet implemented`), **Implemented, not yet proven** (built, no conformance fixture), and the new **Delegated, tool not installed** (each id names the tool it needs, e.g. `SEC-006 (needs osv-scanner)`); `claimed but not yet proven` is the sum of the last two. The JSON coverage line gains `delegated_unproven` (`[{"id", "tool"}]`); `gaps` and `claimed_unproven_ids` are unchanged apart from `claimed_unproven_ids` no longer being the only unproven list. Tests: the headline number equals its list in both states (no tool installed, and tool installed so the claim has its proof) and covered + claimed-but-unproven + not applicable + not covered equals the catalog total.

## 0.47.1 - 2026-11-15 (proposed, Added: EFX-005 (opt-in), a `&mut self` method that returns a value)

**EFX-005 is built in part (Rust, opt-in): a method that changes state and answers a query in one call.** Roadmap item 11 (`docs/rules/REMAINING.md`). Each method of an inherent `impl` whose receiver is `&mut self` and whose return type is a value (not `()`, `Self`, `&mut T`, `!` or `Result<(), E>`) is one Info finding at its name, low confidence. Accepted idioms (`pop`, `take`, `remove`, `swap`, `replace`, `insert`, `next`, `drain`, `compare_exchange`, `fetch_*` and the like, and names ending `_mut`) and trait impls are not reported. Opt-in: runs when named (`coderipper check EFX-005`), in no profile. Not judged: whether the mix is meant, `&self` methods that mutate through a cell (`EFX-007`), other languages. Conformance fixtures `conformance/EFX-005`.

## 0.47.0 - 2026-11-15 (proposed, Breaking: DOC-001 is an alias of MOD-001)

**DOC-001 ("Public items are documented") becomes an alias of MOD-001** (CireSnave's ruling 1, the pattern of the seven pairs merged in 0.45.0). The catalog keeps one record, MOD-001, which answers to both ids in `--skip-rule`, the allowlist and blocking; a record named `DOC-001` no longer exists, so a tool that listed the catalog by id sees one fewer rule (229). MOD-001 already reports undocumented public items for Rust; DOC-001's other-languages case stays a note in `docs/rules/REMAINING.md`. To keep the old behaviour of a `DOC-001` allowlist entry, change nothing: it resolves to MOD-001.

## 0.46.0 - 2026-11-15 (proposed, Breaking: the fourteen slug-named rules have numbered ids; ARC-002 is Medium)

**The fourteen rules named by a kebab-case slug now have ids in their domains** (CireSnave 2026-11-07, ruling 7: rename them and fix each project). `unused-return-values` is `ERR-012`, `lint-suppression` `GOV-010`, `conflict-marker` `GOV-011`, `reachability` `MOD-011`, `unused-parameters` `RDB-014`, `patent-index-match` `SUP-014`, `dependency-freshness` `SUP-015`, `licence` `SUP-016`, `ci-security` `SUP-017`, `version-consistency` `WSP-010`, `ci-protection-presence` `WSP-011`, `version-and-changelog` `WSP-012`, `patent-sweep-record` `WSP-013` and `security-support-statement` `WSP-014`. Findings, JSON, SARIF and the conformance fixtures carry the new id.

**The old name is accepted for one release.** It is an alias: `coderipper check licence`, `check = "licence"` in an `[[allow]]` entry, `blocking = ["licence"]` and `--skip-rule licence=why` all still work and print one warning per name saying what it is now. A `[reachability]` settings table is not a rule name and is unchanged. `python tools/migrate-rule-ids.py [--dry-run] [PATH ...]` rewrites a `.coderipper.toml` (and `check <old>` / `--skip-rule <old>` in a workflow or script) to the numbered ids, keeps line endings and is idempotent; `--dry-run` exits 1 when something would change, so it can gate CI. A test ties the tool's table to the catalog's aliases.

**ARC-002 is Medium** (was Low): a cycle between components means they cannot be built, tested or replaced apart. Measured at this commit over the 58 Rust projects under C:\Projects: no project declares an `[architecture]` table, so ARC-002 ran to a verdict on none of them and reported no finding; its precision cannot be measured on this corpus until a project declares components.

## 0.45.0 - 2026-11-15 (proposed, Breaking: seven duplicate rule ids become aliases; REL-003 findings are CON-004 findings)

**RDB-010, API-010, EVO-003, SEC-008, TST-010, AIH-005 and REL-003 are no longer records; each is an alias of the rule it duplicated** (CireSnave 2026-11-07, ruling 1: "merge as aliases"): DOC-006, DOC-002, MOD-006, ERR-009, WSP-007, TST-013 and CON-004. The catalog has 224 rules (was 231). SEC-008 now applies where ERR-009 does (Rust as well as TypeScript and Python), which is the Rust gap Pip's review found.

**One finding with both names.** REL-003 and CON-004 read the same channel creation, so a project that ran both got two findings for one site. There is one rule now, `CON-004`, and one finding. A name that is an alias is resolved wherever a rule is named: `coderipper check REL-003`, `check = "REL-003"` in an `[[allow]]` entry, `blocking = ["REL-003"]` and `--skip-rule REL-003=why` all mean `CON-004`, so no `.coderipper.toml` has to change. The only visible change is the id on the finding (`CON-004` for what was `REL-003`), and the removed `conformance/REL-003` fixtures (identical to CON-004's apart from the name).

**What each merge kept.** The surviving record absorbed the alias face: DOC-006 is `contested` (RDB-010 was); MOD-006 is Low (EVO-003 was Low); ERR-009 says telemetry and carries SEC-008's masked-secret remediation and its related rules; WSP-007 covers an interface between components in one repository as well as between repositories (TST-010 did). One rise is deliberate and costs nothing today: SEC-008 was Medium and ERR-009 is High (low confidence); neither has a checker yet, so no finding changes, and ERR-009's severity is the open GOV-006 question the rules review raised, not something this merge decides. The Rust coverage SEC-008 gains is on the record only until a checker is built.

## 0.44.0 - 2026-11-15 (proposed, Breaking: zizmor's and buf's own ignore files are honoured)

**SUP-008 and API-006 honour the project's own tool ignores** (CireSnave 2026-11-07, ruling 8: "Honor each tools' own ignore files"). Until now both rules turned the project's ignores off (`zizmor --no-config`, and a replaced `buf.yaml`), which contradicted GOV-002's idea of a waiver and ignored a decision the project had already written down. Now a tracked `zizmor.yml` (or `.github/zizmor.yml`) is honoured, a `# zizmor: ignore[...]` comment is reported at **Info** instead of its real severity, and the `breaking: ignore:` and `ignore_only:` of tracked `buf.yaml` files are carried into the configuration buf is given (an ignore inside another is dropped, which buf refuses). `use:` and `except:` are still not read, so a project cannot change which rules run.

**Each such waiver is said, with a needs-reason note.** A zizmor config that disables an audit or ignores a place is one finding at the file: Medium when no comment says why (a bare `disable: true` is not free), Info when one does. A buf.yaml that ignores a path is one Info finding at the file (`needs a reason`): GOV-002 still wants a reason, an owner and an expiry, and an `[[allow]]` entry in `.coderipper.toml` carries all three. Info does not gate. The visible change is that a project with such an ignore stops failing on the finding it ignored. Measured against the real zizmor and buf (the pinned releases, in the integration tests).

## 0.43.98 - 2026-11-15 (proposed, Added)

**MOD-007 mechanical half is built (opt-in): a component that declares a purpose has a root file that states one.** Roadmap item 11 (PM ruling 2026-11-15). For each `[[architecture.component]]` with a non-blank `purpose` (the key DOC-003 added), the root file of each path (`src/lib.rs`, `src/main.rs`, `lib.rs`, `main.rs`, `mod.rs` under it, or `<path>.rs`) must hold a non-blank `//!` doc; otherwise one Info, low-confidence finding at line 1. Silent without a declared purpose; opt-in (`coderipper check MOD-007`). **The judgement half is not built:** whether the stated responsibility agrees with the declared purpose or joins unrelated actors compares natural-language texts and needs a language model or a human, so it remains a named row with ARC-010. Evidence: no portfolio repository declares a `purpose` yet (see DOC-003), so the rule reports nothing there today; 6 unit tests and a conformance pair.

## 0.43.97 - 2026-11-15 (proposed, Added)

**PRF-006 is built (opt-in): a performance exception names the benchmark that justified it.** Roadmap item 11 (PM ruling 2026-11-15: a comment marker, no config key; Info, low confidence, opt-in, silent without markers). The convention a repository adopts by writing it: a source comment that **begins** with `PERF-EXCEPTION:` and gives a benchmark reference on its own line or in the comment text of the next two lines: an `http(s)` link, a path with a `bench`, `benches`, `benchmark` or `benchmarks` directory (`benches/decode.rs`), or a `bench::` name, as in `// PERF-EXCEPTION: get_unchecked in the hot loop, see benches/decode.rs`. A marker with none is one Info finding per file, at the first such marker, with the count. A repository with no marker is not applicable. Comment families are those of `RDB-008` (`//` and `/* */`, `#`, `--`), whose comment reader the rule shares (`rdb008.rs` items made `pub(super)`, no change in behaviour). The convention is documented in `docs/rules/prf.md` and the README row. Not judged: whether a link resolves or the benchmark shows what the comment says, a performance deviation that carries no marker, a reference above the marker. Evidence: `git grep PERF-EXCEPTION` at `HEAD` over the 81 non-worktree checkouts under `C:\Projects` (2026-11-15) finds the text nowhere, so by design the rule reports nothing on them and is silent until a project adopts the marker (a looser count, comments naming `get_unchecked`, `inline(always)`, a hot loop or hot path, finds 64 candidate sites in 10 checkouts that carry no marker, which is the adoption gap, not a finding); it is exercised by 7 unit tests and a conformance pair (a marker naming `benches/sum.rs` clean, a marker with no reference reported at its line).

## 0.43.96 - 2026-11-15 (proposed, Added)

**DOC-003 is built (opt-in): each declared component carries a purpose and an owner. New optional keys `purpose` and `owner` on `[[architecture.component]]` (schema addition, additive).** Roadmap item 11 (PM ruling 2026-11-15: optional keys, absent means the rule is silent). The architecture declaration's `[[architecture.component]]` now accepts `purpose = "what it is for"` and `owner = "who answers for it"`; before this change both were rejected as unknown keys, and a declaration without them parses exactly as before. DOC-003 reads the `.coderipper.toml` at `HEAD`: a declaration in which **no** component carries either key has not adopted the convention and is "not applicable"; once any component carries one, every component without a non-blank `purpose` and a non-blank `owner` gets one Low, High-confidence finding at its `[[architecture.component]]` header, naming the missing key. Opt-in: it runs when named (`coderipper check DOC-003`), in no profile, advisory. Not judged: whether a purpose says anything, whether an owner is a real person or lane, a declaration moved to another file, purposes written only as comments. Evidence: the six repositories under `C:\Projects` with an `[architecture]` table at `HEAD` (2026-11-15) declare 133 components in all (Unpopped 9, agent-loop 22, baracuda 77, lightbulb 21, redactant 4, vulkane 0) and none carries a `purpose` or `owner` key (the two `owner` lines in lightbulb belong to `[[architecture.waiver]]` entries), so by design the rule reports nothing on them today and is silent until a project adopts the keys; its value so far is shown by 7 unit tests and a conformance pair (a component with a purpose and no owner, reported at its header line).

## 0.43.95 - 2026-11-14 (proposed, Breaking: a new default-on rule)

**EFX-001 is built: a component tagged `pure = true` that names a file, network, environment, process, clock, randomness or thread API (Rust, `syn`, advisory Medium).** It reads the `[architecture]` declaration's `pure` tag (#342) and the paths the component's source names, resolved through each file's `use` declarations (a renamed import is still seen), against one effect list for the whole repository (`std::fs`, `tokio::fs`, `std::net`, `tokio::net`, `reqwest`, `hyper`, `std::env`, `std::process`, `tokio::process`, `std::time::SystemTime` and `Instant`, `chrono::Utc::now` and `Local::now`, `rand`, `getrandom`, `std::thread`, `tokio::spawn`) plus `[architecture.effects] add`, minus `remove`. One finding per site. **Nothing runs without a pure tag**: a repository with no declaration or no pure component gets "not run", never clean, unless it says `none = ["pure"]`. **`pure` means none of the listed effects is named, not referentially pure.** Also: `[architecture.effects]` entries are normalized (trimmed, trailing `::` dropped), an entry that is not a `::` path is a configuration error, and so is a `remove` entry that is not on the built-in list. Evidence: unit tests, and a seeded-defect fixture with a clean twin under `conformance/EFX-001`; no third-party repository declares a pure component yet (the 2026-11-12 reading found none with an `[architecture]` table), so there is no corpus run. See `docs/rules/efx.md`, `docs/rules/arc.md`.

## 0.43.94 - 2026-11-14 (proposed, Added)

**COR-012 is built in part (Rust, opt-in): an `unsafe impl Send` or `unsafe impl Sync` that the type's own fields contradict.** A new catalog record (`rules/cor.toml`; roadmap item 11, `docs/rules/REMAINING.md`; extends `SEC-005`, which asks only for a `SAFETY` comment). Each Rust file is parsed with `syn`; each `unsafe impl Send` and `unsafe impl Sync` is matched by name to the one struct, enum or union of that name in the package and reported once (Medium, Medium confidence) when a field type names `Rc`, when a `Sync` impl covers a type with a `Cell` or `RefCell` field, or when an impl type parameter has no trait bound at all and a field other than a `PhantomData` uses the matching parameter (the impl then also covers `W<Rc<u8>>`). A raw pointer field is not reported: it is the usual reason for the impl. Opt-in: it runs when named (`coderipper check COR-012`), in no profile, advisory. Not seen: types from another package or a macro, two types of one name (skipped), a cell or `Rc` behind an alias, a too-weak bound, a bound on a project trait (`T: Element` may imply `Send`; any bound but `Sized` counts as one), an impl made sound by a lock. Evidence: `check COR-012` over every non-worktree checkout under `C:\Projects` that tracks `.rs` files (69 checkouts, 2026-11-14, binary built from this branch): 0 findings (one checkout tracks no package source). A denominator: 260 lines of `unsafe impl .. Send/Sync` in 10 checkouts (`git grep`; `fuel` and `fuel-ign1` are the same code). The rule as first written reported 4 sites, all false: `unsafe impl<T: Element> Send for X<T>` in baracuda (2) and bonefish (2), where `Element` is the project's own sealed trait of plain numbers; the unbounded-parameter check now ignores a parameter that has any bound, a change fitted to those 4. The rule has not met a real defect in the portfolio; it is exercised by 9 unit tests and a conformance pair (an `Rc` field behind `Send` reported at its impl line; an `Arc` and a `T: Send` parameter clean).

## 0.43.93 - 2026-11-14 (proposed, Docs)

**The coverage census is refreshed at `091b28e` (0.43.86):** Rust 112 built of 232 (was 102 of 230), 120 unbuilt (97 MECHANICAL, 23 MODEL; was 128, 105, 23), TypeScript 33 of 222, language-neutral 32 of 184; eight rules the 2026-11-12 census listed as unbuilt are built (`API-008`, `EXT-007`, `ERR-006`, `OPS-010`, `RDB-003`, `SUP-006`, `TYP-001`, `TYP-007`) and two rules were added to the catalog. `docs/rules/COVERAGE-CENSUS-2026-11-12.md` and `ROADMAP.md` item 11.

## 0.43.91 - 2026-11-14 (proposed, Added)

**CON-012 is built in part (Rust, opt-in): a public `async fn` whose future is not `Send`.** A new catalog record (`rules/concurrency.toml`; roadmap item 11, `docs/RULES-REVIEW-2026-11-07.md` item 4; clippy's `future_not_send` is nursery). Each Rust file is parsed with `syn`; a `pub` free `async fn`, or a `pub` `async fn` of an inherent `impl`, gets one Low finding when a parameter is typed `Rc`, is a raw pointer or is a shared `&Cell`/`&RefCell` (Medium confidence; an async fn keeps every parameter in its future), or when a local built from `Rc` or cast to a raw pointer is declared before the function's last `.await` (Low confidence). A file whose text contains `?Send`, `spawn_local`, `LocalSet` or `wasm_bindgen` is single-threaded on purpose and is not read. Opt-in: it runs when named (`coderipper check CON-012`), in no profile, advisory. Not seen: other `!Send` types (a `std` `MutexGuard`, `Ref`, `RefMut`, user types), values made by called functions, a local whose scope ends before the `.await`, `impl Future` returns, async blocks. Evidence: `check CON-012` over every non-worktree checkout under `C:\Projects` that tracks `.rs` files (69 checkouts, 2026-11-14, working binary built from this branch): 0 findings. Of them 67 print nothing for the rule, one tracks no package source (not applicable) and one has a file `syn` cannot parse (named in a note). A denominator for the rule: 2,109 lines starting `pub async fn` in 21 of those checkouts (`git grep`, includes sites under tests and examples that the rule skips), so a clean portfolio is expected for code written against `tokio::spawn`, and the rule's value is for a future where one is not. The rule is exercised by 9 unit tests and a conformance pair (an `Arc` parameter clean, an `Rc` parameter reported at its line); it has not met a real defect in the portfolio.

## 0.43.88 - 2026-11-14 (proposed, Added: the `pure` tag and `[architecture.effects]` in the declaration (no finding yet))

**The `[architecture]` declaration accepts `pure = true` on a component and an optional `[architecture.effects]` table (`add`, `remove`)**, the keys the 2026-11-12 extension proposal gives EFX-001, plus `pure` as a value of `none`. Opt-in and read by nothing yet, so no run changes. Malformed keys, `pure` on an adapter, infrastructure or composition component, an `effects` table with no pure component, a blank or repeated entry, and `none = ["pure"]` beside a pure component are configuration errors that name the file. EFX-001 follows in its own PR. See `docs/rules/arc.md`.

## 0.43.87 - 2026-11-14 (proposed, Added)

**SUP-021 is built in part (Rust, opt-in): a build script that reaches the network, writes outside `OUT_DIR`, never says when to rerun, or uses `unsafe`.** A new catalog record (`rules/sup.toml`; roadmap item 11, `docs/RULES-REVIEW-2026-11-07.md` item 7). Every `build.rs` beside a tracked `Cargo.toml` is parsed with `syn` and gets up to four Low findings, each once at its first site: a path naming a socket or an HTTP client (`TcpStream`, `std::net`, `reqwest`, `ureq`, `curl`, `hyper` and similar); a file-system write (`fs::write`, `fs::copy`, `File::create` and similar) in a script whose text never names `OUT_DIR`; no rerun directive (the text has no `rerun` and calls no `prost_build`, `tonic_build`, `cc::` or `pkg_config`; reported at line 1); an `unsafe` block, function or impl. Opt-in: it runs when named (`coderipper check SUP-021`) and is in no profile, advisory, until a read of the portfolio's build scripts gives a denominator. Not built: proc-macro crates (the record's second half), a download through an unlisted crate or a child process, a script named by `[package] build` other than `build.rs`. Evidence: 89 repositories under `C:\Projects` (non-worktree checkouts at `HEAD`, 2026-11-14): 10 track 49 `build.rs` files in all; the rule as first written reported 14 scripts, 13 of them false (12 in baracuda call a helper `emit_rerun_hints()` that prints the directives, one in fuel/`fuel-onnx` calls `prost_build`, which prints them), so a `rerun` word and a short list of build crates (`prost_build`, `tonic_build`, `cc::`, `pkg_config`) now count as saying when to rerun; those two exclusions were fitted to those 13. After that it reports 1 script, `vulkane/build.rs`, which downloads `vk.xml` with `ureq` when it is not cached (the rule as designed, whether it is a mistake is the owner's call). No script in the 10 repositories writes outside `OUT_DIR` or uses `unsafe` by this reading; `fuel-ign1` is a second checkout of fuel and is the same script.

## 0.43.86 - 2026-11-14 (proposed, Docs)

**The route-authentication design note is now SEC-014** (`docs/rules/design-sec-014.md`, renamed from `design-sec-011.md`), with the PM's rulings recorded: id SEC-014 (the zeroize rule keeps SEC-011; slug migration is coderipper#281), the inventory Info finding is default-on, and "route with no recognised authentication" is Low/Low and opt-in until a denominator read. The `REMAINING.md` row follows the new id. Nothing is built.

## 0.43.85 - 2026-11-14 (proposed, Docs)

**Language options note for CireSnave** (`docs/language-options-2026-11-12.md`; PM task 2026-11-12): how TypeScript, JavaScript, C, C++, CUDA and Slang would be parsed (tree-sitter grammars and `oxc_parser`, all MIT or Apache-2.0, crates.io versions), what rules need from each, first rules, and lane-day estimates marked unmeasured. Includes a small measured experiment: which grammar parses which language's sample. Docs only.

## 0.43.84 - 2026-11-14 (proposed, Docs)

**Coverage census of the rule catalog per language** (`docs/rules/COVERAGE-CENSUS-2026-11-12.md`; PM task 2026-11-12): measured at `main@9da0f91` with the binary's own coverage report. Rust: 230 rules apply, 102 built, 128 not (105 mechanical, 23 needing a model); TypeScript 32 of 221 (the 32nd is SEC-004, a neutral-module rule that reads Rust); the language-neutral rules 31 of 183. The counts are with all 8 delegated tools installed (11 delegated rules; without them Rust reads 89 covered, not 100); the census links `docs/language-options-2026-11-12.md`, which lands in #321. Docs only.

## 0.43.83 - 2026-11-14 (proposed, Docs)

**ROADMAP: rows for TypeScript and JavaScript, C, C++, CUDA, Slang and shader code, and for completing the mechanical Rust rules** (PM task 2026-11-12, CireSnave: "We commonly do TypeScript, JavaScript, C, C++, Slang, and CUDA builds"). Measured at `main@9da0f91`: 128 of the 230 rules that apply to Rust have no check, 105 of them mechanical and 23 needing a model (parked, not declined). The census and language-options documents it links to land in #320 and #321. Docs only.

## 0.43.82 - 2026-11-14 (proposed, Added)

**TYP-007 is built in part: a Rust function with two or more `bool` parameters** (`syn`). A free function, a method of an inherent `impl` or a method declared in a trait, outside tests, examples, benches and `build.rs`, with two or more parameters of the bare type `bool` is reported once, at its name, naming the parameters: at a call site `f(true, false)` does not say which flag is which, and two flags of one type can be swapped unseen. Default on in `extended` and `portfolio`, advisory, Low severity, Medium confidence. Not read: the methods of `impl Trait for Type` (the trait dictates the signature), `&bool` and `Option<bool>`, a `bool` behind a type alias, and the record's second half (a bare `bool` return whose meaning is unclear). Evidence: 55 Rust repos under `C:\Projects` (local checkouts, 2026-11-13): 81 functions in 16 repos (74 with two `bool` parameters, 5 with three, one with four, one with five; agentlife 25, aocl 12, unisql 9, fuel 7), and a read of 20 picked at random found each a function that does take two or more bare `bool`s, as the rule states it; whether to replace them is the owner's call.

## 0.43.81 - 2026-11-14 (proposed, Added)

**SUP-006 is built in part: a Rust package declares a dependency that none of its source files names** (from `Cargo.toml` and the source text, name-based like `cargo-machete`). A key of `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]` (and the target forms), read as the identifier code spells it (hyphen as underscore, any case), that is a token in none of the package's `.rs` files (a build dependency is read in `build.rs`) and that no `[features]` entry forwards to is reported once, at its line in `Cargo.toml`. Default on in `extended` and `portfolio`, advisory, Low severity, Low confidence. Not reported: `[package.metadata.cargo-machete] ignored` and the `cargo-udeps` ignore list (a declared exception that already exists), `-sys` and effect-only crates, a package whose source names `OUT_DIR`. Not seen: a library name that differs from the package name, a derive-only crate. Evidence: 55 Rust repos under `C:\Projects` (local checkouts, 2026-11-13): 127 findings in 16 repos (59 packages; 100 normal, 23 dev, 4 build dependencies); the first reading flagged 149, and the 22 removed by the `OUT_DIR` rule were `libc` in `bindgen`-generated `-sys` packages; of 16 findings picked at random and checked by searching the package for the name, none was used, so no false positive was found in the sample (a name that differs from its package name would not be caught by such a search). Prior art, credited: `cargo-machete` and `cargo-udeps`.

## 0.43.80 - 2026-11-14 (proposed, Added)

**RDB-003 is built in part: a Rust function whose cognitive complexity is over the record's levels** (`syn`; opt-in, `coderipper check RDB-003`, in no profile). SonarSource's *Cognitive Complexity* (G. Ann Campbell, 2017) of every function with a body outside tests, examples, benches, `build.rs` and generated files: +1 plus the nesting level per `if`, `match`, `for`, `while` and `loop`, +1 per `else`, +1 per sequence of like `&&`/`||`, +1 per labelled `break`/`continue` and direct recursive call, closures add nesting. One finding per function over 15 (Low) and over 30 (Medium), Medium confidence. Not built: the "must not become more complex while edited" half (needs a baseline at the merge base). Evidence: 55 Rust repos under `C:\Projects` (local checkouts, 2026-11-13): 891 functions over 15 in 39 repos (255 over 30, median score 23, 90th percentile 49), which is why it is opt-in; one function (`graph_from_metadata`, 21) was scored by hand and matched the rule exactly. Parsers and state machines score high by nature: allow them with a reason.

## 0.43.79 - 2026-11-14 (proposed, Fix)

**The portfolio workflow installs coderipper 0.43.77.** It was pinned at 0.43.49, so a caller could not use the changelog.d fragment rule of `version-and-changelog` (#313), a root `PATENT-SWEEP.md` (#327) or `[architecture] none = [..]` (#322) however it repinned the workflow. Callers pick the new binary up by moving their workflow SHA to this change.

## 0.43.78 - 2026-11-14 (proposed, Docs)

**ROADMAP M17:** a declaration key for API-008 (allowed third-party types per crate, a reason required); API-008 stays opt-in until it exists and the false-positive rate with it is stated, as a sampled rate with its denominator. Docs only.

## 0.43.77 - 2026-11-13 (proposed, Added)

**API-008 is built in part: a public Rust signature that names a type from a third-party dependency** (`syn` and `Cargo.toml`; opt-in, `coderipper check API-008`, in no profile). For a library package, a `pub` function, method, field, alias, const or static whose type path starts with the name of a dependency (or of a name a `use` imports from it) is reported once per package and dependency, at the first site, with the number of sites; Low severity, Medium confidence. Path dependencies and packages of the same repository are not third parties; `pub use` re-exports, trait-impl methods and test code are not read. Whether an exposure is deliberate is not judged (an allowlist entry with a reason declares it). Evidence: 55 Rust repos under `C:\Projects` (local checkouts, 2026-11-13): 253 findings in 37 repos (most for `serde_json` 27, `chrono` 13, `tokio` 12, `half` 9), and a hand read of 26 at random found each one a real exposure as the rule states it; many are deliberate (a JSON value type, a clock), which is why the rule is opt-in. The sibling-package exclusion changed none of the 253 (the sibling crates here live in other repositories). Prior art for the practice, credited: `cargo-check-external-types` and rustc's `exported_private_dependencies` lint.

## 0.43.76 - 2026-11-13 (proposed, Docs)

**SEC-011 design note** (`docs/rules/design-sec-011.md`): the Rust route inventory for axum, actix-web, rocket and warp that would be the first reading of authentication on entry points, with the framework census (7 repositories depend on a Rust web framework), what can and cannot be judged, the staging, and three questions for the PM (the id clash with the zeroize rule of the 2026-10-24 plan, opt-in, whether an inventory finding is wanted). Design only: no rule, no check.

## 0.43.75 - 2026-11-13 (proposed, Added)

**EXT-007 is built in part: a crate-private Rust trait with exactly one implementation** (`syn`; the first of the record's three halves). A trait that is not `pub`, has at least one item, and has exactly one `impl .. for ..` in the package outside `#[cfg(test)]`, for a type the package defines, with no implementation in test code (a test double is the second variant the seam is for) and no `#[automock]`, is reported once at its name: a seam nothing varies. Not reported: an extension trait (the one impl is for a primitive or another crate's type), a blanket impl, a marker trait, a trait named in a `macro_rules!`, a `pub` trait. Low severity, Low confidence, advisory. Not built: unused type parameters, parameters that always receive the same argument, and the history half. Evidence: 55 Rust repos under `C:\Projects` (local checkouts, 2026-11-12): 5 traits at first, of which 2 were extension traits (`ToF32Ext` on `f64`, `TensorResultExt` on another crate's `Tensor`, excluded now); the 3 left (`MaxUnknown` in agentlife, `CpuF16` and `CpuBF16` in fuel) are one-impl private traits, so 3 of 3 are what the rule says (whether each is a mistake is the owner's call). The exclusion was fitted to those two.

## 0.43.74 - 2026-11-13 (proposed, Added)

**`[architecture] none = [..]`: a repository can state it has none of an optional input.** `ARC-003` (volatile detail), `ARC-006` (an API budget), `ARC-007` (owned data) and `ARC-012` (a composition root) each need a section of the declaration that a small library may genuinely not have, and read "not run" without it, which the portfolio workflow fails the job on. `none = ["volatile", "api_budget", "owns_data", "composition"]` (any subset) in `[architecture]` makes each listed rule run and report 0 sites by declaration, with a note that says it is a statement the repository made. An unknown value, a value listed twice, and an input that is both listed and declared are configuration errors; a statement about one input excuses only that input's rule; a repository with no `[architecture]` table is still "not run". Documented in `docs/rules/arc.md`.

## 0.43.62 - 2026-11-13 (proposed, Added)

**ERR-006 is built (Rust): domain errors free of transport details.** For each policy component of an `[architecture]` declaration, a public error type (a struct or enum whose name ends in `Error`) whose fields or variants name a transport or driver type is reported once per `Type::Variant` or `Type.field`, at Low severity and Low confidence: a namespace `ARC-004` counts as infrastructure, or one this rule always counts (`http`, `hyper`, `axum`, `actix_web`, `reqwest`, `sqlx`, `diesel`, `redis` and similar), so `Db(sqlx::Error)` or `Http(http::StatusCode)` is found even when the declaration names no volatile detail. A repository with no `[architecture]` table or no policy component gets "not run", never clean. It is on by default in `extended` and `portfolio`, where it reports and never fails a run.

## 0.43.61 - 2026-11-13 (proposed, Fix)

**A waiver written once at a workspace root now covers the member it names.** A `--workspace` run (and a hand run of one member) read the members' own `.coderipper.toml` only, so an `[[allow]]` entry in the root's file matched no finding of any member, in whatever form it was written. Each member's run now also reads the root's `[[allow]]` entries, with `file` read relative to the workspace root as in the root's own run (`crates/a/src/lib.rs` waives the finding at `src/lib.rs` of the package in `crates/a`). The path stays exact, an inherited entry is shown as coming from the workspace root's file, and a member it does not name never reports it stale. A member's own file waives by the path from the member as before.

## 0.43.73 - 2026-11-13 (proposed, Fix)

**`patent-sweep-record` reads a root `PATENT-SWEEP.md` when `docs/PATENT-SWEEP.md` is not tracked** (redactant#16): a repository that keeps its documents at the top is judged on that file (same version-line, heading and unread-hit checks; the finding names the file read). `docs/` wins when both exist; neither is still the finding that asks for `docs/PATENT-SWEEP.md`.

## 0.43.71 - 2026-11-13 (proposed, Fix)

**A configured `build.build-dir` no longer takes a build out of the shared cache slot.** CodeRipper sets `CARGO_TARGET_DIR` for the builds its checks run, so a dependency is compiled once and the slot holds everything a build wrote. Cargo 1.91 and later split the build products in two: the final artifacts go to the target dir, the intermediates (the hashed `.rlib` and `.rmeta`, build-script output) go to the build dir, which follows the target dir unless `build.build-dir` is configured. A user or a repository that sets one (a short path on Windows, or one with `{workspace-path-hash}`) sent the intermediates elsewhere, and the slot silently stopped being shared: a second checkout could not find the units it needed. CodeRipper now sets `CARGO_BUILD_BUILD_DIR` to the same directory wherever it sets `CARGO_TARGET_DIR` (the build cache slot, a session's target, and the scratch directory of the delegated semver check); an environment variable outranks every config file, and an older Cargo ignores it. A throwaway build with no cache still follows the user's configuration.

## 0.43.70 - 2026-11-12 (proposed, Added)

**TYP-001 is built in part: a public Rust function that takes a domain value as a bare primitive** (`syn`, library code outside tests, examples, benches, `build.rs`, `main.rs` and `src/bin`). It reports, once per function, a parameter named for money (`price`, `amount`, `cost`, ...) or a duration (`timeout`, `ttl`, ...) and typed as a bare number, or two identifier parameters (`*_id`) of the same primitive type, which the compiler cannot tell apart if swapped. A name that states its unit (`timeout_ms`, `amount_cents`) is not reported; a lone `id: &str` is not reported. Low severity, Low confidence, default on in `extended` and `portfolio`, advisory, never gating. Evidence: the rule as shipped flagged 49 functions across the 55 Rust repos under `C:\Projects` (local checkouts, 2026-11-12); a hand read counts 44 genuine and 5 doubtful (3 `amount` parameters that are fuel, not money; one `language_id`; one `ttl` whose unit is in the function name), about 10% false positives. Before the narrowing to same-typed id pairs it flagged 1010 findings, mostly a lone `id: &str`, which is why a lone id is not reported.

**OPS-010 is built in part: a Rust binary package that cannot report its version or build** (from the source and the manifest). A package with a `main.rs` or a `src/bin` file whose sources, `Cargo.toml` and `build.rs` name none of `CARGO_PKG_VERSION`, a clap `version`, `--version`, a build-information crate (`vergen`, `built`, `shadow-rs`, `git-version`) or a build-script variable (`cargo:rustc-env=`) is reported once. Info severity, Medium confidence, advisory. Not seen: a version printed by another package of the workspace, and whether the version carries a source revision. A package under a `fixtures`, `bench`, `benches`, `benchmarks`, `measure`, `xtask` or `testdata` directory, or named `*-bench`, is not read. Evidence: 55 Rust repos under `C:\Projects` (local checkouts, 2026-11-12): 7 binary packages reported at first, 4 of them a fixture, benchmark or measurement helper (excluded now); the remaining 3 (`claude-code-wrapper`, `consent`'s `user-request` and `with-secret`) are shipped tools with no version, so 3 of 3 genuine.

## 0.43.69 - 2026-11-13 (proposed, Fix)

**`version-and-changelog` understands the changelog.d fragment scheme.** A branch that adds exactly one `changelog.d/<topic>.md` fragment (not the README, not one the base already had) and leaves the version alone is no longer reported as "still has version X, the version of the merge-base": the gate stamps the number at merge, and the run says so in a note. No fragment and no bump still fires, and so do two or more fragments.

## 0.43.68 - 2026-11-12 (proposed, Added)

**`test-artifact-path` is built (Rust): a test asks Cargo where a built artifact is.** In test code (a file under `tests/`, `examples/` or `benches/`, a `tests.rs` file, an item under `#[cfg(test)]`, a `#[test]` function), a path derived from `std::env::current_exe()` by going up (`parent()`, `ancestors()`, `pop()`, `with_file_name`) or by joining `"examples"`, `"deps"`, `"target"`, `"debug"` or `"release"` is reported once per function, at Low severity and Medium confidence, advisory. It hard-codes where Cargo puts build products and breaks when Cargo changes its layout (Cargo 1.100 turned 29 of one repository's tests red). Cargo sets the variables a test needs: `CARGO_BIN_EXE_<name>`, `CARGO_MANIFEST_DIR`, `CARGO_TARGET_TMPDIR`, `OUT_DIR`. Not reported: running the test binary itself, printing its path, non-test code, and a function that also reads one of those variables. On by default in `extended` and `portfolio`, where it reports and never fails a run.

## 0.43.63 - 2026-11-12 (proposed, Added)

**`architecture-ratchet` is built: the declaration's `ratchet = true` is now enforced.** A repository whose `.coderipper.toml` has an `[architecture]` table with `ratchet = true` is judged on the number of `[[architecture.waiver]]` entries: more than at the merge-base of `HEAD` with the default branch is one Medium finding at the first surplus waiver, advisory (the portfolio profile reports it and never fails on it). A waiver that replaces another keeps the count. The key was parsed but read by nothing; the ratchet is opt-in, so a repository without `ratchet = true` (every repository today) is "not applicable". No base found, or a `.coderipper.toml` that cannot be parsed, is "ratchet not run", never clean; a run on the default branch, and a base that had no `[architecture]` table, are "not applicable". `lint-suppression` ratchets attributes; this ratchets architecture waivers (choice 6 of the accepted declaration proposal, ruling 365).

## 0.43.60 - 2026-11-12 (proposed, Docs)

Proposal for CireSnave's review, docs only: four optional additions to the `[architecture]` declaration so the rules that cannot run today can read what they need (`pure` and an effect list for EFX-001, `purpose` and `owner` for DOC-003, `[[architecture.isolation]]` for REL-011, a `// coderipper: hot` marker for PRF-004), with eight choices and a recommendation for each. Nothing is built.

## 0.43.59 - 2026-11-12 (proposed, Added)

**SEC-012 is built (Rust): no `Debug` on a type that holds a secret.** A struct is reported, once and at its declaration, at Medium severity and Medium confidence, when it has a secret field that `Debug` prints: it derives `Debug`, or a hand-written `impl Debug` for it reads the field and shows no sign of redaction. A field is a secret when its name says so (`password`, `token`, `api_key`, `private_key`, `client_secret` and similar; a bare `key` is not read) or its type is `Zeroizing`; a companion word (`token_type`, `password_hash`, `key_id`, `credential_issuer`) or a `bool`, number or `Duration` type says it is not. A field of type `Secret`, `SecretString` and the like is masked and not reported. It is on by default in `extended` and `portfolio`, where it reports and never fails a run, and `check SEC-012` runs it alone. To turn it off for a repository, waive it in `.coderipper.toml` with a reason.

## 0.43.57 - 2026-11-12 (proposed, Breaking: a new opt-in rule)

**COR-006 is built in part (Rust, opt-in): the static half.** A package with an `unsafe` block, `unsafe impl` or `unsafe trait` that has no `SAFETY` comment on its line or directly above is reported at High severity and Medium confidence, once per package, listing the sites. A package with no `unsafe` passes, and so does one whose every site is justified. It reads the same inventory as `SEC-005`, so the two cannot disagree. The Miri half (running the test suite under Miri or a sanitizer) is deliberately not built: it needs a nightly toolchain and a run of the projects tests, so a pass says nothing about whether the suite was run under Miri. Run it with `check COR-006`; it is not in any profile.

## 0.43.56 - 2026-11-12 (proposed, Breaking: a new opt-in rule)

**EXT-004 is built in part (Rust, opt-in): the implementer half.** A trait of six or more methods is reported, once and at its declaration, at Low severity and Low confidence, when an `impl` of it in the package leaves three or more members as stubs (an empty body, `unimplemented!()` or `todo!()`). A default method an implementer does not override is not counted. The other half of the rule, clients that each use disjoint subsets of the members, is deliberately not built: it needs a call graph resolved through generics and `dyn` values, which this reader (syntax only, no name or type resolution) cannot do honestly. Run it with `check EXT-004`; it is not in any profile.

## 0.43.55 - 2026-11-12 (proposed, Breaking: a new opt-in rule)

**TYP-002 is built (Rust, opt-in).** A `match` with three or more distinct string-literal patterns, or an `if` / `else if` chain comparing something to three or more string literals, is reported at Low severity and Medium confidence, once at the `match` or the first `if`. The body of `from_str`, `try_from` and `from` is skipped, because turning outside text into a typed value is where a string match belongs. Whether the strings are a closed set or a lookup of data is not judged. Run it with `check TYP-002`; it is not in any profile.

## 0.43.54 - 2026-11-11 (proposed, Docs)

**Design note for reviewed SEC-002 waivers** (`docs/secret-waivers-design.md`): a list in CodeRipper's own repository, one entry per exact gitleaks fingerprint, reviewer, evidence and expiry, never a waiver of a rule or a path. Design only; no behaviour change.

## 0.43.53 - 2026-11-11 (proposed, Breaking: a new opt-in rule)

**REL-009 is built (Rust, opt-in).** A duration measured on the wall clock is reported at Low severity and Medium confidence: `.elapsed()` on a local bound from `SystemTime::now()`, or `.duration_since()` between two such readings, in the same function. `SystemTime::now().duration_since(UNIX_EPOCH)` is a timestamp and is never reported. A start time held in a field or passed in is not followed, and `chrono` or `time` clocks are not read. Run it with `check REL-009`; it is not in any profile.

## 0.43.52 - 2026-11-11 (proposed, Feature: new opt-in rule)

**CON-010 is built: a weak atomic ordering carries a comment (Rust, opt-in).** The tracked `.rs` files of every package are parsed with `syn`, outside tests, examples, tools, `build.rs`, vendored trees and `#[cfg(test)]` code; each use of `Ordering::Relaxed`, `Acquire`, `Release` or `AcqRel` (any path ending that way) with no comment on its line or the three lines above is an undocumented site. A package with any gets one finding, Low severity and Low confidence, listing the first eight sites and counting the rest. Only the presence of a comment is read, never its argument. It is opt-in (`coderipper check CON-010`): an ordering imported by name, held in a constant or written inside a macro's arguments is not seen, and neither is whether the ordering is in fact enough. Fixtures `conformance/CON-010/{defective,clean}`; with `Relaxed` removed from the ordering list the conformance run fails, restored it reads proven. Measured on the committed trees (`HEAD`) of two local checkouts (2026-11-10, `check CON-010 --project`; a checkout can lag `origin/main`): coderipper 2 of 2 weak ordering uses uncommented, auth-framework 42 of 59. The other six checkouts were not measured in this run. How many are defects to fix was not decided here, so the rule's precision is not claimed.

## 0.43.51 - 2026-11-11 (proposed, Feature: new opt-in rule)

**SUP-010 is built: a release workflow signs or attests (opt-in).** A tracked GitHub Actions workflow that publishes a release (the publishers of SUP-009; a `--dry-run` line is not one) and names none of `cosign`, `sigstore`, `slsa`, `provenance`, `attest`, `gpg` or `minisign` outside comments is one Medium finding at Low confidence, at its first publishing line. A repository with no release workflow is not applicable. It is opt-in (`coderipper check SUP-010`) and a local check of the pipeline: the published release is not fetched, a signature is not verified, signing in a reusable workflow or composite action, a release made outside GitHub Actions and the assurance level are not seen. The catalog record moves from `network` to `local` to match. Fixtures `conformance/SUP-010/{defective,clean}`; with the signing words removed the clean fixture fails the conformance run, restored it reads proven.

## 0.43.50 - 2026-11-11 (proposed, CI)

**The portfolio workflow now installs coderipper 0.43.49** (`CODERIPPER_VERSION` was 0.43.41). 0.43.49 carries the reachability fix for `pub use` out of a private module (#304) and ARC-009 reporting a repository with no release tag as not applicable instead of "not run" (#305). It is the newest release on crates.io (tag v0.43.49).

## 0.43.49 - 2026-11-11 (proposed, Breaking: a new opt-in rule)

**EFX-007 is built (Rust, opt-in).** A struct field or a `static` whose type is a cell, lock or atomic (`Cell`, `RefCell`, `Mutex`, `RwLock`, `Atomic*`, read through `Arc`, `Rc`, `Box`, `Option` and the lazy cells) is reported at Low severity and Medium confidence when it has no doc comment and no `//` comment on the line above it. Only the presence of a comment is read, not what it says. Run it with `check EFX-007`; it is not in any profile. `EFX-002` still reports every global mutable static, documented or not.

## 0.43.48 - 2026-11-11 (proposed, Fix)

**ARC-009 is skipped, not "not run", in a repository that has never published a release.** With no tag `v<version>` reachable from `HEAD` and no `[arc009] base`, the rule reported "not run", and the portfolio job fails on any rule that did not run, so every never-published repository (lightbulb#314, fireline#17, ..) failed on the repin to 0.43.41. A repository that has not published has nothing to drift from: it is now a skip (`not_applicable_here`) with a note that says why (`ARC-009 not applicable here: ..`), counted as skipped in the coverage, never clean, never a failed job. New `Check::not_applicable` (default none); a skip with a reason now prints that reason as a note for every module. A repository that sets `[arc009] base`, or later tags a release, is compared as before. Measured on a tagless repository: the 0.43.20 build's note matches the portfolio gate's `not run:` filter (job fails); this build's note does not.

## 0.43.47 - 2026-11-11 (proposed, Fix)

**reachability no longer reports a library's own interface as dead when it sits in a private module** (secretant#4: 43 Medium findings on a lib-only crate with `mod store;` and `pub use store::{FileStore, Store, ..}`). Three causes, all false positives and all fixed: (1) an item reached by a `pub use` out of a module that is not `pub` was not counted as public, so `FileStore`, `Store` and `EntryInfo` classified as plain Medium; the declaration and its public inherent functions now count (kept apart from the ARC-006 budget, whose numbers do not change); (2) `rustc` does not report the methods of a type nothing constructs, only what they call, so the helpers a documented public method calls (`format_recovery`, `protect`) looked called by nothing; the identifiers in the bodies of documented public methods now seed the rescue; (3) `#[serde(with = "codec")]` names a module whose `serialize` and `deserialize` the derive calls, and nothing writes either name; both now count as named. Measured on secretant#4 head 5003716: 43 findings before (0.43.20 build), 0 after. Not handled: a `pub use` that goes through a second private module (`mod a { pub use b::X }`, then `pub use a::X`).

## 0.43.45 - 2026-11-11 (proposed, CI)

**The portfolio workflow now installs coderipper 0.43.41** (`CODERIPPER_VERSION` was 0.39.0). 0.39.0 lacks `[[interface]]` (version-consistency per-interface mode), which blocked FireLine repinning to this workflow. 0.43.41 is the newest release on crates.io (tag v0.43.41).

## 0.43.44 - 2026-11-11 (proposed, Breaking: a new opt-in rule (TST-009))

**TST-009 is built, opt-in** (`coderipper check TST-009`; `src/module/neutral/tst009.rs`, the neutral module's Rust reading, one finding per Cargo package). A package is **risky** when it has a `pub` function (free or an inherent method) named `parse*`, `decode*`, `deserialize*`, `from_str*` or `from_bytes*` that takes `&str`, `String`, `&[u8]`, `Vec<u8>` or `Bytes`, or an `impl FromStr`, or when it has at least five `unsafe` blocks and `unsafe fn`s; a risky package is reported (Medium severity, Low confidence, at its `Cargo.toml`) unless its manifest or the repository root manifest names `proptest`, `quickcheck`, `arbitrary`, `bolero`, `arbtest`, `libfuzzer-sys`, `honggfuzz` or `afl`, or a `fuzz/Cargo.toml` is tracked in the package or at the root. Not seen (`checked_today`): that a target is wired into the pipeline and run regularly, whether a target covers the risky module, input functions with other names, hand-rolled generated-input tests, and modules (the unit is the package).
**Proven and measured.** `coderipper conformance --module neutral --rule TST-009` is proven by the fixtures in `conformance/TST-009`, and two mutations turn it red (the input detection removed: the seeded defect is not reported; the target check removed: the clean twin is reported). **Corpus** (eight committed trees at 2026-11-07: coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse): **13 packages flagged in all eight repositories** (coderipper 1, auth-framework 1, Unpopped 2, PersistAnt 3, configurant 1, httpant 1, releaseant 1, synapse 3; 10 by a decoder, 2 by `unsafe` sites together with a decoder, 1 by `unsafe` sites alone), none has a property or fuzz target, which is the rule's reading and not a missed file, but it is a finding in every repository, so **TST-009 is opt-in**.

## 0.43.43 - 2026-11-11 (proposed, Breaking: a new opt-in rule (TST-004))

**TST-004 is built, opt-in** (`coderipper check TST-004`; `src/module/neutral/tst004.rs`, the neutral module's Rust reading for `mockall`-style mocks). It reports a `#[test]` function that sets up at least **four** `expect_*` mock expectations and at least four times as many as it has assertions (a test that is mostly mock set-up), or that makes at least **three** `.times(..)` call-count checks and has no assertion (a test that only verifies who called whom). Low severity, Low confidence; `Result::expect_err` is not counted. The thresholds are the rule's own and not configurable yet. It is **contested** in the catalog (mockist teams verify interactions on purpose) and it cannot tell an internal collaborator from a boundary the project does not own, so it runs only when named. Mocks from other libraries, hand-written fakes and a mock built in a helper are not seen (`checked_today`).
**Proven and measured.** `coderipper conformance --module neutral --rule TST-004` is proven by the fixtures in `conformance/TST-004`, and two mutations of the rule turn it red (the mock-heavy branch removed: the seeded defect is not reported; the assertion ratio removed: the clean twin is reported). **Corpus** (eight committed trees at 2026-11-07, 1,320 tracked Rust files outside fixture directories: coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse): **0 sites**, and **none of the eight depends on `mockall`**, so the zero shows the rule does not misfire on code with no mocks (it did count `Result::expect_err` as a set-up until a search of the corpus for `expect_` calls turned up `expect_err`) and says nothing about how it reads real `mockall` tests; that is why it is opt-in.

## 0.43.42 - 2026-11-11 (proposed, Breaking: a new opt-in rule (TST-006))

**TST-006 is built in part, opt-in** (`coderipper check TST-006`; `src/module/neutral/tst006.rs`, the neutral module's Rust reading, a static proxy). It reports a `#[test]` function (any `#[test]`, `#[tokio::test]` and the like) whose body **connects out** (`TcpStream::connect`, `UdpSocket::connect`, or `get`/`post`/... on `reqwest`, `ureq`, `surf` or `isahc`), **reads the wall clock** (`SystemTime::now`, `Utc::now`, `Local::now`, `OffsetDateTime::now_utc`, `Timestamp::now`, `Zoned::now`) or **names a shared location** (a string literal under `/tmp`, `/var`, `/etc`, `/home`, `/usr`, `C:` or `~/`, or a call to `env::temp_dir`), one Medium-severity, Low-confidence finding per test naming the kinds found. A test that binds a `TcpListener` or names a loopback address is a local-server test and its network calls are not reported; `#[ignore]` tests and `Instant::now` are left alone. It cannot see reach made by a helper, a fixture or the code under test; the full rule (run the suite offline with the clock frozen) is not built, and the record says so (`checked_today`).
**Proven and measured.** `coderipper conformance --module neutral --rule TST-006` is proven by the fixtures in `conformance/TST-006`, and two mutations turn it red (the clock branch removed: the seeded defect is not reported; the loopback exemption removed: the clean twin is reported). **Corpus** (eight committed trees at 2026-11-07: coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse): **175 sites**, 124 reading the clock, 48 naming a shared path, 1 reaching the network and 2 two kinds (auth-framework 107, synapse 20, coderipper 14, Unpopped 12, configurant 11, PersistAnt 8, httpant 2, releaseant 1). Reading the names, most clock sites build a value stamped with `now` (a token or session) and some of the shared-path sites use a path literal such as `/etc/passwd` as data for a path-traversal test, not as a file to open, so the rule is noisy and is opt-in and Low confidence for that reason (the sites were read by name, not each one by hand).

## 0.43.41 - 2026-11-11 (proposed, Feature: two new opt-in rules)

**ERR-009 and SEC-008 are built: a secret named in an error message or a log record (Rust, opt-in).** One scan reads the tracked `.rs` files outside tests with `syn` and reads the tokens of each macro directly. **SEC-008** (no sensitive data in logs or telemetry) reports a logging macro (`error!`, `warn!`, `info!`, `debug!`, `trace!`, `log!`, `event!`, the `tracing` span macros) that names a sensitive value, Medium severity. **ERR-009** (errors and logs leak no sensitive data) reports the same reading for error-message macros (`anyhow!`, `bail!`, `ensure!` without its condition, `eyre!`, `format_err!`, `panic!`), for a `format!` inside `Err(..)`, `.context(..)`, `.with_context(..)`, `.map_err(..)`, `.ok_or(..)`, `.ok_or_else(..)` or `.expect(..)`, and for `write!`, `writeln!` or `format!` inside the `Display` impl of a type named `...Error` or `...Err`, High severity. Both are Low confidence: the reading is of names, not of data flow. A name is sensitive when its last word is `password`, `passwd`, `passphrase`, `secret`, `token`, `credential(s)`, `cookie`, `authorization`, `bearer` or `apikey`, or its last two words are `api_key`, `private_key`, `secret_key`, `signing_key`, `access_key`, `session_key`, `auth_key`, `master_key` or `encryption_key` (`token_count`, `token_type`, `tokenizer`, `has_password` are not). It counts as a variable or field in the arguments, a named `tracing` field (`token = ?t`) or an inline format capture (`"bad {token}"`); it does not count as the receiver of `len` or `is_empty`, as the base of a plain field read (`auth_token.user_id`), when passed through or called with a redacting name (`redact`, `mask`, `hash`, `digest`, `fingerprint`, `obscure`, `hide`, `scrub`, `sanitize`, `anonym`, `censor`, `safe`), as the name of a call, or as a named field given a literal. Both are opt-in (`coderipper check ERR-009`, `coderipper check SEC-008`): a secret behind a name that does not say so, a `{:?}` of a whole struct that holds one, a type that redacts itself on display and a log made by a wrapper are not seen. Fixtures `conformance/{ERR-009,SEC-008}/{defective,clean}`; with `info` and `bail` renamed in the macro lists both conformance runs fail, and restored both read proven. Measured on the committed trees (`HEAD`) of the local checkouts of eight of our repositories (2026-11-10; a checkout can lag `origin/main`, and one did): SEC-008 reports 2 sites in 2 repositories and ERR-009 reports 1 site in 1 repository; the other repositories report none. Of the 3 sites, 1 is a protocol constant and 1 is a parser token, neither of them a secret, and 1 was a real leak in a stale checkout that its owner had already fixed at `origin/main` (checked there with a positive control), so none of the 3 is an open defect. The first reading, before the plain-field and redacting-method exclusions, reported 40 SEC-008 sites in one repository, nearly all a field read of a token object. Three sites are too few to claim the rules' precision.

## 0.43.40 - 2026-11-10 (proposed, Feature: new opt-in rule)

**OPS-003 is built: a library writes no raw output (Rust, opt-in).** The tracked `.rs` files of a library package (one with `src/lib.rs` or a `[lib]` table) are parsed with `syn`, outside tests, examples, tools, `build.rs`, vendored trees, a binary's source (`main.rs`, `src/bin/`) and `#[cfg(test)]` code; each call of `println!`, `print!`, `eprintln!`, `eprint!` or `dbg!` (also path-qualified) is one finding at Low severity and High confidence, subject `<file>:<function>:<macro>`. It is opt-in (`coderipper check OPS-003`): a print by a macro the package or a dependency defines, a hand-written write to `stdout()` or `stderr()`, a print inside another macro's arguments and other languages are not seen, and a library that prints by design (a command-line tool's support code) is a waiver with a reason. Fixtures `conformance/OPS-003/{defective,clean}`; with `println` removed from the macro list the conformance run fails, restored it reads proven. Measured on the committed trees (`HEAD`) of the local checkouts of eight of our repositories (2026-11-10, `check OPS-003 --project`; a checkout can lag `origin/main`): 341 sites in 6 repositories (coderipper 63, auth-framework 193, releaseant 52, synapse 26, PersistAnt 5, httpant 2; Unpopped and configurant 0). Most are the printing modules of a package that is a library and also ships a command (`src/cli.rs` holds 61 of coderipper's 63 and 43 of releaseant's 52; `src/admin/cli.rs` and `src/cli/mod.rs` hold 175 of auth-framework's 193) or conformance harness crates, which is why the rule stays opt-in. How many are defects to fix was not decided here, so the rule's precision is not claimed.

## 0.43.39 - 2026-11-10 (proposed, Feature: two new opt-in rules)

**EFX-002 and CON-011 are built: process-wide mutable state (Rust, opt-in).** One scan reads the tracked `.rs` files outside tests with `syn` and reports a `static mut`, and a `static` whose type names `Mutex`, `RwLock`, `RefCell`, `Cell`, `UnsafeCell`, `ArcSwap` or an `Atomic*` type (read through `OnceLock`, `LazyLock`, `Lazy`, `Arc` and `Box` to what they hold, so a lazily built `Regex` is not a site), including entries of `lazy_static!` and `thread_local!` and statics declared inside a function. **EFX-002** (only an allowlisted module owns global mutable state) reports each site at Medium severity and confidence; **CON-011** (shared state has a declared owner) reads the same sites and reports them at Low, so the two cannot disagree. Subject `<file>:<name>`. Both are opt-in (`coderipper check EFX-002`, `coderipper check CON-011`): no allowlist or owner inventory is read, so every site is a finding to remove or to waive with its owner named; a type alias that hides the lock, statics in other macros and other languages are not seen. Fixtures `conformance/{EFX-002,CON-011}/{defective,clean}`; with the `Mutex` and `RwLock` read blinded both conformance runs fail, and restored both read proven. Measured with `coderipper check EFX-002 --project` on the working trees of eight of our repositories (2026-11-10; heads coderipper 893e8f5, auth-framework 881c696d, Unpopped 8ad1f43, PersistAnt 7a6868a, configurant 6f6625f, httpant 466d8ad, releaseant 9a4be32, synapse 23e21e06; several trees had uncommitted changes, which this rule reads): 34 sites in 7 repositories (auth-framework 12, coderipper 11, PersistAnt 5, synapse 3, and one each in Unpopped, httpant and releaseant; configurant 0). By type: 20 atomics, 4 `Mutex`, 4 `Cell`, 3 `RefCell`, 3 `RwLock`. Most are counters and statistics (auth-framework's metrics collectors, coderipper's result-cache counters), a few are caches or registries, and several are ids and sequence numbers in test helpers that the file-level test exclusion does not cover (`testdb.rs`, a conformance harness). How many are defects to fix was not decided here, so the rules' precision is not claimed.

## 0.43.38 - 2026-11-10 (proposed, Feature: two new opt-in rules)

**CON-008 and REL-001 are built: outbound calls and awaits carry a deadline (Rust, opt-in).** One scan reads the tracked `.rs` files outside tests with `syn` and finds three kinds of site: an HTTP client built without a timeout (`reqwest::Client::new()`, `reqwest::get(..)` and the `blocking` forms, or a `Client::builder()` / `ClientBuilder::new()` chain ending in `.build()` with no `.timeout(..)`, `.connect_timeout(..)` or `.read_timeout(..)` in it; a bare `Client` counts when the file imports it from `reqwest`), an awaited `TcpStream::connect(..).await` (tokio, async-std, smol) that is not inside a call of `timeout(..)` or `timeout_at(..)`, and a blocking `std::net::TcpStream::connect(..)` (`connect_timeout` is the call that has a deadline). **REL-001** (outbound calls have deadlines) reports all three kinds; **CON-008** (an await on something outside the process has a timeout) reports the awaited connects only, so the two rules read the same sites and cannot disagree. One finding per site at Medium severity and confidence, subject `<file>:<function>:<what>`. Both are opt-in (`coderipper check REL-001`, `coderipper check CON-008`): a request sent with `.send().await` on a client built elsewhere, a deadline applied by a wrapper or a middleware layer, database and RPC clients and a timeout set from the environment are not seen, and a call that waits on purpose is a waiver with a reason (the rules say exceptions are declared). Fixtures `conformance/{CON-008,REL-001}/{defective,clean}`; with the awaited-connect read switched off only the CON-008 conformance run fails, and with `Client::new()` unread only the REL-001 run fails. Measured on committed trees of eight of our repositories (2026-11-10): REL-001 reports 31 sites in 3 repositories (19 in one, 8 in another, 4 in the third), CON-008 reports 9 sites in 2 repositories (8 and 1). The sites in the repository with 19 and in the one with 4 are mostly `reqwest::Client::new()` in code that calls external services in production; the 8 in the other are connects of its own bench and conformance harnesses to a local server, which a deadline would also bound but where a stall is a test failure and not an outage. How many are defects to fix was not decided here, so the rules' precision is not claimed.

## 0.43.37 - 2026-11-10 (proposed, Feature: a new opt-in rule)

**CON-005 is built: no detached spawned task without a written reason (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and reports a call of a free spawn function (`tokio::spawn`, `task::spawn`, `task::spawn_local`, `spawn_blocking`, `thread::spawn`, `std::thread::spawn`, an `async_std` or `smol` spawn, or a bare `spawn(..)` that the file imports from one of them, a rename included) whose handle is dropped on the spot: the call is a statement of its own, or is bound to `_`. A handle kept in a variable (`let handle = ..`, `let _task = ..`), returned, pushed, awaited or joined is not reported, nor is a spawn through a method (a `JoinSet`, a scope), where a set or a scope owns the task. A detached spawn with a justification is not reported either: a `//` comment on the call's line, or in the comment block directly above it, that says why (`detach`, `fire-and-forget`, `background`, `on purpose`, `deliberate`, `intentional`, `supervis`, `owned by`). Functions under `#[cfg(test)]` or any `#[..::test]` attribute are skipped. One finding per detached spawn at Medium severity and confidence, subject `<file>:<function>:<callee>`. It is opt-in (`coderipper check CON-005`): it sees the dropped handle, not whether the task forwards its own errors, and a handle that is kept and never joined, or a spawn through a wrapper of the project, is not seen. Fixtures `conformance/CON-005/{defective,clean}`; with expression-statement spawns no longer read, the conformance run fails (`the seeded defect was not reported at src/lib.rs:4`). Measured on committed trees of eight of our repositories (2026-11-09): 72 sites in 6 repositories (synapse 41, httpant 14, configurant 6, auth-framework 6, coderipper 4, PersistAnt 1; Unpopped and releaseant read clean). Three sampled sites are deliberate (a watchdog thread, a stdio pump thread, a periodic scan loop) without a reason written beside them in the words the rule reads, which is what it asks to be written; how many of the 72 are defects was not measured, so the rule's precision is not claimed.

## 0.43.36 - 2026-11-10 (proposed, Feature: a new opt-in rule)

**EXT-001 is built: no catch-all arm over another file's enum (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and collects the package's own enums (an enum name held by two enums of the package, and an enum marked `#[non_exhaustive]`, are left out). It reports a `match` whose arms name variants of exactly one of them by a path with the enum's name (`Shape::Circle`, `crate::shape::Shape::Circle { .. }`, alone or in an or-pattern) when the `match` has an unguarded catch-all arm (`_`, or a lower-case binding) that absorbs at least one variant no other unguarded arm lists, and the `match` is in another file than the one that defines the enum (the file stands for the module). One finding per `match` at Medium severity and confidence, at the catch-all arm, naming the absorbed variants, subject `<file>:<function>:<enum>`. It is opt-in (`coderipper check EXT-001`): it cannot tell a catch-all that is a deliberate default from one that is an oversight, and it does not see a bare variant name after `use Shape::*`, a `Self::` pattern, an enum of another crate, a tuple scrutinee, `if let` or `matches!`. A deliberate default is an allowlist entry with a reason, or a `#[non_exhaustive]` enum. Clippy's `wildcard_enum_match_arm` (a restriction lint, off by default) is the same idea at type-checker precision. Fixtures `conformance/EXT-001/{defective,clean}`; with `_` no longer read as a catch-all the conformance run fails (`the seeded defect was not reported at src/area.rs:6`). Measured on committed trees of eight of our repositories (2026-11-09): 102 sites in 6 repositories (Unpopped 54, auth-framework 36, synapse 8, PersistAnt 2, httpant 1, releaseant 1; the other two read clean), and what the sample shows is mostly matches that handle a few variants and default the rest on purpose, so the rule's precision as a defect finder is low and is not claimed; it is a list of every place that would absorb a new variant silently.

## 0.43.35 - 2026-11-10 (proposed, Feature: a new opt-in rule)

**COR-003 is built: a codec pair has a round-trip property test (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and finds a *codec pair*: two public functions or methods of one scope (the same `impl` self type, or the same module; trait impl methods count as public) whose names are a verb pair, with the same optional suffix: `encode`/`decode`, `serialize`/`deserialize`, `to_bytes`/`from_bytes`, `to_json`/`from_json`, `pack`/`unpack`, `compress`/`decompress`, `encrypt`/`decrypt`, `marshal`/`unmarshal` (so `encode_header` pairs with `decode_header`, not with `decode_body`). A pair is covered when a `.rs` file of the package (test directories included) names a property-test library (`proptest`, `quickcheck`, `prop_assert`, `bolero`, `test_strategy`) and holds both function names as whole words; a pair that is not covered gets one finding at the encoder, Medium severity and Low confidence, subject `<file>:<scope>:<encoder>/<decoder>`. It is opt-in (`coderipper check COR-003`): it matches names, and it does not judge that the property asserts the round trip, nor the rule's second half (repeating normalization is stable). Fixtures `conformance/COR-003/{defective,clean}`; with the covered test inverted the conformance run fails on both twins. Measured on committed trees of eight of our repositories (2026-11-09): 17 sites in 4 repositories (12 in Unpopped, 1 in PersistAnt, 1 in synapse, 3 in auth-framework), each a real encoder and decoder pair (bit packing, `serde(with)` modules, a record codec, a TACACS header, symmetric encryption); none of the four repositories uses a property-test library at all, so the findings are the rule's claim read straight, and whether a given newtype's serde impl needs a property test is for the owner to decide, by allowlist entry with a reason.

## 0.43.34 - 2026-11-10 (proposed, Feature: a new opt-in rule)

**COR-007 is built: no exact float equality (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and reports a `==` or `!=` with an operand that is visibly a float: a non-zero float literal (`0.5`, `1e-9`, `2f64`), a cast to `f32` or `f64`, or an associated constant such as `f64::EPSILON`, `f64::NAN` or `std::f64::consts::PI`; and `assert_eq!`, `assert_ne!`, `debug_assert_eq!` and `debug_assert_ne!` with a non-zero float literal. A comparison with a zero literal, `INFINITY`, `NEG_INFINITY`, `MAX`, `MIN` or `MIN_POSITIVE` is a test of an exact sentinel and is not reported (Clippy's `float_cmp` lets those pass too). One finding per comparison at Medium severity and confidence, subject `<file>:<function>:<what>`. It is opt-in (`coderipper check COR-007`): it sees a float only where the source shows one, so two variables typed `f64` compared with `==` are not seen, and the rule's second half (the tolerance is stated) is not judged. Fixtures `conformance/COR-007/{defective,clean}`; with the `==` and `!=` detection switched off the conformance run fails (`the seeded defect was not reported at src/lib.rs:3`). Measured on committed trees of eight of our repositories (2026-11-06): 1 site in 1 repository, `frac == 0.5` in a rounding routine that tests an exact tie of a power-of-two fraction on purpose, so it is a deliberate comparison and not a defect. Nothing was tuned on that reading; a dyadic literal (`0.5`, `0.25`) compared on purpose is an allowlist entry with a reason.

## 0.43.33 - 2026-11-10 (proposed, Docs)

**Triage of the 2026-11-07 rules review, and `checked_today` for the 29 implemented rules that lacked it.** `docs/RULES-REVIEW-2026-11-07.md` gives a verdict (agree, disagree, partly, with the file and line) for each claim of the review. Measured at `origin/main` c715b60: **66 of 231 rule ids have an implemented check** (52 numbered, 14 slug-named; 26 built-in, 29 neutral-module of which 8 opt-in, 11 delegated; 63 distinct detectors), not 36; ARC is 10 of 12 and MOD 10 of 11; six domains (AIH, COR, EVO, PRF, TST, TYP) have none. The records of ARC-001 to 009 and 011, MOD-001 to 006, 008 to 010, `reachability`, `unused-return-values`, `unused-parameters`, `version-consistency`, `ci-protection-presence`, OPS-011, API-001, API-007, SEC-002 and SEC-009 now say what each checker reads and reports today and what it does not judge; where the code departs from a record's statement the review lists it. API-003's statement gains the 0.x clause (before 1.0 the second number is the major). `docs/rules/REMAINING.md` is brought to 66 built and 165 rows, with ten scheduled new rules from the review's list of missing rules. No source change.

## 0.43.32 - 2026-11-10 (proposed, Docs)

**API-012 is marked not checkable** (CireSnave 2026-11-07, ruling 5: "keep"). Pip's review called it a design essay, not a checkable rule. The record stays in the catalog as guidance; `docs/rules/REMAINING.md` now says no checker will be built for it.

## 0.43.31 - 2026-11-10 (proposed, Docs)

**AIH-010, "the tests ran, and passed, before the work was called done", is a catalog rule, read as the CI-status reading** (CireSnave 2026-11-07, ruling 4: "the CI-status reading for now"). Pip's review found no rule that says an agent runs the tests before claiming it is finished. A repository cannot show what an agent did, so the rule's evidence is the forge's check status for the commit; a harness hook that watches the agent itself is out of scope until CireSnave says otherwise. The record is `network` (it reads the forge) and experimental. There is no checker yet: it joins the scheduled list, built on the forge reads `ci-protection-presence` already makes.

## 0.43.30 - 2026-11-10 (proposed, Fix)

**API-009 reads enums only** (CireSnave 2026-11-07, ruling 3: "yes"). It also flagged every `pub struct` whose named fields are all `pub`, but `#[non_exhaustive]` on a data struct stops a downstream crate building it with a struct expression, so that is usually the design, not a defect; the cure the rule asked for broke the callers it meant to protect. A `pub enum` with variants and no `#[non_exhaustive]` and no doc saying the set is closed is still reported. The rule stays opt-in (`coderipper check API-009`).

EXT-001 (a catalogue record with no checker yet) now says a catch-all arm that the compiler requires over a `#[non_exhaustive]` enum is never a finding, so marking an enum to satisfy API-009 does not trade it for an EXT-001 finding.

## 0.43.29 - 2026-11-10 (proposed, Fix)

**The lint-suppression ratchet counts only suppressions without a reason** (CireSnave 2026-11-07, ruling 2: "only unexplained"). It counted every `allow` and `ignore` attribute "reasons or not", so one well-reasoned allow failed a branch like ten bare ones. Now a branch that adds an `allow` or `ignore` with no reason is the Medium finding it was; one that adds a suppression with a `reason = ".."` (or `#[ignore = ".."]`) is an **Info** finding (`allow-explained-count`), which does not gate. The per-attribute "has no reason" finding is unchanged.

## 0.43.28 - 2026-11-10 (proposed, Fix)

**SEC-002 findings are Critical, as the rule's record says.** The gitleaks mapping reported `High` while `rules/sec.toml` has `default_severity = "critical"` (CireSnave 2026-11-07: "Raise the code to Critical"). The same scan under OPS-006 stays `High`, which is OPS-006's own record severity.

## 0.43.27 - 2026-11-09 (proposed, Added: PRF-003 (opt-in, Rust))

**PRF-003 is built in part, Rust only, opt-in.** Run it by naming it, `coderipper check PRF-003`; it is in no profile. It reads production source with `syn` and reports, **per function, one Medium finding at low confidence** at the first site with the sites listed, for four shapes inside a loop (a `for`, `while` or `loop`, or the closure given to an iterator adaptor such as `map` or `for_each` on an iterator): a linear search (`contains`, `iter().any`, `iter().find`, `iter().position`) of a `Vec`, `VecDeque`, slice or array declared outside the loop; `s = format!(.. s ..)` rebuilding a string declared outside it; a `query`, `query_as`, `query_row`, `prepare` or similar call with a `SELECT` string literal; and a `clone`, `to_vec` or `to_owned` of a collection or string declared outside it whose copy is only read (`.iter()`, `.len()`, `.contains()` and the like) or iterated by a `for` inside another loop; a clone that is handed on is not read, and neither are the closures of `map_err`, `ok_or_else`, `unwrap_or_else` and `or_else`. A collection's type is known only from a typed parameter, a typed or constructed `let` or a field of the same file. Not read: a collection whose type is not declared, a search inside a called function, per-row `INSERT`, `UPDATE` or `DELETE`, whether the loop or the collection is large, whether a clone is needed; TypeScript and Python are not read. A cue to read, never a verdict; the allowlist subject is `Owner::function` or the function name. Fixtures `conformance/PRF-003/{clean,defective}`; the corpus counts are in the pull request.

## 0.43.26 - 2026-11-09 (proposed, Fixed: ARC-005 treats an FFI `-sys` crate as the stable end)

**ARC-005 no longer reports a dependency on an FFI `-sys` crate as "depends on the less stable".** A component named `*-sys` (or `*_sys`), cargo's convention for a binding to a system library, is the stable end of a graph by design, but its few edges gave it a high instability by neighbour count, so `baracuda-ozimmu -> baracuda-ozimmu-sys` was reported (found by the ARC/MOD measurement of 2026-11-09, read as a false finding). Such edges are left out and counted in the rule's note. The same shape under another name is still reported. Test: `an_edge_to_an_ffi_sys_crate_is_left_out_and_the_same_shape_with_another_name_is_reported`.

## 0.43.25 - 2026-11-09 (proposed, Added: PRF-005 (opt-in, Rust))

**PRF-005 is built in part, Rust only, opt-in.** Run it by naming it, `coderipper check PRF-005`; it is in no profile. It reads production source with `syn` and reports **one Medium finding at low confidence per growable collection** (`Vec`, `VecDeque`, `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet`, `BinaryHeap`, `LinkedList`, `IndexMap`, `IndexSet`, `DashMap`, `DashSet`, looked through `Mutex`, `RwLock`, `RefCell`, `Arc`, `Rc`, `LazyLock`, `OnceLock` and similar wrappers) that is a `static` or `thread_local!` static, or a field whose name contains `cache` or `memo` (not `memory`) (or any field of a struct named so), that is inserted into or pushed to and that nothing in the repository removes from, evicts, clears, truncates, reassigns, `mem::take`s or compares by `len()`. The finding is at the declaration; the allowlist subject is the static's name or `Owner::field`. Names are matched across the repository by identifier, so a bound on another type's field of the same name hides a candidate. Not read: whether the collection takes external input, growth or a bound through a returned reference, a macro or an alias the rule does not follow, types that bound themselves (`lru::LruCache`), locals and fields not named like a cache, tests; TypeScript and Python are not read. A cue to read, never a verdict. Fixtures `conformance/PRF-005/{clean,defective}`; the corpus counts are in the pull request.

## 0.43.24 - 2026-11-09 (proposed, Fixed: the source-reading module rules run on a virtual workspace root)

**MOD-001, MOD-002, MOD-003, MOD-004, MOD-005, MOD-008, MOD-009 and ARC-008 now run on a virtual workspace root** (a `[workspace]` with no `[package]`, the layout of Fuel, baracuda and Unpopped), one member at a time, exactly as `--project <member directory>` would: a member's own `.coderipper.toml` applies, every finding names its member, and every note says which member it is about. Before, each failed with "is not a package directory", so a measurement of the portfolio had no data for the twelve repositories that are virtual workspaces (found by the ARC/MOD measurement of 2026-11-09). A directory that is neither a package nor the workspace root is still refused. Rules that build (reachability and the like) still want `--workspace`; that is unchanged. Fixture: `tests/virtual_workspace_rules.rs` (a virtual workspace with a seeded MOD-008 pass-through in one member and a clean twin in the other; the defect is reported in that member only).

## 0.43.23 - 2026-11-09 (proposed, Fixed: version-consistency per-interface mode no longer treats 0.0.z as a major release)

**A project at `0.0.z` no longer asks its `[[interface]]` crates for its number** (found by FireLine: a root at 0.0.13 raised four High findings against interface crates that keep their own versions). `0.0.z` has no major number, so only `X.0.0` and `0.Y.0` count as major releases in the per-interface mode. Fixtures: a root at `0.0.13` with interface crates at their own versions is clean, and a root at `0.4.0` still reports an interface crate behind it. Without `[[interface]]` nothing changes.

## 0.43.22 - 2026-11-09 (proposed, Fix)

**CI keeps the pinned tools the delegated tests install.** `ci.yml` caches `$RUNNER_TEMP/coderipper-test-tools` (key: the OS and a hash of `src/tools/tools.lock`) and the eight `tests/delegated_*.rs` files install into it when `CODERIPPER_TEST_TOOLS_DIR` names it (a throwaway tempdir otherwise, as before). A tool is downloaded once, not once per test binary per run, so a GitHub releases outage no longer fails a run that already has the tool. The cache is not trusted: the install hashes an installed tool against the lock and fetches it again when it differs (checked by overwriting the cached gitleaks with garbage: the next run restored the original bytes).

## 0.43.21 - 2026-11-09 (proposed, Fix)

**A pinned tool download is tried three times.** A 5xx answer, a failed connection, a timeout or an unresolvable host is retried after 5 s and then 20 s (each attempt is logged on stderr); a 4xx, a bad URL or a download that keeps failing still fails as before, with the last error and the same `download_failed` code. The retry is inside the fetch, so a file whose hash does not match the lock is never retried: `checksum_mismatch` fails at once after a single fetch. Why: GitHub releases answered 504 for buf, checkov and lychee and failed a whole CI run each time.

## 0.43.20 - 2026-11-09 (proposed, Fix)

**A tool download that fails says so in one line.** `download_failed: <tool> <version> from <url>: <reason>` now ends "(the download failed, it is not a finding in your code: re-run the job)", so a lane reading a red portfolio job that hit a GitHub releases outage does not mistake it for a finding. It is still a hard failure by design; the code `download_failed` the portfolio workflow matches on is unchanged.

## 0.43.19 - 2026-11-09 (proposed, Added: version-consistency has a per-interface mode, `[[interface]]` in `.coderipper.toml`)

**A project whose crates version by their own interface can say so** (CireSnave's ruling, board 295, 2026-10-25/28: each interface crate versions by its own interface, meeting at one number at major releases). List the crates with `[[interface]]` (`package` and a required `reason`); each is left out of the one-version comparison, so interface crates may differ from each other and from the project between major releases, while the root package and the tools keep following the project number. When the project is at a major release (`X.0.0`, or `0.Y.0` before 1.0), every interface crate must be at that number, and one that is not is reported. An entry naming no package of the project, or a package that is also in `[[tracks]]`, is an error, never a pass. Without `[[interface]]` nothing changes. Built for FireLine.

## 0.43.18 - 2026-11-09 (proposed, Added: RDB-007 (opt-in, Rust))

**RDB-007 is built in part, Rust only, opt-in.** Run it by naming it, `coderipper check RDB-007`; it is in no profile. It reads production source with `syn` and reports **one Info finding per file at low confidence**, at the first site, with the counts and the first sites, for two shapes: a number that is an operand of an arithmetic, comparison or compound-assignment operator, an argument of a function or method call, or a bare value (a `let` initialiser, a `return` value, the right side of `=`, a struct-field value, a block tail) and is not trivial (`0`, `1`, `2`, `10`, `100`, `1000`, `1024`, `255`, `60`, `24`, the powers of two up to `4096`, `0.0`, `1.0`, `0.5`; a negated trivial value is trivial), and a string of two or more characters that appears three or more times in the file. Not read: `const` and `static` items, enum discriminants, array lengths, attributes, macro arguments (so format strings), the arguments of a tuple-struct or enum constructor, tests. A literal is a cue to read, never a verdict; the allowlist subject is the file path. Not seen: a literal inside a macro or copied through a variable, a string repeated across files; TypeScript and Python are not read. Fixtures `conformance/RDB-007/{clean,defective}`; the corpus counts are in the pull request.

## 0.43.17 - 2026-11-09 (proposed, Added: RDB-004 (opt-in, Rust))

**RDB-004 is built in part, Rust only, opt-in.** Run it by naming it, `coderipper check RDB-004`; it is in no profile. It reads production source with `syn` and reports, per function, at Low severity and medium confidence, up to three findings: more than 7 parameters (`self` not counted; not read in the methods of a trait impl), control flow nested 5 or more deep (`if`, `match`, `loop`, `while`, `for`; an `else if` shares its `if`'s level, a closure adds none), and a `bool` parameter the body uses directly as an `if` or `while` condition or a `match` scrutinee. The figures are the conservative end of common limits (clippy's `too_many_arguments` default for the parameters) and are signals, not verdicts; an allowlist entry for `name` or `Type::name` silences all three. Not seen: macro bodies, generated code, a `bool` behind a type alias, a flag copied into a variable first, a shadowed name, a long but flat function; TypeScript and Python are not read. Fixtures `conformance/RDB-004/{clean,defective}`; the corpus counts are in the pull request.

## 0.43.16 - 2026-11-08 (proposed, Fix)

**CI: the caller pins the portfolio workflow at the commit that exempts "declares no `[architecture]` table" notes (#279).** The pin was the 0.39.0 commit, so main's Portfolio job stayed red on the ARC-001..007 notes after #279 fixed the workflow. Only `ci.yml` changes; no code.

## 0.43.15 - 2026-11-08 (proposed, Fixed: the portfolio workflow no longer fails a repository for not declaring an `[architecture]` table)

**The reusable portfolio workflow treated "ARC-001 not run: this repository declares no [architecture] table" as a rule that failed to run**, so every repository without a declaration (CodeRipper's own main included, red since 0.39.0 put the ARC rules in the portfolio profile) failed its sweep job with "a rule did not run". Declaring an architecture is the repository's choice and the rules say so in their own note ("a gap, not a pass"); the step now leaves those notes out of the failure test. Every other "not run" note still fails the job.

## 0.43.14 - 2026-11-07 (proposed, Breaking: a new default-on rule (TST-003))

**TST-003 is built** (`src/module/neutral/tst003.rs`, the neutral module's Rust reading; default-on). It reports a `#[test]` function (any `#[test]`, `#[tokio::test]` and the like, in `tests/` files and `#[cfg(test)]` modules alike) whose body is **empty**, whose only assertions are **tautologies** (`assert!(true)`, `assert!(!false)`, `assert_eq!` of the same literal) with no other call or check, or that **calls nothing and checks nothing** (only `let` bindings and literals) (Medium severity; High confidence for an empty body or a tautology, Medium for the no-call body). A test that calls code and asserts nothing (a smoke test), a test marked `#[ignore]` or `#[should_panic]`, and a test whose body declares an item (a nested `fn`, a compile-time reachability check) are not reported. The half of the catalog statement that needs per-test coverage, a test that names a unit and never reaches it, is not built and the record says so (`checked_today`).
**Proven and measured.** `coderipper conformance --module neutral --rule TST-003` is proven by the fixtures in `conformance/TST-003`, and two mutations of the rule turn it red (the tautology branch removed: the seeded defect is not reported; the `#[ignore]` skip removed: the clean twin is reported). **Corpus** (eight committed trees at 2026-11-07, 1,310 tracked Rust files outside fixture directories: coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse): the first run reported **1 site**, a compile-only reachability test in PersistAnt; the rule now leaves out a test whose body declares an item, so the corpus reports **0** (this refinement was checked on that test's shape in a unit test and the corpus was not re-run), which is why TST-003 is on by default.

## 0.43.13 - 2026-11-07 (proposed, Breaking: one new opt-in rule (COR-001))

**COR-001 is built, opt-in** (`coderipper check COR-001`; the public-surface reader of the 0.43 line, shipped on its own). It reports a Rust `pub fn` that returns `Result` and has no `# Errors` section in its docs, a `pub unsafe fn` with no `# Safety` section, or a `pub fn` whose body names `panic!`, `unreachable!`, `unimplemented!`, `todo!` or `assert!`/`assert_eq!`/`assert_ne!` and has no `# Panics` section (Low severity, Medium confidence; `debug_assert!`, `unwrap()` and `expect()` are not read). Same public-surface definition as API-004, API-009 and ERR-004. It has fixtures under `conformance/COR-001` and a `checked_today` record.
**Measured on the corpus** (eight committed trees at 2026-11-06: coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse): COR-001 reported 1,811 sites (auth-framework 1,159, synapse 349, PersistAnt 150, coderipper 27, releaseant 0), far too many to put in front of everyone, so it is **opt-in**.

## 0.43.12 - 2026-11-07 (proposed, Feature: a new opt-in rule)

**TYP-005 is built: money is not held in a binary float (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and reports a named struct or enum-variant field, a function parameter, a `let` binding with a type annotation, or a function return whose name has a word `price`, `cost`, `balance`, `fee`, `salary`, `wage`, `payment`, `amount`, `money`, `revenue` or `charge` (a plural counts) and whose type, as written, is `f32` or `f64` (also inside `Option`, `Vec`, a reference or a tuple). A name with a word such as `rate`, `ratio`, `percent`, `factor`, `scale`, `weight` or `score` is left out. One finding per site at Medium severity and Low confidence. It is opt-in (`coderipper check TYP-005`): it guesses from names, not from module tags, so a quantity named like money that is not money is reported too. Fixtures `conformance/TYP-005/{defective,clean}`. Measured on committed trees of eight of our repositories (2026-11-06): 3 sites in 2 repositories; one is a money amount (`transaction_amount: f64` in a payment-authentication request), two are a routing `cost` metric of a transport (not money). Nothing was tuned on that reading, so the rule stays opt-in and its precision is about one site in three on this corpus.

## 0.43.11 - 2026-11-07 (proposed, Breaking: three new default-on rules (SUP-005, SUP-009, OPS-009))

**SUP-005, SUP-009, OPS-009 (default-on) and SEC-007, REL-007 (opt-in) are built** as language-neutral checks over tracked files, each with a seeded-defect fixture and a clean twin. **SUP-005**: a package that a tracked `Cargo.lock` resolves to more than three versions is listed with its versions (Info, one finding per lockfile); the limit is chosen from the corpus (13 of 3,173 package entries in nine lockfiles) and is a constant, because settings do not reach the language-neutral module. **SUP-009**: a GitHub Actions workflow that publishes a release and names no SBOM tool (Info, at the publishing line). **OPS-009**: a Prometheus alert with no `annotations.runbook_url` (Info, at the alert's line; not applicable without a rule file that holds an alert). **SEC-007** and **REL-007** check presence only, from file names and headings (a threat model; a failure model), at Info, and are opt-in (`coderipper check SEC-007`, `REL-007`) because they fire on every repository of the corpus, this one included: the text of a document is never judged. On the nine corpus repos (committed trees, result cache off): SUP-005 reports 3 lockfiles (13 packages: `windows-sys` with 6 versions, `hashbrown`, `glam`); SUP-009 reports 1 workflow, `release.yml` of one repository (a first version also reported a `cargo publish --dry-run` line and a `docker push` to a staging registry, which is why a dry run is no longer read and `docker push` left the list); OPS-009 reports none, because no repository tracks a Prometheus rule file with an alert, so it was exercised only by its fixtures; SEC-007 and REL-007 report every repository, this one included. One reader, one pass.

## 0.43.10 - 2026-11-07 (proposed, Feature: a new opt-in rule)

**EXT-002 is built: no downcasts on abstractions (Rust, opt-in).** The rule reads the tracked `.rs` files outside tests with `syn` and reports a call that asks which concrete type is behind a value: `.downcast_ref::<T>()`, `.downcast_mut::<T>()`, `.downcast::<T>()`, `.is::<T>()`, `.type_id()` and `TypeId::of::<T>()`. A downcast to an error type (`anyhow::Error`, `Box<dyn Error>` and `io::Error` are inspected that way by design) is not reported. One finding per site at Medium severity and confidence, subject `<file>:<function>:<call>`. It is opt-in (`coderipper check EXT-002`): it reads the syntax only, so a method of another type with a downcast's name is reported too, and a registry that must know the concrete type is an allowlist entry with a reason. Fixtures `conformance/EXT-002/{defective,clean}`. Measured on committed trees of eight of our repositories (2026-11-06): the first reading reported 6 sites in 3 repositories, all 6 of them error-chain walks (`dyn Error` sources, `anyhow::Error`) or panic payloads (`Box<dyn Any + Send>` downcast to `String` or `&str`), which is what those APIs are for; the rule now skips a downcast of a value named like an error or payload (`err`, `source`, `cause`, `inner`, `payload`) and a downcast to `String` or a reference, and reports 0 findings on all eight. That is a tuned reading of a small corpus, so the rule is opt-in and its precision on a real abstraction downcast is shown by the seeded fixture only.

## 0.43.9 - 2026-11-07 (proposed, Docs)

Internal records only. No behaviour changes.

## 0.43.8 - 2026-11-07 (proposed, Fix)

**The `ci.yml` caller of the reusable portfolio workflow is pinned to the commit that installs coderipper 0.39.0** (`portfolio.yml@556c7c587b4c...`, from the 0.20.1 commit `84cb133`), the second step of the two-step pin after the workflow itself moved to 0.39.0 (#253), as for 0.20.1 (#235, #236). No source change.

## 0.43.7 - 2026-11-07 (proposed, Added: TYP-006 (opt-in, Rust))

**TYP-006 is built in part, Rust only, opt-in.** Run it by naming it, `coderipper check TYP-006`; it is in no profile. It reads production source with `syn` and reports a `.unwrap()` or `.expect(..)` call that has no written invariant, as one Medium finding per file at high confidence naming the first site and the count. A site is justified by a comment on the same line, up to the end of the statement, or alone on the line above that begins with `INVARIANT`, `SAFETY` or `UNWRAP-OK`, or by an `expect("..")` message that states why it cannot fail. Test code is skipped; `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`, `unwrap_err` and `expect_err` are not sites. **Why opt-in:** run on the committed trees of eight repositories it counts 517 unjustified calls in 125 files (coderipper 7 in 6 files, auth-framework 64 in 30, Unpopped 74 in 29, PersistAnt 75 in 20, configurant 1 in 1, httpant 33 in 8, releaseant 7 in 5, synapse 256 in 26), so it is a count to read, not a gate. These are counts only; no sample was read for false positives, and a type with its own `unwrap` method is counted. It is also the static core of ERR-003, which is not built. Not seen: TypeScript non-null assertions and other languages, the receiver's type, calls inside macros.

## 0.43.6 - 2026-11-06 (proposed, Breaking: a new default-on rule)

**ARC-012 is built: construction only in composition roots.** For each policy component of an `[architecture]` declaration, the rule reads its crates with `syn` and reports a struct literal or constructor-looking call (`new`, `default`, `open`, `connect`, `create`, `build`, `init`, `try_new`, `new_*`, `with_*`, `from_*`) of a struct that is declared in an adapter or infrastructure component and implements a port (a trait declared in the workspace, or one named in the new `[architecture.composition] ports`), resolved through `use` paths, outside the declared `[architecture.composition] roots`, `src/main.rs`, `src/bin/**` and test code. One finding per site at Medium severity and medium confidence, subject `<component>:<crate>::<Type>`; a deliberate exception is an allowlist entry with a reason. A repository that declares no roots (or no composition component), no adapter component or no policy component gets "not run", never clean, so a repository without the declaration is unaffected. Syntactic: glob imports, aliases, macros and factory functions elsewhere are not seen; dependency containers consulted outside a root are not looked for. Fixtures: `conformance/ARC-012`.

## 0.43.5 - 2026-11-06 (proposed, Added: ERR-001 (opt-in, Rust))

**ERR-001 is built in part, Rust only, opt-in.** Run it by naming it, `coderipper check ERR-001`; it is in no profile. It reads production source with `syn` and reports a failure dropped with no stated reason, one finding per site at Medium severity and medium confidence: `let _ = call();`, `_ = call();`, `call().ok();` as a statement, an `Err(_) => {}` arm, and `if let Ok(..) = call` with no `else` when the call is a file-system, file, socket or `Command` call or a read, write or flush method. A comment on the same line, up to the end of the statement, or alone on the line above is the stated reason the rule asks for and silences the site, the opposite of `lint-suppression`. Test code and `impl Drop` are skipped; a bare `call();` that discards a `Result` stays with `unused-return-values`. **Why opt-in:** run on the committed trees of eight repositories (coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse) it reports 191 sites, 22 of them in CodeRipper itself, most of them real uncommented drops (`kill`, `wait`, cleanup `remove_file`, channel `send`) and a few deliberate fallbacks, so default-on needs the owners' decision. The counts were taken before a list of bool- and Option-returning methods (`any`, `insert`, ...) was excluded. Not seen: TypeScript and Python (the catalog names both), whether the dropped value is a `Result`, a drop through a macro. Also adds the shared `rust_src` helper for the Rust source checks.

## 0.43.4 - 2026-11-06 (proposed, Fix)

**The one rule-count pin #262 left in `tests/neutral_module.rs` (`proofs.len() == 28`) reads the registry**, with a check that no rule is registered twice. It passed only while the neutral module had exactly 28 rules, so the first rule PR after #262 failed `every_registered_claim_is_earned_by_its_fixtures`. No source change.

## 0.43.3 - 2026-11-06 (proposed, Fix)

**`zip` 9.4.0 to 9.4.1 in `Cargo.lock`** (a patch release of the archive reader the tool installer uses for the zip-packaged tools: gitleaks, lychee, zizmor, checkov on Windows). Found by the installed 0.39.0 portfolio sweep (`dependency-freshness`, Medium: "zip is locked at 9.4.0 and 9.4.1 is available"). No source change; the tool-install tests (`tools::` archive and download tests) pass on the new version.

## 0.43.2 - 2026-11-06 (proposed, Fix)

**The tests no longer pin the number of rules, so a new rule no longer conflicts with every other rule PR.** `tests/neutral_module.rs` read a hard-coded list and count of the neutral module's rules (22, 25, 26, 29...), `tests/coverage_cli.rs` a count of the covered neutral rules and of the claimed-but-unproven delegated ones, and two unit tests the number of rules registered. They now read the registry (`NeutralModule::describe`, `delegated_rule_ids`), with a positive control that the registry holds a known rule, and a test that a rule id is registered exactly once. A registered rule without fixtures still fails the proof test. No source change.

## 0.43.1 - 2026-11-06 (proposed, Fix)

**The reusable portfolio workflow installs coderipper 0.39.0** (`CODERIPPER_VERSION` in `.github/workflows/portfolio.yml`, from 0.20.1), the newest published release (crates.io, tagged `v0.39.0`). The 0.20.1 install printed the two MOD-002 "not registered" Info lines because it lagged 19 minor versions behind the rules the repository's own configuration names; 0.39.0 registers them. The caller pin in `ci.yml` (`portfolio.yml@<commit> # 0.20.1`) moves to the commit of this change in a second, fragment-only change once this one is on `main`, as for 0.20.1.

## 0.43.0 - 2026-11-06 (proposed, Breaking: a new default-on rule (API-004) and two opt-in rules)

**API-004, API-009 and ERR-004 are built** (the public-surface package, `src/module/neutral/surface.rs`, one `syn` walk over first-party Rust outside tests and binary roots; the neutral module's rules 20 to 22). An item counts as public when its visibility is a bare `pub` and every inline module above it is `pub`; the methods read are the `pub` methods of inherent `impl` blocks of types that are not private in the same file. **API-004** reports a `#[deprecated]` attribute with no `since` or no `note` (Low severity, Medium confidence). **API-009** reports a `pub enum` with variants, or a `pub struct` whose named fields are all `pub`, that has no `#[non_exhaustive]` and no doc comment calling it closed (Low, Medium). **ERR-004** reports a `pub fn` returning `Result` whose error is `String`, `&str`, a boxed trait object, `anyhow::Error` or `eyre::Report`, or `anyhow::Result` (Medium, Medium). Each has fixtures under `conformance/` and a `checked_today` record that says what is not seen (items reached through `pub use` or a module in its own file, macros, whether a note names a replacement, a type alias that hides the error).
**Measured on the corpus** (eight committed trees at 2026-11-06, after the review fixes: coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse): API-004 reported 0 sites; `#[deprecated]` attributes exist in three of the trees and the ones read carry both fields, so the zero is the rule's reading and not a missed file (positive control: the unit tests and the fixture report a bare attribute), and API-004 is on by default. API-009 reported 1,619 sites (auth-framework 1,074) and ERR-004 reported 128 (in all eight repositories, 24 in coderipper itself, mostly `anyhow::Result` in internal helpers that are `pub` inside a private module tree), so **API-009 and ERR-004 are opt-in** (`coderipper check API-009`), as EFX-003 is.

## 0.42.0 - 2026-11-06 (proposed, Breaking: new default-on rule (EXT-003))

**SEC-005 (unsafe inventory, opt-in) and EXT-003 (trait impl stubs, default-on in `extended` and `portfolio`) are built** as neutral-module checks over Rust packages (`syn`, from `HEAD`), each with a seeded-defect fixture and a clean twin. **EXT-003** (Medium): a method of a non-test trait impl that calls `todo!`/`unimplemented!`, or is a short straight-line body that only says "not supported" or "not implemented". On the nine corpus repos: 2 findings, 1 clear stub (`BlockQ8_1::to_float`, `unimplemented!`) and 1 arguable (`AuthMethodEnum::refresh_token`, a refusal beside a `supports_refresh() -> false` flag); a first version also reported two methods that merely name the phrase in one arm or write a message, which is why branching bodies and `Display`/`Debug` impls are no longer read for the phrase. **SEC-005** (Info, opt-in: `coderipper check SEC-005`): per package, `unsafe` blocks, `unsafe fn`s and `unsafe impl` items are counted; a finding names the blocks with no `SAFETY` comment directly above, or tells a package with no `unsafe` to forbid `unsafe_code`. On the corpus: 73 findings in 8 of the 9 repos, 57 of them the forbid prompt and 16 packages with undocumented sites (88 of 104 blocks in `fuel-cpu-backend`, 168 of 226 in `fuel-cuda-backend`), which is why it is opt-in. COR-006 is not claimed. One reader, one pass.

## 0.41.1 - 2026-11-06 (proposed, Docs)

**Lane briefs for packages F (concurrency), G (panics, swallowed errors, unsafe) and H (repository files), and TYP-003 is now an alias of MOD-010.** The two records were one rule (a declared invariant type has private fields and a validating constructor); the catalog keeps one record, `MOD-010`, which answers to `TYP-003` (`aliases`), so allowlist entries and `coderipper check TYP-003` keep working. The catalog has 231 rules; `docs/rules/REMAINING.md` has 183 rows.

## 0.41.0 - 2026-11-05 (proposed, Breaking: a new default-on rule (CON-002) and three opt-in rules)

**CON-002, CON-003, CON-004 and REL-003 are built** (Package F, Rust concurrency; `src/module/neutral/concurrency.rs`, one `syn` walk over first-party Rust outside tests, the neutral module's rules 20 to 23). **CON-002** reports a std-style guard (`.lock()`, `.read()`, `.write()`, `.borrow()`, `.borrow_mut()`) that is held when an `.await` is evaluated in an `async fn`, `async` block or `async` closure, at the acquisition (a `let`-bound guard to its block's end or `drop`, a temporary to its statement's end; an awaited acquisition, an async lock, is not one). **CON-003** reports a call that resolves through the file's `use` items to `std::thread::sleep`, a `std::fs` function, `TcpStream::connect`, `reqwest::blocking`, `Command::new(..).output()/.status()` or `.block_on(..)` inside async code (not inside a non-async closure, which is what `spawn_blocking` takes). **CON-004** and **REL-003** (one reading, two ids) report a channel created with no capacity (`std::sync::mpsc::channel`, `unbounded_channel`, `futures` `unbounded`, `crossbeam_channel::unbounded`, `flume::unbounded`, `async_channel::unbounded`). All four are Medium severity and Medium confidence, with fixtures under `conformance/` and `checked_today` records that say what is not seen (helpers, macros, receiver types, byte-bounded queues).
**Measured on the corpus** (eight committed trees at 2026-11-05: coderipper, auth-framework, Unpopped, PersistAnt, configurant, httpant, releaseant, synapse): CON-002 reported 0 sites in all eight, so there is no sample to read and the rule is on by default at Medium, tested only by its unit tests and fixtures; CON-003 reported 35 (27 in PersistAnt, 5 in synapse, 3 in auth-framework; `std::thread::sleep` and `std::fs` calls in async functions, true to the rule's text, many of them start-up reads); CON-004 and REL-003 reported 15 each (a `std::sync::mpsc::channel` in thread code in five repositories, one tokio `unbounded_channel` each in PersistAnt and synapse). Because those two would put new Medium findings in five of eight repositories, **CON-003, CON-004 and REL-003 are opt-in** (`coderipper check CON-003`), as EFX-003 is; CON-002 runs in the profiles that run the neutral module. coderipper's own one site (a channel bounded by a byte budget in `src/module/external.rs`) is reported when the opt-in rules are asked for by id; the sweeps do not run them, so it carries no waiver.

## 0.40.0 - 2026-11-05 (proposed, Breaking: two delegated rules claimed (OPS-006, REL-005))

**OPS-006 (no secrets in configuration files) and REL-005 (probes and resource limits in manifests) are claimed by the delegates that already run, with no new detection.** Both mapping questions were answered by running the pinned tools on a fixture written for the purpose: the pinned gitleaks 8.30.1 reports a made-up password and a Stripe-shaped key in `config/app.yaml` (SEC-002 rules `generic-api-key` and `stripe-access-token`), and the pinned checkov 3.3.30 reports `CKV_K8S_8`, `_9`, `_11` and `_13` (liveness probe, readiness probe, CPU limits, memory limits) for a Deployment with none, and none of the four for a twin that sets them. **OPS-006** is the gitleaks scan of SEC-002, narrowed to configuration files (YAML, TOML, INI, properties, XML, JSON other than lockfiles, dotenv and docker-compose files) and reported under its own id (High; a secret in a configuration file is reported under SEC-002 and OPS-006 both). **REL-005** is checkov asked for those four checks over the tracked infrastructure definitions, Medium, one finding per failed check at the resource; the requests checks (`CKV_K8S_10`, `_12`) are not the rule's. Each has a seeded-defect fixture and a clean twin, proven against the real tools (`coderipper conformance --module delegated`: OPS-006 proven, REL-005 proven). Both need their tool installed (a gap otherwise); the Rust-language coverage count of claimed-but-unproven rules goes from 11 to 13 while no tool is installed. One reader, one pass.

## 0.39.0 - 2026-11-05 (proposed, Breaking: a new default-on rule)

**ARC-004 is built: infrastructure types kept out of policy signatures.** For each policy component of an `[architecture]` declaration (`role = "policy"`, or no role and `volatility = "stable"`), the rule reads the public signatures of its library with `syn` (a `pub` function, a `pub` method of a public type, a public trait's items, `pub` fields, enum variant fields, public aliases, constants and statics) and reports the types they name that resolve, through the module's `use` paths, to a declared infrastructure namespace or name (`[architecture.volatile]`, or the new `[arc004] patterns`) or to a crate of a volatile, adapter or infrastructure component. A public alias of such a type is looked through. One finding per signature at Medium severity and medium confidence, subject `<component>:<item>`; a deliberate exception is an allowlist entry with a reason. A repository that declares no policy component or nothing as infrastructure gets "not run", never clean. Default on in `extended` and `portfolio`; a repository without the declaration is unaffected. Syntactic: glob imports, macro-generated items and aliases in other crates are not seen. Fixtures: `conformance/ARC-004`.

## 0.38.0 - 2026-11-05 (proposed, Breaking: a new default-on rule)

**ARC-011 is built: signs of a distributed monolith, as far as one crate shows them.** For each workspace crate, a pair of top-level modules that **each name the other** (the edges `MOD-002` reports) **and** were changed together is reported (Info, low confidence, default on in `extended` and `portfolio`, never gating): at least 3 commits touched a file of both (`[arc011] min_commits`) and they are at least 60% of the commits that touched either (`min_share_percent`), over the newest 500 non-merge commits of the crate (`window`; a commit touching more than 25 files is set aside, `max_files`). Two modules that cannot be understood apart and are never edited apart are one module split in two; the finding names both edges with file and line and the newest commits, and says to merge them or to decide a direction and remove the back reference. A service graph across repositories, shared schemas and call fan-out are not read, and only direct mutual references between two top-level modules are. Measured on eight of our repositories (the committed trees of coderipper 3f5eb81, auth-framework 881c696d, Unpopped dcc3174, PersistAnt 32ccc43, configurant dd7a331, httpant 466d8ad, releaseant d773059, synapse 40ec84f; 25 pairs of modules that refer to each other were compared): 0 findings at the defaults, 0 at 2 commits and 50%, and at 2 commits and 30% 1 in Unpopped (`kernel` and `launch`, 7 of 17 commits, plausible), 1 in configurant (`error` and `schema`, 6 of 16 commits, probably not a defect: an error module and the modules that return it refer to each other by design) and 1 in synapse (`sender_auth` and `types`, 3 of 9 commits, probably not a defect: a shared `types` module is a hub). Of the three, one is plausible and two look like modules that refer to each other by design, so the thresholds stay where they are and the rule stays Info. A false-positive rate is not claimed. Squash-merge history makes commits coarse and renames are not followed. Allowlist the subject `<crate>:<a>,<b>` with a reason. Conformance fixtures: `ARC-011/defective` and `clean`. The conformance runner now also clears the worktree before it copies the fixture itself after a `.history` step, so a fixture file that keeps the size and timestamp of the last step's is not committed as unchanged.

## 0.37.4 - 2026-11-05 (proposed, Docs)

**`docs/rules/REMAINING.md`: the catalog rules that have no check yet.** One row for each of the 184 catalog rules that no check of any kind covers (232 catalog rules, 20 `BuiltinCheck` rows, 19 in-process module checks, 9 delegated-tool rules, 48 built by some route), grouped by what a lane can do without a model, with the input each needs, the closest check to copy, a size guess, an advisory flag and a patent-sweep risk. It also records why the package-e brief's count (catalog minus `BuiltinCheck::ALL`, 212) was replaced by the accurate one, and recommends the next three packages. Documentation only; no behaviour changes.

## 0.37.3 - 2026-11-05 (proposed, Fix)

**Dependencies updated to their newest versions** (`cargo update`; `Cargo.lock` only, no manifest requirement changed): cc 1.10.0 to 1.11.0, crc32fast 1.5.3 to 1.5.4, js-sys 0.3.106 to 0.3.107, log 0.4.34 to 0.4.35, toml 1.1.8 to 1.2.0, toml_writer 1.1.3 to 1.2.0, ureq 3.5.0 to 3.5.1, ureq-proto 0.6.5 to 0.7.1, wasm-bindgen 0.2.129 to 0.2.130 (with wasm-bindgen-macro, wasm-bindgen-macro-support and wasm-bindgen-shared), winnow 1.0.4 to 1.0.5 and zip 9.1.3 to 9.4.0. These are the 14 packages the repository's own `dependency-freshness` rule reported as behind on 2026-11-05; none was held back.

## 0.37.2 - 2026-11-05 (proposed, Fix)

**MOD-004 sets aside hub fields.** A field that more than half of a large type's (eight or more) clustered methods use joined every method into one cluster, so big dispatcher types could never be reported (Fuel's `VulkanBackend`). It is now set aside before grouping and named in the finding. Over every package of the nine corpus repos (result cache off): 8 findings before, 13 after, 7 new and 2 dropped; the 7 are read in `docs/rules/mod.md` (3 read as mixed jobs, 4 arguable). A single-field type (Fuel's `Tensor`) cannot be split by field and stays unreported; that limit is now documented. Still Info, low confidence, advisory.

## 0.37.1 - 2026-11-05 (proposed, Fix)

**Registering a check no longer edits the same lines as every other new check.** The rows of `builtin_checks!` after the six legacy ones are sorted by id (a test enforces it), the check types re-exported from `checks` and the `mod`/`pub use` pairs in `checks/architecture` are one per line in name order, and the README's Rust rule rows are in id order (a test checks that too, and that each built-in check has a row). Two changes that add different rules now touch different lines instead of conflicting at the end of each list. The set of checks and their results are unchanged; the non-legacy checks now run in sorted order, so under `extended` findings of different rules can appear in a different order in the report (measured on this repository at 22bb19e: the same 14 findings, the same exit code 3, and the sorted output is byte-identical; only the position of two MOD-002 findings moved). The `classic` output is unchanged. Because the rows are now inserted in order, the implicit discriminants of the public `#[non_exhaustive]` enum `BuiltinCheck` move when a row is added; `Cargo.toml` allows cargo-semver-checks' `enum_no_repr_variant_discriminant_changed` lint for it, and `BuiltinCheck::ALL` is the order to rely on.

## 0.37.0 - 2026-11-04 (proposed, Breaking: a new default-on rule)

**MOD-009 (long reach-through chains) is built.** From the package's own structs, it finds the fields and the one-argument-free accessors that lead from one struct to a different one, and reports a method-call or field-access chain whose consecutive links each follow such a hop once there are at least 4 of them, e.g. `r.b.c.d.e`. Builders and iterator pipelines are not chains. Advisory: Info, low confidence, never gating; default on in `extended` and `portfolio`, not `classic`. Set `[mod009] min_hops = 3` in the repository's own `.coderipper.toml` to see more (at least 2); the note prints how many chains there are at each depth. Allowlist the chain text with a reason. Matching is by name, so a configuration tree read on purpose reads as a chain. Measured 2026-11-04 on committed trees with the depth histogram the check prints (every package of each repository): coderipper 3f5eb81: 1 chain of 3 hops; auth-framework 881c696d: 193 of 2 hops and 37 of 3; synapse 40ec84f: 56 of 2 and 5 of 3; configurant dd7a331: 15 of 2; PersistAnt 32ccc43: 2 of 2; releaseant d773059: 2 of 2; Unpopped dcc3174 and httpant 466d8ad: 0 of 2 or more. The deepest chain anywhere is 3 hops, so the default of 4 reports 0 findings on every repository, and a seeded chain of 4 is reported (`conformance/MOD-009/defective`). All 43 chains of 3 hops were read: 37 are `parent.config.<section>` or `builder.config.<section>` in auth-framework's sub-builders (a builder that writes one section of a configuration it holds), 5 are `config.smtp.password` and `config.imap.password` in synapse (a configuration tree read on purpose) and 1 is `concrete.location.start_point` in coderipper's parser of a tool's JSON report; none is a traversal that one would ask to be hidden behind a method, which is why the default is 4 and `[mod009] min_hops = 3` is the way to see them.

## 0.36.0 - 2026-11-04 (proposed, Breaking: a new default-on rule)

**ARC-009 is built: architectural drift since the last release.** For each workspace crate, the module cycles (the count `MOD-002` reports) and the public surface (the sum `ARC-006` budgets) are read at `HEAD` and at the base, the newest `v<version>` tag that is not `HEAD` or `[arc009] base`, from the git object store with no checkout. **Low** when the cycles grew; **Info** when the surface grew by more than 25% and at least 10 items (`[arc009] surface_growth_percent`, `surface_min_items`). A repository with no release tag and no `base` gets "not run" in the coverage, never clean. Measured on eight of our repositories: 1 finding (httpant-server, a real new cycle). Instability margins and violations of declared layers over time are not compared yet. Allowlist `<crate>:cycles` or `<crate>:surface` with a reason.

## 0.35.1 - 2026-11-04 (proposed, Fix)

**reachability: an exported item with no in-repo caller is Info, and use in a doc example counts as use in tests.** On the fresh 0.33.6 Rig run (rig-core, 38 judged findings: 0 false, 0 true, 38 arguable) 24 of 28 Medium findings were undocumented `pub` constants (provider model ids) that downstream crates import. A `pub` item reachable through `pub` modules is now Info whether or not it is documented (new "exported" class; documented items keep their own wording and stay the roots of the "what it reaches is live" rescue, undocumented ones are not roots). A name that appears only in a fenced block of a `///` or `//!` comment is graded like one named only in tests, and the summary now says "only used in this crate's tests or documentation examples" instead of "zero callers". A `pub` item in a private module, and a dead private item, stay Medium. Matching is still by bare name. Recall is unmeasured: no true positive has been seen on this corpus.

## 0.35.0 - 2026-11-04 (proposed, Breaking: a new default-on rule)

**MOD-006 is built: divergent change, from the committed history.** For each source file at `HEAD`, `git log` over the newest 500 non-merge commits (`[mod006] window`) is read, the commits that touched the file are joined when they touched a source file in common, and the file is reported (Info, low confidence, default on in `extended` and `portfolio`, never gating) when two or more groups of at least 3 commits (`min_commits`) result: it is edited together with sets of other files that never overlap. A commit touching more than 25 files (`max_files`), a file that over a fifth of the commits touch, a document edited with the file and a registry (`lib.rs`, `mod.rs`) are set aside and counted in a note. Measured on eight of our repositories: 1 finding at the defaults, 8 with `min_commits = 2`, 75 with `min_commits = 1`. Squash-merge history makes commits coarse; renames are not followed. Conformance fixtures can now carry a `.history` directory of numbered steps, each committed in order before the fixture. To accept a finding, allowlist the file path with a reason.

## 0.34.0 - 2026-11-04 (proposed, Breaking: a new default-on rule)

**ARC-005 (depend toward stability) is built.** For each component of the dependency graph that `ARC-002` already reads (workspace crates by `path`, and the module groups of a crate declared in `[architecture]`; with no declaration, each workspace member), it computes the instability `I = Ce / (Ca + Ce)` and reports an edge `A -> B` when `I(B) - I(A)` reaches the margin, ranked by the margin. Advisory: Info, low confidence, never gating. The default margin is 0.3; set `[arc005] min_margin = 0.5` in the repository's own `.coderipper.toml` to report less (a value outside `(0, 1]` is an error). An edge to a component declared `volatility = "volatile"` and an edge inside a cycle (`ARC-002`'s) are not reported. Default on in `extended` and `portfolio`, not `classic`. Allowlist the subject `a->b` with a reason. Instability counts neighbours, not change, so a frozen dependency can be flagged: the finding says so. Measured 2026-11-04 on committed trees (coderipper 3f5eb81, auth-framework 881c696d and releaseant d773059: one crate, 0 edges, so nothing to judge; Unpopped dcc3174: 4 components, 5 edges; PersistAnt 32ccc43: 9, 18; configurant dd7a331: 6, 7; httpant 466d8ad: 6, 9; synapse 40ec84f: 9, 17; Fuel 627c2bb7c: 45, 166): 0 findings at the default margin 0.3 in every repository, and 0 at a margin of 0.05 in the five small multi-crate ones (Fuel and the single-crate repositories were not re-run at 0.05). The same binary reports 1 finding on the seeded fixture `conformance/ARC-005/defective`. A false-positive rate is not claimed, because there was nothing to read: the crate-level reading is quiet on a layered workspace, and the module-level reading needs declared module groups.

## 0.33.9 - 2026-11-04 (proposed, Fix)

**ci.yml calls portfolio.yml at the commit that installs 0.20.1** (was `ee9c395`, 0.9.24), so this repository's own portfolio job runs the newest published release rather than one from before many fixes.

## 0.33.8 - 2026-11-04 (proposed, Fix)

**portfolio.yml installs the newest published release.** `CODERIPPER_VERSION` was 0.10.0 while crates.io has 0.20.1, so the scheduled release-drift check was red and every fix since was unreachable from callers. Pinned to 0.20.1. Callers pin `portfolio.yml` by commit SHA, so `ci.yml` is repinned to the merge commit of this change in a follow-up (a SHA on main exists only after the merge). The 0.21 to 0.33 line is not published; a publish batch repins again.

## 0.33.7 - 2026-11-04 (proposed, Docs)

**docs/RIG-0E.md: the first precision sample of a real third-party workspace (0xPlaygrounds/rig at 44f8d5b8).** 329 findings judged (up to 30 per rule); `reachability` is the weak rule (23 of 30 false), and the defects it found in CodeRipper are scheduled as separate fixes. Read-only; nothing was posted upstream.

## 0.33.6 - 2026-11-04 (proposed, Fix)

**reachability no longer reports everything behind a documented library entry point.** A documented `pub` item of a library (the class E8 grades Info as library API) is the interface: callers outside the repository reach whatever it reaches. After the `pub` narrowing nothing inside the crate constructs it, so rustc called it dead and every private helper, constant and handler only it reaches, and the advice "remove or revive those first", followed in a cascade. Those items are now live: the identifiers of each such entry point are roots of the reachability walk, the entry points themselves are still reported at Info, and the note on the run says how many items this set aside. An undocumented `pub` item is not declared interface and keeps its cascade (a test covers both, and a dead private function beside a documented entry point). Measured on 0xPlaygrounds/rig at 44f8d5b8, package `plugins/rig-steel`: 70 findings (56 Medium, 14 Info) before, 2 (both Info, `SteelPlugin` and `RUN_STEEL`) after. Found by the first third-party sweep (docs/RIG-0E.md, where 23 of 30 sampled reachability findings were false); the cascade is the mechanism behind every case I traced (a Bevy plugin's `build`, a tool's `call`), not a missed `add_systems` registration. A documented entry point that another documented entry point reaches (a constant or method its plugin's code uses) is no longer reported either: "zero callers" was false of it, and only the outermost entry points stay at Info. Matching stays by bare name, so a documented entry point whose name another dead item shares can hide that item.

## 0.33.5 - 2026-11-04 (proposed, Fix)

**lint-suppression says that a comment beside the attribute is not a reason.** The rule is unchanged (only `reason = ".."` and `#[ignore = ".."]` count, as documented), but a reader who had written `#[allow(dead_code)] // why` was told only "has no reason". The finding's detail now names the attribute form and says a comment is not one. Found on the first third-party sweep (docs/RIG-0E.md), where the reviewer first took three such findings for false positives; the PM ruled them correct.

## 0.33.4 - 2026-11-04 (proposed, Fix)

**MOD-001 no longer fails a run with an invalid finding when a large public surface has a single gap.** A share under 1% (1 of 142 undocumented items, found on rig-tools) was written `(0%)`, and the bare word `0` made `Finding::validate` take the summary for an absence claim without a positive control, so the finding was dropped with an error. It now reads `under 1%`. Found by the first sweep of a third-party workspace (docs/RIG-0E.md).

## 0.33.3 - 2026-11-03 (proposed, Docs)

**CONTRIBUTING.md, docs/DIRECTORY.md, docs/FILE-FORMATS.md and the logo; the README no longer says CodeRipper audits only Rust.** The README, the
`lib.rs` crate docs and the `--help` summary now say what is true: CodeRipper audits a project in any language it holds, started with Rust, and
reports a rule that does not cover a project's language as *not run here*. The three new documents were checked field by field against
`src/finding.rs`, `src/catalog.rs`, `src/allowlist.rs` and `src/conformance.rs`. The logo master is `docs/assets/coderipper-logo-claw.png`
(1600x1600) with a `.webp` export that the README shows. The `Cargo.toml` description still says "a Rust project" (a lane may not edit it): the PM
is asked to change it when the version is stamped.

## 0.33.2 - 2026-11-03 (proposed, Fix)

**RDB-008 commented-out code no longer reads layout notation as code.** A run of whole-line comments now counts as commented-out code only when at
least one line is strongly code-shaped (ends in `;`, `{` or `}`, or opens with a statement keyword). Lines that merely end in `(`, `,` or `)` are how
dispatch tables, layout algebra and shape comments read too, so a run made only of them is documentation. The check stays opt-in
(`[rdb008] commented_out_code = true`). Measured on NVIDIA/cutlass at v4.8.1 (7978 files at HEAD, opt-in on): 49 files before, 29 after; of 7 dropped files
sampled, 6 were notation or documentation and 1 (`python/cutlass_library/generator.py`, tuple-literal rows) was real commented-out code that is now missed.

## 0.33.1 - 2026-11-03 (proposed, Fix)

**Parallel-lane preparation, no behaviour change.** `src/builtin.rs` is now one table (`builtin_checks!`): a new check is one row, and the registration order, the proven set and the `classic` membership are derived from it, so five test files no longer hard-code counts (`catalog`, `coverage`, `coverage_cli`, `conformance`, `external_module` now derive them from `BuiltinCheck::ALL`). `NOT_IN_CLASSIC` is gone; `BuiltinCheck::in_classic` replaces it, and a unit test pins the `classic` set to the six legacy checks. `tools/stamp-version.py` stamps a version onto fragments in `changelog.d/` and `patent-sweep.d/`, so lanes stop colliding on `CHANGELOG.md`, `Cargo.toml` and `docs/PATENT-SWEEP.md`. One-page briefs for the next rule packages are in `docs/lanes/`.

## 0.33.0 - 2026-11-03 (proposed, Breaking: a new default-on rule)

**ARC-008 is built: indirection that earns nothing, advisory** (PM task 2026-11-01, ARC and MOD families; design note 3.10: shapes only). A new Rust rule on the package, default on in `extended` and `portfolio`, not in `classic`; Info at low confidence only, never gating.

**Two shapes, and the check judges neither.** (1) **A trait with one implementation and no test double**: a trait of the package with at least one method, implemented exactly once in the non-test code, never implemented in test code (`#[cfg(test)]` items and test files by name), the implementing type not named like a double (`Mock`, `Fake`, `Stub`, `Dummy`, `Spy`, `InMemory`, `Noop`, `Null`, `Test`). Not reported: a `pub` trait of a library (consumers may implement it: the `ARC-006` public-surface reading), a supertrait of another trait, a blanket-implemented trait, a trait with no method. (2) **A chain of forwarding types**: a struct with one field (through `Arc`, `Rc`, `Box` or a reference) whose every method taking `self`, at least two, is one call to that field with the same arguments; when the type of its field is such a struct too, the two are a chain, reported once at the first type. Not done: the design's chains of near-identical data mappers and long call paths before any I/O, which need data flow.

**Measured, and said plainly.** On seven of our repositories on 2026-11-03 the rule finds **nothing**: 0 in all seven. With the public exemption switched off, for the measurement only, the shape finds 9 traits: coderipper's `Cargo` (implemented by `RealCargo`) and `Github` (`GhCli`), five in auth-framework (`AuthorizationStorage`, `ConfigWatcher`, `AuthRouterExt`, `ExtractProfile`, `FederationOrchestrator`) and two in synapse (`ConnectivityConfigExt`, `StateStore`); every one is a `pub` trait of a library, a port or an extension point, which is why public traits are exempt. No chain of forwarding types exists in any of the seven. So there is no corpus rate and no true positive found on real code; the shapes are shown by the unit tests and the conformance fixtures, which is all that can be said.

**Scope, said plainly.** Syntactic and by name: two traits or types of one name share their facts, an implementation made by a macro is not seen, and a test double written in `tests/` (an integration test) is not read, so a non-public trait whose only double is there would be reported (the text says allowlist it with the reason). Text only: no change, patch or list of options is offered.

**Checked.** 12 unit tests (one implementation and no double is a shape; a second implementation, a double in a `cfg(test)` module and a double by name each end it, with the plain form as control; a blanket impl, a marker trait, a supertrait and public API are not reported; an implementation in a test file is a double; a Service-Repo-Adapter chain is reported once at its first type; one forwarding type alone, a type with a method of its own and a type with one method are no chain; methods written in another file than the struct still count; findings are Info at low confidence and name the shape; an unparsable file is an error). Conformance fixtures `conformance/ARC-008/{defective,clean}`.

## 0.32.0 - 2026-11-03 (proposed, Breaking: it changes what gates by default)

**`reachability` grades documented library API and test-only items as Info (E8, option B, approved by the PM 2026-11-03).** Every finding of the legacy `reachability` check was Medium, and Medium gates under `--deny medium`. Two classes of what it finds are not a defect of the code, and are now **Info**; everything else stays **Medium**. This is a change to the default gating of an existing check, so it is Breaking (the second number).

**Library API.** The item is written `pub`, is reachable through `pub` modules (or a `pub use`) from the library root, and carries documentation (`///`, `#[doc = ..]`, `#[doc(..)]` other than `hidden`, or the `//!` in a module's own file): the public surface `ARC-006` and `MOD-001` read. Its callers are outside this repository and removing it is a breaking change. An undocumented `pub` item, or a documented one in a module no `pub` path leads to, stays Medium. **Test-only.** The item's name appears in the crate's own test code (a `#[cfg(test)]` item, or a file named `tests.rs`, `test.rs`, `*_test.rs`, `*_tests.rs`) which the library build does not compile, and the library build finds no live caller (a caller that is itself dead does not count, so the name may also appear in library code nothing reaches). Matching is by bare name, so a dead item that shares its name with something a test calls is Info too (still reported, one grade lower; the text says so). `[reachability] public_api` declarations and `[[allow]]` entries work as before.

**Not done (classes of the evidence file `C:\Projects\.lane-state\e8-reachability-evidence.md`).** A type reached only through a field or a return type, a name collision between callers, and a chain of dead roots (classes a, d, f) are not handled; neither is the `unreachable_pub` lint.

**Measured.** On the committed trees of five of our repositories on 2026-11-03: 777 findings, every one Medium before this change; now **536 are Info as documented library API** (releaseant 2, PersistAnt 1, synapse 52, auth-framework 481), **58 are Info as test-only** (synapse 6, auth-framework 52) and **183 stay Medium** (synapse 33, auth-framework 150; configurant has none), a 76% reduction of what gates under --deny medium. 10 library-API rows and 14 test-only rows were read: the library-API rows are documented pub items (the declaration and the line above were read); the test-only rows include private functions called only by another dead function and by tests, which is what showed that the first wording of the detail (the name appears nowhere in the library) was wrong for dead chains; it was corrected to no live caller. Whether some of the 58 are name collisions was not measured (matching is by bare name, said in the finding).

**Checked.** 4 unit tests in `reachability/classify/tests.rs` (a documented public item is library API and the same item not written `pub`, or on another line or file, is plain; a name in test code is test-only and library API wins over it; the API sites are the documented items reachable through `pub` modules and not an undocumented one nor one in a private module, and a package without a library has none; test identifiers come from `#[cfg(test)]` items and test files by name and not from the library) and 4 end-to-end tests in `tests/reachability.rs` through `rustc` (documented API is Info and an undocumented one and a private dead one stay Medium; a documented item in a private module stays Medium; an item named in `#[cfg(test)]` code with no live caller is Info and a dead one named nowhere stays Medium; a test file by name makes the same item test-only). **Mutation check, one per rule:** with the documented-and-public condition removed (every `pub` item treated as API) the unit test and two end-to-end tests fail; with the test identifiers ignored the unit test and two end-to-end tests fail. Both mutations were applied by `sed`, run, and reverted.

## 0.31.0 - 2026-11-03 (proposed, Breaking: a new default-on rule)

**MOD-008 is built: pass-through wrappers, advisory** (PM task 2026-11-01, ARC and MOD families; design note 3.6, which said "measure first"). A new Rust rule on the package, default on in `extended` and `portfolio`, not in `classic`; Info at low confidence only, never gating.

**What it reports.** A free function or an inherent method whose whole body is one call that forwards all its parameters, in order, unchanged: `g(a, b)`, `self.g(a)` (an alias for another method of the type), `g(&self.x, a)`; the call may be inside `Ok(..)`, `Some(..)`, `?`, `.await` or `.into()`. At least one parameter besides `self` must be forwarded. One **Info** finding per wrapper naming the pair and the reasons a layer may be worth keeping.

**What it does not report, learned from the corpus.** The first definition also counted `self.field.method(args)` and constructors. On seven of our repositories it flagged **228** items, 198 in one. A random sample of 24 of those 198 showed what they were: documented methods of a facade type forwarding to its managers (`AuthFramework::register_email` to `self.mfa_manager.email.register_email`), accessors hiding a field (`add_rule` calling `self.rules.push`), and newtype or enum-variant constructors (`Self(roles)`, `Self::DeviceFlow(error)`). Those hide something (the field), or build a value, so they are not what the design's "adds interface without hiding anything" means; they were removed from the shape, one class at a time. The 52 left after the field calls were excluded were read line by line: 15 were constructors (then excluded too), and of the remaining 37 coderipper's own 2 were removed from the code, leaving 35 that are aliases and convenience layers (`google_client_id` calling `client_id`, `constant_time_eq` calling `secure_string_compare`, `builder(..)` calling `Builder::new(..)`, `seconds(s)` calling `Duration::from_secs(s)`, `check_username` calling `validate_username`), which do match the definition. Whether such a layer earns its place is the reader's call, which is why the finding is Info at low confidence and says so.

**Measured.** After the shape was narrowed: 0 findings in four repositories (coderipper, PersistAnt, configurant, httpant) and 35 in three (auth-framework 30, synapse 4, releaseant 1). The two wrappers coderipper had (`acquire_for_session` calling `acquire`, `shown_path` calling `first_line`) were removed in this change, not waived: the one caller of the first now calls `acquire` and keeps its comment, and the three callers of the second call `first_line`, whose doc already says it is safe to print.

**Scope, said plainly.** Syntactic and per file: the callee is named, not resolved; a macro body is not read; generics, `where` clauses and `async`-ness of the callee are not compared; a parameter that is a pattern makes it not a pass-through. Text only: no change, patch or list of options is offered.

**Checked.** 10 unit tests (all arguments forwarded in order is a wrapper; an alias method and a free call with a field are wrappers and a call on a field is not; `Ok`, `Some`, `?`, `.await`, `.into()` and `return` are looked through; a changed, reordered, added or dropped argument is not a pass-through, with the plain form as control; a function with nothing to forward is delegation; trait impl methods and the crate-root facade are exempt and the same function elsewhere is not; test items are not read and functions are counted; one Info finding per wrapper; an unparsable file is an error; a tuple-struct or variant constructor is not a wrapper). Conformance fixtures `conformance/MOD-008/{defective,clean}`.

## 0.30.0 - 2026-11-03 (proposed, Breaking: a new default-on rule)

**MOD-001 is built, in part: a small, documented public surface, advisory** (PM task 2026-11-01, ARC and MOD families; the public-surface half of the design note's section 3.9). A new Rust rule on the package, default on in `extended` and `portfolio`, not in `classic`; Info and Low only, never gating.

**What it reports.** One finding per library package that has undocumented public items, on the public surface `ARC-006` reads (declarations reachable through `pub` modules and `pub use` leaves, plus the public inherent functions of public types): the items that carry no documentation (no `///`, no `#[doc = ..]` or `#[doc(..)]` other than `hidden`, and, for `pub mod x;`, no `//!` in `x.rs`), with **both counts** (the design's census distinction: the public *items* and the *members* of the public types), the share, and the first places. A `#[doc(hidden)]` item is in neither list. **Info** for any gap, **Low** from 50% of at least 20 documentable items, a chosen figure that no repository of ours is near. The size of the surface is stated, not judged (a declared ceiling is `ARC-006`'s job).

**Measured, and read.** On committed trees on 2026-11-03: coderipper 0 of 233 public items undocumented (the first run flagged 22 `pub mod` declarations, which are documented by the `//!` inside their own files, as `rustc`'s `missing_docs` accepts; the check now reads the module file, and nothing in coderipper was changed to make it pass), PersistAnt 0 of 97, releaseant 1 of 200, configurant 26 of 226 (11%), auth-framework 380 of 4,762 (8%), synapse 237 of 1,152 (21%). Sixteen of the findings in auth-framework and configurant were read in the source: every one is a public item with no `///` above it (a plain `//` comment is not documentation), so the findings are true gaps. No false-positive rate is claimed beyond that.

**Not done here, and said so.** The part of the design that folds the reachability check's precision (E8: types reached through fields, the public API of a library root as a root, test-only callers, name collisions, non-function items, dead-root chains) is a change to the `reachability` check and is a separate piece of work; so are the delegated `unreachable_pub` and `missing_docs` rustc lints, which need a build (this rule reads the source and sees every item's doc attribute at once). A public item that nothing uses stays `reachability`'s finding.

**Scope, said plainly.** Syntactic: an item is public when every module above it is `pub` or it is re-exported; macro-generated items, doc comments made by a macro, `#[path]` modules and `cfg`-gated items are not resolved; trait items and enum variants are not asked for documentation; a binary-only package offers no library API and is noted. The finding names counts and places and offers no change.

**Checked.** 9 unit tests in `public_surface/tests.rs` (documented and undocumented told apart; `#[doc(hidden)]` and non-public items left out, with a control; public inherent functions of public types counted and private types not; an item in a private module not part of the surface; a documented surface has no finding and a gap among ten is Info; most of a large surface is Low and a small one never; both counts and the first places stated; a binary-only package; a file module documented by its own `//!`). `api_budget.rs` gained the documentation facts; its 13 tests still pass. Conformance fixtures `conformance/MOD-001/{defective,clean}`.

## 0.29.0 - 2026-11-03 (proposed, Breaking: a new default-on rule and a new opt-in setting)

**MOD-010 is built: invariant-bearing types keep fields private, advisory** (PM task 2026-11-01, ARC and MOD families; on the `invariant_types` key of a component, which the 0.21 declaration already parses). A new Rust rule on the repository, default on in `extended` and `portfolio`, not in `classic`; Low and Info only, never gating.

**Declared half.** A type named in the `invariant_types` of a component, found by name in the `src/` of that component's crates (test items skipped): **Low** when it has a `pub` field; **Info** when it derives `Default` or `Deserialize` (without `#[serde(try_from = ..)]` or `from`) while it has a validating-looking constructor, because the derive builds a value without the check; **Info** when the name is a struct in none of the component's crates (stale declaration, with a positive control). **Not measured:** no repository of ours declares `invariant_types` yet, so there is no corpus rate for this half; it fires only for types a project names, which is why it is on by default.

**Inferred half, opt-in** (`[mod010] inferred = true` in the repository's own `.coderipper.toml`; a system or user file does not turn it on; an unknown key under `[mod010]` is an error that names the file). **Info** at low confidence for a `pub` struct with a validating-looking constructor (an inherent `new`, `try_new`, `parse` or `from_*` that takes an argument, returns `Result<Self, _>` or `Option<Self>` and rejects directly: `Err`, `None`, `bail!` or `ensure!`, `None` counting only for an `Option` and `?` not counting) and a `pub` field. The first definition counted `?`, took zero-argument constructors and counted `None` as a field value: 22 findings on three repositories, of which the configuration loaders (`from_env`), state builders (`new()` calling `Foo::new()?`) and `None` initial values were plainly not guards; those were removed one by one. **What is left, read constructor by constructor: 14 findings; 6 guard an invariant (a SIWE message, a SPIFFE ID, a permission string, an operand descriptor, a structure key, an accumulator pair), 4 are wire-format parsers whose invariant is debatable (the TACACS+ header and three reply bodies), and 4 are plain data records (a passkey method whose only `Err` is for a disabled feature, a provider profile parsed from a token, two benchmark records).** That is 4 to 8 false positives of 14, over what a default-on rule may have (CireSnave, 2026-10-25), so this half is off unless asked for, as `RDB-008`'s commented-out-code half is.

**Scope, said plainly.** Syntactic and matched by name; a derive made by a macro, a manual `impl Default` or `Deserialize`, a builder and an `unsafe` constructor are not seen. The finding names the fields and nothing else: no change, patch or list of options is offered. `ComponentDecl`'s `invariant_types` was the last key of the declaration no rule read, so its `#[expect(dead_code)]` is gone.

**Checked.** 13 unit tests (fields, derives and constructors read; a wrapping constructor, `?` alone, a missing argument and `None` as a field value are not validating, each with a positive control; serde `try_from`; test items skipped; a declared type with a `pub` field is Low and with private fields clean; `Default`/`Deserialize` derives are Info; a stale name is Info with a control; the inferred half needs a public type, a public field and a checking constructor and is off unless asked for; a declared type is not also reported by the inferred half; the setting is read from the config text and a broken file is off; one end-to-end run on a real git workspace). Conformance fixtures `conformance/MOD-010/{defective,clean}`.

## 0.28.0 - 2026-11-03 (proposed, Breaking: a new default-on rule)

**MOD-002 is built: no cycles between modules, advisory** (PM task 2026-11-01, ARC and MOD families; the same graph and set-finding as `ARC-002`, at the grain of a module). A new Rust rule on the package, default on in `extended` and `portfolio`, not in `classic`; Low and Info only, never gating.

**What it reports.** In the module graph of a package (`modgraph.rs`: the tracked `.rs` files under `src/` reached from `lib.rs`/`main.rs` through `mod`, test items skipped), the strongly connected sets of two or more modules. An edge is a path written in an item (or a `use`) in one module that names an item inside another.

**The design question (2 of the design note), answered as it proposed:** a child naming its parent (`use super::X`, `self::`) is idiomatic and would make nearly every module a cycle with its parent, so it is not an edge; a module reaching back to one that contains it counts only when written from the crate root (`crate::a::X`); the crate root takes no part (`crate::Error` or `crate::Result` in `lib.rs` is the crate's façade); the `use` that builds a `pub use` re-export is the interface, not a dependency. **Low** when a set spans two or more top-level modules, **Info** when it is inside one. One finding per set (subject: the module paths sorted and comma-joined, file: that of the first module) with the number of modules, the edges (file and line each) and the edges whose removal dissolves it. No dependency levels, tree, metric or ranking is computed.

**Measured, and read.** On seven of our repositories on 2026-11-02: 0 findings in four (Unpopped, PersistAnt, httpant, releaseant) and 7 sets in three (coderipper 2, auth-framework 3, configurant 2). Sixteen edges were read in the source: all six of coderipper's own, the four of configurant's two sets, those of `providers`/`tokens` and of `storage::core`/`dashmap_memory`, and two of the 12-module set in auth-framework. Every one is a real `use` or path, so the findings are true cycles; whether a cycle is *wrong* (a trait and its in-crate implementation are a cycle by construction) is a judgement left to the reader at Low and Info. Not every edge of the 12-module set was opened. No false-positive rate is claimed.

**CodeRipper's own two sets are waived with reasons, not fixed here** (`.coderipper.toml`, the same form as the MOD-005 entries): `allowlist`, `architecture` and `config` (the loaders of the first two read the file through `config::read_file`, and `config` holds the types they own) and `session` and `worktree` (one concept in two files). Each entry names an owner and the condition that removes it. A first attempt at fixing the first (moving `FILE_NAME` to a neutral module) did not remove the cycle and was reverted.

**Checked.** 9 unit tests (a loop across top-level modules is Low with file and line; a chain is none with its edge as control; `super` is no edge; an absolute reach back is an Info cycle inside one top-level module; the crate root takes no part; a `pub use` is no edge; test items skipped; a three-module loop names every dissolving edge; a real package with and without the loop). Conformance fixtures `conformance/MOD-002/{defective,clean}`.

## 0.27.0 - 2026-11-02 (proposed, Breaking: a new default-on rule)

**MOD-003 is built: no reaching into a module's internals, advisory** (PM task 2026-11-01, ARC and MOD families; the first P-class check after the A-class ones, on the module graph of 0.25). A new Rust rule on the package, default on in `extended` and `portfolio`, not in `classic`; Low only, never gating.

**What it reports.** In the module graph of a package (the tracked `.rs` files under `src/` reached from `lib.rs`/`main.rs` through `mod`; test items skipped), a path written in an item, or a `use`, that names an item inside a module at least one level below a sibling's root (`crate::a::b::X` written outside `a`), **when a module on the way re-exports that item** (`pub use`, `pub(crate) use` or `pub(super) use`; by name, renamed, or by a glob of the module that holds it). The owner offers the item at its entry point and the caller went past it. One **Low** finding per file with the count, the first line and the shorter path the owner offers. The module graph now also keeps the line of every path and every re-export (`modgraph.rs`), shared with the ARC rules.

**The design question (3 of the design note), answered as it proposed:** report a reach-through only where a re-export was bypassed; a deep path with no re-export in the way is not reported, because the owner never offered a shorter one and the rule cannot say the caller went around anything. A path inside the caller's own subtree and the `use` that builds the re-export are never reported.

**Measured, and what that does and does not say.** On the checked-out trees of seven of our repositories on 2026-11-02 (the Rust packages among those tried; a repository with no Rust package at its root was not run), **0 findings in six** (coderipper itself, Unpopped, PersistAnt, configurant, httpant, releaseant) and **33 files in auth-framework**. For the 33, the module pairs behind the findings were read in that repository's source (`utils` re-exports `validation::*`, `authentication` re-exports `credentials::*`, `storage` re-exports `core::AuthStorage`, `config` re-exports `ConfigBuilder as LayeredConfigBuilder`, `server::core` globs its children, `server` re-exports `ClientRegistrationRequest`): in each, the offered path exists, so the finding is a true bypass of a re-export. Not every one of the 33 files was opened, only every distinct module pair behind the sampled ones. Whether bypassing is *wrong* in a crate whose modules are `pub mod` is a judgement the rule leaves to the reader (Low). No false-positive rate is claimed beyond that.

**Scope, said plainly.** Syntactic: a re-export made through a macro or an alias is not seen; a path inside a macro call's tokens is not read; a glob re-export is taken to offer every item of the module it globs (true only of its public items); a file `syn` cannot parse is an error, never a smaller count. One package at a time.

**Checked.** 9 unit tests (a deep path with a re-export is a reach-through; the entry-point path and a deep path with no re-export are not; a `use` and a renamed re-export; a glob re-export; the re-export's own `use` and paths inside the subtree are not; test items skipped; a path into another crate; one finding per file with count, line and shorter path; no root file). Conformance fixtures `conformance/MOD-003/{defective,clean}`.

## 0.26.1 - 2026-11-03 (proposed)

**`portfolio.yml` no longer walks `$HOME` on the machine that runs it.** The two "Disk use ... (log only)" steps ran `du -sm "$RUNNER_TEMP/coderipper-build" "$HOME/.cargo" "$HOME/.cache/coderipper-bin"` on every runner. On a self-hosted runner the machine user's cargo home is huge: Humboldt run 41550578993 (job `portfolio`, runner `-humboldt`) sat 28 minutes in that `du` and held the runner, blocking Humboldt #165; the same unbounded-`du` class as an earlier hang. Now `df -h /` runs everywhere, and the directory sizes are measured only on a GitHub-hosted Linux runner (`if: runner.os == 'Linux' && runner.environment == 'github-hosted'`), each `du` bounded by `timeout 60`. Nothing reads these numbers, so the diagnosis the log gave on a hosted runner is kept and a self-hosted runner loses only a number nobody used.

**Checked.** A test in `tests/portfolio_workflow.rs` reads the workflow text: every `du` and `find` in a step must be bounded by `timeout 60`, and one that names `$HOME`, `${HOME}` or `~/` must sit in a step limited to a GitHub-hosted runner; its positive control is that the scan finds exactly the two bounded steps. The workflow's `CODERIPPER_VERSION` is unchanged (it names a published release).

## 0.26.0 - 2026-11-02 (proposed, Breaking: a new default-on rule)

**ARC-002 is built: no cycles between components, advisory** (PM task 2026-11-01, ARC and MOD families; on the component graph `ARC-001` reads, now with module groups). A new Rust rule on the repository, default on in `extended` and `portfolio`, not in `classic`; Low only, never gating.

**What it reports.** The strongly connected sets (Tarjan) of two or more components in the graph of edges between components: workspace crates (normal and build dependencies by `path`) and module groups of a crate (the module graph of 0.25), each edge mapped to the components that hold its ends. One **Low** finding per set, subject the component names sorted and joined by commas, with the number of components it spans, the edges between them and the edges whose removal dissolves it: every single edge that does when one is enough, otherwise a depth-first set in name order that dissolves it but is not necessarily the smallest. **High** confidence when only crate edges are in the set, **Medium** when a module group is. Cargo refuses a cycle between crates, so a cycle here is between components of more than one crate, or between module groups of one crate.

**No declaration is not clean.** No `[architecture]` table, or one that declares no component and no layer: reported as **not run** with what to add.

**Scope, said plainly.** An `allow` edge or a waiver of `ARC-001` does not excuse a cycle. Cycles *inside* one component are not reported, which departs from the design sketch (Info): in Rust a parent module and its child routinely name each other, so the finding would be noise on almost every module. The module graph is a lower bound (a cycle through a macro call's tokens, an alias or a glob re-export is not seen); the edges named are real as far as they go. No false-positive rate is claimed: the rule was not run on a corpus for this PR.

**Checked.** 9 unit tests (a loop found and a chain not, with the same nodes as the control; two loops are two sets; every single dissolving edge named; when none is enough the depth-first set really dissolves the cycle; two components that reach each other through their crates are one finding with the right subject, confidence and edges; a one-way dependency is none, with the edge count as control; a module group lowers the confidence; the not-run outcomes; two end-to-end runs on a real git repository, a cycle between module groups and its clean twin). Conformance fixtures `conformance/ARC-002/{defective,clean}`.

## 0.25.0 - 2026-11-02 (proposed, Breaking: an existing default-on rule now judges module groups)

**ARC-001 judges module groups inside a crate** (PM task 2026-11-01, ARC and MOD families; the single-crate example of the declaration proposal, 4.2). A component whose `paths` name files, directories or patterns inside a crate was noted and not judged; it is now judged from the module graph of the crate, with the same layers, `allow` edges and waivers as crate edges. A repository that declares module groups gets findings it did not get before, which is why this is Breaking.

**What it reads.** The tracked `.rs` files under `src/` at `HEAD` (files of test code by name and `cfg(test)` items skipped), reached from `src/lib.rs` (or `src/main.rs` when there is no library) through `mod x;` declarations and inline modules. A **reference** is a path written in an item that starts with `crate`, `self` or `super`, or with the name of a child module of the module it is written in, or a `use` of one (groups, renames and globs by their prefix); it resolves to the file that holds the longest module path it names, and an edge goes from the file holding the reference to that file when the two differ (the `mod x;` declaration itself is containment, not dependency). A file is placed in the component whose `paths` entry names it (an exact file, a directory, or a pattern with `*` and `**`; the longest entry wins), and the edges between components are judged like crate edges; each group is also a member for `allow`, waivers and findings. A group that matches no reachable file is an **Info** stale-declaration finding with a positive control (how many files the same read placed elsewhere); a note per crate gives its file count, edge count and files in no group.

**Scope, said plainly.** A lower bound: a path inside a macro call's tokens, a path through a `use` alias or a glob re-export and an item named only by its type are not followed; `#[path]` modules are not read; with both `lib.rs` and `main.rs`, only the library's tree is read and the binary's is noted; a file declared by no `mod` is counted in a note. A file `syn` cannot parse is an error, never a smaller graph. A multi-crate workspace whose declaration places only the inside of one crate still judges edges into that crate as before. **No false-positive rate is claimed**: the rule was not run on a corpus for this PR.

**Checked.** 12 new unit tests in `modgraph/tests.rs` (paths through `crate`, `self`, `super` and child modules; external paths and a path past the root name nothing, with a positive control; edges from referring file to referred file; use groups, globs and `super`; an inline module belongs to its file; test items skipped and unreached or missing files noted; a library with a binary; an unparsable file is an error; `paths` entries as files, directories and patterns; the longest entry places a file; two end-to-end runs on a real git repository, one defective and one clean twin) and 3 in `tests.rs` (module groups judged against the layers, an `allow` edge covering one, a stale group with its control).

## 0.24.0 - 2026-11-02 (proposed, Breaking: a new default-on rule)

**ARC-007 is built: data owned by one component, advisory** (PM task 2026-11-01, ARC and MOD families; the fourth A-class check, on the `owns_data` key of a component the 0.21 declaration already parses). A new Rust rule on the repository, default on in `extended` and `portfolio`, not in `classic`; Low and Info only, never gating.

**What it reads.** For each name some component declares in `owns_data`, every *other* component's crates at `HEAD`: the string literals of the `.rs` files under `src/` (test items skipped; literals inside macro calls such as `sqlx::query!` and `format!` are read) that are exactly the name or are shaped like SQL (a word among select, insert, update, delete, join, into, table, alter, truncate, drop, create) and hold the name as a whole word, ignoring case; and the `.sql` files under the crate directory (lines outside `--` comments that name it). One **Low** finding at **low confidence** per (name, other component) with the count and the files, subject `<component>:<name>`; an **Info** finding for a name two components both declare.

**No declaration is not clean.** No `[architecture]` table, or no component with `owns_data`: reported as **not run** with what to add.

**Scope, said plainly.** A text match, not a query analysis: a log label equal to the name, or an SQL-shaped message that holds it, is counted; a name built at run time, read from configuration or mapped by an ORM is not seen; non-Rust crates are not read; `tests/`, `benches/`, `examples/` and `build.rs` are not read. A file `syn` cannot parse is an error, never a smaller count. Crate granularity; module groups are noted, not judged. **No false-positive rate is claimed**: the rule was not run on a corpus for this PR.

**Checked.** 10 unit tests (a literal that is the name or SQL holding it; prose, a longer identifier and a part of a word not, with a positive control; literals read from macro calls with test items skipped; raw and escaped strings by value; an unparsable file is an error; `.sql` lines outside comments; one finding per name and other component with counts and files; nothing found is nothing; two owners is Info; the not-run outcomes). Conformance fixtures `conformance/ARC-007/{defective,clean}` (a billing crate that selects from the `orders` table another component owns, and the twin that reads its own table).

## 0.23.1 - 2026-11-02 (proposed, a new opt-in setting)

**RDB-008 second half is built, opt-in: runs of commented-out code** (the named row left from 0.17; PM ruling 2026-11-02: opt-in). Off unless the repository's own `.coderipper.toml` sets `[rdb008] commented_out_code = true` (a system or user file does not turn it on; an unknown key under `[rdb008]` is an error that names the file). When on, every tracked C-like, Python and Ruby file is read, not only those that name a to-do, and a run of three or more consecutive whole-line comments that are at least three quarters code-shaped (a line ending in `;`, `{` or `}`, or opening with a statement keyword; doc comments `///` and `//!` are not read) is one Low finding per file at low confidence, with the count of runs and the first line. The unowned-TODO half is unchanged.

**Why opt-in, with the measurement.** The heuristic was run over the cutlass tree (the corpus the PM named) and the first run of each flagged file was read: 49 files, 82 runs; **18 were commented-out code and 31 were documentation** (layout notation such as `E<0,1> := ((_0,_1,_0,...),_0,_0,...)`, pseudo-code that explains an optimized loop, concept sketches, tables of tensor shapes), so about **63% false positives**, far above what a default-on rule may have (CireSnave, 2026-10-25: default on only when the false positives are few). Four cases that could be read either way were counted as false positives. Only the first run of each file was read, so this is a rate of files, not of runs. Tightening the line test does not separate the pseudo-code from real code. Revisit default-on when the heuristic can tell the two apart (ROADMAP row).

**Checked.** 10 unit tests in `rdb008.rs` (runs found, and prose, quoted code and doc comments not; Python; TOML not judged; off without the key, on with it, false the same as absent; the key read from the config text and a broken file is off).

## 0.23.0 - 2026-11-02 (proposed, Breaking: a new default-on rule)

**ARC-006 is built: component API within budget, advisory** (PM task 2026-11-01, ARC and MOD families; the third A-class check, on the `[architecture.api_budget]` key the 0.21 declaration already parses). A new Rust rule on the repository, default on in `extended` and `portfolio`, not in `classic`; Low and Info only, never gating.

**What it counts.** For each component with a budget, in the library (`src/lib.rs`) of each of its crates, from the tracked `.rs` files under `src/` at `HEAD`, test items skipped: the public **items** (a `pub` function, struct, enum, union, trait, type alias, constant, static, module, `#[macro_export]` macro or `pub use` leaf, counted only when every module above it is `pub`; `pub(crate)` and `pub(super)` are not public) and the **members** of the public types (pub fields, variants, trait items, inherent `pub` associated items, wherever in the crate they are written, so a type declared in a private module and re-exported still has its members counted). The finding states both counts (CireSnave's census rule: sites and distinct items differ), and their sum is compared with the budget. **Low** when over budget; **Info** for a `pub use` whose root is a library the component does not own (subject `<component>:third-party`) and for a budget entry naming no declared component.

**No declaration is not clean.** No `[architecture]` table, or no `[architecture.api_budget]` entry: reported as **not run** with what to add.

**Scope, said plainly.** Syntactic: macro-generated items and `#[path]` modules are not seen, a `cfg`-gated item counts as enabled, two types of one name share their members, a glob re-export counts once, and a third-party type in a public *signature* is not seen (that is API-008). A binary-only crate counts zero and says so; a file `syn` cannot parse is an error, never a smaller count. Crate granularity; module groups are noted, not judged. **No false-positive rate is claimed**: the rule was not run on a corpus for this PR.

**Checked.** 13 unit tests (items by kind, members, private modules hiding items unless re-exported, no double count of a re-exported declaration, test items skipped, third-party roots including `::crate` paths and group/rename leaves, globs, binary crate and missing module file noted, an unparsable file is an error, over budget versus at budget, the Info findings, not-run outcomes). Conformance fixtures `conformance/ARC-006/{defective,clean}` (five public items against a budget of four with a re-exported library type, and a twin inside the budget).

## 0.22.0 - 2026-11-02 (proposed, Breaking: a new default-on rule)

**ARC-003 is built: stable policy avoids volatile detail, advisory** (PM task 2026-11-01, ARC and MOD families; the second A-class check, on the `[architecture]` declaration of 0.21). A new Rust rule on the repository, default on in `extended` and `portfolio`, not in `classic`; Low and Info only, never gating.

**What it counts.** For each component tagged `volatility = "stable"` (with `role = "policy"` or no role; an adapter, infrastructure, composition or test-support component is not judged), in the tracked `.rs` files under `src/` of each of its crates at `HEAD`, test items skipped: uses of the `[architecture.volatile] names` (an identifier token equal to one), uses of the `namespaces` (`sqlx::` is the tokens `sqlx` and `::`; a longer identifier such as `not_sqlx` does not match, and a name in a string or comment is not a token), and, when `feature_cfg_in_policy = true`, the `cfg` and `cfg_attr` attributes that test a Cargo feature, per feature. One finding per component with the counts, the three most affected files and the features; the components are ranked in a note (the Fuel lane's counts, fuel#574, are what the ranking is first compared with). **Low** when a name or namespace is used, **Info** when only feature attributes are found; medium confidence.

**No declaration is not clean.** No `[architecture]` table, no `[architecture.volatile]` names, namespaces or `feature_cfg_in_policy`, or no component tagged stable: reported as **not run** with what to add (`Check::not_configured`, as ARC-001).

**Scope, said plainly.** Syntactic: an identifier equal to a declared name is counted whether or not it is that type, a type alias, a re-export or a macro's output hides a use, and a `use` and each later use of the imported name are separate places. `cfg!(feature = ..)` calls are not counted, only attributes; `build.rs`, `tests/`, `benches/` and `examples/` are not read. Crate granularity: a component whose `paths` point inside a crate is noted, not judged. A file `syn` cannot parse is an error, never a smaller count. **No false-positive rate is claimed**: the code was not read on a corpus for this rule; the finding says it is a count to inspect. A deliberate use is allowlisted with the component as subject and a reason. The `VolatileDecl` keys now carry no `dead_code` expectation; `quote` is a direct dependency (already in the tree through `syn`).

**Checked.** 10 unit tests (a name counted wherever it is an identifier, not in a string or comment with the same declaration finding the real thing, a namespace prefix and not a longer identifier, feature attributes per feature and only when asked, test items skipped, an inline module counted once per item, an unparsable file is an error, Low versus Info and the ranking, only stable policy components judged, the not-run outcomes). Conformance fixtures `conformance/ARC-003/{defective,clean}` (a stable `core` crate that declares and uses `BackendId`, and the twin that takes a trait it owns, with the same declaration) earn the claim.

## 0.21.0 - 2026-11-02 (proposed, Breaking: a new default-on rule and a new configuration table)

**ARC-001 is built: dependencies follow the declared component graph, advisory** (PM task 2026-11-01, ARC and MOD families; the first A-class check, on the `[architecture]` format CireSnave accepted: `docs/superpowers/specs/2026-11-01-architecture-declaration-proposal.md`, all six recommendations). A new Rust rule on the repository (`cargo metadata --no-deps`, which runs no build script), default on in `extended` and `portfolio`, not in `classic`; Low and Info only, never gating.

**The declaration** is an `[architecture]` table in the repository's own `.coderipper.toml` (a repository's file may set it): `[[architecture.layer]]` bottom first (a crate may depend on its own layer or any layer below), `[[architecture.allow]]` edges (a `reason` is required), `[[architecture.waiver]]` (`edge`, `reason`, `owner` and `until`, all required) and `[[architecture.component]]` (`paths` that point at a crate directory make the component stand for that crate). The keys the later A-class rules read (`volatile`, `composition`, `api_budget`, `owns_data`, `invariant_types`, `ratchet`) already parse, so a declaration is written once, and are not judged yet. An unknown key, a name used but not declared, a crate in two layers, an `allow` with no reason and a waiver with no real end date are errors that name the file. `file = "..."` (a declaration in another file) is refused with an error that says it is not read yet.

**What it reports.** Low: a crate-graph edge that goes up a layer, or is not allowed, with both layers named. Info, about the declaration itself: a declared component that names no crate (an absence claim, with the crate list as its positive control), a crate the declaration does not place, a waiver for an edge that is not a violation. An **unexpired waiver is printed as a note on every run** with its reason, owner and end date; **an expired one no longer covers its edge**, and the finding says it ended.

**No declaration is not clean.** A repository with no `[architecture]` table, or one with no layers, is reported as **not run** in the coverage with a note that says what to add. This is a new outcome for a built-in rule (`Check::not_configured`, host reason code `not_configured`), counted as not run and never as clean or as a failure.

**Scope, said plainly.** Crate granularity only: a component whose `paths` point inside a crate (module groups) is noted and not judged yet (the module graph of a single crate is the next step); dev-dependencies are not judged (the note counts them); a dependency by version with no `path` resolves to the registry copy and is not an edge; an edge to or from a crate the declaration does not place is not judged (counted in the note). No false-positive rate is claimed: the rule is exact for the edges it sees, and what it judges is the declaration the project wrote.

**Checked.** 21 unit tests (the declaration's validation, layer direction, `allow`, a waiver unexpired and expired, a stale waiver, an unplaced crate, a stale component, a component over a crate directory, module paths, the metadata reader, the not-run outcome). Conformance fixtures `conformance/ARC-001/{defective,clean}` (two crates in two layers, the foundation crate depending on the top one, and the same declaration with the dependency reversed) earn the claim.

## 0.20.1 - 2026-11-02 (proposed)

**CI: `portfolio.yml` has a job timeout, a caller can change it, default 30 minutes** (PM request 2026-11-02: a slow portfolio job held both Humboldt runners for 40 minutes; GitHub's default job timeout is 360). New input `timeout-minutes` (number, default 30) and `timeout-minutes: ${{ inputs.timeout-minutes }}` on the `portfolio` job. A repository whose sweep needs longer passes `with: timeout-minutes: <n>`. A test (`tests/portfolio_workflow.rs`) pins the input, its type and default, and that the job uses it; removing the job line makes it fail. **Callers pick this up only by moving their workflow SHA** to a commit that has this change; nothing changes in any caller until the PM announces a repin. No change to the CodeRipper binary or `CODERIPPER_VERSION`.

## 0.20.0 - 2026-11-02 (proposed, Breaking: a new default-on rule)

**MOD-004 is built: types that split into separate usage clusters, advisory and low confidence** (PM task 2026-11-01, ARC and MOD families; design `docs/superpowers/specs/2026-11-01-arc-mod-checks-design.md` section 3.5; stacked on 0.19.0 / #210). A new Rust-module rule (`syn`, read at `HEAD`), default on in `extended` and `portfolio`, not in `classic`; Info only, never gating. For each struct it groups the methods of its inherent `impl` blocks by the `self.field`s they use, directly or through the sibling methods they call (macro arguments such as `format!("{}", self.a)` are read as tokens), and reports a type whose methods fall into two or more clusters of two or more methods each, among four or more methods outside the thin ones. Accessors, setters, derived values (at most two statements, two fields and no sibling call) and builder steps (`self` by value) are members of no cluster, so a struct with a getter per field does not split into as many clusters as it has fields. The finding names each cluster's methods and fields, says it is weak evidence, and says what to do.

**The figures are chosen by reading, not by percentile, and the finding says so.** On the nine-repo corpus (origin/main on 2026-11-01: 3,706 structs, 720 with any cluster) the first definition, which excluded only one-statement accessors, reported 19 types; reading their clusters, about eight were builders (`QuickStartBuilder`, `ProviderProfile`, `AuthToken`), data records with a helper per field (`SessionData`, the two Dinov2 configs), a config object (`AuthConfig`) or an encode/decode pair (`Tokenizer`). Treating thin methods and builder steps as accessors left **6**: auth-framework `TuiApp`, `DashboardManager`, `AdvancedJarmManager`, `FapiManager`; fuel `ResidencyFile` and `Tokenizer`. By their clusters, 5 of the 6 read as mixed jobs (for example `AdvancedJarmManager`: response creation and JWE decryption over five fields, delivery over the HTTP client) and `Tokenizer` does not (encode and decode over inverse tables). This is a reading of cluster shape, not of the code, so **no false-positive rate is claimed.**

**Recall is low and that is the honest limit.** Fuel's large types (`Tensor` with 252 methods, `VulkanBackend` with 183) are not reported: their methods reach one another through shared state or helpers, so they form one cluster, and a field reached by destructuring or passed on through a helper is not seen. Of 3,706 structs, 6 are reported. The rule finds a type that has clearly separate halves; it does not find every type that does too much (MOD-005 finds the large ones).

**Checked.** Unit tests (19) cover clusters over disjoint fields, a bridging method, a call to a sibling, accessors, a derived value, a builder step, macro arguments (a field and a call), trait-impl methods, test items, a name two structs share, an unparseable file, and a type named `None` still validating. Mutation: 8 mutations that compile and could ship (a call no longer carries the callee's fields; test items read; trait-impl methods as members; thin up to three statements; builder steps as members; macro arguments unread; two clusters not enough; a cluster needing three methods), each applied once with its anchor asserted: 8 of 8 caught. Conformance fixtures `conformance/MOD-004/{defective,clean}` (a type with a log/level half and a cache/hits half, and the same type with one method that uses both) earn the claim.

**Not seen, said in every finding:** a field reached by destructuring (`let Self { a, .. } = self`) or passed on through a helper taking `&self.a`; items a macro generates; a macro that renames `self`; a name two structs in a crate share (noted); trait-impl methods; enums. Test items are not read.

## 0.19.0 - 2026-11-01 (proposed, Breaking: a new default-on rule)

**MOD-005 is built: size and coupling outliers, advisory** (PM task 2026-11-01 for the ARC and MOD families, CireSnave: *"Those in its ARC and MOD families are very important to me."*; design `docs/superpowers/specs/2026-11-01-arc-mod-checks-design.md` section 3.1). A new Rust-module rule (`syn`, read at `HEAD`), default on in `extended` and `portfolio`, not in `classic`; reported and never gating (Info and Low). It builds the shared fact layer (per-file code lines, the other modules a file names, the files naming it, per-type fields and inherent methods) the later P-class rules read.

**Findings.** Info: a file of 1,035 or more code lines; or one that names 14 or more other modules (fan-in alone is not reported: a small stable module that many files depend on is depend-toward-stability working, and CodeRipper's own `finding.rs`, named by 44 files, showed it); or a type with 30 or more members (fields plus inherent methods) and at least one method (a record of fields only is skipped). Low: a file of 2,234 or more code lines that also names 7 or more other modules or is named by 6 or more other files. Each finding states the value, the threshold, where the threshold came from, and what to do.

**Thresholds are percentiles of the pooled corpus, MEASURED by this check's own metrics** on a snapshot of each repo's `origin/main` on 2026-11-01 (Fuel 3a41200c, auth-framework 24e45ca7, Unpopped 019050a, KISS d4fa3d1 (conformance crate), PersistAnt 7590b33, configurant dd7a331, httpant 466d8ad, releaseant c924154, coderipper ee8c579): 1,263 production files and 3,706 structs. Code lines p95 1,035, p99 2,234; fan-out p95 7, p99 14; fan-in p95 6 (beside size only); members p99 30. Pooled, not per project: Fuel's own p99 is 4,734, so a project-relative rule would call a 4,000-line file ordinary in the project that most needs the finding. Whole-file line counts in the design note (p95 1,927) include inline test modules and are superseded by these.

**What it reports on the corpus (117; 132 before the record rule and the fan-in change):** 8 Low (Fuel 6, Unpopped 2), 56 Info size, 14 Info coupling, 39 Info type. By repo (Low / Info size / Info coupling / types): Fuel 6/28/4/20, auth-framework 0/22/5/13, Unpopped 2/2/2/3, KISS 0/0/0/1, PersistAnt 0/2/0/0, configurant 0/0/0/2, httpant 0/1/1/0, releaseant 0/0/1/0, coderipper 0/1/1/0.

**On this repository** (its CI runs `--deny info` on itself): `src/cli.rs` (size: 1,439 code lines, `run_and_report` alone about 437) and `src/module/neutral/mod.rs` (names 21 modules). Each is a per-finding `[[allow]]` in `.coderipper.toml` with its reason, owner and what ends it; no path is excluded. `cli.rs` is a real candidate for a split and the entry says so; `neutral/mod.rs` is the rule registry, whose fan-out is the number of rules by construction. A third finding, `finding.rs` named by 44 files, was not waived: it showed that fan-in alone is not a defect, and the rule was changed.

**Checked, and what that does and does not show.** (1) The counts were reproduced by a second, independent implementation of the thresholds over the same dump: every repo agrees (it validates the threshold logic, not the metrics). (2) Code lines: 24 files (all 8 Low and 16 seeded-random Info-size) recounted by a separate brace-matching counter that skips each `#[cfg(test)]`/`#[test]` item: 24 agree (one within 9 of 1,158 lines). (3) Fan-in: two Low files recounted by grep: `unpopped/src/plan.rs` 10 = 10 once comments and test items are excluded; `fuel-tensor/src/lazy.rs` 9 against 10 reported (the one difference is not explained). (4) **Whether findings are worth acting on was judged from file and type shape, NOT by reading the code**, so no false-positive rate is claimed. By shape: of 41 flagged types, 2 are records of 31 fields with no method (now skipped) and 2 are builders; the large Fuel and auth-framework managers (`Tensor` 252 methods, `VulkanBackend` 183, `NodeHandle` 194) look like real candidates. Of the 8 Low files, 5 look like real candidates (`fuel-dispatch` `dispatch.rs` 6,513 lines and `pipelined.rs`, `fuel-cuda-backend` `storage.rs`, `fuel-tensor` `lazy.rs`, `fuel-vulkan-backend` `lib.rs` 12,851) and 3 look cohesive by structure (`unpopped` `oracle.rs`, a deliberately independent reference interpreter; `plan.rs`, the central plan builder; `fuel-quantized` `k_quants.rs`, exactly at the threshold). The Info tiers are cues to inspect, which is why none gates. (5) Mutation check: 7 mutations that compile and could ship (a threshold `>=` to `>`; `||` to `&&` for coupled; records reported again; test items measured; ancestor edges kept as fan-out; comment lines counted), each applied once with its anchor asserted (an earlier run failed to apply one after `cargo fmt` moved its text, and was redone): 6 of 6 applicable caught by the unit tests; a seventh (the file itself counted in its own fan-in) is an equivalent mutant (its own module is already removed from its fan-out), so the dead filter was deleted. (6) Conformance fixtures `conformance/MOD-005/{defective,clean}`: a 1,100-line file and a 31-member type against a 1,000-line file and a 29-member type; the rule is proven (`the_rust_module_earns_six_of_its_eight_claims`).

**Not seen, said in every finding:** items a macro generates; glob-import targets; `#[path]` modules; a type name two structs in a crate share (counted in a note, methods attributed to neither). A module naming its own ancestor is containment and is not fan-out (design ASK 2, the PM's ruling pending). Growth over time needs history and is not measured. A `src/bin` file is measured for size only. `tests/`, `benches/`, `examples/` and `build.rs` are outside `src/`.

**One hazard met, not fixed here:** the result cache is keyed by version, check id and committed tree, so while the version does not change, an edit to a cacheable check serves the earlier result for an unchanged tree (it hid a bug fix in this change's corpus runs until `CODERIPPER_RESULT_CACHE=off`). A release changes the version; a working copy does not.

## 0.18.6 - 2026-11-01 (proposed)

**Docs only: the `[architecture]` declaration, proposed for CireSnave's review** (`docs/superpowers/specs/2026-11-01-architecture-declaration-proposal.md`; PM notice 2026-11-01: *"lane proposes, I review"*). The schema, three worked examples (Fuel's layers from its own tier file, a small single crate, the smallest useful declaration), what each ARC/MOD rule reads from it, what a project without one gets, and six choices with recommendations. No A-class check is built on it until he has reviewed it. No code changed.

## 0.18.5 - 2026-11-01 (proposed)

**Docs only: design note for the ARC and MOD checks** (`docs/superpowers/specs/2026-11-01-arc-mod-checks-design.md`; PM task 2026-11-01, relaying CireSnave). Per rule: class, measurement, data source, threshold method, the `[architecture]` declaration format for A-class rules, a build order, five open choices marked ASK, a corpus size table (9 repos, measured at each `origin/main`). No code changed; no rule's catalogue row changed.

## 0.18.4 - 2026-11-01 (proposed)

**Docs only: ROADMAP row E8, `reachability` precision on a large library workspace** (the Fuel lane's finding on 497 Medium rows: test-only callers, dead-root chains, non-fn items; PM 2026-11-01: scheduled for the first week after FULL SPEED, not built now). No code changed.

## 0.18.3 - 2026-11-01 (proposed)

Internal records only. No behaviour changes.

## 0.18.2 - 2026-10-31 (proposed)

**Brief mode: `--top N` prints the N most severe findings and says what it left out** (ROADMAP E3, PM task 2026-10-31). Findings are ranked by severity, then confidence, then report order; human and `short` output end with `coderipper: N more finding(s) not shown (2 high, 1 medium)`; JSON prints N `coderipper-finding` lines and adds `findings_omitted` to the `coderipper-summary` line, whose `findings` stays the full count. Without the flag nothing changes, and the flag changes no exit code, no waived-finding line and no coverage output.

## 0.18.1 - 2026-10-31 (proposed)

**SEC-004 part c is built: a weak algorithm in use, Info** (ROADMAP R3, family 1, plan section 8 step 3; stacked on 0.18.0). A `use` of the `md5`, `sha1`, `sha1_smol`, `des`, `rc4` or `ecb` crate or of a type named `Md5`, `Sha1`, `Des`, `Rc4` or `Ecb` is one finding per `use` item, and a fully qualified call into one of those crates with no `use` of it in the file is one finding per call; test items are skipped. It is an inventory, not a defect: protocols mandate MD5 and SHA-1 in places, so the finding asks for a waiver that names the protocol. Reported and never gating. Not built: the loader check that rejects a weak-algorithm waiver without a reason; algorithms reached through a wrapper or a non-Rust language.

## 0.18.0 - 2026-10-31 (proposed, Breaking: a new default-on rule)

**SEC-004 parts a and b are built: a literal key and TLS verification switched off** (ROADMAP R3, family 1, PM task 2026-10-31; plan `2026-10-24-security-crypto-rules.md` section 8 step 2). A new language-neutral-module rule, default on in `portfolio` and `extended`, reported and never gating. Every tracked Rust file outside vendored, fixture and development directories is parsed with `syn`, and test items are skipped. **4a (High):** `from_secret`, `new_from_slice`, `Key::from_slice`, `hmac::Key::new` or `UnboundKey::new` given a non-empty string or byte literal, or a local bound to one in the same function. **4b (High):** `danger_accept_invalid_certs` or `danger_accept_invalid_hostnames` with anything but the literal `false`, and rustls `.dangerous()`; a configuration pass-through and `.dangerous()` (which installs any custom verifier, strict or not) are Medium confidence and say to check. One finding per site. Exact on API names, which is why it is default-on under the ruling of 2026-10-25 (item 4: exact syntax, few findings, a seeded fixture both ways). Not judged: weak algorithms (4c), AEAD without associated data (4d), non-constant-time comparison (4e), keys from `concat!`, a `const` or a helper, a custom verifier, other languages. **Measured:** the rule finds the shape of the family's incident in a portfolio project; findings in portfolio projects go to their lanes privately, and no site, file or line is named here until the fixes ship. A portfolio-wide false-finding count was not complete when this entry was written.

## 0.17.7 - 2026-10-31 (proposed)

**Docs only: the performance design (`docs/superpowers/plans/2026-10-23-performance-rules.md`) now states the 2026-10-25 rulings** (ROADMAP R1 and D2; PM task of 2026-10-31). Default-on: PRF-020, PRF-009, PRF-019, PRF-011, PRF-015. Opt-in with positions: PRF-014, PRF-013, PRF-010, PRF-017, PRF-012; PRF-016 and PRF-018 only under `[perf] hot_paths`. The written bar is 70% of a 30-finding sample, not 80%; the marker is the comment `// coderipper: hot`; the first 4-of-12 sample is marked superseded. No code changed.

## 0.17.6 - 2026-10-31 (proposed)

**EFX-003 is built: environment variables are read in one configuration module, and it is OPT-IN** (M13; lane pick; PM ruling 2026-10-31: the first measurement's false-finding rate was "many", so it is not default-on). The rule runs when named (`coderipper check EFX-003`), and in no profile on its own; it is claimed and proven by its fixtures like the other neutral rules. A new `opt_in_rule_ids()` in the neutral module lists such rules, and the profiles leave them out unless the id is named. Tracked source files in Rust, Python, JavaScript and TypeScript, Go, Java, Kotlin, Scala, Ruby, C# and PHP; a repository whose **named** reads are in three or more files gets one Low finding naming them (the three is **chosen, not measured**, and does not separate the noise). Not counted: forwarding the whole environment (`env::vars()`, `os.environ.copy()`, `dict(os.environ, ..)`), platform variables (`PATH`, `HOME`, `USERNAME`, `LOCALAPPDATA`, `XDG_*`, `CI`, `CARGO_MANIFEST_DIR`, ...), a read inside a string literal or a Python docstring, development tooling (`tools`, `scripts`, `probe`, `spikes`, `xtask`, `docs`, `e2e`, `examples`, `.github`, `*.config.*`, `build.rs`) and test code. Not Breaking: no profile runs it, so no existing run gains a finding.

## 0.17.5 - 2026-10-31 (proposed)

Docs only: `docs/CONSUMER-CHANGES-0.15-TO-0.17.md`, what 0.15.1 to 0.17.4 changed for a consumer of the published 0.15.0 (rules, exit codes, output, migration), for a publish decision. No change to the binary; the number is a proposal, the PM allocates at gate.

## 0.17.4 - 2026-10-31 (proposed)

Docs only: ROADMAP row F6 is parked as likely stale (seen on 0.9.6, not on 0.10.0). No change to the binary; the number is a proposal, the PM allocates at gate.

## 0.17.3 - 2026-10-31 (proposed)

**A failed link now says what the linker could not do** (roadmap F6, step 1). The cause of a broken build carried the first note of rustc's `linking with `cc` failed` error, which is the whole `"cc" ...` command line, so the 400-character cut hid the linker's own words. A link failure now carries the note that names the missing library or symbol (`cannot find -l...`, `undefined reference`, `LNK1...`), and no diagnostic carries a command-line note when another exists. Message text only; not Breaking. Test: `a_failed_link_carries_the_linkers_words_not_the_command_line`. The number is a proposal, the PM allocates at gate.

## 0.17.2 - 2026-10-31 (proposed)

Docs only: ROADMAP row F6 (a member that cannot link fails the whole sweep, from the cpufish finding). No change to the binary; the number is a proposal, the PM allocates at gate.

## 0.17.1 - 2026-10-30 (proposed)

**RDB-008 false positives fixed** (the two the PM asked about after the 0.17.0 measurement; 5 of 74 first-hit lines were wrong, ~7%). A comment marker inside a single-line string literal (`"`, and `'` or a backtick where the language has them; a Rust lifetime and a char literal are handled) is no longer a comment, and `TODO [name]` counts as an owner like `TODO(name)`. Only removes findings, so not Breaking. A string that spans lines is still not tracked. Tests: two new unit tests. The number is a proposal, the PM allocates at gate.

## 0.17.0 - 2026-10-30 (proposed) - BREAKING

**RDB-008 first part is built: a `TODO` or `FIXME` in a source comment names an owner or a ticket** (M13; lane pick, no config needed). A new language-neutral rule, default on in `portfolio` and `extended`, experimental in the catalog and so reported, never gating (**Breaking** by the default-on rule: a repository with a bare to-do gains a finding). Tracked source files by extension (C-like `//` and `/* */`, hash and dash comments) outside the usual fixture and vendored directories; a to-do is owned by `TODO(name)`, `@name`, an issue reference (`#123`, `PROJ-123`) or a link on its line. Low, one finding per file. Not judged: the rule's second half (commented-out code), an owner on another line, prose files. A comment marker inside a string literal is read as a comment (known false positive). **Measured** (PM ruling 2026-10-30) on the 66 primary checkouts under C:\Projects (working-tree HEAD, not origin/main): 56 with no finding; 10 with findings, 76 files and 117 bare comments in all (cutlass 72, fuel 26, wasm-sandbox 6, lightbulb 4, vulkane 4, auth-framework 1 plus two copies, fam 1, auto-discovery 1). Of 16 hit lines read, 14 were real and 2 were a marker inside a string literal (both vulkane); the other ~100 were not read.

## 0.16.1 - 2026-10-30 (proposed)

Docs only: ROADMAP row E1 (cached symbol index) is marked deferred until E2 exists, with the reason (the C7 design rule). No change to the binary; the number is a proposal, the PM allocates at gate.

## 0.16.0 - 2026-10-30 (proposed)

**Breaking: `reachability` and `unused-return-values` findings carry a qualified `subject`** (roadmap E5), as `unused-parameters` already did: the item's inline modules, impl type and enclosing functions, then its name (`S::new`, `m::S::method`). Two same-named methods in one file no longer share an allowlist entry. A top-level item keeps its bare name. **To migrate:** an `[[allow]]` `symbol` or a `[reachability] public_api` `symbol` naming a method, field or variant must now be the qualified name; an entry that no longer matches is reported as stale, so it cannot go quiet. A line with two same-named candidates, or a file `syn` cannot parse, keeps the bare name. Tests: `qualify` unit tests and one for the unused-return-values tags. The number is a proposal, the PM allocates at gate.

## 0.15.9 - 2026-10-30 (proposed)

**The dotless `/etc/coderipper/coderipper.toml` is read** (roadmap F4, rest), before `/etc/coderipper/.coderipper.toml`, so a system file there may be spelled either way (both are read; the dotted one is the stronger). Unix only; the other places keep the one dotted name. Not Breaking: a machine without the new file is unchanged. Test: the search-order unit test. The number is a proposal, the PM allocates at gate.

## 0.15.8 - 2026-10-30 (proposed)

Docs only: ROADMAP row F1 is marked built (0.15.3 to 0.15.6 all merged). No change to the binary; the number is a proposal, the PM allocates at gate.

## 0.15.7 - 2026-10-30 (proposed)

**`max_runtime_minutes` is enforced** (roadmap F4, first part). When a `[limits]` file or `CODERIPPER_MAX_RUNTIME_MINUTES` sets the ceiling, a watchdog thread started after the configuration is read ends the process at that many minutes with `coderipper: stopped: the run passed max_runtime_minutes = N (from SOURCE); part of the audit did not happen` and exit 3 (a check could not run), so a run that hit the ceiling can never read as clean. Before this the ceiling was only reported. Child processes already spawned (cargo, a tool) are not killed by the watchdog and may outlive it. Not Breaking: without the ceiling nothing changes, and the 30-minute value in the docs is a suggestion, not a default. Test: a unit test that the watchdog fires after its delay; the end-to-end stop at real minutes was NOT run. 0.15.6 is #189's proposed number; the PM allocates at gate.

## 0.15.6 - 2026-10-30 (proposed)

**`--message-format short`** (roadmap F1, last slice): one line per finding, `file:line: severity: summary [check id]`, with the place first so an editor can jump to it (a finding with no place leads with its package). Stdout carries nothing else (no waivers, coverage or summary); errors and notes stay on stderr. Also a value for the `message-format` configuration key. `human` and `json` are unchanged.

## 0.15.5 - 2026-10-30 (proposed)

**`cargo coderipper --sweep` and `--check <id>` as flags** (roadmap F1, third slice): the cargo subcommand takes the modes as flags, as cargo spells its own. `--sweep` runs the sweep, `--check <id>` (or `--check=<id>`) runs exactly one check; both together, or `--check` with no id, is a usage error (exit 2); nothing after `--` is read as a flag. The explicit subcommands (`sweep`, `check <id>`) work as before, and the `coderipper` binary is unchanged.

## 0.15.4 - 2026-10-30 (proposed)

**`-p/--package <name>`** (roadmap F1, second slice): as `cargo -p`, checks only the workspace member with that package name (repeatable; implies `--workspace`, conflicts with it). The checks that judge the repository as a whole do not run (a note says so), a name that is no member is an error that lists the members, and `[[skip_member]]` still applies to a named member. Library: `CheckContext::packages(..)`, a new field on a `#[non_exhaustive]` struct.

## 0.15.3 - 2026-10-30 (proposed)

**`--manifest-path <Cargo.toml>`** (roadmap F1, first slice): names the project to check as `cargo --manifest-path` does, in place of `--project` (the directory that holds the file). It conflicts with `--project` and `--scope`, and a path whose file name is not `Cargo.toml` is a usage error (exit 2). `-p/--package`, `--sweep`, `--check <id>` as flags and the `short` message format remain open.

## 0.15.2 - 2026-10-30 (proposed)

**`--min-coverage <pct>`: an opt-in floor on COVERAGE** (roadmap M3; PM task 2026-10-30, option A: the spec's section 6 and Q7 wording; a floor on the share of rules passed would duplicate `--deny`). With it, the run exits 1 when the covered percentage (covered / rules in the catalog) of any language it reports is below `pct`, names each such language on stderr (`coderipper: coverage below the floor: ...`), and turns the coverage report on. A language found in the repository that no module checks is measured by the language-neutral rules alone (**measured** with this build on a Rust crate with one `.ts` file: rust 11.8%, typescript 8.6%); a run that reported no language at all fails the floor explicitly, never silently. It never lowers a worse code (3 over 1 over 0). `pct` outside 0 to 100 is a usage error (exit 2). **Not Breaking:** without the flag nothing changes, so no existing caller's exit code moves; the new flag only adds a way to exit 1. The ROADMAP row now says coverage, so it cannot be read as the rules-passed floor again. Tests: `tests/coverage_cli.rs` (floor 0 passes, 100 fails naming rust, a floor of 10 fails the TypeScript package (the percentages move with the tools installed, 5.9% and 8.6% were both seen, so the test only asserts that it is named), a finding keeps exit 1, bad values exit 2) and unit tests of the floor decision. Run on Windows only; CI covers Linux and macOS.

## 0.15.1 - 2026-10-30 (proposed)

**`restored_files_get_a_new_mtime_and_files_nothing_touched_keep_theirs` no longer races the filesystem clock** (PM task 2026-10-30; it failed once on ubuntu-latest in CI run 41019953681 at the "stamped AFTER the build ended" assertion: Linux stamps mtimes from a coarse clock that can lag `SystemTime::now()`). The test now pins every file to an explicit past time, refreshes git's index, and compares the restored file with the rewrite's own stamp. Test-only: no change to the binary or the library. Run 5 times on Windows only; Linux is checked by CI, not by me. The 50 ms sleep that 0.15.0 carried is superseded.

## 0.15.0 - 2026-10-30 (proposed) - BREAKING

**`security-support-statement` (a released project's `SECURITY.md` promises no support period and claims no support for an old line) is built** (PM task 2026-10-30), and this repository gets a `SECURITY.md` whose "Supported versions" section is the PM's text word for word (`C:\Projects\.lane-state\support-text.md`; diffed identical). A new language-neutral rule, default on in `portfolio` and `extended`, experimental in the catalog and so reported, never gating (**Breaking** by the default-on rule: a repository with such a file gains a finding). For a repository whose root manifest declares a publishable version (the `patent-sweep-record` test) and that tracks a `SECURITY.md` (root, `.github/` or `docs/`) with a section headed "supported versions": Medium for a table row marked with a check mark for a line older than the manifest's, or a second marked row; Medium for a support period, a number (digits, or one to twelve, eighteen or twenty-four as words) followed by month(s) or year(s). Not judged: a repository with no `SECURITY.md` or no such section, a promise worded without a number, whether the statement is true.

## 0.14.1 - 2026-10-30 (proposed)

**`portfolio.yml`: a full disk and a tool that would not install are named, and the disk is made roomier first** (PM task 2026-10-30; synapse#290, run 41007729285, which called the workflow at 30e012b: three workspace members failed to build with "failed to write", the gitleaks download failed with `No space left on device`, SEC-002 never ran, and the job ended `Process completed with exit code 3` with the cause one line in thousands). On a GitHub-hosted Linux runner, before the checkout: the toolchains the image ships and this job never uses (`/usr/share/dotnet`, the Android SDK, GHC, CodeQL, Boost, Swift) and the Docker image cache are removed, the space freed is logged, and the job fails with `disk: only N GB free ...` if `MIN_FREE_GB` (8, **chosen, not measured**) is not met; the same floor is checked again before the sweep, after the install and cache restores. The sweep step now keeps the secrets scan's exit code apart, turns each `check error: ... failed to run` line (the first ten) and each tool-install failure (`tool_install_failed`, `tool_missing`, `checksum_mismatch`, `download_failed`, `consent_not_given`, ...) into an `::error::` annotation naming the cause, and fails the job when one was printed even if the exit code was 0. Before this the job already failed on that run (exit 3), but the guard looked only for `note: ... not run:` lines, and a failed install is a `check error:` line. Tests `tests/portfolio_workflow.rs` pin the steps and their order. **Callers pick this up only by moving their workflow SHA.** No change to the CodeRipper binary or `CODERIPPER_VERSION`. **Positive controls, run on `ubuntu-latest` from scratch branches of this repository that called this workflow as `uses: ./...` (the branches are deleted):** (1) a seeded fake secret: the first seed (`api_key = "a50aa64a..."`, entropy 3.418) was NOT caught, run 41011084402 green, because it is below gitleaks' generic-rule entropy floor of 3.5, so that control was invalid and says nothing about the workflow; a re-seed of entropy 4.9 was caught, two `generic-api-key` findings at `scratch-seeded-secret.txt:1` and `:2`, run 41011655133 red; (2) a 1 MB tmpfs mounted over `$RUNNER_TEMP/tools` before the sweep, so the gitleaks download hits a real `No space left on device`: run 41011088468 red, with annotations `SEC-002 failed to run (tool_missing): tool_install_failed: gitleaks 8.30.1: No space left on device ...` and `a tool the secrets scan needs was not installed: ...`; (3) `MIN_FREE_GB` set to 9999: run 41011093690 red in the first steps with `disk: only 113 GB free on / after removing the unused toolchains; the job needs at least 9999 GB ...`. **Measured on that image:** the cleanup freed 27 GB (about 86 GB free before, 113 GB after). The failing synapse run has no `df` numbers (it ran the older workflow), so how much its sweep used is NOT known; the "Disk use after the sweep" step will show it on the next run, and if a big workspace uses most of 86 GB the cleanup is margin, not a cure.

## 0.14.0 - 2026-10-30 (proposed) - BREAKING

**`OPS-012` now judges the declared-feature conventions** (PM task 2026-10-29, ROADMAP M16). A convention is judged only for a feature the binary itself offers, from its source and manifest (`syn`): (1) `--yes`, `--quiet` or `--verbose` matched in an argument loop, or a clap field with `long` and no `short`, while the short form (`-y`, `-q`, `-v`) is named nowhere in the file; (2) a file that calls `stdin()` and opens files, in a package where nothing treats `"-"` as standard input and `clio` is not a dependency (Low confidence); (3) a manifest naming a colour crate that reads no `NO_COLOR` by default (`owo-colors` without `supports-colors`, `yansi`, `nu-ansi-term`; read from their sources: `colored`, `console`, `crossterm` and `anstream` read it themselves and `termcolor` does under `ColorChoice::Auto`, so none of those is judged) with no source of the package naming `NO_COLOR`, and `var_os("NO_COLOR").is_some()` (or `is_none`, `is_ok`, `is_err`), which counts an empty value when the convention counts it only when set and non-empty; (4) a `loop` in `main` with no `break` or `return`, or a `TcpListener`/`UnixListener::bind` or `axum::serve`, in a package whose sources never mention `ctrlc`, `ctrl_c`, `signal`, `SIGINT`, `SIGTERM` or `SetConsoleCtrlHandler` (Low confidence). **Breaking** by the default-on rule (the same finding id gains cases, so a repository can gain findings). Still experimental in the catalog: reported, never gating. Not judged: another language, a flag handed to a child process, a handler or `-` named only in another package, and any dynamic probe (the binary is not run).

## 0.13.0 - 2026-10-29 (proposed) - BREAKING

**`OPS-012` (a command-line tool follows the platform's conventions) is built** (PM task 2026-10-29, ROADMAP M15, the static half of the OPS-011 follow-up). A Rust rule in the language-neutral module, default on in `portfolio` and `extended` (**Breaking** by the default-on rule: a project that does these gains findings), experimental in the catalog and so reported, never gating. From the source of each binary (`main.rs`, `src/bin/`; `syn`): a fixed `nano`/`vim`/`vi`/`nvim`/`emacs`/`pico`/`notepad` started in a file that never names `EDITOR` or `VISUAL`; a `.join(".name")` on the home directory in a file that never names XDG, `APPDATA`, `config_dir` or a directories crate (the advice is per platform: `%APPDATA%` on Windows, XDG on Linux only); `env::args` with two or more flags named in a package whose `Cargo.toml` names no argument parser; `-v` printing the version or `-V` setting verbosity (match arms and clap `short`). Low severity, Medium confidence. Not judged: other languages, an editor or parser named in another file, `format!`-built paths, and the declared-feature checks (M16).

## 0.12.1 - 2026-10-29 (proposed)

**`[[cli_waiver]]` (PM task 2026-10-29, first user agentlife's `lane-restart`):** a repository waives named `OPS-011` probes for one binary (`bin`, `probes`, a required non-blank `reason`); the run prints `waived: ... <reason>`, the other probes are still judged, an entry without a reason or with an unknown probe is a configuration error, and a stale one is noted. The rule stays default-on.

## 0.12.0 - 2026-10-29 (proposed) - BREAKING

**`OPS-011` (a binary answers `--version`, `--help` and a bad flag, and does nothing else) is built** (CireSnave 2026-10-29: *"Get that CodeRipper rule in place."*; the case was `synapsed --version` starting the daemon and failing on a store path instead of printing a version). A Rust rule, default on in `extended` and `portfolio` (**Breaking** by the default-on rule: a project whose binaries do not meet the standard gains findings), experimental in the catalog and so reported, never gating. It builds the package's binaries from the committed tree (`cargo build --bins`, the build cache and the result cache apply) and runs each through `--version`, `-V`, `--help`, `-h` and an unknown flag, each in a fresh temporary directory with an empty environment (only `PATH` and the Windows system variables; `HOME`, `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, the `XDG_*` roots and the temp directory point into the sandbox) and a 10-second timeout. It expects: exit 0 and a version line containing the manifest version; usage on stdout and exit 0 for help; exit 2 for the unknown flag with the message on stderr and stdout empty; no ANSI escape sequence in any output (it is a pipe); no panic; and nothing created, changed or removed anywhere in the sandbox. A timeout (retried once) makes the finding Medium, any other failure Low. One finding per binary, subject = the binary's name, so an allowlist entry with a reason covers a binary that cannot answer. **Not checked, and said so:** `package.json` `bin` entries and Python console scripts; a missing-file argument; `$EDITOR`, config dotfiles in the home root, hand-rolled argument loops, `-v`/`-V` swapped, stdin `-`, `-y`/`-q`/`-v`, `NO_COLOR` and Ctrl-C (queued as ROADMAP M15 and M16). **Not in `classic`** unless named by id (its output is a contract). This is the first rule that runs the built binaries, not only the build scripts (`executes_project_code`; ROADMAP M4's `--untrusted` will refuse it). Proven by `conformance/OPS-011` (seeded defect: a state file written on every start) and by unit tests with one failing program per assertion.12 addendum).

## 0.11.0 - 2026-10-26 (proposed) - BREAKING

**`API-001` (breaking public changes since the last release) is run by cargo-semver-checks** (decision 285 M8: *"many checks are too valuable to delay, so if others haven't built them, we need to sooner rather than later"*). **Breaking** by the default-on rule (ROADMAP "Default-on policy" item 6, before 1.0 the second number): a Rust library that removes or changes a public item without the version bump the change needs now has a High finding when the tool is installed (`coderipper tools install cargo-semver-checks --install-tools`, a pinned, hash-verified standalone build for Windows, Linux and macOS, x86_64 and aarch64 except Windows arm); without it the rule is a reported gap and changes no exit code. The baseline is the newest release tag below `HEAD`, else the merge-base with the default branch; no tag, no default branch or no library target is a gap, never clean. The tool builds both sides (so build scripts and procedural macros run, and cargo may download dependencies); it runs with its target directory in a scratch directory, so nothing is written into the project. A report that cannot be read is an error. Findings are at the place the item was in the baseline. Real-tool tests (`tests/delegated_semver.rs`) and conformance fixtures (`conformance/API-001`).

**`API-007` (database migrations are safe step by step) is run by squawk** (decision 285 M8, the second of the "build now" list; also **Breaking** by the same policy). With squawk installed (`coderipper tools install squawk --install-tools`, a pinned, hash-verified single-file build for Windows x86_64, Linux and macOS, x86_64 and aarch64) it reads the tracked PostgreSQL migrations (a `.sql` file in a `migrations`/`migrate` directory or named like a versioned migration) and reports the changes that take a table offline or lose data: a dropped column or table (High), a changed column type, a rename, a `NOT NULL` column without a default (High), a constraint added without `NOT VALID`, an index built without `CONCURRENTLY` (Medium). squawk's style advice is excluded; a statement it cannot parse makes a clean result a gap; the repository's `.squawk.toml` is not read, but a `-- squawk-ignore` comment is honoured by the tool and every finding says how many exist. Without the tool the rule is a reported gap. Real-tool tests (`tests/delegated_squawk.rs`) and fixtures (`conformance/API-007`).

**`CON-006` (no lock-order cycles) is built** (decision 285 M8, the third of the "build now" list; default on, **Breaking** with the others). A native Rust rule, from the source alone (`syn`): it reports two functions that take the same locks in opposite orders by direct nesting, and a lock taken while it is held, at High severity and **Low confidence** (a possible deadlock). Locks are named by `self.field`, `self.a.b`, `self.shards[i]` or a `static`; guard lifetimes follow Rust's rules (a `let`-bound guard to the end of its block or `drop`, a temporary to the end of its statement, a plain `if` condition before the body). **Precision, honestly:** run over the default branch (the GitHub tarball, i.e. `origin/main`) of the 38 portfolio repositories that have Rust source: **2 findings in 2 repositories**, one a certain self-deadlock (`wasm-sandbox`: an `if let` scrutinee guard held while the body takes the same `Mutex`; issue filed) and one borderline (`lsp-bridge`: three tokio `RwLock`s read in different orders; a deadlock needs a pending writer; issue filed), none clearly false. A first run read local checkouts and reported a third site in `auth-framework` that exists only on `release/0.4.x` (real there, already reworked on main): a lesson, not a result. Too few findings to state a rate; it ships on because CireSnave's rule is default-on unless a rule produces many false positives. A lock reached through a call, a local variable or a parameter is not seen, so a pass is evidence about direct nesting only.

## 0.10.3 - 2026-10-26 (proposed)

**`--scope FILE`: one command over several repositories** (audit row C7, slice 2; CireSnave, 2026-10-25: *"CodeRipper was designed to work across multiple projects at once right from the start... Lets keep cross-repo abilities."*). `coderipper sweep --scope portfolio.list` (also `fast` and `check ID`) runs the command over each repository the file lists, one path per line (`#` comments, blank lines, relative paths read from the file's directory), each under its own `.coderipper.toml`. Output is grouped by repository (a marker line before each; `coderipper-scope` and `coderipper-scope-summary` lines in JSON), a repository that cannot be read is reported and the others still run, and the exit code is the worst (3 over 1 over 0). A list that names nothing, an unreadable list and `--scope` with `--project` are usage errors. **Not breaking** (a new option). With the result cache (0.9.54) an unchanged portfolio is mostly reused.

## 0.10.2 - 2026-10-26 (proposed)

**A result cache for the checks that build the project** (audit row C7, the "incremental cache" CireSnave's 2026-10-25 ruling and the PM's 2026-10-15 ruling name as the lever). `reachability`, `unused-return-values` and `unused-parameters` analyse the committed tree, so a second run over the same tree, toolchain, features and build environment now reads the stored result instead of building (this repository's `reachability`: 48 s, then 1 s). Correctness never depends on it: only a verdict is stored (never an error or a gap), a damaged or missing entry runs the check, and a run that reused or computed results through the store ends with one stderr line (`coderipper: result cache - N reused (same committed tree), M computed`); it is not a note on the result, so a clean run prints what it always did. Off alone with `CODERIPPER_RESULT_CACHE=off`; off with the build cache (`CODERIPPER_CACHE=off`), which is also the default for a library user. Key and limits in the README. **Not breaking** (no output changes except that stderr line). Also `Cargo.lock`: zip 9.1.1 to 9.1.2 (`dependency-freshness` reports a locked crate that is behind, and the repository sweep fails on it). **Design rules**: the key stays the whole committed tree plus toolchain plus options, never a per-file, per-snippet or per-function hash; a partly changed tree reuses nothing; the store is local only. The member-level key and `--scope` follow.

## 0.10.1 - 2026-10-26 (proposed)

**CI: `portfolio.yml` installs 0.10.0** (`CODERIPPER_VERSION` 0.9.37 to 0.10.0, now on crates.io). The shared portfolio check of every repository that pins this workflow therefore runs the 0.10 rules, including the new `patent-sweep-record` (advisory) and `SEC-009` (a gap until checkov is installed). Callers pick it up by moving their workflow SHA to the merge commit. No code changes.

## 0.10.0 - 2026-10-26 (proposed) - BREAKING

**Breaking** (before 1.0 the second number is the major): two rules are new and **on by default**, so a project that was clean under 0.9.x can have a finding it did not have (ROADMAP "Default-on policy", item 6).

- **`SEC-009` (least privilege in infrastructure definitions) is run by checkov** (0.9.51). It runs when checkov is installed (`coderipper tools install checkov --install-tools`, a pinned, hash-verified standalone build, no Python needed); without it the rule is a reported gap and changes no exit code. It then reports wildcard and administrator grants and elevated container privileges in tracked Terraform, Dockerfile, Kubernetes, CloudFormation, ARM, Bicep and Serverless files. Checkov has no Apple-silicon build, so there the rule is always a gap.
- **`patent-sweep-record`** (0.9.53): a repository whose root `Cargo.toml` or `package.json` declares a publishable version and that has no `docs/PATENT-SWEEP.md` naming a version in its version line, with headings for ideas, queries and hits and no hit marked `unread`, is reported at Medium. Advisory (not a `--profile portfolio` blocking floor). Opt out with an `[[allow]]` entry and a reason, or `publish = false` / `"private": true`.

Also since 0.9.46, not breaking: `version-and-changelog` accepts a list item (`- 0.6.0-rc1 -- text`) as a changelog entry (0.9.48); `Cargo.lock` zip 9.1.1; the decision-285 rulings are recorded in `docs/` and `ROADMAP.md`; CodeRipper's own patent sweep is `docs/PATENT-SWEEP.md`. Before that, in 0.9.44, every run reports the share of rules that passed (a line on stdout in the extended profile, on stderr under `classic`; `rules_ran`, `rules_passed` and `rules_passed_percent` in the JSON summary): a script that parses the last line of stdout should look for the summary line instead.

## 0.9.53 - 2026-10-25 (proposed)

**`patent-sweep-record`: a release needs a patent sweep on record** (CireSnave, 2026-10-25: *"Ensure a patent sweep has been done of every one of our projects before release."*). A new language-neutral rule, default on, Medium: a repository whose root `Cargo.toml` or `package.json` declares a version that could be published and that tracks no `docs/PATENT-SWEEP.md`, or whose record is not a sweep (no heading for ideas, queries and hits), has a hit with the verdict `unread`, or names no version in the manifest's version line, is reported: a file that exists is not a sweep, and an unread hit is not clear. `publish = false` and `"private": true` are not judged; a project that will never be released opts out with an `[[allow]]` entry and a reason, which stays visible. **Breaking** for a consumer who upgrades (a default-on rule can add a finding to a clean project; before 1.0 that is the second number, but this rule is advisory and not in the `portfolio` blocking floor, which the PM sets). This repository has its own sweep on record (`docs/PATENT-SWEEP.md`).

## 0.9.52 - 2026-10-25 (proposed)

**Docs only.** No behaviour changes.

## 0.9.51 - 2026-10-25 (proposed)

**`SEC-009` is run by checkov** (audit row M7, CireSnave's ruling of 2026-10-25 that a good tool is supported whatever language it is written in). The pinned standalone checkov 3.3.30 build (no Python) is installed with `coderipper tools install checkov --install-tools` and run offline over the project's tracked Terraform, Dockerfile, Kubernetes, CloudFormation, ARM, Bicep and Serverless files, restricted to 37 checks that are the rule's wording (wildcard and administrator grants, privilege escalation, privileged containers, shared host namespaces, added capabilities, root containers). A `checkov:skip` comment is not honoured and the finding says so; an unparsed file or a project with no definition is a gap, never clean. Adds `checkov` to `tools.lock` (three platforms) and the rule to the extended profile; the README no longer says the rule is declined. The isolated Python-environment installer for tools with no binary stays on the roadmap.

## 0.9.50 - 2026-10-25 (proposed)

**Docs: decision 285 recorded** (CireSnave's rulings of 2026-10-25 on the sixteen audit calls). New: `docs/superpowers/plans/2026-10-25-decision-285-rulings.md` (the 70% default-on threshold and the performance rules' positions, the valuable-and-unbuilt checks, the provenance record schema, the dashboard stack options, the cross-repository and result-cache plan) and `docs/hosted-service/sandbox-hardening-gate.md` (the checklist CireSnave approves before any submitted repository is built). The terms of service are marked approved; H3 and H8 are recorded in the hosted-service plan; ROADMAP rows C7, M8, M12, H2 to H8, R1 to R3, T1 and T2 carry their rulings. Also `Cargo.lock`: zip 9.1.0 to 9.1.1 (the `dependency-freshness` rule reports a locked crate that is behind, and the repository sweep fails on it). No behaviour changes.

## 0.9.48 - 2026-10-25 (proposed)

**`version-and-changelog` accepts a list item as a changelog entry** (found by the auth-framework lane's portfolio run): a line such as `- 0.6.0-rc1 -- what changed` now names its version, as `## 0.6.0-rc1` and `[0.6.0-rc1]` already did; before, every version-bump PR to a repository whose changelog is a bullet list got "has no entry for Cargo.toml version X". The whole-token rule is unchanged (`0.6.0` is still not an entry for `0.6.0-rc1`, nor the reverse), and prose that merely mentions a version is still not an entry.

## 0.9.46 - 2026-10-25 (proposed)

**`patent-index-match`: a yarn or pnpm entry that is the repository's own code is not a registry package, and a bare `npm:` alias names its real package** (review of #164). A yarn Berry `name@workspace:`, `link:`, `file:`, `portal:`, `exec:`, tarball or git descriptor, and a pnpm key whose version is a path or an address, no longer match an index name as if they were the registry package of that name (`name@workspace:pkg` with `version: 0.0.0-use.local` was read as `name` at 0.0.0-use.local); `alias@npm:real` with no range reads as `real`. Red-first tests for both.

## 0.9.44 - 2026-10-25 (proposed)

**Every run reports the percentage of rules passed** (audit row M3, CireSnave's ruling of 2026-10-25). Of the rules that ran to a verdict, the share that found nothing: the human output ends with `rules passed: N of M that ran (P%)`; the JSON summary line gains `rules_ran`, `rules_passed` and `rules_passed_percent` (`null` when no rule ran), and the coverage line's `run` object gains `passed_percent`. Rules that did not apply or could not run are in neither count; coverage (how much of the catalogue CodeRipper can check) is a separate number, defined beside it in the README. Never changes the exit code. **Not breaking** (new keys only); the golden summary-key test is updated. `--min-coverage` stays on the roadmap.

## 0.9.43 - 2026-10-25 (proposed)

**`patent-index-match` reads `yarn.lock`, `pnpm-lock.yaml` and `gradle.lockfile`** (audit row C8). Yarn classic and Berry (an `npm:` alias names the real package), pnpm lockfile versions 5, 6 and 9 (`packages` only; `snapshots` repeats it), and Gradle's `group:artifact:version=configs` lines. Like the other lockfiles, a package only a lockfile names is graded one step below the index's action at low confidence, and a package a manifest declares is reported once, from the manifest. **`go.sum` is not read, on purpose:** the pinned index lists crates, PyPI, npm and Maven names only, so a Go lockfile could match nothing; the note says so rather than implying coverage.

## 0.9.42 - 2026-10-25 (proposed)

**Docs: hosted v1 runs with DOC-010 off and osv-scanner limited to the OSV host (CireSnave's H6 ruling); `buf` and `zizmor` re-verified for network and plugin use by reading the code.** No behaviour changes.

## 0.9.41 - 2026-10-25 (proposed)

**`ci-protection-presence`: a ruleset-only default branch is audited for force-push and deletion** (audit row C5, part). A branch that passes on its rulesets alone (no classic protection) now gets one `Medium` finding for each of `non_fast_forward` and `deletion` that no active rule for the branch (`rules/branches/<branch>`) provides, read on its own so one present does not hide the other missing. One more GET in that case. A branch with classic protection is audited from its classic settings as before. Still open in C5: required reviews and signed commits, required-check names matched against the workflows, non-default branches, non-GitHub forges, rate limits, and telling a taken-over fork from a plain one.

## 0.9.40 - 2026-10-25 (proposed)

**Docs only: the per-member footprint design records that part B is not needed.** Fuel's first hosted Linux run of the pinned portfolio job (fuel#499) used about 6 GB of a 145 GB root filesystem with 80 GB free, and a Windows measurement of the build cache for 45 members gave 3.8 GB; the "14 GB" runner was an assumption. Part A (`[[skip_member]]`, 0.9.35) stands. `docs/member-footprint-design.md` has the numbers and the condition for reopening.

## 0.9.39 - 2026-10-25 (proposed)

**`portfolio.yml` installs 0.9.37, and checks it did** (PM task, 2026-10-25; the change that follows each publish). `CODERIPPER_VERSION` moves from 0.9.24 to 0.9.37 (published and tagged, f26b741e), which brings `dependency-freshness`, `[[skip_member]]` and the licence-holder ruling to every caller that moves its SHA. New step: after the install, `coderipper --version` must equal `coderipper $CODERIPPER_VERSION` or the job fails and prints both (a caller once pinned a SHA that installed 0.9.20 while saying 0.9.24). A test keeps the step in the file.

## 0.9.38 - 2026-10-25 (proposed)

**`portfolio.yml` logs disk use** (PM task, 2026-10-25): two log-only steps, `df -h /` and `du -sm` of the build directory, `~/.cargo` and the binary cache, before the install and (`if: always()`) after the sweep. Fuel's portfolio job runs out of disk on a hosted runner and a Windows measurement of the sweep's build cache (3.8 GB for Fuel's 45 members) does not explain it; callers cannot add steps to a reusable workflow, so the numbers have to come from here. No behaviour change; callers pick it up by moving their SHA.

## 0.9.37 - 2026-10-25 (proposed)

**`licence`: a person as copyright holder is Info, not Medium** (PM task, 2026-10-25). CireSnave's standing ruling, relayed by the PM: *"All licenses/copyrights can name me"*. Both findings (a licence file, and source-file headers) keep their text but are Info and say it is a standing ruling, not a defect. The "no licence file" High, the manifest mismatch and the missing-SPDX Medium are unchanged. Checks that deny at Medium no longer fail on a holder line.

## 0.9.36 - 2026-10-25 (proposed)

**Scheduled audits** (audit row C6, part): `.github/workflows/scheduled-audits.yml` runs `dependency-freshness`, SUP-002, SEC-006 and DOC-010 daily and on dispatch, built from this repository's source, and fails when a rule did not run. Each passes locally at 07ff52e. The portfolio-wide schedule in `portfolio.yml` waits for a published release with `dependency-freshness` (0.9.28 or later); npm, pip, Maven and Gradle lockfiles stay open.

## 0.9.35 - 2026-10-25 (proposed)

**`[[skip_member]]`: a declared, reasoned skip of a workspace member** (PM task 2026-10-25; Fuel's portfolio job fails on members that need an SDK a hosted runner lacks). An entry in the repository's `.coderipper.toml` (`name`, `reason`, `owner`, optional `needs` = an executable that must be absent from `PATH`) keeps `--workspace` from building that member. Each run says `<member>: not judged (declared skip): <reason> (owner ...)` and counts it; it is not a failure. A `needs` tool that is present means the member is built. An entry naming no package is an `allowlist` finding. `WorkspaceRun` gains `members_skipped` (the struct is `#[non_exhaustive]`). The build-cache bound (design part B) is not in this change. Design: `docs/member-footprint-design.md`.

## 0.9.34 - 2026-10-25 (proposed)

**Docs only: design for the per-member footprint limit** (PM task, 2026-10-25; Fuel's portfolio job overflows a hosted runner and fails on members that need an SDK). `docs/member-footprint-design.md`: a declared, reasoned `[[skip_member]]` entry that reports a member "not judged" without failing the job, and a build cache bounded during a run. No code changed. 0.9.33 is proposed by #156; the PM allocates the number.

## 0.9.32 - 2026-10-25 (proposed)

**Docs only: audit row D3 closed.** The `reachability/mod.rs` limitation note said a `--project` nested in a larger repo analyzes the enclosing root; it analyzes the nested crate (diagnostic paths re-based from the workspace root), and a directory that is not a package's own is refused with the member names. Comment change only.

## 0.9.31 - 2026-10-25 (proposed)

**Tag every publish** (issue #94, "Tag the source"). `tools/release-tag.sh tag <version> --push` tags the commit a published version came from, read from the crate's `.cargo_vcs_info.json`; `check` fails when origin lacks the newest published version's tag, and `release-drift.yml` now runs it. `RELEASING.md` records the process. Tags `v0.9.20` and `v0.9.24` were created (annotated, pushed, read back). **No other version is tagged**: 27 of the 34 published versions carry no vcs info and 5 name a commit that is not in the repository, and a tag on a guess would be false.

## 0.9.30 - 2026-10-24 (proposed)

**Docs only: audit rows D1 and half of D3.** The eleven built rules (API-006, DOC-005, DOC-009, DOC-010, SEC-006, SUP-001, SUP-002, SUP-004, SUP-008, SUP-011, WSP-001) no longer read "no check yet" on their `docs/rules` pages; each row says native or delegated and what is checked, taken from the rule's `checked_today`. The README's `patent-index-match` row now says lockfiles and Gradle version catalogs are read (0.9.24) and names the four lockfile kinds that are not. Also D2: the stale status lines of the audit-host, multi-language and programme, three-faces and triage documents, the coverage doc's settings-audit row, and two supersession notes (performance, security). Still open: the `reachability/mod.rs` doc comment (a code change) and the provenance plan's data-file counts, which this lane could not re-verify.

## 0.9.29 - 2026-10-24 (proposed)

**Docs only: the spec-to-roadmap audit** (PM task, 2026-10-24). `ROADMAP.md` gains 53 rows for work that a spec, plan or README describes and the roadmap did not name (16 need a decision), each with its source, a status checked against the code, and what is read in full against in part. Three stale statements in `ROADMAP.md` are corrected (six native Rust checks, the unreproducible "96", `dependency-freshness` built). No code changed.

## 0.9.28 - 2026-10-24 (proposed)

**New check `dependency-freshness`** (coverage doc section 4, build order 6): is every package in `Cargo.lock` at the newest version the registry has? CireSnave's rule, CLAUDE.md 9: *"I want all of my projects' dependencies on their most recent versions at all times."*

- Reads `cargo update --dry-run --verbose` (never writes the lockfile): a package with a newer compatible version, and one a manifest requirement holds below a newer release, is one finding each. A dependency a workspace member declares is **Medium**, a transitive one **Low**. `Adding` lines are not staleness.
- Network tier (a sweep check), meant for a schedule: a PR would turn red the day any dependency published. A package that cannot move is waived with `[[allow]]` (`check = "dependency-freshness"`, `file = "Cargo.lock"`, `symbol` = the package name) and its reason.
- No `Cargo.lock` is one Info finding; a cargo failure, or output with no sign the dry run finished, is an error, never clean. Cargo only: npm, pip, Maven and Gradle lockfiles are not read.
- **`coderipper sweep` runs one more check**, so a sweep with `--deny info` now fails on any stale dependency. This repository's lockfile was brought current in the same change.
- Tests: `each_package_behind_is_one_finding_and_adding_is_not_staleness`, `a_fresh_lockfile_is_empty_and_a_cargo_failure_is_an_error`, `no_lockfile_is_an_info_finding_not_a_clean_run`, `updating_and_unchanged_behind_lines_are_read_and_the_rest_is_not`.

## 0.9.27 - 2026-10-24 (proposed)

**`ci-protection-presence` also audits repository settings** (coverage doc section 4, build order 5, the settings-audit extension).

- One **Medium** finding per setting that differs from CireSnave's (6.5; CLAUDE.md 3 and 4): `allow_squash_merge` must be on, `allow_merge_commit` and `allow_rebase_merge` off, `delete_branch_on_merge` on; and on a branch with classic protection `enforce_admins` must be **off** (admins keep a bypass, 2026-09-18), `allow_force_pushes` and `allow_deletions` off.
- A branch governed only by rulesets gets the repository-level audit alone (ruleset `non_fast_forward`/`deletion` rules are not read yet).
- **A fork is skipped** with one Info finding (6.5: forks he has not taken over are not his). A taken-over fork is not told apart.
- Reading needs admin on the repository: a reply without a field, or a failed `branches/<b>/protection` read, is an error, never clean. **A caller whose token lacks admin now gets an error from this check where it got a verdict before.** The portfolio sweep runs as the PM with admin; the repo's own CI already skips the rule.
- Tests: `each_setting_that_differs_is_its_own_finding_the_positive_control`, `the_portfolios_own_settings_are_clean_the_negative_control`, `admins_who_can_bypass_are_the_wanted_state_not_a_finding`, `merge_settings_a_token_cannot_see_are_an_error_never_clean`, `a_protection_reply_without_a_setting_is_an_error_and_a_failed_read_is_one_too`, `a_fork_is_not_audited_at_all`, `a_branch_governed_only_by_rulesets_gets_the_repository_audit_alone`.

## 0.9.26 - 2026-10-24 (proposed)

The `ci.yml` self-call is repinned to `portfolio.yml@ee9c3950`, the merge of 0.9.25, whose workflow installs 0.9.24 (the pin before it ran 0.9.20). No code change.

## 0.9.25 - 2026-10-24 (proposed)

**CI: `portfolio.yml` installs coderipper 0.9.24** (published 2026-10-24, read back from crates.io), so callers get `patent-index-match` on agent-safety-bed 1.4.0 and its lockfile and Gradle version catalog reading. No code change. Callers repin to the merge of this change.

## 0.9.24 - 2026-10-24 (proposed)

**`patent-index-match` reads lockfiles and Gradle version catalogs**, so a package no manifest declares (a transitive dependency) can match the index. Follow-up to the rule's "cannot see" list; 0.9.23 (the 1.4.0 index data) ships in the same release.

- Read: `Cargo.lock`, `package-lock.json` (lockfileVersion 1, 2 and 3), `poetry.lock`, `uv.lock`, `Pipfile.lock`, and `*.versions.toml` (`[libraries]` as `"g:a:v"`, `{ module }` or `{ group, name }`; read as a manifest, so a match there is graded like a declared dependency). Not read: `yarn.lock`, `pnpm-lock.yaml`, `go.sum`, `gradle.lockfile`.
- **A locked match is graded one step below the index's action and at low confidence** (High becomes Medium; Medium and Low become Low), because the repository may not choose a transitive package: a transitive `avoid` entry is a Medium finding and cannot fail the portfolio gate (floor High); a declared one still does. The summary says "locked package ... declared by no manifest read, so probably transitive". **This is a design choice** (agreed with the PM, 2026-10-24): the repository may not control a transitive package, so a lockfile alone does not carry the full grade. **A package that is both declared and locked grades as declared**: it is reported once, from the manifest, at the index's own action and medium confidence (a declared `avoid` is High and does fail the portfolio gate), and the lockfile entry adds nothing.
- A locked package that any manifest in the repository declares is reported once, from the manifest (at the declared grade, see above); one package in two lockfiles (or two versions) is one finding. The repository's own packages are not judged: a Cargo package with no `source`, a package-lock entry outside `node_modules/` or marked `link`, a uv package whose source is `virtual` or `editable`.
- The note now reads "N lockfile(s) read, M locked package(s) compared"; a repository with only lockfiles is no longer "not applicable". An unparseable lockfile is a note, as for manifests.
- Tests: `a_gradle_version_catalog_is_read_in_all_three_library_forms`, `a_locked_package_no_manifest_declares_is_one_step_lower_and_low_confidence`, `a_package_a_manifest_declares_is_reported_once_from_the_manifest`, `the_projects_own_packages_in_a_lockfile_are_not_judged`, `package_lock_v3_v1_and_pipfile_lock_are_read`, `an_unparseable_lockfile_is_a_note_not_a_clean_run`.

## 0.9.23 - 2026-10-24 (proposed)

**`patent-index-match` reads agent-safety-bed 1.4.0** (was 1.2.0; upstream commit `3074b3c`, `data/patent-tiers.PIN` records version, commit and sha256, and the data, `LICENSE` and `NOTICE` are copied from that commit unchanged: upstream's copyright line now reads "Thinker's Journal" where our 1.2.0 copy said "Eric Evans").

- **What changes in findings:** the same 66 entries and the same package names (74 names, 18 entries with none), but 1.4.0 re-graded the evidence behind each entry ("reported, not verified" where no patent database was searched), so the `action` of 28 entries moved: 29 entries are now `flag-for-review` (was 1), `allow` 13 (was 26), `allow-with-conditions` 14 (was 21), `separate-component` 7 (was 15), `avoid` still 3. A dependency that was silent (`allow`) or Low can now be Medium: e.g. `cadical`, `llama_cpp_2`, `stable-baselines3`, `pyro`, `swe-bench` are Medium. `avoid` (High) is unchanged: `gensim` and the other two. **The portfolio floor for the rule is High, so no caller's gate changes**; the extended profile reports more Medium findings.
- Tests: the two tests that named severities (`cargo_names_match_by_hyphen_underscore_and_by_package_rename`, `pyproject_pep621_optional_groups_and_poetry_are_read`) now expect the 1.4.0 grades; `the_pinned_index_matches_its_pin` checks the new sha256.

## 0.9.22 - 2026-10-24 (proposed)

The `ci.yml` self-call is repinned to `portfolio.yml@e40c8557`, the merge of 0.9.21, whose workflow installs 0.9.20 (the pin before it ran 0.9.6). No code change.

## 0.9.21 - 2026-10-24 (proposed)

**CI: `portfolio.yml` installs coderipper 0.9.20** (published 2026-10-24, read back from crates.io), the first release whose Rust checks do not need a target to link, so callers building with `DOCS_RS=1` (baracuda) stop failing with "linking with cc failed". Callers repin to the merge of this change.

## 0.9.20 - 2026-10-24 (proposed)

**Fix: the Rust checks no longer need the target to link.** `unused-return-values`, `unused-parameters` and `reachability` built with `cargo build --all-targets`, so with `DOCS_RS=1` a bin or example that needs a native part the skipped build script did not produce (baracuda's `kernels-sys` symbols) compiled but failed with "linking with cc failed", and the rules reported the crate as unbuildable (baracuda run 40098520475: 21 errors at 0.9.6, 4 at 0.9.14). They now run `cargo check` (same lints, no codegen, no link). Test: `a_target_that_cannot_link_does_not_break_the_analysis` (a bin calling an undefined extern symbol: red on `cargo build`, green on `cargo check`, and the lint is still reported). The cross-run staleness tests now look in `.rmeta` as well as `.rlib`, since `check` writes metadata only.

## 0.9.19 - 2026-10-24 (proposed)

Docs only: the provenance design (0.9.15) corrected after the files were opened and the coverage rule made strict, as the PM's routing and the fuel lane's question needed. **The 0.9.15 headline, "the portfolio keeps its data well", is withdrawn:** the first scan counted a record as covering a file if it sat in the same directory or merely mentioned the directory anywhere, so a record that names other files hid the files it does not name (the fuel lane was right that nothing sits next to `qwen3_0_6b_cpu_reference.json`). With the rule that a record covers a file only if it names the file or shares its stem: **42 of 75 data files and fixtures are not named by any provenance record** (24 in fuel, 6 in Humboldt, 3 in unisql, 2 in auth-framework, 1 in each of six more), 32 right on inspection, 5 unclear, 5 not; and 2 of the 33 that are named lack a content hash (0.9.15 said 4, then 3). Also: `vulkane/vulkan.jpeg` is a painted Vulcan, not the Khronos logo; `baracuda/assets/barracuda.png` is a photograph-grade image with no source; auth-framework's `test_private_key.pem` is described by its README. The incident conclusion stands: the one detector is the network licence check.

## 0.9.18 - 2026-10-24 (proposed)

**Fix (urgent): `portfolio.yml` installed a stale CodeRipper.** `CODERIPPER_VERSION` was 0.9.6 on `main` while 0.9.7 to 0.9.14 were published, so no workflow SHA could install `public_api_crates`, the ratchet wording, `--summary` or any later fix (Unpopped found it; the previous repin notice pointed at a SHA that installed 0.9.6). It is now **0.9.14**, the newest published release. **It cannot drift again unnoticed:** `tests/portfolio_version.rs` checks, always and offline, that the version is well formed and not ahead of `Cargo.toml` (it would not install), and, in the new scheduled `release-drift.yml` (daily, and on demand), that it **equals the newest non-yanked version crates.io lists**; a workflow behind the newest release fails with "every fix since is unreachable from CI; bump CODERIPPER_VERSION and repin the callers". Control: the drift that happened (0.9.6 against 0.9.14) fails, equal passes, ahead (unpublished) fails, a malformed version fails; the index reader ignores a yanked version. The comparison is with what is *published*, not with `Cargo.toml`, because a docs-only or workflow-only version is not published and the workflow must not name it. **Every caller must repin** to the SHA of this change's merge; after each future publish the workflow bump is the next change.

## 0.9.14 - 2026-10-24 (proposed)

Fix (commy reported the portfolio job red on `main`): the `lint-suppression` ratchet on a run of the default branch now says **`ratchet not applicable: HEAD is the merge-base ... (a run on the default branch)`**, not `ratchet not run: ...`. There is no branch to compare on `main`, so nothing failed to run; `portfolio.yml` fails a job on any "not run:" note, and only a text exception for this one note kept `main` green. A real gap (no base found, a base file that cannot be read or parsed) still says `ratchet not run`, and the job still fails on it. Tests: the note for each case, and `the_ratchet_on_the_default_branch_is_not_applicable_not_a_rule_that_did_not_run` (a repository whose `origin/main` is its own `main` says not applicable; the same repository on a branch that adds a suppression runs the ratchet and reports it).

**commy's red run has a second cause that no release fixes:** commy calls `portfolio.yml@c665210`, the 0.8.19-era workflow, whose guard predates the exception added in 0.8.22 (it fails on the default-branch note). A repository on that pin must repin to a `portfolio.yml` of 0.8.22 or later; the 0.9.14 wording makes the exception unnecessary for the next pin.
## 0.9.15 - 2026-10-24 (proposed)

Docs only: `docs/superpowers/plans/2026-10-24-provenance-rules.md`, the design and measurement for family 2 (provenance and licence of committed data and code), with CireSnave's standing rule as its premise and fuel's recorded Qwen-AWQ incident as its test. **The incident has exactly one detector, a check of the licence a record claims against the licence the source publishes (network, sweep tier)**: replayed on the pre-rewrite commit, the static rules are silent on it (the record existed, named a pinned revision, and claimed a compatible licence) except that the record carried no hash of the committed bytes. Six rules (SUP-014 to SUP-019) with precision notes; a census of the portfolio's 45 committed data files (*0.9.19 corrects both counts and withdraws the "well kept" reading: 42 of 75 data files are named by no provenance record, 2 of 33 named files lack a hash*), a sample of 21 of 42 branch-URL provenance comments (8 right), and a check that no real third-party copyright holder in a header is uncredited. Nothing is built; the scripts are kept under `provenance-prototype/` as `.txt`.

## 0.9.13 - 2026-10-24 (proposed)

Docs only: the re-sample of the unzeroized-secret rule (SEC-011) outside auth-framework, as the PM asked after 0.9.12. A fresh 30 drawn from 54 findings in 12 repositories is **14 of 30 where a reviewer would act (47%), 19 of 30 right (63%)**; the first sample's 83% was 22 parts auth-framework in 30. **Withdrawn:** 0.9.12's headline and plan said the rule clears the gate and ships default-on; it does not, and is opt-in until a matcher that drops the bare field name `token` clears a fresh 30 outside both samples. The retraction is made in the design document's headline, catalogue row, results table, section 6, plan and open points, and in the 0.9.12 entry below. A v4 matcher (77% on the same 30, 10 of 13) is recorded as a hypothesis only, because it was read off that sample. The sampler and table generator are added under `security-prototype/`.

## 0.9.12 - 2026-10-24 (proposed)

Docs only: `docs/superpowers/plans/2026-10-24-security-crypto-rules.md`, the design and measurement for family 1 (security and cryptography) of the ROADMAP's next rule families. Eleven rules with precision notes; a throwaway detector validated against **seven recorded incidents** in auth-framework and synapse (it separates the commit before from the commit after on five, and the document says the other two are not statically checkable); a measurement on eight repositories. ~~One rule clears the precision gate (unzeroized secret fields: 25 of 30 where a reviewer would act)~~ *withdrawn in 0.9.13: 22 of those 30 were auth-framework; a re-sample outside it is 14 of 30, and no rule clears the gate*; weak algorithms are an inventory (all ten are protocol-mandated); the name-based log and hard-coded-constant rules do not clear. Its findings in auth-framework were reported privately (one was a real vulnerability, fix in progress) and are not printed. Nothing is built; the detector and controls are kept under `security-prototype/` as `.txt`.

## 0.9.11 - 2026-10-24 (proposed)

Fix (Humboldt#131, run 538a60c): `portfolio.yml` no longer installs into `~/.cargo/bin`. On a shared self-hosted runner `cargo install coderipper` failed with "failed to move ... coderipper.exe to ...\.cargoin\coderipper.exe: Access is denied (os 5)": parallel runs share that directory and a running executable cannot be replaced; the compile also took 13m43s on every run.

- Each run builds with `--root $RUNNER_TEMP/coderipper-build` and prepends the resulting `bin` to `PATH` (through `GITHUB_PATH`).
- The finished tree is published to a version-keyed cache, `${CODERIPPER_BIN_CACHE:-$HOME/.cache/coderipper-bin}/<version>-<os>-<arch>`, by a rename: a run that finds a usable copy compiles nothing; two runs that race both finish with a complete copy (the loser removes its staging copy, and one that was moved *into* the winner's directory is taken back out); a half-written tree is never visible. A cached binary is used only if `--version` reports exactly the pinned release; a damaged copy is cleared and rebuilt. Nothing is written over a binary that may be running.
- On a GitHub-hosted runner the cache directory is restored and saved by `actions/cache` (v6.1.0, the pin `ci.yml` already uses), keyed on the OS, architecture and version; a self-hosted runner just keeps the directory.
- Checked locally with a fake `cargo` that sleeps three seconds: two concurrent runs both exit 0 and publish one copy (two builds, as expected, since both started before either finished); a third run uses the cache and calls `cargo` zero times; no staging directory is left behind; a copy whose `--version` is wrong is replaced; `~/.cargo` is never created. **Not yet run on a Windows self-hosted runner**: the Windows path differs only in the `.exe` name, and the run that proves it is two concurrent pull-request runs on the Humboldt runner.
## 0.9.10 - 2026-10-24 (proposed)

Docs only: `docs/superpowers/plans/2026-10-24-performance-rules-precision.md`, the precision sample of the performance (`PRF`) candidate rules (the PM's task: 30 per rule). **No rule clears the gate** (at least 80% true positives on at least 30 findings): the allocation-in-loop family is 0 of 42, `to_owned`/`to_vec` 6 of 20, linear-search forms 1 of 22, `vec-new-then-push` 7 of 9 (a census), `unbuffered-io` 2 of 2 (a census). The detector (a throwaway, with two positive controls and a seeded order), every verdict and its reason, and the rule changes that follow are in the document; the detector and controls are kept under `perf-prototype/` as `.txt`. Restates the design document's 12-finding sample as 3 of 12 under the stricter rubric. Nothing is built.
## 0.9.9 - 2026-10-24 (proposed)

A package with no `src/` is analysed from its cargo targets (the PM's ruling after baracuda's `examples`, which has only `[[bin]]` entries with a `path` at the package root and made all three Rust checks die with a bare "os error 3" until 0.9.6 named the cause). `cargo metadata` gives each library and binary target's root file (`Package::roots`, libraries first); when `src/` does not exist the rewrite reads and rewrites those root files, and the sentinels (positive controls) go into them: `reachability` and `unused-return-values` into the first root, `unused-parameters` into every root. Checked on the real layout: `check reachability`, `unused-parameters` and `unused-return-values` on baracuda's `examples` at 8e162f7 now run and report no issues (unused-parameters notes that `cutlass_gemm.rs` and `forge_hello.rs` are not built: their `required-features` are off).

**Still refused, by name:** a root file outside `src/` that declares a file module (`mod helper;`), because the module's file would be neither rewritten nor read and the result would look complete and not be; the error names the file and the module. Tests: `a_package_whose_targets_are_outside_src_is_analysed_from_its_cargo_targets` (the layout, all three checks run, a seeded unused function and an ignored return are found) and `a_target_outside_src_with_a_file_module_is_refused_by_name_not_half_read`.

## 0.9.8 - 2026-10-23 (proposed)

The `ci.yml` self-call is repinned to `portfolio.yml@66d358e1`, the merge of 0.9.7 (its workflow installs 0.9.6, which has `DOCS_RS` handling and the "not judged" note; the pin before it ran 0.8.19).

`--summary` (the PM's request, to track a portfolio sweep): per-rule counts for a run. Human: a totals line and one line per rule after the findings. JSON: one `coderipper-rule-summary` line before the `coderipper-summary` line, with stable fields `reason`, `project`, `findings`, `waived`, `declared_public`, `opt_outs`, `errors` and `rules` (`rule`, `findings`, `waived`, `declared_public`, `severities`). `opt_outs` is `[[allow]]` waivers plus `public_api`/`public_api_crates` declarations: the visible opt-outs of the default-on policy. A rule that ran clean has no row. No exit code changes. Tests: `tests/summary_cli.rs` (absent without the flag; human; JSON order and fields, totals equal the rows' sums) and two unit tests.

## 0.9.7 - 2026-10-23 (proposed)

`[reachability] public_api_crates`: declare a whole crate's public items as API with one entry (baracuda's second sweep, run 40025510102: 753 `reachability` findings, of which 725 of the 730 that parse are in crates with `publish` not `false`, and 12 of 12 sampled are `pub` items reachable through a `pub mod` tree, so intended API). `{ crate = "<package>", reason = "..." }` in the **workspace root's** `.coderipper.toml` covers every `reachability` finding of that cargo package, printed as `[declared-public]` with the reason. **Each member's own run reads it** (the nearest enclosing workspace root's file, entries naming that package only), so a run by hand of one member, `--project crates/x`, agrees with `--workspace` and with CI (PersistAnt had reproduced CI member by member and got different results). Why a new key: a member's finding paths are relative to the member, and a member's run reads only the member's own file, so the root's `public_api` globs could not name one crate. A name that is no package of the workspace is reported by name by the `--workspace` run. Tests: three unit tests, `a_crate_level_public_api_declaration_covers_one_package_of_a_workspace` (one package covered, the other not; a misspelt name is reported) and `a_member_run_by_hand_agrees_with_the_workspace_run_on_a_root_only_declaration` (root-only config, two members, `--project` on each).

`portfolio.yml` moves `CODERIPPER_VERSION` to 0.9.6 (the first release with `DOCS_RS` handling, the "not judged" note and the protoc step's companion fix); the `ci.yml` self-call is repinned in a follow-up, to the merge of this change.

**Decision pending (not changed here): should `reachability` treat the public items of a published library as API by default?** Evidence is in the PR description; the default is unchanged.
## 0.9.6 - 2026-10-23 (proposed)

Fix (baracuda's second sweep, run 40025510102): the Rust checks assert nothing for a member that cannot be built, and the output did not say which.

- `portfolio.yml` sets `DOCS_RS=1` for the sweep step: a build script that honours the docs.rs convention skips its native or CUDA toolchain (nvcc), so such a crate compiles on a hosted runner. **The analysis is then static only**: it reads the source and does not prove the native part builds.
- A `--workspace` run now ends with a note naming each member that could not be built or run ("not judged (...): a, b"), beside the per-check errors it already printed (`WorkspaceRun::members_failed`, a new field on a `#[non_exhaustive]` struct). A member whose build still fails (a build script that ignores `DOCS_RS`) stays an error, so the job fails on it instead of passing for the others.
- A package whose targets are outside `src/` (only `[[bin]]` entries with a `path` at the package root: baracuda's `examples`) failed with a bare "The system cannot find the path specified (os error 3)". It now says "<dir> has no `src/` directory: this package's targets ... are outside `src/`, which the Rust checks do not support yet, so none of them was judged". **Supporting such a package is not done**; it needs the targets' `src_path` from `cargo metadata`.
- `portfolio.yml` installs `protobuf-compiler` on a GitHub-hosted Linux runner, so a crate whose build script needs `protoc` (mlmf's `prost-build`, run 40034994212) can be judged; not on a self-hosted runner. The "not judged" note above is the other half of that finding: a crate that still cannot be built is named, not left as an unlabeled exit 3.
- Tests: `a_member_that_cannot_be_built_is_named_as_not_judged_and_docs_rs_lets_it_be_read` (the member fails without `DOCS_RS`, is named, and is analysed with it) and `a_package_whose_targets_are_outside_src_says_so_instead_of_a_bare_os_error`.
## 0.9.5 - 2026-10-23 (proposed)

Docs only: `ROADMAP.md` gains "Next rule families" (the PM's tasks carrying CireSnave's words, 2026-10-23): the default-on policy in eight points, and fourteen families, each with three candidate rules and the incident that is its positive control (or a statement that none was supplied). Family 13 (documentation) has four tiers: deterministic checks including doc-comment presence and staleness, a prose-lint tier (native Rust set, optional Vale shell-out), metrics, and an off-by-default LLM tier. Nothing is built.

## 0.9.4 - 2026-10-23 (proposed)

`ci-security`: the self-hosted-runner finding now says the job "names no GPU or other hardware it needs" and prints the `[[allow]]` entry that waives it (`file`, `symbol = "<job>:runner"`, a `reason` placeholder), so a lane need not look it up. The rule's doc states the precision: GPU words stand in for "needs our hardware", so a self-hosted job that needs other hardware (PersistAnt's power-loss rig) fires every time, by design, and is waived with a reason. No change in what fires.
## 0.9.3 - 2026-10-23 (proposed)

Docs only: `docs/superpowers/plans/2026-10-23-performance-rules.md`, the design for the `PRF` rule family (PM task from CireSnave 2026-10-23): eleven statically checkable rules with precision notes and positive controls, what is not checkable and must never become a rule, "performance claim without a benchmark" as a check, the scoping that keeps it quiet (`[perf] hot_paths`, opt-in until a precision gate), how it avoids contradicting the Clean Code rules, and a measurement on fuel, baracuda and Unpopped with 12 sampled findings judged one by one (4 of 12 true; the allocation-in-loop family 0 of 7). Nothing is built.
## 0.9.1 - 2026-10-23 (proposed)

Fix: `portfolio.yml` passes `--workspace` to the sweep when the root `Cargo.toml` has a `[workspace]` table. `--project .` on a virtual workspace root made `reachability`, `unused-return-values` and `unused-parameters` error ("not a package directory"; baracuda run 40013917052, the same layout as fuel), and on a root package that also has members (auth-framework, synapse) it analysed the root only and skipped the members without saying so. A repository with no `[workspace]` runs as before. Cost: a workspace run compiles every member (fuel measured 1742 s cold on 2026-10-15), so a large workspace's advisory job is slow on a cold runner; the build cache is the lever. Test: `a_virtual_workspace_root_runs_the_rust_checks_only_with_workspace` (without the flag the root errors; with it a seeded defect in a member is found). **Whose coverage changes** (layouts read from the forge on 2026-10-23): baracuda and fuel (virtual workspaces: the three Rust checks ran nowhere before, they now run on every member) and auth-framework and synapse (a root package plus members: only the root was analysed, the members now are), so their finding counts rise; lightbulb (one package) is unchanged. **Build cache:** on a GitHub-hosted runner the job now restores and saves CodeRipper's build cache (`actions/cache` v6.1.0 pinned to its SHA, keyed on the CodeRipper version and `Cargo.lock`; saved even when the sweep fails on a finding), so a repeat run compiles only what changed. A self-hosted runner keeps its own cache directory and skips the steps. First-run and cached times are NOT measured yet: the only figure on record is fuel's 1742 s cold whole-workspace reachability run (2026-10-15, local); the first hosted runs will be read and reported.

## 0.9.0 - 2026-10-23 (proposed) - BREAKING

**The default profile now runs every rule.** `coderipper`, `cargo coderipper`, `fast`, `sweep` and `check` with no `--profile` used to run the `classic` profile (the five original checks and `conflict-marker`); they now run `extended`: those, plus every language-neutral rule, the rules delegated to a tool (a tool that is not installed is a reported gap, never a failure; `--install-tools` fetches them), and the coverage report. CireSnave's ruling (board 144); the PM allocated 0.9.0 (pre-1.0, so the second number).

- **What a consumer sees:** a project that ran the default and fails on `--deny` (the default `info`, or `--deny medium`) can now fail on findings of rules it never ran, such as `WSP-001` (no CODEOWNERS), `SUP-001`, `SUP-004` and `SUP-008`. Nothing changes until it moves to 0.9.0.
- **To keep the old rule set:** pass `--profile classic`, or set `profile = "classic"` in `.coderipper.toml` or a wide config file. To fix instead of waive, see each finding; a waiver is an `[[allow]]` entry with a reason.
- **Unchanged:** `--profile portfolio` (what the portfolio's pull-request job runs) keeps its rule set and floors; the library's `Profile` type and `run_checks_in` are untouched (the profile is an argument there); exit codes and the JSON shape.
- Tests that were about the five original checks or the exit codes now pass `--profile classic` explicitly; the extended-profile tests are unchanged.
## 0.8.22 - 2026-10-23 (proposed)

Fix: `portfolio.yml` on a self-hosted Windows runner. `shell: bash` resolved to `C:\WINDOWS\system32\bash.exe`, the WSL launcher ("no installed distributions"), so the first step failed before coderipper ran (found by ThinkersFoundation-site#14, run 40005533893; it hit every private Windows repository). A new first step, run only on Windows in Windows PowerShell, finds Git for Windows' `bash.exe` (beside `git.exe`, else `C:\Program Files\Git\bin`), puts its directory first on `PATH` for the later steps, and fails with a message naming the missing install if neither exists. Linux and macOS runners skip it. The same workflow sets `RUSTC_WRAPPER` and `CARGO_BUILD_RUSTC_WRAPPER` to empty: a self-hosted runner account can inherit another user's `sccache` wrapper that it cannot execute, which failed `cargo install` (ThinkersFoundation run 40007365677, after the bash step passed). The "a rule did not run" guard also accepts the two base-comparing rules (the lint-suppression ratchet, version-and-changelog) saying they have no base on a run of the default branch: it made the advisory job red on every project's `main` with no findings (dirty-ranges run 40008349786). Every other rule that does not run still fails the job. Callers on a self-hosted Windows runner must try the new pin there before moving to it.

## 0.8.21 - 2026-10-23 (proposed)

The `ci.yml` self-call is repinned to `portfolio.yml@c665210`, the merge of 0.8.20, whose workflow installs 0.8.19 (the pin before it ran 0.8.17). No code change.

## 0.8.20 - 2026-10-23 (proposed)

CI pins moved to 0.8.19: `portfolio.yml` `CODERIPPER_VERSION`; the `ci.yml` self-call stays at its 0.8.17 pin until a follow-up repins it to this change's merge commit (the workflow at 0.8.19's merge still installs 0.8.17). No code change.

## 0.8.19 - 2026-10-23 (proposed)

`patent-index-match` reads Maven and Gradle (follow-up to the rule below, which listed them as not judged).

- `pom.xml` (each `<dependency>` by `groupId:artifactId`; a property placeholder is compared as written) and `build.gradle` / `build.gradle.kts` (each quoted `group:artifact[:version]` string) are compared with the index's 12 `maven` names (8 entries). Still not judged: Gradle version catalogs (`libs.versions.toml`), coordinates built from variables, lockfiles, transitive dependencies.
- Test: `maven_pom_and_gradle_coordinates_match` (a listed pom and Gradle dependency are found, `junit:junit` in both is not).

## 0.8.18 - 2026-10-23 (proposed)

Self-hosted and trigger lints (`docs/portfolio-ci-coverage.md` build order 5, second row), added to `ci-security`.

### Added
- `ci-security`: a job on a self-hosted or custom-labelled runner under `pull_request` or `pull_request_target` whose `if:` lacks the same-repo condition (`github.event.pull_request.head.repo.full_name == github.repository`, either operand order) is **High**; with the condition but no `environment:` it is **Medium** (CireSnave's self-hosted policy 5.1h; a private repository on the Free plan cannot have required reviewers, so waive the Medium there). A job limited by its own `if:` to other events is not judged, as for secrets.
- `ci-security`: a `pull_request` trigger whose `branches:` filter names neither `main` nor `master` (nor `*`/`**`), or whose `branches-ignore:` names one of them, is **Medium**.
- Planted cases both ways: `conformance/ci-security/defective` gains `selfhosted.yml` and `branches.yml`; unit tests for each finding with positive controls (reversed operand order, a release-only job, a push trigger, a hosted runner, a catch-all filter).

### Changed
- `ci.yml` calls `portfolio.yml` at `5e6e1d4` (0.8.17, the commit that merged #119) and `portfolio.yml` installs 0.8.17 (published).

### Not judged
- Repository visibility (a private repository is the waiver above) and the forge's approval setting; a runner chosen by an expression; the default branch's real name (main and master are assumed).

## 0.8.17 - 2026-10-23 (proposed)

`lint-suppression` ratchet (`docs/portfolio-ci-coverage.md` build order 5, first row; GOV-001 against the merge-base).

### Added
- Rule `lint-suppression`: the `allow` and the `ignore` attributes of the repository at `HEAD`, reasoned or not, are counted and compared with the tree the branch started from (the merge-base, found as `version-and-changelog` finds it). A kind whose total rose is a **Medium** finding at the first surplus attribute (advisory in `--profile portfolio` unless the repository lists the rule in `blocking`). Totals are compared, so a moved or renamed file adds nothing.
- Planted cases both ways: `conformance/lint-suppression/{defective,clean}` now carry a `.baseline`; unit tests for a rise in each kind, equal, fewer, a rename, a new file, no base, and an unparsable base file.
- `BaseTree::paths` (the base's tracked files).

### Not judged
- Owner and detector per suppression (an attribute has no field for them); suppressions in `Cargo.toml` `[lints]`; attributes in macro bodies. With no base (a shallow clone, the default branch itself) or a base file `syn` cannot parse, the ratchet is a note ("ratchet not run"), never a pass.

### Changed
- `ci.yml` calls `portfolio.yml` at `c0309d0` (0.8.16, the commit that merged #118) and `portfolio.yml` installs 0.8.16.

## 0.8.16 - 2026-10-23 (proposed)

Found by the first run of `portfolio.yml` (#117): this repository's two `SEC-002` `[[allow]]` entries were reported as "names a check that is not registered" under `--profile portfolio`.

### Fixed
- The allowlist's "not registered" judgement took the rule list of the profile being run, so an entry for a rule of another profile (a delegated rule under `portfolio` or `classic`) read as a typo. Over the built-in checks it now takes every rule of the build (each named once); a name that is no rule at all is still reported, and a run over a list of the caller's own checks still judges entries against that list alone (the documented gotcha, `tests/custom_check.rs`). Tests (each red before): `an_allow_entry_for_a_rule_outside_the_profile_is_not_called_unregistered` (the typo case is its positive control), `the_list_of_registered_rules_in_an_unknown_entry_names_each_rule_once`, `an_entry_naming_a_rule_of_a_profile_is_unknown_to_a_run_of_your_own_checks`.

## 0.8.15 - 2026-10-23 (proposed)

This repository calls its own `portfolio.yml` (build order 4, second half).

### Added
- Job `portfolio` in `ci.yml`: `uses: ciresnave/coderipper/.github/workflows/portfolio.yml@23406320fe7e4483bedfe41b5b71128a574d8718` (the commit that merged the workflow, 0.8.14), `permissions: contents: read`, no inputs and no secrets. Not a required check yet.

## 0.8.14 - 2026-10-23 (proposed)

Reusable workflow `portfolio.yml` (`docs/portfolio-ci-coverage.md` build order 4). Stacked on #115 (0.8.13).

### Added
- `.github/workflows/portfolio.yml`, a `workflow_call` workflow: installs the pinned release (`cargo install coderipper --version 0.8.13 --locked`, a version the caller cannot override) and runs `coderipper sweep --profile portfolio --deny medium --no-config --project .` plus `coderipper check SEC-002 --install-tools` (the profile holds the neutral rules only, so the secrets scan is its own step) on a full-history checkout. Input `runs-on` (default `ubuntu-latest`); `contents: read` only, no secrets declared; every step Bash; refuses a fork or `pull_request_target` run on a runner that is not GitHub-hosted (reachability builds the crate, so a `build.rs` would run there); fails the job when a rule printed "not run", except the Rust-only rules where there is no Rust crate and the skipped `ci-protection-presence`.

### Not done
- This repository does not call the workflow yet: a call pinned by SHA needs a commit of `main` that holds the file, so it follows this merge.

## 0.8.13 - 2026-10-22 (proposed)

Rule `version-and-changelog` (`docs/portfolio-ci-coverage.md` build order 3; PM ruling 2026-10-21 on EXPECTATIONS 6.6, and CireSnave 2026-09-17: "If a change is made and pushed, the version should change in some way. If it is a breaking change, the major version should change.").

### Added
- Rule `version-and-changelog` (neutral module, advisory in `--profile portfolio`; catalog record in `rules/wsp.toml`): Medium when the root `Cargo.toml` (`[package]`, else `[workspace.package]`) or `package.json` version is the base's; Medium when a version that changed, or a manifest the base lacked, has no entry in the root `CHANGELOG*`/`CHANGES*` file (a heading, or a line that begins with the version, naming it as a whole token) or the repository has no changelog.
- The base: the merge-base of `HEAD` with `origin/HEAD`, else `origin/main`, else `origin/master` (`RepoView::base`). A coverage gap, never clean, when none exists, when the history is missing (a shallow clone: `fetch-depth: 0`), and on the default branch where `HEAD` is the base.
- Planted cases both ways: `conformance/version-and-changelog/{defective,clean}`, each with a `.baseline`, and unit tests with a positive control for each finding and for the whole-token entry match.

### Changed
- The conformance runner records a fixture's `.baseline` commit as `origin/main`, as a clone would have it, so a rule that asks where a branch left the default branch finds it.
- The neutral module claims twelve rules (was eleven).

### Not judged
- The `version-deferred` label (a forge fact; the PM's gate allocates the number and re-checks at merge), which component a breaking change moved, manifests below the root, `pyproject.toml`, lock files, and what an entry says.

## 0.8.12 - 2026-10-22 (proposed)

Rule `ci-security` (PM task from CireSnave 2026-10-22: "Require approval before workflows from outside collaborators run. Don't give pull-request-triggered jobs on a public repo any repository secrets. Prefer hosted runners for public repos wherever a job doesn't need our GPU."). Stacked on #113 (0.8.11).

### Added
- Rule `ci-security` (neutral module, advisory in `--profile portfolio`; catalog record in `rules/sup.toml`): High for a job of a `pull_request`/`pull_request_target` workflow that reads `secrets.NAME` (not `GITHUB_TOKEN`), `secrets: inherit`, or a top-level `env` secret; High for a `pull_request_target` job whose `actions/checkout` takes the pull request head; Medium for a job on a self-hosted or custom-labelled runner that mentions no GPU/CUDA/Vulkan/ROCm/OpenCL; Low for a workflow with no top-level `permissions:`.
- Planted cases both ways: `conformance/ci-security/{defective,clean}` (one defective workflow per finding) and unit tests with a positive control for each.
- Dependency `serde_yaml_ng` 0.10 (workflow YAML).

### Not judged
- Repository visibility (run the rule over the public repositories) and the forge setting "require approval for outside collaborators" (a settings-audit read, not a file); a runner chosen by an expression; secrets reached through composite actions or called workflows.

### Changed
- The neutral module claims eleven rules (was ten).

## 0.8.11 - 2026-10-22 (proposed)

Rule `licence` (PM task, `docs/portfolio-ci-coverage.md` build order 1; EXPECTATIONS 6.4 and 6.4a).

### Added
- Rule `licence` (neutral module, `--profile portfolio` floor High; catalog record in `rules/sup.toml`): **High, the only blocking finding:** no licence file at the repository root (`LICENSE*`, `LICENCE*`, `COPYING*`, `UNLICENSE*` or a `LICENSES/` directory). **Medium, reported and never blocking** (the owner's words that expectations "are not gates that have to be verified before we proceed"): a manifest `license` identifier (`Cargo.toml`, `package.json`, `pyproject.toml`) that no licence file is named for (one generic `LICENSE` is accepted for any, its text is not read); source files with no `SPDX-License-Identifier` in their first 15 lines; a header naming a licence other than the project's with no `NOTICE` or `THIRD-PARTY` origin record; a copyright line naming the owner as a person. The per-file findings are one finding per repository naming the count and the first five files.
- Planted cases both ways: `conformance/licence/{defective,clean}` and unit tests for each finding, the root-only search, expression parsing, and the skipped directories.

### Changed
- The neutral module claims ten rules (was nine); the coverage report counts one more covered rule per language.
- Every tracked source file now starts with `SPDX-License-Identifier: MIT OR Apache-2.0` (126 files; the new rule found 124 of 127 without one on this repository), and `LICENSE-MIT` names the organisation, Thinker's Journal, as holder instead of a person (EXPECTATIONS 6.4).
- Conformance fixtures `patent-index-match/{clean,defective}/requirements.txt`: `requests` 2.32.0 to 2.33.0 (dependabot #111, folded in; the fixtures only name a package, nothing is installed).

### Not judged
- The licence text itself; whether a copied file's header is its origin's; another owner's personal name (the list of personal forms is built in); manifests below the root; markup and data files.

## 0.8.10 - 2026-10-22 (proposed)

`--profile portfolio`: the profile a repository's pull-request check runs (build order step 4 of `docs/portfolio-ci-coverage.md`, first part).

### Added
- Profile `portfolio` (`Profile::Portfolio`): the five original checks and every language-neutral rule (`SUP-001`, `SUP-004`, `SUP-011`, `DOC-005`, `DOC-009`, `WSP-001`, `lint-suppression`, `conflict-marker`, `patent-index-match`), **without** the rules delegated to a tool (no network, no tool to install). It fails the run by a floor per rule (`coderipper::portfolio_floor`) instead of one `--deny`: `SUP-004` and `version-consistency` at Medium, `conflict-marker` at Low, `patent-index-match` at High (its `avoid` action); every other rule (including `SUP-001`, `WSP-001` and `ci-protection-presence`, until the owner rules them blocking) reports and never blocks, per the owner's words that expectation-class rules "are not gates that have to be verified before we proceed". `--deny none` still never fails on a finding. A waiver is an `[[allow]]` entry as in every profile.
- Key `blocking = ["RULE-ID", ..]` in a repository's `.coderipper.toml`: rules that repository has made blocking for itself under `--profile portfolio` (a finding at Low or above fails the run). A repository flips a rule once it is clean for it; it never lowers a default floor; an unknown rule id is a usage error.
- Tests: `tests/portfolio_cli.rs` (an `avoid` dependency blocks; `flag-for-review` and conditions entries are shown but pass; `--deny none`; a delegated rule is a usage error; the floor table).

### Notes
- Still to come in this step: the reusable workflow `portfolio.yml` that calls the profile pinned by SHA, and the licence and version-and-changelog rules joining the floor table.
- Any data file a check pins by hash must be hashed over its LF bytes: a Windows checkout converts text to CRLF (coderipper#110 failed on Windows for that reason).

## 0.8.9 - 2026-10-22 (proposed)

Rule `patent-index-match`: a declared dependency the patent-safety index lists (PM task from CireSnave 2026-10-22: "get CodeRipper working with it").

### Added
- Rule `patent-index-match` (neutral module, extended profile; catalog record in `rules/sup.toml`): each dependency declared in `Cargo.toml`, `package.json`, `pyproject.toml` (PEP 621, dependency groups, Poetry) or `requirements*.txt` is compared by registry name with the `match` lists of the agent-safety-bed index. By the entry's action: `avoid` is High, `flag-for-review` Medium, `allow-with-conditions` and `separate-component` Low, `allow` is not reported. A finding carries the entry's id, tier, licence and note, and says **index match**: not legal advice, not a patent clearance, and a dependency with no match is not cleared. Waivable with an `[[allow]]` entry. Not judged: Maven and Gradle (the index lists Maven names; no parser reads them yet), lockfiles and transitive dependencies, a technique written in the project's own source, the 18 index entries that list no package name.
- The index is pinned in the crate: `data/patent-tiers.json` from agent-safety-bed 1.2.0 (commit `5bd779f`), `data/patent-tiers.PIN` (version, commit, sha256) and the upstream `LICENSE` and `NOTICE` (Apache-2.0; credit kept). No network at lint time. A test fails if the data and the pin disagree.
- Planted cases both ways: `conformance/patent-index-match/{defective,clean}` (a `gensim` requirement, an `avoid` entry, must be found; unlisted dependencies must not) and unit tests for every manifest, normalisation (PEP 503, hyphen/underscore, scoped npm, `package` and `npm:` aliases), `ray[rllib]` extras, and the wording.

### Changed
- The neutral module claims nine rules (was eight); the coverage report counts one more covered rule per language.

## 0.8.8 - 2026-10-21 (proposed)

Rule `SUP-004`, dependencies only from published sources (PM task, CireSnave 2026-10-21: the rule against relative path dependencies should be a CI check; EXPECTATIONS 6.8).

### Added
- Rule `SUP-004` (neutral module, extended profile; catalog record already in `rules/sup.toml`, now with `checked_today`): a Cargo path dependency that leaves the repository is High
  (dependencies, dev-, build-, workspace, target tables, `[patch]`, `[replace]`, a `.cargo/config.toml` `paths` override); a `git =` dependency is Medium and is waived through an
  `[[allow]]` entry; a Rust `include!`, `include_str!`, `include_bytes!` or `#[path]` that leaves its crate is Medium, and High when it leaves the repository (a `CARGO_MANIFEST_DIR` join is reported only then: a test finding its workspace is not a published-crate defect);
  an npm `file:`/`link:` dependency leaving the repository is High, an npm git or URL spec Medium. Fixture and vendored directories are skipped. Not judged: other ecosystems,
  run-time `..` joins, `version` on in-repository path dependencies, a registry allowlist.
- Planted cases both ways: `conformance/SUP-004/{defective,clean}` and unit tests for each table and shape.

### Measured
- Over `origin` default branches of 36 checkouts under `C:\Projects` (a `git archive` of each; 3 more, `claude-code-wrapper`, `llm-bench`, `unpopped-harness`, could not be archived and are not counted; run by `check SUP-004 --profile extended` at 0.8.8): **144 findings in 9 repositories, 27 clean.** 24 are `git =` dependencies (candlelight 11, lightbulb 9, baracuda 2, mlmf 2: each needs a named blocker or the published version), 2 are High (`commy` `gen_certs.rs`, `include_str!("../tests/...")` from the repository root), and 118 are Medium `include*!` that leave their crate (fuel 97, mlmf 9, PersistAnt 5, baracuda 4, Humboldt 2, Unpopped 1). Those 118 are real packaging defects for a published crate but many are in `tests/` (they pass in the workspace); no path dependency outside a repository was found. A first run also flagged 40 `CARGO_MANIFEST_DIR` joins that stay inside the repository; those are no longer reported.

## 0.8.7 - 2026-10-21 (proposed)

Which portfolio rules a CI job can check, and the design of one check set (PM task). Documentation only.

### Added
- `docs/portfolio-ci-coverage.md`: every rule in `CLAUDE.md` and `CIRESNAVE-EXPECTATIONS.md` classified CI / partly / no, what covers it today, the build list, and a `portfolio` profile with one reusable workflow.

## 0.8.6 - 2026-10-21 (proposed)

`cargo deny check` runs in CI (PM task). No source change.

### Added
- `deny.toml`: advisories deny (yanked too) with no ignore entries; licences limited to a permissive allow-list (MIT, Apache-2.0
  with or without the LLVM exception, ISC, BSD-3-Clause, Zlib, Unlicense, 0BSD, Unicode-3.0, CDLA-Permissive-2.0); unknown registries
  and git sources denied. Before this file `cargo deny` allowed no licence at all and reported 200 errors.
- CI job `deny` (`EmbarkStudios/cargo-deny-action`, pinned to the v2.1.1 commit).

## 0.8.5 - 2026-10-21 (proposed)

Lock-only security update (PM task). No source change.

### Security
- `Cargo.lock`: `rustls-webpki` 0.103.15 -> 0.103.16 (RUSTSEC-2026-0382/0383) and `webpki-roots` 1.0.9 -> 1.0.10 (RUSTSEC-2026-0381, distrusted emSign roots). `cargo audit` reports no vulnerabilities after the update; `webpki-root-certs` is not in this lock.

## 0.8.4 - 2026-10-20 (proposed)

ROADMAP refreshed to `main@ea58701` (0.8.3); it was dated 2026-10-14 (0.6.14). Documentation only.

### Changed
- `ROADMAP.md`: items 1-3, 5-7 marked done, the group5 audit recorded, and the WSP-001 / DOC-009 / SUP-008 / SUP-001 bar re-measured over
  33 fresh clones (was 27): 11 / 0 / 97 / 7 findings, against 24 / 21 / 326 on 2026-10-14. The default-ruleset release number is now
  the next Breaking one, not 0.7.0 (0.7.0 shipped the protocol enums).

## 0.8.3 - 2026-10-20 (proposed)

The compiled-in checks are one closed set (PM task, group5 audit row 3). Not breaking: see the note on `Finding::check_id`.

### Added
- `builtin::BuiltinCheck` (`ALL`, `id`, `from_id`, `is_proven`, `build`). `registered_checks()` and the Rust module's list of proven claims
  (a hand-kept `PROVEN` string list) are derived from it; a new variant makes the compiler name each `match` that must decide, and a test
  ties each variant's id to the id of the check it builds.

### Not done
- `Finding::check_id` and `AllowEntry::check` stay strings: findings arrive from external modules and delegates with ids that are not built-in
  checks, so a closed enum there would reject them. The audit's "breaking" mechanism applies only if that is wanted.

## 0.8.2 - 2026-10-20 (proposed)

GitHub's error wording is read in one place (PM task, group5 audit row 7). Not breaking.

### Added
- `ApiError::kind()` and `ApiErrorKind` (`EmptyRepository`, `PlanLimit`, `Other`). `ci-protection-presence` matched `message.contains("empty")` and
  `contains("Upgrade to GitHub Pro")` inline; it now asks `kind()`, so a reworded GitHub answer is one edit with one test, not two silent flips.

## 0.8.1 - 2026-10-20 (proposed)

The fixture contract is checked over the whole `conformance/` tree (PM task, group5 audit row 8). Not breaking.

### Added
- A test enumerates `conformance/` from the git index and fails for a directory that is not a catalog id, a rule missing its `defective`
  or `clean` twin, a defective fixture expecting nothing, a clean twin expecting a finding, or an expectation naming another rule. The runner
  already refused these, but only for a rule it was asked to run.

## 0.8.0 - 2026-10-20 (proposed, Breaking)

A rule's domain, languages and scopes are enums, not strings (PM task, group5 audit row 9).

### Changed (Breaking)
- `Rule::domain()` returns `Domain` (21 variants; `Domain::as_str` gives the three letters), `Applicability::languages` is `Vec<Language>`
  (`any`, `rust`, `typescript`, `python`) and `Applicability::scopes` is `Vec<CodeScope>` (`first_party`, `third_party`). A record naming
  anything else now fails to parse, naming the bad value, instead of loading and matching nothing. Module protocol language strings are
  unchanged: they come from external modules.

## 0.7.4 - 2026-10-20 (proposed)

The configuration keys `profile`, `deny` and `message-format` are the same enums as the flags (PM task, group5 audit row 4).
Stacked on nothing; not breaking.

### Changed
- `Profile`, `Deny` and `MessageFormat` are defined once, in `config.rs`, and derive both `serde::Deserialize` (kebab-case) and
  `clap::ValueEnum`. The three string arrays, the `one_of` check and the second parse of each value in `cli.rs` are gone, so the file and the
  flag cannot drift apart. The accepted spellings are unchanged.
- A wrong value in a configuration file now fails inside the TOML parse, so the message carries the file, the line and serde's list of the
  accepted values (`unknown variant "sometimes", expected one of ...`) in place of the hand-written sentence. Still an error in every build.

## 0.7.3 - 2026-10-18 (proposed)

An absence is declared by the constructor, not guessed from the words of the summary (PM task, group5 audit row 3; approved option (a) on 2026-10-18).
Stacked on 0.7.2 (#97), which is stacked on 0.7.1 (#98).

### Added
- `Finding::absence(check_id, severity, confidence, project, summary, detail, positive_control)`: the only constructor of an absence claim, and the
  control is a parameter, so it cannot be built without one. `Finding::claim` (`Claim::Presence` | `Claim::Absence`) is a new field, serialized only
  for an absence (`"claim":"absence"`), so every existing report and the golden file are unchanged and a finding from an older module reads back as a
  presence.
- `validate()` now refuses a declared absence whose control is missing or blank, including one that arrived over the wire from a module, whatever its
  summary says. The English word list (zero, no, none, missing, unreachable, 0) stays as the backstop for a presence finding that says otherwise; a
  test pins that it still fires on one built with `Finding::new`.

### Changed
- `--message-format json`: a finding line gains the key `"claim":"absence"` when the check declared an absence (an additive key; a presence finding's
  line is byte-for-byte what it was). `tests/message_format.rs` pins the new key set for `unused-return-values`.
- The checks whose finding is "something is not there" declare it: `doc009` (no glossary), `wsp001` (no CODEOWNERS / no default owner), `sup001`
  (lockfile not committed), `sup011` (vendored directory not excluded; no word in the list catches "does not exclude"), and the struct-literal findings of
  `reachability`, `unused-parameters`, `unused-return-values` and `ci-protection-presence`. Findings that report a defect read at a place keep
  `Finding::new` (their control, where they have one, is still set with `.positive_control`).

## 0.7.2 - 2026-10-18 (proposed)

A check names its rule through a generated constant, so a misspelt rule id does not compile (PM task, group5 audit row 4). Stacked on 0.7.1 (#96).

### Changed
- `build.rs` writes a `pub const` for every rule id in `rules/*.toml` (`WSP-001` -> `rule_id::WSP_001`, `conflict-marker` ->
  `rule_id::CONFLICT_MARKER`) and fails on an id that is not an identifier or collides with another. The 17 rule-id constants of the neutral
  module, the delegated tools and the Rust checks (and `reachability`'s `id()`) are those constants instead of string literals. No behaviour change.
- Shown: `crate::rule_id::WSP_0O1` in `wsp001.rs` is `error[E0425]: cannot find value` and `cargo check` exits 101; restored, it builds.
- Not converted: the rule ids written as literals inside tests (they assert what the constants say) and `"allowlist"` (a stale-entry finding, not a rule).

## 0.7.1 - 2026-10-18 (proposed)

A bad shipped `tools.lock` fails the build, not only a test or a run (PM task, group5 audit row 1). (#96).

### Changed
- `build.rs` reads `src/tools/tools.lock` and runs the lock rules over every entry (64-hex hashes, safe name/version/file/member components, the
  platform form, a licence, an allowed source scheme, archive/member/file_sha256 together, no duplicate name and platform); a violation panics the
  build with the entry named. The rules moved to `src/tools/lock_rules.rs`, a file with no crate dependencies that `build.rs` includes by `#[path]`
  and `ToolsLock::parse` calls, so the build-time check and the run-time parser cannot drift. Messages are unchanged. New build dependency: `toml`.
- Shown, not just argued: with the first entry's `sha256` set to `deadbeef`, `cargo build` fails (exit 101, "gitleaks 8.30.1: sha256 must be 64 hex
  digits"); restored, it builds. Before this the same lock built and the `embedded()` panic waited for the first `cargo test` or the first run.

## 0.7.0 - 2026-10-18 (proposed, Breaking)

The module protocol's closed sets are types, not strings (PM task, group5 audit row 2; EXPECTATIONS 6.16: a closed set is checked where the data
enters, not where it is used).

### Changed (Breaking)
- `RuleClaim::status` is `ClaimStatus` (`ImplementedNative`, `Delegated`, `NotApplicable`), and `Request::unit` / `Request::run_tier` are
  `RequestUnit` (`Package`, `Repository`) and `RequestTier` (`Fast`, `Sweep`), instead of `String`. The JSON is the same strings
  (`"implemented-native"`, `"package"`, `"fast"`, ...), so a conforming module is unaffected; a hello or request with any other value is now a parse
  error. The conformance runner's separate "status the protocol does not define" check is gone (it cannot happen); a test replaces it at parse time.
- `Request`, `Hello`, `RuleClaim` and `Capabilities` are `deny_unknown_fields`: a module that sends a key the protocol does not define fails its
  hello instead of being half-read. (Findings and rule results are unchanged: they may still carry extra keys.)
- Test: `tests/protocol_closed_sets.rs` (written first and red: all three accepted the bad input).

## 0.6.43 - 2026-10-17 (proposed)

A committed merge conflict is a finding, in every profile (PM task after baracuda#197 merged `<<<<<<< HEAD` into `docs/DEVICE-TESTS.md` and every
gate passed).

### Added
- Rule `conflict-marker` (neutral module; catalog record in `rules/gov.toml`; **runs under `classic` too**, the one neutral rule that does): a tracked
  text file with a line that starts with seven `<` and a space (or is those seven alone) opens a conflict region, a line that starts with seven `>`
  and a space closes it, and a line of seven `=` counts only between them (alone it is a Markdown heading underline). One High finding per region at
  its first line; a region never closed, and a closing marker with no opening, are findings too. Not read, so that quoting the markers is not a
  defect: a fenced code block in a Markdown file, anything under `fixtures`, `testdata`, `conformance`, `snapshots`, `golden` or a vendored
  directory, patch files (`.patch`, `.diff`, `.rej`, `.orig`), a file with a NUL byte, a file over two megabytes. Git is asked once which files hold a
  candidate line (`git grep`), so a large repository is not read blob by blob (fuel, 1809 files: seconds, not minutes). A `classic` run in a
  directory that is not a git repository with a commit does not take it (nothing to read); `extended` still errors there, as the other neutral rules do.
- Planted case both ways: `conformance/conflict-marker/{defective,clean}` (a conflict in a page at line 5; the same text in a fenced block, and a
  heading underline, reported as nothing), unit tests for each shape (CRLF, never-closed, stray close, fence and tilde fence, fixtures, vendored,
  patch, binary, six characters, indented), and a CLI test that `classic` and `extended` both report it and `--deny` fails the run.

### Changed (a behaviour change in `classic`)
- **The default profile now runs a sixth rule.** `classic` was the five original checks and nothing else; it now also runs `conflict-marker`, so a
  repository with a committed conflict marker fails a plain `coderipper fast` (exit 1 at `--deny info`), and `--coverage` counts one more rule that ran
  ("5 clean" where a one-crate run said 4). A repository with no marker sees no other change.

### Measured
- Over the 27 default-branch clones of 2026-10-17: the rule found `baracuda` `docs/DEVICE-TESTS.md:4` (the merge that started this; region lines 4-8) in a
  clone taken before baracuda#199 removed it; **re-fetched after #199, all 27 are clean**, including coderipper itself.

## 0.6.42 - 2026-10-16 (proposed)

Q14 triage (PM task; CireSnave 2026-10-16: "Go with your recommendation" = no breaking release yet).

### Changed
- **A `reachability` finding on an item written `pub` says so and names both cures.** In the 2026-10-16 sample of 30 findings
  (`auto-discovery`, `mlmf`), 28 were rooted in a `pub` item of a published library (true as stated, not dead) and 2 were private dead
  code, but the text was the same for both. The detail now adds: "It is written `pub`: if it is this library's API, declare it under
  `[reachability] public_api` with a reason; if not, remove it or narrow it to `pub(crate)`." Only with a library; the summary and the
  set of findings are unchanged. Planted both ways in `tests/reachability.rs`.

### Added
- `docs/portfolio-triage/2026-10-16-q14-remeasurement.md`: WSP-001, DOC-009 and SUP-008 re-measured (11, 3 and 176 findings against 24,
  21 and 326 on 2026-10-14; every one a true defect in the repository's own files, so no rule changed), every repository-level rule on
  `baracuda`, `synapse` and `fuel`, the reachability read, and the measured bar.

## 0.6.41 - 2026-10-16 (proposed)

A Rust lint suppression or ignored test says why (CireSnave 2026-10-16: *"That same general dislike applies to
#[allow(dead_code)] as well.  That should also be a last resort."*). Extended profile only; the default set is unchanged.

### Added
- Rule `lint-suppression` (neutral module, extended profile; catalog record in `rules/gov.toml`, related to GOV-002 and TST-005):
  a tracked `.rs` file's `#[allow(..)]` / `#![allow(..)]` (also inside `cfg_attr`) or `#[ignore]` with no reason is a Low finding at
  its line. `allow(lints, reason = "..")` and `#[ignore = ".."]` pass; a comment beside the attribute is not a reason. `dead_code`
  is named, with the cure (delete, use, or gate with `cfg`). Every attribute that does carry a reason is counted in a run note
  (`lint-suppression: N allow and M ignore attribute(s) carry a reason and pass`), so the debt stays visible when nothing is
  reported. Read with `syn`, at `HEAD`; vendored directories are skipped; a file that does not parse is a note. Not read: macro
  bodies, `#[expect]`, `[lints]` tables, other languages.
- Planted case both ways: `conformance/lint-suppression/{defective,clean}` (a bare `allow(dead_code)` and a bare `#[ignore]`
  reported at their lines; the same shapes with reasons, a commented-out attribute and an attribute inside a string reported as
  nothing), plus unit tests for each shape, `cfg_attr`, blank reasons, `expect`, vendored code and an unparsable file, and a CLI test
  that classic does not run it.

### Changed
- CodeRipper's own sweep (`--profile extended --all-features --deny info`) stays exit 0 with the same 4 waived and no new waiver:
  the four attributes the rule found in this repository (`clippy::permissions_set_readonly_false` twice,
  `clippy::too_many_arguments`, `clippy::zombie_processes`) now say why.
- `Verdict::Noted` (internal): a neutral rule can return notes beside its findings.

## 0.6.40 - 2026-10-16 (proposed)

No `#[allow(dead_code)]` attribute is left in the repository (CireSnave 2026-10-16: *"That same general dislike applies to
#[allow(dead_code)] as well.  That should also be a last resort."*). 25 removed; none was a last resort.

### Changed
- Tests: `tests/common/mod.rs` held two helpers and 13 test files allowed dead code because each used a subset. `MANIFEST` is now
  `tests/common/manifest.rs`, included by the 9 files that use it (`#[path]`); `tests/cli_help.rs` used neither and no longer
  includes `common`.
- `src/build_cache`, `src/config.rs`: items only the command-line program uses are `#[cfg(feature = "cli")]` (or
  `any(feature = "cli", test)` when unit tests use them) instead of allowed. Without the `cli` feature `ConfigFile` accepts the
  five keys only the CLI reads (`redact`, `install-tools`, `cache`, `tools`, `limits`), whatever their value, and does not look
  at them; every other unknown key is still an error, and with `cli` behaviour is unchanged. `tests/config_cli_only_keys.rs`
  pins both builds, and CI runs it without `cli`.
- `src/cargo_json.rs`: `RawTarget.name` and `.kind` exist only in test builds, the only place they are read.
- `src/session.rs`: `release_lock_for_test`, called by nothing, is deleted.

## 0.6.39 - 2026-10-15 (proposed)

CodeRipper's whole extended sweep on itself runs in CI.

### Added
- `.github/workflows/ci.yml`: job `coderipper-sweep` runs `sweep --profile extended --all-features --deny info --install-tools`
  over the repository with its history fetched. Measured on this branch's tree: exit 0, no finding, 4 waived (1 declared public
  API, 3 history-only SEC-002 placeholders), 17 fixture findings not reported. Not a required check yet; the existing
  `coderipper` job (`fast --deny medium`, classic) is unchanged.
- `--skip-rule ID=WHY` (repeatable, on `fast`, `sweep` and `check`) and the library's `run_checks_in_with_tools_skipping` /
  `run_workspace_in_with_tools_skipping`: a built-in check is not called, and the run carries a note
  `<ID> not run: skipped on request (<WHY>)`. A name that is no built-in check, and a skip with no reason, are errors. The CI job
  uses it for `ci-protection-presence` alone: the job's token (`contents: read`) cannot read branch protection (run 38841727909
  exited 3, "cannot read ciresnave/coderipper from GitHub"), and a personal access token is not to be given to a job. That check
  runs in the PM's sweep under an admin account. Existing functions are unchanged.
- The sweep job fails when any rule did not run: an unavailable delegated tool is a note, which never changes the exit code, so the
  job reads the notes on stderr and fails on any `not run: ... is not available` (review finding on #89; the other notes - API-006 without a changed .proto, the skip we asked for, the fixtures count - stay notes).

## 0.6.38 - 2026-10-15 (proposed)

The three SEC-002 findings CodeRipper's own sweep reported in `src/` (measured on 0.6.36 at ba87887).

### Fixed
- `src/module/delegate/gitleaks.rs` (test) and `src/redact.rs` (a doc comment) no longer hold a key-shaped literal at HEAD: the
  test joins its placeholder at run time, and the doc comment names the marker without writing it.

### Changed
- `.coderipper.toml` waives SEC-002 for those two files, with a reason, an owner and a removal condition. The scan reads
  history, and the two commits that introduced the literals (24cb9f1a, f8c78dbe) stay in it, so editing HEAD cannot clear
  the finding; none of the three is a secret (a made-up AWS-key-shaped placeholder in a test; a marker line with no key body).

## 0.6.37 - 2026-10-15 (proposed)

A repository's own conformance fixtures are no longer reported when it is swept (CodeRipper's own `sweep --deny info` exited 1,
16 of 20 findings from `conformance/**`; measured on 0.6.36 at ba87887).

### Changed
- A finding located at `conformance/<rule>/<variant>/...`, where `<variant>` holds an `expect.toml`, is left out of the run
  and counted in one stderr note ("N finding(s) in this repository's own conformance fixtures ... were not reported"). Such a
  fixture is defective on purpose, and the repository that holds it is not the project it describes. Nothing else is
  excluded: the same files anywhere else, or under `conformance/` without an `expect.toml`, are reported as before.
  `coderipper conformance` is unaffected (it runs a fixture as the project root, where its paths are not under `conformance/`).
  This also takes the `clean` DOC-010 fixture's `/docs/guide.md` out of a repository-wide run (a root-relative link resolves to
  the repository root there, not to the fixture's).

### Added (tests only)
- `suppression` tests: a defective fixture finding is left out and counted; a same-shaped file outside `conformance/`, one
  without `expect.toml`, and a `..` path are all kept.

## 0.6.36 - 2026-10-15 (proposed)

The uncommitted-changes note and `--project`'s help no longer overclaim (review findings on #86).

### Fixed
- The note counted only tracked edits, so a fix that existed only as an untracked file produced no warning although the
  worktree checks do not see it; untracked (not ignored) files are now counted.
- The note and `--project`'s help said "the checks" analyse `HEAD`; only `reachability`, `unused-return-values` and
  `unused-parameters` do. `version-consistency` and API-006 read the working tree, and both texts now say so.

## 0.6.35 - 2026-10-15 (proposed)

`--help` and the run say that the committed tree is what is analysed.

### Added
- `--project`'s help states that the checks analyse the committed tree (`HEAD`) in a throwaway worktree and that uncommitted
  changes are not analysed.
- A run over a project with tracked files that have uncommitted changes prints one stderr note with the count, so a fix that
  is only in the working tree is not mistaken for a check that found no change (found on `fuel`). stdout and JSON are unchanged.

### Added (tests only)
- `tests/cli_help.rs` (the phrases in `--project`'s own help block) and `tests/cli.rs` (a clean tree has no note, a dirty one
  names the count).

## 0.6.34 - 2026-10-15 (proposed)

`--features`, `--all-features` and `--no-default-features` reach the build step.

### Added
- The three flags on `fast`, `sweep` and `check` (so on `--workspace` too). A target whose `required-features` are off is not built
  and so could not be checked; they are appended to the `cargo build -p <package>` of `unused-parameters`, `unused-return-values` and
  `reachability`. Library: `CheckContext::cargo_features` and the public `CargoFeatures`. The module `Request` carries them
  (`cargo_features`, left out of the wire message when default). With `--workspace` a named feature must exist on every member
  (`--all-features` has no such limit).

### Added (tests only)
- `tests/cargo_features.rs` and `tests/cli.rs::features_flags_reach_the_build_so_a_gated_bin_is_checked`; unit tests of the argument list.

## 0.6.33 - 2026-10-15 (proposed)

`unused-parameters` names a target cargo did not build instead of blaming the code.

### Fixed
- **A bin with `required-features` that are off was reported as "`unused_variables` is suppressed crate-wide".** Such a target is never
  compiled, so its sentinel cannot be reported; the run failed with a cause that was false (found on `fuel`, whose
  `fuel-capture-fixtures` has `required-features = ["capture"]`). The check now records which target roots cargo built, and says
  `target not built: required-features=[capture]` in the finding's positive control and as a run note for one it did not. A
  built target whose sentinel is missing still fails the run, and so does a run in which no target root was proven.
  The target is matched by its exact path (not a path with the same tail), the manifest's `./` spellings and the nested
  `src/bin/<name>/main.rs` layout are understood, and the note is a run note (`run_noted`), not only a process statistic.

### Added (tests only)
- Two cases in `tests/unused_parameters.rs`: a gated bin beside a built lib (the message is asserted), and a crate-wide
  `allow(unused)` in the built lib beside a gated bin (still an error).

## 0.6.32 - 2026-10-14 (proposed)

Planted variants for `reachability` (the false-negative control of decision 180, completing the Rust checks).

### Fixed
Three spellings of a dead `pub` item that the line-based `pub` -> `pub(crate)` downgrade did not see, so rustc's `pub` exemption hid
them and the check reported nothing (a false negative; no live item was ever reported dead by these):
- **`pub union`.** `union` was not a declaring keyword; the union stayed `pub`, and what was reported instead was its two never-read
  fields. The union is now downgraded and reported by its own name.
- **An outer attribute on the item's own line** (`#[derive(Debug)] pub struct S;`, `#[inline] pub fn f() {}`). The line began with
  `#[`, not `pub`, so it was never downgraded. Leading attributes on the line are now skipped (a proc-macro entry point is still
  left `pub` by the guard, which runs first).
- **A tab after `pub`** (`pub<TAB>fn f() {}`); only a space was recognised.

### Documented
- The downgrade is line-based: a second item on a line after another (`pub fn a() {} pub fn b() {}`) and a `pub` separated from its
  keyword by a line break stay exempt and are not reported. `rustfmt` writes neither. Listed with the other known limitations.

### Added (tests only)
- `tests/reachability_variants.rs` (10 cases: every function qualifier, the item kinds (struct, enum, alias, const, static, trait, module, union), a union, a method in an impl, a one-line
  module, attributes and whitespace before `pub`, every way an item is live: path, rename, glob, const expression, type position,
  bound; and the items the compiler keeps for the linker or the author) and four unit tests in the rewriter.

## 0.6.31 - 2026-10-14 (proposed)

A seeded defect and clean twin for `ci-protection-presence`, the one rule that had none (it asks GitHub, which a fixture cannot make answer).

### Added
- **Conformance fixtures may name an `origin`** (`origin = "<url>"` in `expect.toml`): the runner gives the fixture's repository that
  remote, for a rule that asks which forge repository it is in. Nothing else changes for a fixture without the key.
- `tests/fixtures/forge/ci-protection-presence/{defective,clean}` and `tests/ci_protection_fixture.rs`: the pair is run through the
  conformance runner and the Rust module over a stub `Github` that answers, from the real response shapes, for `acme/unprotected`
  (enforces nothing: reported at `github:branch-protection`) and `acme/protected` (three required contexts: clean). Controls: the same
  fixtures fail when the stub answers the other way round, and a fixture with no `origin` is `Errored`, never proven.
- The Rust module does NOT claim `proof` for this rule: a real run of those fixtures would ask the real GitHub about repositories that
  do not exist. The rule is exercised end to end by the test, not earned as a claim.

## 0.6.30 - 2026-10-14 (proposed)

Planted variants for the Rust checks (the false-negative control of decision 180, continued from 0.6.29).

### Fixed
- **`unused-return-values` mistook a caller on its callee's own line for a recursive call.** A call is dropped as recursion when
  it lies inside the callee's own span, which was compared by line only, so `fn callee() -> i32 { 1 } fn caller() { callee(); }`
  lost the discarded call and the function was not reported. The span is now bounded by column as well (in the rewritten source,
  where the tag attributes shift every later column on the line); a genuinely recursive call is still dropped.

### Documented
- **`unused-parameters` reads parameter sites from `src/` only.** An unused parameter in `tests/`, `examples/` or `benches/` is
  built and rustc warns, but it is not reported, the boundary `unused-return-values` already documented. Pinned by a test; widening
  it is a product decision, not made here.

### Added (tests only)
- `tests/unused_parameters_variants.rs` (8 cases: every function spelling, inherent-impl spelling, nesting and `cfg`, shadowing,
  every way of reading a parameter, allow/expect at every level, trait-impl shapes, target scope) and
  `tests/unused_return_values_variants.rs` (5 cases). `version-consistency` already had a case per documented shape and
  `reachability` was not covered by this pass. Every case passed when written except the two named above.

## 0.6.29 - 2026-10-14 (proposed)

CodeRipper's own run on itself, part 3: planted variants for the five language-neutral rules (the false-negative control of decision 180).
Each rule's conformance fixture seeds one shape of its defect, so a rule can be "proven" and still miss a sibling shape.

### Fixed
- **SUP-001 misread `cargo` with global flags before the subcommand.** `cargo -q build`, `cargo --quiet test`, `cargo -v clippy`,
  `cargo --color always build`, `cargo -Z unstable-options test`, `cargo --config k=v test` and `cargo +nightly -q build` were not seen
  (the subcommand was looked for in the first word after `cargo` and an optional `+toolchain`), so a CI step that resolves afresh passed.
  Seen now; `cargo --locked build` and `cargo -q --locked test` stay clean.

### Added (tests only)
- `src/module/neutral/variants.rs`: 15 table-driven cases over SUP-001 (every cargo command spelling, lockfile kind and
  application shape), SUP-011 (every vendor directory name against every analysis configuration), WSP-001 (nine defect shapes, nine
  clean ones), DOC-009 (glossary names and the term shapes) and DOC-005 (status spellings, supersession both ways). Every other
  case passed when written; the case that did not is the SUP-001 one above.

## 0.6.28 - 2026-10-14 (proposed)

CodeRipper's own run on itself, part 2: the eight `unused-return-values` findings and the three standing waivers (decision 180).

### Fixed
- **`unused-return-values` no longer tracks a function that hands back its closure's result** (`fn with<T>(f: impl FnOnce() -> T) -> T`,
  also `F: FnOnce() -> T` and `where` forms, `&dyn Fn(..) -> T`, `Box<dyn FnOnce() -> T>`). `T` is whatever the closure returns, so a
  caller whose closure returns nothing discards nothing; the three scoped helpers in this repository (`with_session`, `with_config`,
  `with_policy`) were reported for it. `fn id<T>(t: T) -> T` and `fn make<T: Default>() -> T` are still tracked. Seen in the
  `unused-return-values` clean fixture.
- **This repository's own code:** the remaining findings were call sites that discard a value on purpose; each is now `let _ = ...`,
  the form the check defines as a deliberate discard (`redact`, `resolve`, `embedded`, `apply`, `fake_repo_dir`, the session test
  `build`, and `augment` in `conformance.rs`).
- **`.coderipper.toml` holds no `[[allow]]` waiver any more:** `augment` and `with_session` are fixed in code and by the rule above;
  `run_checks_in` is declared in `[reachability] public_api` (its reason is printed with the finding).

## 0.6.27 - 2026-10-14 (proposed)

CodeRipper's own run on itself (CireSnave, decision 180: "If our testing tool doesn't pass its own tests, that's the first thing to fix"):
the findings of `coderipper sweep --profile extended --deny info` on `main@1087468` that were true, fixed.

### Fixed
- **`git worktree add failed` names git's reason** (issue 75). The checkout the reachability and return-value checks analyse is made with
  `git worktree add`; a failure used to be the bare sentence, so a CI flake carried no cause. The error now includes git's first lines.
- **This repository's own findings (no code change):** `.github/CODEOWNERS` (WSP-001); `--locked` on the nine `cargo` commands of
  `ci.yml` and `live-tools.yml` that lacked it (SUP-001); the `docs/rules/README.md` link `con.md` to the file that exists,
  `concurrency.md` (DOC-010; `con` is a reserved Windows device name); `rustls` 0.23.45 to 0.23.46 in `Cargo.lock` (SUP-002,
  RUSTSEC-2026-0346 to 0349); the two fixture `vendor` directories named in `codecov.yml` (SUP-011).

## 0.6.26 - 2026-10-14 (proposed)

### Changed
- **This repository's workflows declare `permissions: contents: read`** at the top of `ci.yml`, `coverage.yml` and `live-tools.yml`
  (the 11 SUP-008 `excessive-permissions` findings of the 2026-10-14 portfolio sweep; the actions were already pinned by #68). No job
  needs more: none writes to the repository, comments or uses an OIDC token. No code changed.

## 0.6.25 - 2026-10-14 (proposed)

### Changed (a loosening: fewer DOC-009 findings)
- **DOC-009 asks for a glossary only from ten documentation pages.** A repository with one to nine `.md` pages under `docs/` or `doc/` and no
  glossary is now "not applicable" (a coverage gap, never a finding); a glossary that exists is still judged for repeated terms. The
  2026-10-14 sweep of 27 repositories found nine of DOC-009's 21 findings on one to six pages. Not configurable: a repository that
  disagrees waives the finding with a reason. The seeded defect under `conformance/DOC-009/defective` now has ten pages.

### Fixed
- **`coderipper check <RULE>` for a rule that does not apply is no longer "failed to run (no_verdict)" with exit 3.** The host treated a
  module that skipped every requested rule as having given no verdict; for an in-process module (the language-neutral rules) a skip
  of the one rule asked for is the answer, "not applicable". An external module that skips everything is still `no_verdict`.

## 0.6.24 - 2026-10-14 (proposed)

### Documentation
- **Portfolio triage of WSP-001, DOC-009 and SUP-008** (ROADMAP item 3; `docs/portfolio-triage/2026-10-14-wsp001-doc009-sup008.md`): one list per
  rule over 27 repositories at their default branch, each classed true defect, rule too strict or waiver with a reason. Report only; no
  other repository was changed. No code changed.
- **ROADMAP item 5 is marked DONE** (the configuration layers shipped in 0.6.21).

## 0.6.23 - 2026-10-14 (proposed)

### Added
- **`[reachability] public_api` in `.coderipper.toml`** (ROADMAP item 6(a), option B as ruled by the PM). A list of `{ file, symbol?,
  reason }` entries declaring what a library intends as public API; `file` is a path or glob (`*`, `?`, `**`). Matching
  `reachability` findings do not fail the run and are printed as `[declared-public/<severity>]` (not hidden, reason shown); JSON
  `waived` items carry `"declared_public": true` (the new field `Waived::declared_public` is `false` and omitted for ordinary
  waivers). An entry that matches nothing warns, by name, as an `allowlist` Info finding. The repository's own file may set it
  (`[reachability]` joins the list of keys a repository may set); a wide file may too, with the same warning and
  `(declared by <file>)` as for `[[allow]]`, and is not judged stale there. `reason` is required and an unknown key is an error.

## 0.6.22 - 2026-10-14 (proposed)

### Changed (a loosening: fewer `reachability` findings in a workspace that uses `[patch]` or `[replace]`)
- **`reachability` sees a dependent that reaches the package through `[patch]` or `[replace]`** (ROADMAP item 6(b); the 0.6.8
  limit). `cargo metadata --no-deps` gives a dependency written `engine = "0.1"` no `path`, so a member redirected to the
  workspace copy by the root manifest's `[patch.<source>]` or `[replace]` table rescued nothing. The root manifest is now read
  and an entry whose `path` is a workspace member's directory makes that member's dependents count, exactly as a `path`
  dependency does. **A run that reported such items now reports fewer findings.** Not seen, as before: a patch through a
  git source, to a directory outside the workspace, or set in `.cargo/config.toml`.
- **Not changed: ROADMAP item 6(a)** (an intended public API with no in-repo consumer is still reported). Every `pub` item of a
  library is public API by definition, and the check exists to find the ones nothing uses, so no signal in the source separates
  "intended for outside users" from "dead"; any rule that did (a `pub use` at the root, a doc comment) would hide real dead items.
  The answer stays the reasoned per-file `[[allow]]` waiver in README "Waiving a finding". Whether a project should declare its
  published surface (a `[reachability] public_api` list) is a design question for the PM, not built here.

## 0.6.21 - 2026-10-14 (proposed)

### Added
- **Configuration layers** (ROADMAP item 5; design `docs/superpowers/plans/2026-10-13-configuration-layers.md`). A `.coderipper.toml`
  is now also read from `/etc/coderipper/`, `/etc/` and the home directory (Windows: `%ProgramData%\coderipper\`, `%ProgramData%\`,
  `%USERPROFILE%`), weakest first, then the repository's file, then the environment, then flags. Wide files may set defaults for
  `deny`, `profile`, `message-format`, `redact`, `install-tools`, `[cache]` and `[tools]` (the environment variables keep winning),
  ceilings under `[limits]` (combined by minimum and reported, not enforced by CodeRipper itself), and `[[allow]]`, `[[tracks]]`,
  `[buf]`. New flags `--config <path>` / `--no-config` (and `CODERIPPER_CONFIG` / `CODERIPPER_NO_CONFIG`). A run that read a wide
  file names it on stderr.
- **A waiver from a wide file** is applied with one stderr warning per file ("waivers belong in each repository"), printed with
  `(waived by <file>)` (JSON `waived_by`; `Waived::source`), and never reported as a stale entry.

### Changed
- **The repository's file is restricted to an allowlist** of keys: `[[allow]]`, `[[tracks]]`, `[buf]` and the new `profile`. Every key
  that is new in this release is wide-file-only, so **no existing repository file changes meaning**; a known key outside the list
  is skipped with a warning, an unknown key is an error as before.

### Notes
- Behaviour with no wide file present is unchanged, and a library caller sees no wide file (the command-line program reads them).
  One difference for a library caller: a repository file that sets a *known* wide-only key (`deny`, `[cache]`, ...) is now
  accepted and ignored by the library (it was an unknown-key error); the command-line program warns and skips it.
- Not built from the design yet: the run-time stop at `max_runtime_minutes` (the ceilings are reported), a dotless
  `/etc/coderipper/coderipper.toml` spelling, and pinning a profile against a repository's choice.

## 0.6.20 - 2026-10-14 (proposed)

### Security
- **Every GitHub Action in `ci.yml`, `coverage.yml` and `live-tools.yml` is pinned to a commit SHA** with its tag as a trailing
  comment (21 `uses:` lines; the PM's pin patch was regenerated on top of 0.6.19 because #67 added a job, and `live-tools.yml`
  was pinned the same way). This closes the SUP-008 triage finding this lane raised against itself. No code changed.

## 0.6.19 - 2026-10-14 (proposed)

### Added
- **CodeRipper runs on its own source in CI** (the `coderipper` job of `ci.yml`: `coderipper fast --deny medium`), as every Rust
  repository of the portfolio is meant to (ROADMAP item 7; the PM approved `--deny medium` and the default profile). The first
  run read 12 findings, 4 of them Medium or worse; each is dispositioned, none by configuring a path out of the analyser:
  - `set_cache_config`'s `bool` ("false if a configuration was already set") was discarded by the command line: it now says so on
    stderr and keeps the earlier configuration, instead of ignoring it (behaviour change only in a process that configured the
    cache before the command line did, which no command-line run does);
  - three are waived in the new `.coderipper.toml` with their reasons (`run_checks_in`, a public entry point with no in-crate
    caller; `augment`, a recursion whose result the top call reads from a table; `with_session`, generic over a closure that
    returns nothing). The 8 Low findings are printed and do not fail the job.

## 0.6.18 - 2026-10-14 (proposed)

### Added
- **`coderipper conformance --redact`.** The same switch as on `fast`, `sweep` and `check` (0.6.11): known secret shapes are removed
  from what a fixture's build or tool wrote before a reason is printed, in `human` and `json` output alike, and a reason passes
  through the redaction once more on its way out. It changes no verdict and no exit code, and it is off by default. This removes the
  "`conformance` has no `--redact`" limit of 0.6.11. Tested with a fixture whose defective project fails to build with a message
  that quotes `API_KEY=<value>`: the value is in the output without the flag (the control) and is not with it, and the exit code
  is 3 either way.
- **Under `--redact`, an error that stops a whole run is redacted too**, for every subcommand that has the switch: the final
  `coderipper: <error>` line (a fixture's unreadable `expect.toml`, whose parse error quotes the line it stopped at) went to
  stderr as it came, and now goes through the same redaction. Without the switch nothing changes.
  Not covered: a caller of the library's `conformance::run` gets the verdict strings as they were made; only the command line
  redacts them.

## 0.6.17 - 2026-10-14 (proposed)

### Fixed
- **SEC-002 no longer fails a repository that tracks a path longer than 260 characters on Windows.** Measured with gitleaks 8.30.1
  over a repository whose one commit holds a 292-character path: git warns `unable to access '<directory>/.gitattributes': Filename
  too long` for each directory of the path, gitleaks logs each warning as an error and stops reading, and the wrapper (correctly)
  reported "gitleaks did not read the history", so the rule was a failure (exit 3), never a result. The tool's own `git` is now run
  with `core.longpaths=true`, set through git's environment configuration (`GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_0`,
  `GIT_CONFIG_VALUE_0`): neither the repository's nor the user's config file is modified (the user's global config is still read, as before; git older than 2.31 ignores these variables and the scan fails loudly as it did). With it the same repository scans 1
  commit and reports what it holds (the seeded secret is found, in a new test against the real tool). No other tool is changed: only
  gitleaks was observed to fail this way.

## 0.6.16 - 2026-10-14 (proposed)

### Fixed
- **`reachability` runs on a procedural-macro crate whose entry point is written inside `cfg_attr` (the remainder of issue 54).**
  0.6.7 kept `#[proc_macro]`, `#[proc_macro_derive(..)]` and `#[proc_macro_attribute]` functions `pub` but did not read an
  attribute written as `#[cfg_attr(<predicate>, proc_macro_derive(..))]`, so that crate still exited 3. The three names are now
  recognised after the predicate of a `cfg_attr`, on one line or spread over several (strings and `//` comments are skipped; the
  predicate itself is not read, because `proc_macro` is also a cfg name). The rewrite cannot evaluate the predicate, so a function
  whose attribute applies only under some cfg is kept `pub` in every build: that can hide a dead item in such a function, never
  report a live one. Every other `pub` item in the crate is still downgraded. This supersedes the 0.6.7 sentence that says an
  attribute inside `cfg_attr` is not recognised (that entry now points here).
- No backport branch: published 0.6.9, 0.6.11 and 0.6.14 already carry the 0.6.7 fix, and the line is pre-1.0 (users take the newest
  0.6.x), so this ships in the next 0.6.x publish.

## 0.6.15 - 2026-10-14 (proposed)

Documentation only; no code or behaviour change.

### Added
- **`ROADMAP.md`: where CodeRipper should go, in order, and who consumes it** (the PM's request; the PM edits it). Nine items,
  from the remainder of issue 54 (a proc-macro entry point written inside `cfg_attr` still exits 3) through the triage that gates
  the all-rules-by-default breaking release, to the hosted service, which waits for CireSnave's go. It records what a search of the
  portfolio's tracked CI files found: no repository runs CodeRipper in its CI yet, this one included.

## 0.6.14 - 2026-10-13 (proposed)

Documentation only; no code or behaviour change.

### Added
- **Design: runner isolation** (`docs/superpowers/plans/2026-10-13-runner-isolation.md`, nothing built, nothing measured). Replaces
  the container-first v1 stance: a hardware-virtualised microVM is the required isolation (plain containers not admitted,
  emulation a measured fallback); requirements R1-R10; a threat model; a comparison of container, gVisor, Firecracker, Cloud
  Hypervisor, QEMU/KVM, Hyper-V, Windows Sandbox, WSL2 and emulation with the evidence for each and what is not known; a
  default-deny network with a proxy-side domain allowlist and per-repository approvals recorded in the report; the host-side agent as
  the attack surface; result integrity for runners the operator does not run; a per-host-class and per-stack launch gate with its
  fixtures; and the measurement spike (CodeRipper's own build: 46 s in a hardware-virtualised Linux guest, 2 min 36 s native on
  Windows, 3 runs each, caveats in section 9; the emulation arm was attempted, is blocked (no user-mode emulator is registered) and stays unmeasured by ruling, see section 9.3). The terms' section 4 now says the network is limited to an allowlist and the report
  lists approved domains.

## 0.6.13 - 2026-10-13 (proposed)

Documentation only; no code or behaviour change.

### Added
- **Design: configuration layers** (`docs/superpowers/plans/2026-10-13-configuration-layers.md`, nothing built). One file name,
  `.coderipper.toml`, searched in `/etc/coderipper/`, `/etc/` and the home directory and combined; after those the repository's
  file (restricted to an allowlist of keys: `[[allow]]`, `[[tracks]]`, `[buf]`, `profile`; every other key warns and is skipped,
  an unknown key is an error); after that the environment variables; command-line flags last. Limits are ceilings combined by
  minimum and are enforced from outside the job's container. `[[allow]]`/`[[tracks]]` in a wider file are applied with a warning
  and marked in the report. Requested by CireSnave, 2026-10-13.

## 0.6.12 - 2026-10-13 (proposed)

Documentation only; no code or behaviour change.

### Changed
- **Hosted service: the terms of service are now a template each hosting site renders (v2), and the queue ordering is a weight
  with aging.** `docs/hosted-service/terms-of-service-draft.md` is rewritten after CireSnave's 2026-10-13 answers and two outside
  reviews of v1: the operator (the site that hosts a CodeRipper service) fills in `{OPERATOR_NAME}`, `{CONTACT}`,
  `{GOVERNING_LAW}`, `{MIN_AGE}`, `{LIABILITY_CAP}` and its own retention values; an intake authorisation text with `{repository}`
  and `{username}`; a processing licence; run-time (30 minutes by default) and resource limits; third-party runners disclosed;
  takedown, privacy, secret, abuse and vulnerability reports as separate processes; a narrow compensation clause that excludes the
  operator's own fault; copyright complaints and retention are the hosting site's, not CodeRipper's. Part D records an Arizona and
  federal desk check of the liability and compensation clauses, with what it found and what it did not. **Not legal advice; no
  lawyer has reviewed it.** `docs/superpowers/plans/2026-10-12-hosted-service.md` section 10 replaces "fewest runs, then least
  resource" with a weight (recent wall-clock use, expected run time, a site adjustment) that is lowered every N minutes (default
  10) while a job waits, so a heavy job is delayed but not delayed forever. Nothing is built.

## 0.6.11 - 2026-10-13 (proposed)

### Added
- **`--redact` (and `coderipper::redact::set_policy(RedactionPolicy::On)`): third-party output is redacted on its way out.**
  Step 2 of the redaction pass designed in `docs/superpowers/plans/2026-10-12-redaction-pass.md`; **off by default, so no run's
  output changes unless it is asked for.** With it on:
  - a failed build script is reported as a fixed sentence built from what cargo says about it, never from what the script
    printed: `build script of foo-sys 0.1.0 failed (exit status 101); its output is withheld` (the package, its version and the
    exit status are each checked against a strict grammar and dropped when they do not fit);
  - the stderr of an external module or of a delegated tool that crashed is not repeated: `...; its stderr is withheld` after
    the exit status; a module's unreadable hello is not echoed either;
  - every other third-party string that reaches a message (a compiler error's text, a note, the stderr a delegated tool wrote on
    an exit that was not a failure, a line of a tool's report) goes through `redact::text` **before** its length cut, so a cut
    cannot leave half a secret; `redact::text` also removes ANSI escapes and zero-width characters first, so a secret split by one
    cannot hide;
  - the whole `RunResult` (errors, notes, each finding's summary, detail, project, subject, member, positive control and location
    file, each waiver's reason) goes through it once more at the end of each library run function, and one note says how many
    placeholders the result holds, counted from the result itself.
  A result built or deserialised elsewhere is covered by the new `RunResult::redact()`.
  Redaction never changes an exit code, a finding's existence or an error's existence. It removes known keys and shapes only
  (see 0.6.10): **a secret with no recognisable key or shape is not removed, and no output is called clean.** The policy is a
  process-wide setting (set it once at start-up), as the build cache's configuration is.
  Not done: a compiler message that quotes the project's own source (`compile_error!`, `include_str!`) is redacted, never
  withheld; a build script's name and version are shown as cargo's line gave them (a process that writes an unindented
  `error: failed to run custom build command for ...` line to cargo's stderr can choose them, within a strict character set); a
  path that contains a user name is not touched; `conformance` has no `--redact`; the hosted service's own scratch-prefix
  stripping and its escaping on render are the hosted front end's.

## 0.6.10 - 2026-10-13 (proposed)

### Added
- **`coderipper::redact`: a function that removes known secret shapes from third-party text** (`redact::text(&str) -> (String,
  usize)`, and `redact::REDACTED`). It is the first of two steps of the redaction pass designed in
  `docs/superpowers/plans/2026-10-12-redaction-pass.md`; **nothing calls it yet**, so no output of any run changes. The second
  step wires it into the sinks (a build failure's `Cause:`, an external module's stderr, a delegated tool's stderr, notes) behind
  a `--redact` policy that is off for local runs and on in the hosted service.
  It replaces: the userinfo of a URL (`scheme://user:password@host`, also when the password holds `/`, `?` or `#`); the value
  after a key whose name contains `token`, `secret`, `password`, `passwd`, `pwd`, `apikey`, `credential`, `privatekey`,
  `session` or `cookie`, or has `auth`, `oauth`, `authkey` as a whole segment (`KEY=value`, `KEY: value`, `"key": "value"`,
  also with escaped quotes); the credential of an `Authorization:` header (plain or quoted, as in JSON), and of a bare
  `Bearer`/`Basic` word that looks like a token (16+ characters with a digit, or 32+); a `PRIVATE KEY` block (also a PGP block,
  and a block whose start was cut off); a 32+ character word that follows such a key with no separator; and a short list of
  token shapes (GitHub, AWS access key ids, npm, crates.io, Slack). **It removes known keys and shapes only: a secret with no
  recognisable key or shape is not found, and the output is never "clean".** It over-redacts on purpose (`tokenizer=bpe` loses
  `bpe`, `ssh://git@host` loses `git`, an unlisted `Authorization` scheme loses two words) but leaves a developer's diagnostics
  alone (`crate::auth::Claims`, `src/session.rs:12:5`, ``expected token: `;` ``). It is idempotent. The count it returns is an
  upper bound on values (a value two rules both recognise counts twice). Known gaps: a multi-parameter `Digest` header keeps
  its later parameters; `--password hunter2` (a flag, a space) is not seen unless the word is long; a URL password that
  starts with a digit and holds `/`, `?` or `#` reads as a port. It does not remove paths that contain a user name.

## 0.6.9 - 2026-10-13 (proposed)

### Fixed
- **`reachability` no longer says an item "has zero callers" when it has callers that are themselves reported.** After the
  `pub` downgrade a whole chain lights up: a private helper called only by an unused public function was reported as
  "`children_of` has zero callers found within this crate" although `eval_recipe` calls it (the 2026-10-12 sweep read 9 of 32
  sampled findings of this kind). When every item that mentions the candidate is itself a finding of the same run, the
  summary now reads "`children_of` is reachable only from `eval_recipe`, which has no callers found within this crate" (up to
  three names, then a count), and the detail says to deal with those first. A candidate nothing mentions, or that anything not
  reported mentions, keeps the old text. The set of findings, their locations, subjects and severities, and the exit code are
  unchanged; only the `summary` of such findings (and the `detail`) differ, so a script that matched the old sentence for these
  items must allow for the new one. A type is not attributed to its own methods (an inherent impl lends its header to them).
  Two dead items that only call each other (`fn a() { b() }`, `fn b() { a() }`) are said to be reachable only through each
  other, since "which has no callers" would be false of either. Matching is by identifier, like the rest of the rescue, so a
  name shared with another item can make the list longer than the truth, and a word that appears only in a string literal that
  is itself a path, or in `{name}` inside a string, counts as a mention; an `impl` header and a `use ... as` alias are not
  read, so the list can also be incomplete. Applies to a package with a library (the only case the rescue pass runs).

## 0.6.8 - 2026-10-13 (proposed)

### Changed (a loosening: fewer `reachability` findings in a workspace)
- **`reachability` counts what the workspace members that depend on a package use.** A member was judged alone, so a library's
  API that only its sibling crates call was reported as having "zero callers" (the 2026-10-12 sweep read 32 findings in four
  repositories: 9 were live through another member or through trait dispatch, all 8 sampled from `unisql` among them). The
  check now also reads every `.rs` file of the members that depend on the package under test, directly or through other
  members, by `path` dependency of any kind (normal, dev, build), and does not report an item one of those files names. A member
  that does not depend on the package rescues nothing, and a dependent's library counts as well as its bins and tests, so an
  item a middle crate re-exports to a third is still seen. **A run that reported such items now reports fewer findings (and a
  `--deny` run that failed only on them now passes).**
- The note on a finding says how many candidates were set aside only because of a member, and lists the members that
  depend on the package.
- Matching stays by identifier, as for bins and tests, so it can hide a dead item that shares a name with something a dependent
  member names (it does not report a live item as dead). A dependency redirected with `[patch]` or `[replace]` is not seen
  (cargo metadata gives it no path), so a member that reaches the package that way rescues nothing.

## 0.6.7 - 2026-10-13 (proposed)

### Fixed
- **`reachability` runs on a procedural-macro crate (issue 54).** The check downgrades every top-level `pub` to `pub(crate)`
  to see what nothing uses, and it did that to `#[proc_macro]`, `#[proc_macro_derive(..)]` and `#[proc_macro_attribute]`
  functions too; rustc requires those to stay `pub` ("functions tagged with `#[proc_macro_derive]` must be `pub`"), so every
  proc-macro crate was "could not run" with exit 3 (found on `vulkane_derive` in the 2026-10-12 portfolio sweep). The three entry
  points now stay `pub`; every other `pub` item in the crate is still downgraded, so a dead helper next to them is still
  reported. A crate with a proc-macro member that exited 3 only for this reason now runs. The attribute is recognised line by
  line: on its own line, stacked with other attributes, `//` or `/* */` comments, doc comments or blank lines, spread over
  several lines, or followed by the item on the same line; an attribute written inside `cfg_attr` is not (that crate still exits
  3; **fixed in 0.6.16**). An attribute whose brackets never balance is given up on at the next line starting with `pub ` or `#[`.
  `unused-return-values` and `unused-parameters` were run on a minimal proc-macro crate and were not affected.

## 0.6.6 - 2026-10-12 (proposed)

### Documented
- **Hosted service: terms of service draft, scheduling, and the community-post route.**
  `docs/hosted-service/terms-of-service-draft.md` is a plain-language draft of the terms and the takedown/abuse text for scan-by-URL
  (public repositories the user can push to; a no-network sandbox; results shown and posted by the user), with every legal assumption
  marked and the contact left as `{CONTACT}`: **a draft for CireSnave's approval, not legal advice and not reviewed by a lawyer.**
  `docs/superpowers/plans/2026-10-12-hosted-service.md` gains §10 (the queue is ordered by fewest runs in the last month, then least
  resource used, per CireSnave; capacity limits for runners that are his own VPS and home PCs, with stricter isolation because they
  are his machines) and §6.1 (route A agreed with the Community lane: the user posts from their own session via a URL-fragment
  prefill and an idempotency key; no service credential). Nothing is built; no behaviour changes.

## 0.6.5 - 2026-10-12 (proposed)

### Documented
- **Hosted service: sandbox, abuse policy and community-post scope (design only).**
  `docs/superpowers/plans/2026-10-12-hosted-service.md` turns CireSnave's board-180 answers into a design: face A (results uploaded
  from the user's own CI, first) and face B (scan by URL, later); a per-job isolated runner whose build phase has **no network at
  all**, so a hostile `build.rs` cannot exfiltrate and a build that needs the network is a reported gap, never a pass; fair-share
  ordering by an account's trailing usage (no quota) with a per-account concurrent-job cap of 2 stated as a safety measure; v1 B
  scans only a public repository the logged-in user can push to; retention 30 days by default, user-settable, ceiling 365. It
  records the Community lane's finding that **no service can post as a user today** (browser sessions only, no idempotency key, no
  per-account post rate limit) and what that does to the "results post to community" ruling. Nothing is built; no behaviour changes.

## 0.6.4 - 2026-10-12 (proposed)

### Documented
- **Redaction pass (design only).** `docs/superpowers/plans/2026-10-12-redaction-pass.md` lists every place third-party build and tool
  output reaches CodeRipper's output, what is done to it today (ANSI, control and bidi characters removed, length cuts; **no secret
  redaction anywhere**), and a design for the hosted service: say less first (fixed sentences for build-script and tool failures),
  redact known key and URL-userinfo shapes second, one function plus a final pass at serialisation. Nothing is built; a developer's
  local output is unchanged.
- **Known limit of 0.6.3's set-aside note.** `reachability` prints "N dead-code candidate(s) were set aside" as a note only when the
  check has no findings at all (`findings.is_empty()`). When every finding is waived, the note is not printed; the count is in the
  findings' `detail`, as before. Untested: DOC-010's findings limit is applied after the web-root reading, and no test sets
  `max_findings` for it.

## 0.6.3 - 2026-10-11 (published)

### Changed (a loosening, not a fix)
- **`reachability`'s "N dead-code candidate(s) were set aside" is a note, not a finding.** When a library's own bin, test, example or
  bench names every candidate, the check used to report one `Info` finding saying so. Under the 0.5.0 default (`--deny info`: any
  finding fails) that bookkeeping line made a crate with nothing wrong exit 1. It is now a note (stderr, and `notes` in the JSON summary),
  so **a run that exited 1 on only that line now exits 0**. The count is still printed on every run that sets candidates aside and finds
  nothing else; when there are findings, the count is still in their `detail`.
- API: `Check::run_noted` (default: `run` and no notes) lets a check say something that is not a finding; `RuleOutcome::notes`; the human
  line for a clean run now reads `(see the N note(s) on stderr)` instead of `(N not run: see the notes on stderr)`, because a note is not
  always a rule that did not run.

## 0.6.2 - 2026-10-11 (proposed)

### Added
- **A build that fails now says why.** `reachability`, `unused-parameters` and `unused-return-values` used to end a crate whose build
  failed with "build reported real compiler error(s) (or failed without any diagnostic), so no result can be trusted" and nothing else
  (a SvelteKit app's `backend/` crate on a machine with no OpenSSL: a `-sys` build script panicked, and the message never said so). The
  message now ends `Cause: <...>`: the first real compiler error with its code and place (`error[E0425]: cannot find value ... (src/main.rs:2)`),
  or cargo's own first `error:` line and the first two lines the failed build script printed (`error: failed to run custom build command
  for `openssl-sys v0.9.117` | Could not find directory of OpenSSL installation, ...`), on one line, control characters removed, cut at
  400 characters. Exit codes are unchanged (3); the strings in the JSON summary's `errors` now carry the cause too, which is third-party
  build output (paths, environment values a build script printed): a hosted service must treat it as untrusted text.
- **Text output names where a finding is.** `[Medium/High] app — actions/checkout@v4 is not pinned to an immutable hash at
  .github/workflows/ci.yml:24 (SUP-008)`: ` at <file>:<line>` (or ` at <file>` for a finding about a whole file) before the check id, for
  findings and waived findings alike. Eight findings of one rule used to print eight identical lines; the JSON always had the location. A
  finding line still ends in `(<check id>)` (a waived one then adds `-- reason: ...`). A script that matched the whole summary text of a text line exactly must allow for the suffix (the
  JSON output is the stable interface).

## 0.6.1 - 2026-10-11 (proposed)

### Fixed
- **DOC-010 no longer reports a root-relative link in an HTML page as dead.** lychee resolves `/branding/a.png` against the repository
  root, which is how GitHub reads a Markdown file and not how a site serves a page (a SvelteKit app serves it from `static/`, an Astro
  site from `public/`). The 2026-10-11 dogfood run reported two such links in a SvelteKit `app.html` as dead although both files exist
  under `static/`. In a `.html`/`.htm` page, a link that is written root-relative on its line is now **not judged** (the repository does
  not say where the web root is): it is not a finding, the run says how many it did not judge, and a run with nothing else to say is
  the usual gap, never clean. A dead relative link in the same page is still a finding, and a root-relative link in Markdown is still read
  against the repository root. Found by reading the link on its line, not by guessing a web root. Known limits: a line that holds both a relative and a root-relative
  reference to the same file leaves both not judged; a form the reader does not recognise (an unquoted value ending in another character, a
  non-ASCII spelling the page escapes) is still read against the repository root, the old behaviour.

### Documented
- README: where `.coderipper.toml` is read from. A root file is **not** applied to crates discovered below the root (each reads its
  own); that errs toward more findings, never fewer, and `--deny` is one setting for the whole run.

## 0.6.0 - 2026-10-11 (proposed)

### Breaking
- **A project root with no tracked `Cargo.toml` is "no Rust crate at this path", not an error.** `coderipper fast`/`sweep`/`check` and
  `cargo coderipper` used to ask cargo about the root, fail four times (`cargo metadata ... could not find Cargo.toml`) and exit 3 on any
  repository that is not a crate at its root (found by the 2026-10-11 dogfood run: a Rust-free site and a SvelteKit app with its crate in
  `backend/` both exited 3 and were never audited). They now exit 0 (or 1 on a finding) with a note, and the four crate-reading rules are
  *not run here* in the coverage. A script that treated that exit 3 as "this repository is not Rust" must read the note instead.
- **Crates below the root are discovered and checked** (git index, never a disk walk): each cargo workspace found is checked as `--project`
  would check its members, and the run says which crates it found. A nested crate that does not build is exit 3 as before. `--workspace`
  does the same when the root has no crate.

### Added
- `Check::requires_rust_crate()` (default `false`; the four crate-reading built-ins return `true`): the host does not run such a check at a
  root with no crate. A check that is not about Rust (`ci-protection-presence`, your own) is unaffected.
- `LanguageCoverage::claimed_unproven_ids` and a `claimed_unproven_ids` key in the `coderipper-coverage` JSON line.

### Fixed
- **The coverage list no longer calls a built rule "not yet implemented".** `ci-protection-presence` (built, no conformance fixture yet
  because it needs a forge) was listed under "Not yet implemented"; it is now listed under "Implemented, not yet proven". `gaps` in the JSON
  line is unchanged (it still holds both).

## 0.5.0 - 2026-10-09 (proposed)

### Breaking
- **A finding fails the run by default.** `--deny` used to be off: findings were printed and the run exited 0 unless the caller passed
  `--deny <level>`. It now defaults to `info`, so **any finding makes the run exit 1** (CireSnave's rulings Q7 and Q9, 2026-10-08).
  **To restore the old behaviour pass `--deny none`** (findings are printed, the run never fails on one); `--deny medium` (or any level)
  still lets findings below it through. A CI job or script that ran `coderipper` or `cargo coderipper` without `--deny` and expected
  exit 0 now exits 1 when the project has a finding. The stale-waiver and unknown-check findings of the allowlist (check `allowlist`) are
  findings like any other and fail the run too. Exit 3 (a check could not run) still outranks exit 1.
- **An `[[allow]]` entry with a key it does not know is now an error.** Before 0.5.0 such an entry (an old `note = "..."`, a misspelt `line = 5`)
  loaded and suppressed; now the file does not load, the run reports `allowlist: ...` and exits 3. An existing `.coderipper.toml` whose entries
  carry only `check`, `file`, `symbol` and `reason` loads and behaves as before (apart from the default exit code above).
- **Coverage gaps never fail a run** (unchanged and now stated as a rule): a rule not implemented for a language, or whose tool is not
  installed, is reported as not run, never as a finding.

### Added
- **Waivers.** An `[[allow]]` entry now needs only `check`, `file` and `reason`. `symbol` is optional (omitted: every finding of the check in
  the file), and a new optional `lines = "12"` / `"10-20"` (inclusive) narrows an entry to findings reported at those lines. A finding with no
  line is never matched by an entry with `lines`. A `lines` value that is not a line or a range (`"0"`, `"20-10"`, `"+5"`, `"5 - 7"`) is an error
  rather than a wider waiver.
- **A waived finding is shown, not dropped.** Human output prints `[waived/<severity>] ... -- reason: <reason>` for it; `RunResult::waived`
  (a new public field; `Waived { finding, reason }`) carries it; it never counts toward exit 1. The stale-entry judgement is unchanged (an
  entry that waived at least one finding is live).
- **JSON schema addition:** a `coderipper-waived` line per waived finding (the `Finding` fields, plus `waiver_reason`), and `waived` (a count) in
  the `coderipper-summary` line. Existing keys and lines are unchanged.
- The roadmap records the `SEC-009` (checkov) decision: no Python prerequisite and no `pip` installer; the rule stays a reported coverage gap
  until checkov ships a standalone binary or another route is justified (README, "Rules waiting on a tool").

## 0.4.5 - 2026-10-09 (proposed)

### Added
- **API-006 (schema changes obey evolution rules), run by [buf](https://github.com/bufbuild/buf)** (Apache-2.0; multi-language P3, PR 7)
  under `--profile extended`: `buf breaking`, category `FILE`, over the project's Protocol Buffers schemas, comparing the **working tree**
  with a **baseline** commit. Local-tier: the baseline is a commit of the local repository and the invocation names no remote (not measured with
  the network blocked); no token reaches the tool.
- **The baseline** is the git ref named by `[buf] baseline = "<ref>"` in `.coderipper.toml` (new; a branch, tag or commit, normally the last
  release), else the merge-base of `HEAD` with `origin/HEAD` (`origin/main`, `origin/master`). A ref that was named and does not resolve is an
  error (`config_invalid`); a ref that starts with `-` is refused, never passed to git.
- **Nothing compared is a gap, never clean** (PM ruling). Asked to compare a tree with itself, buf answers with nothing, and that is not a
  check. The rule is reported as **not run** when there is no `origin` and no named ref, when a shallow clone lacks the merge-base, when **no
  `.proto` file differs** from the baseline (a run on the default branch with a clean tree, where the merge-base of `HEAD` with itself is
  `HEAD`; a branch that changes no schema), when the files that differ are **not below a module that has schema on both sides** (measured: buf
  is not given them, exits 0 and prints nothing), when the baseline holds no `.proto` file below a module (a schema that is new cannot break
  anyone), and when every schema was removed from the tree. Uncommitted schema changes are compared with the baseline, also on the default
  branch. A rename away from `.proto` counts as a deletion (`git diff --no-renames`).
- **Modules.** buf needs the same modules on both sides and refuses a module with no schema (measured: "input contained 1 images, whereas
  against contained 2"; "had no .proto files"). The roots are read from each side's own `buf.yaml`/`buf.work.yaml` (the baseline's from
  git) and the modules compared are those with schema on both sides: a module added since the baseline cannot break anyone and is skipped; a
  module that had schema in the baseline and has none now is a removal buf cannot report, so the result carries a note and a clean result is
  **not run**.
- **The repository cannot silence the rule.** Measured with buf 1.73.0: a `buf.yaml` with `breaking: ignore:` drops the findings, at the tree and
  at the baseline, nested ones too. Both are replaced by a configuration given on the command line (`--config` and `--against-config`).
  An inline `// buf:breaking:ignore` comment is not a feature of buf 1.73.0 (measured: the finding comes back); `buf:lint:ignore` is lint's
  and the rule does not run lint. The project's way to suppress a finding is the `.coderipper.toml` allowlist.
- **Module roots** (where a file's imports are relative to) are read from the tracked `buf.yaml`/`buf.yml`/`buf.work.yaml` files: a v1 file's
  directory, a v2 file's directory or the `path:` of each of its `modules:`, a work file's `directories:`; else the project's directory. buf is
  given the top of the working tree as its input and these as its modules (measured: a module root is only found that way when the tool
  runs outside the project). A project that sits in a subdirectory of a repository, or a linked worktree, is compared the same way and its
  findings are named relative to the project.
- **A schema buf cannot compile makes the rule a gap** (a missing import, which includes a Buf Schema Registry dependency since no
  token reaches the tool; a syntax error). Measured: buf builds all of the schemas or none; with one file that does not compile it prints
  `COMPILE` entries (exit 100) and **no violation at all**, even for a real breaking change in another file. So the rule is reported as
  **not run**, naming the file, never clean.
- **A file that was deleted has no `path` in buf's output** (`FILE_NO_DELETE`); it is named from buf's message when exactly one file of the
  baseline or the index matches, else the finding is kept without a location.
- **Only the project's files are reported:** buf walks the module roots on disk, so a finding is kept only for a file the index tracks or the
  baseline had (a removed file is reported by its baseline name; there is no skip list for these: a package of the project called `target` or
  `vendor` is judged). A violation left out is counted, the result says so, and a clean result then becomes **not run**. Output past the findings
  limit is an error.
- **One finding per violation**, at the file and line buf prints, severity and confidence from the catalog (high), subject buf's rule id
  (`FIELD_SAME_TYPE`, `FILE_NO_DELETE`, ...). buf's text is third-party text: control characters are removed and the length is cut.
- **buf 1.73.0 is pinned** for `x86_64-windows`, `x86_64-linux`, `aarch64-linux`, `aarch64-macos` and `x86_64-macos`, as the publisher's bare
  binaries; the hashes are the ones in the release's `sha256.txt`, re-checked against the downloaded files. (`windows_arm64` is not pinned,
  as for gitleaks and osv-scanner.)
- **Conformance and tests.** The fixture runner can give a fixture a history: a `.baseline/` directory is committed first, the fixture proper
  on top of it. `conformance/API-006/` (a field retyped from `int32` to `string`, and a compatible new field) is proven against the real
  buf. `tests/delegated_buf.rs` installs the pinned buf and covers the cases above against it. Every repository in the tests is built by the
  test: **pull-request CI depends on no web site and no day's data** (it downloads the pinned buf from its GitHub release once).

### Known limits
- Only Protocol Buffers: other schema formats (Avro, JSON Schema, OpenAPI, GraphQL) need their own tools. buf's lint and its `WIRE` and
  `WIRE_JSON` breaking categories are not run.
- Whether a retyped field was in use anywhere is not known; the rule reports the schema change.
- A project with a Buf Schema Registry dependency, or with schemas that import a file kept outside its modules, is a gap until the import can
  be resolved (no registry token reaches the tool).
- The `buf.yaml` reader is small (v1 directory, v2 `path:` entries in block or flow style, work-file `directories:` as a block list). A form
  it does not know yields no root; with no root at all the project's directory is the module, and imports that do not resolve make the
  rule a gap, never a clean pass.
- A stray schema in an untracked or ignored directory below a module root that conflicts with the project's (the same message declared twice)
  stops buf from building anything: the rule is a gap. (buf's `--exclude-path` is relative to the tool's working directory, which is a scratch
  directory by design, so it could not be used.)
- Not exercised: a `--workspace` run (the baseline is read from the git history of the checkout the rule is given, and `[buf] baseline` from the
  `.coderipper.toml` in it; a test covers `--project <member>` only).
- A malformed or dependency-bearing `buf.lock` in the project makes buf fail (an error, not a gap). A schema inside a git submodule is not
  tracked by the project's index and is not compared. The configuration is passed twice on the command line, so very many modules (hundreds)
  could reach a Windows command-line limit.
- A path containing `#` or `,` cannot be given to buf (its input syntax): the rule is a gap there.
- Only gitleaks, osv-scanner, lychee, zizmor and buf are pinned. checkov (PyPI only) needs a Python-prerequisite decision.

## 0.4.4 - 2026-10-09 (proposed)

### Added
- **SUP-008 (CI workflows pinned and least-privileged), run by [zizmor](https://github.com/zizmorcore/zizmor)** (MIT; multi-language
  P3, PR 6) under `--profile extended`. zizmor is given the project's *tracked* GitHub Actions files (`git ls-files`): the workflows in
  `.github/workflows/` and every `action.yml`/`action.yaml` (not those below `node_modules`, `vendor`, `third_party` or `target`). It runs
  **offline**, so the rule needs no network and no token and is not sweep-tier. Of what zizmor reports only the three audits that are this
  rule's wording are kept: `unpinned-uses` (an action or reusable workflow referenced by a tag or branch, not an immutable hash), `unpinned-images` (a `container:`,
  `services:` or `docker://` image not pinned to a digest) and
  `excessive-permissions` (the broad default token, `write-all`, `read-all`, a workflow-level write scope). Every other zizmor audit
  (template injection, credential persistence, dangerous triggers, ...) is another rule's business and is not reported as SUP-008.
- **One finding per zizmor finding**, at the file and line of its primary location, severity and confidence zizmor's own, subject the
  `uses:` value (or, for a permission, the place in the file: `permissions`, `jobs.build`). Workflow text is third-party text: control
  characters are removed and the length is cut.
- **The stricter `pedantic` persona is used, on purpose.** Measured against zizmor 1.30.1, its default persona does not report
  `permissions: write-all` or an unpinned `container:` image at all; `pedantic` reports both (and, on the workflows probed, nothing for the audits kept
  that the `auditor` persona adds). A test pins the reason: it fails if the default persona starts reporting `write-all`.
- **A workflow zizmor could not read makes a clean result a gap.** Measured: a workflow with a YAML syntax error beside a valid one is skipped
  with a warning and zizmor exits **0** with `[]`. zizmor is run quietly (`-q`: stderr then holds only warnings and errors, so a long log
  cannot push the warning out of the part kept), and a warning that an input failed to parse, validate or load beside an exit 0 is a partial read (another audit's warning is not): findings carry a note, and a
  clean result is reported as **not run** (`SUP-008 not run: ...`), never clean. A project whose every workflow is unreadable (zizmor exits 3,
  "no inputs collected") and a project with no workflow or action are gaps too.
- **The analysed repository cannot silence the rule** (design 5.2). Measured: a committed `zizmor.yml` or `.github/zizmor.yml` with
  `rules: unpinned-uses: disable: true` drops the findings, and so does a `# zizmor: ignore[unpinned-uses]` comment. `--no-config` and
  `--no-ignores` are passed; a finding that carries such a comment is still reported and says that CodeRipper does not honour the comment.
  (`.gitignore` does not hide a file named on the command line; measured.) The project's way to suppress a finding is the
  `.coderipper.toml` allowlist.
- **zizmor 1.30.1 is pinned** for `x86_64-windows`, `x86_64-linux` (gnu), `aarch64-linux` (gnu), `aarch64-macos` and `x86_64-macos` (every
  build the release has), as the publisher's archives (`.zip` on Windows, `.tar.gz` elsewhere). **The release lists no checksum file**: the
  archive hashes are the SHA-256 digests GitHub computed for each release asset (`assets[].digest` of the release API), re-checked against the
  downloaded archives; the lock pins the extracted executable's hash too.
- **Many workflows are read whole**: file names are passed to zizmor in groups that fit a command line (a Windows command line is cut at
  32 767 characters); a test with 250 workflows checks that none is lost at a seam.
- **Conformance and tests.** `conformance/SUP-008/` (a workflow using `actions/checkout@v4`, and the same workflow pinned to the commit
  the `v4.2.2` tag names) is proven by the fixture runner against the real zizmor. `tests/delegated_zizmor.rs` installs the pinned zizmor
  and runs the fixtures and the CLI against it, including the cases above. zizmor runs offline and every workflow in the tests is written
  by the test, so **pull-request CI depends on no web site and no day's data** (it downloads the pinned zizmor from its GitHub release once).

### Changed
- The delegation framework's run result now carries the tool's stdout (`ToolRun::stdout`), for a tool with no option to write its report to
  a file; the `git ls-files` listing lychee used is now shared (`tracked_listing`). No behaviour change.

### Known limits
- zizmor cannot know what a job *needs*: a workflow-level `contents: write` is reported even when it is needed (the finding carries zizmor's
  confidence), and the allowlist is how to say so. The rule is about *declared* permissions.
- A write scope declared on one job (`jobs.x.permissions: contents: write`) is **not** reported: zizmor treats that as the right way to ask
  for it. A workflow-level `read-all` is reported.
- A `uses:` with no `@ref`, an expression (`${{ matrix.action }}`) or a workflow that is not UTF-8 makes zizmor stop for the whole project
  (exit 1, "no audit was performed"): the rule is then an **error** naming the cause, never clean, and no other file is judged until it is fixed.
- A tracked `action.yml` that is not a GitHub action (another tool's configuration with that name) is warned about by zizmor and keeps
  the rule a gap ("could not read part"). Fixture and example directories are not excluded.
- Whether a pinned hash is the commit the tag names (zizmor's `impostor-commit` audit) and other online audits are not run: the rule is
  offline.
- Workflows outside `.github/workflows` are not read (GitHub does not run them); `dependabot.yml` and pre-commit files are not audited.
- A finding that zizmor reports twice for one cause (a workflow with no `permissions:` block is reported at the workflow and at each job)
  is two findings, with different subjects.
- Only gitleaks, osv-scanner, lychee and zizmor are pinned. buf follows; checkov (PyPI only) needs a Python-prerequisite decision.

## 0.4.3 - 2026-10-09 (proposed)

### Added
- **DOC-010 (documentation links resolve), run by [lychee](https://github.com/lycheeverse/lychee)** (Apache-2.0 OR MIT; multi-language
  P3, PR 5) under `--profile extended`. lychee is given the project's *tracked* Markdown, HTML and text documents (`git ls-files`, so hidden directories such as
  `.github/` are included and a virtualenv, a build directory or another worktree is not; a tracked file below `node_modules`, `vendor`,
  `third_party` or `target` is left out), extracts their links and checks each: a link to a file or directory must exist (a root-relative `/docs/a.md` is resolved against the project root) and a web page
  must not answer `404 Not Found` or `410 Gone`. **The rule is sweep-tier** (it requests web pages): `coderipper sweep --profile extended`
  runs it, `coderipper check DOC-010 --profile extended` runs it with the network permitted, `fast` leaves it alone.
- **One finding per dead link**, at the document and the line it is on, subject the target (project-relative for a local one),
  severity `Low`, confidence `High` for a local target that does not exist and `Medium` for a web page that answered 404 or 410 (a
  site can answer a bot differently from a reader). Link text is third-party text: control characters are removed and the length is cut.
- **A link that could not be settled is not a good link.** A timeout, a failed connection, a rate limit (`429`), a `403` from a site that turns
  bots away and a `5xx` are *not judged*: not findings, and not evidence the link works. A run where no link is dead but some were not
  judged, a project with no links, and a run where lychee skipped a document it could not read (it exits 0 and says so only on stderr:
  measured with a file that is not UTF-8) are each a **coverage gap** (`DOC-010 not run: ...`), never a clean rule. When dead links are found beside
  links that were not judged, every finding says how many.
- **The analysed repository cannot silence the rule** (design 5.2). Measured against the real tool: a committed `lychee.toml` with
  `exclude = [".*"]` makes lychee exit 0 having excluded every link, and a `.lycheeignore` or `.gitignore` entry hides links or whole documents.
  `lychee.toml` and `.lycheeignore` are only read from the working directory, and lychee is run from an empty scratch directory (with `--config`
  naming an empty file as a second guard and `--no-ignore`), so none is read; the project's way to suppress a finding is the `.coderipper.toml` allowlist.
- **lychee 0.24.2 is pinned** for `x86_64-windows`, `x86_64-linux` (gnu), `aarch64-linux` (gnu), `aarch64-macos` and `x86_64-macos`, as
  the publisher's archives (`.zip` on Windows, `.tar.gz` elsewhere); the archive hashes are the ones in the `.sha256` file the publisher
  ships beside each asset, re-checked against the download, and the lock pins the extracted executable's hash too. (The musl, arm, i686
  and windows-arm builds are not pinned.)
- **Conformance and tests.** `conformance/DOC-010/` (a README linking a guide that is not there, and a clean twin whose every link is to a
  file in the fixture) is `needs_network = true` (unproven without `--network` or the tool, not failed) but requests nothing from the
  web. `tests/delegated_lychee.rs` installs the pinned lychee and runs the fixtures and the CLI against it, including the cases above; its
  only link to a closed port is `127.0.0.1:9` ("connection refused", the same every day). **Pull-request CI does not depend on any web site** (no link check requests one; the tests download the pinned lychee from its GitHub release once);
  the one test that does (a gone page on github.com, a live one on example.com) is `#[ignore]` and runs only in the scheduled, non-required
  `.github/workflows/live-tools.yml`.

### Known limits
- Only a `404`/`410` or a missing local target is *dead*. A domain that no longer resolves is reported by lychee as a failed connection, which
  cannot be told from a machine that is offline, so it is *not judged* (it makes the result a gap rather than a finding).
- `#fragment` links are not checked (the anchors a renderer generates differ from lychee's), nor are mail addresses, other URL schemes,
  or links inside code blocks. The rule is sweep-tier even for a project whose links are all local: a run without the network permission
  reports it as a gap and does not run lychee `--offline`.
- Links to `localhost` or `127.0.0.1` (a development server) cannot be reached from a checker and so are *not judged*: a README that
  mentions one keeps the rule a gap on every run, unless a dead link is found beside it.
- A root-relative link (`/docs/a.md`) is resolved against the project root, the way GitHub reads it. A site served from a subdirectory
  (`static/`, `public/`) reads `/css/x.css` differently, and such a link is reported as a missing file.
- Only tracked documents are read (an untracked or ignored file is not), a file system that ignores case can say a link exists that
  does not on Linux, and the file named in a finding is the repository's own text (control characters in it are removed in the detail).
- A busy project's links to rate-limited hosts (GitHub, say) may keep the rule a gap on some days. CodeRipper does not pass lychee a
  `GITHUB_TOKEN` (the tool runs with a scrubbed environment).
- Only gitleaks, osv-scanner and lychee are pinned. zizmor and buf follow, one per release; checkov (PyPI only) needs a Python-prerequisite decision.

## 0.4.2 - 2026-10-09 (proposed)

### Added
- **SUP-002 (dependencies free of known advisories) and SEC-006 (no known exploitable dependency vulnerabilities), run by
  [osv-scanner](https://github.com/google/osv-scanner)** (Apache-2.0; multi-language P3, PR 4) under `--profile extended`. osv-scanner reads
  the lockfiles, manifests and SBOMs it knows anywhere under the project (but not inside a `node_modules` directory, even with `--no-ignore`), resolves each package to an exact version and asks osv.dev
  which advisories cover it. **Both rules are sweep-tier (they use the network):** `coderipper sweep --profile extended` runs them,
  `coderipper check SUP-002 --profile extended` runs one with the network permitted, and `fast` leaves them alone.
- **One finding per advisory group** (advisories that osv-scanner treats as the same flaw) of one package in one lockfile, at the lockfile
  (no line), subject `ecosystem:name@version`, so the allowlist can name `check` + `file`. Severity follows the group's highest CVSS
  score (9.0 and up `Critical`, 7.0 `High`, 4.0 `Medium`, below `Low`); an advisory with no score is `High`, not hidden. Confidence is
  `Medium` for SUP-002 and `Low` for SEC-006. Advisory text is third-party text: control characters are removed and each summary is cut short.
- **SEC-006 is narrower than SUP-002, and it does not know whether the flaw is reachable.** It reports the groups scored 7.0 or higher
  (or unscored) as a "known high-severity advisory" (or "known advisory with no severity score"), never as "exploitable", and every
  SEC-006 finding says reachability is not analysed. The rule's record says the same in `checked_today`; the rule keeps its id. Reachability is call analysis, which osv-scanner offers only for Go and Rust and does
  by building the project's code (a Rust build script runs), so it is not run. A SEC-006 finding means a serious advisory covers the pinned
  version, not that the project can be attacked through it.
- **The analysed repository cannot silence these rules** (design 5.2): osv-scanner reads an `osv-scanner.toml` in every directory it
  scans (its `IgnoredVulns` drop advisories) and honours `.gitignore`; CodeRipper runs it with `--config` naming an empty file and
  `--no-ignore`, so neither a committed `osv-scanner.toml` nor a `.gitignore` entry hides a lockfile or an advisory. Both were measured
  against the real tool (an ignored advisory vanishes from a plain osv-scanner report and stays in CodeRipper's).
- **A partial read is not a clean result.** osv-scanner names a lockfile it could not read only on stderr (measured: exit 127 when nothing
  else was found, exit 1 beside advisories); that is `tool_failed` (exit 3) naming the file, and so is an empty report with anything on
  stderr. Findings that were read beside an unreadable lockfile are still reported, each with a note that part of the project was not judged. Exit `128` (no package sources found) is a **coverage gap**, not a clean rule: nothing was judged. Exit `1` with no findings in
  the report, an unreadable report, or any other exit code is a failure.
- A run that asks for both rules runs osv-scanner once (the two rules share the report).
- **osv-scanner 2.6.0 is pinned** for `x86_64-windows`, `x86_64-linux`, `aarch64-linux`, `aarch64-macos` and `x86_64-macos`, as the
  publisher's bare binaries; the hashes are those in its `osv-scanner_SHA256SUMS`. (The windows-arm64 build is not pinned yet.)
- **Conformance: `many = true` in `expect.toml`.** An expectation is met by exactly one finding; a rule that reports what an outside
  database holds today reports a number a fixture cannot fix, so an expectation may say "one or more at this file". None is still a miss
  and a finding elsewhere is still unexplained. `conformance/SUP-002/` and `conformance/SEC-006/` (a lockfile pinning lodash 4.17.15, and a
  clean twin) use it and `needs_network = true`: they are `unproven` without `--network` (and without the tool), not failed.
  `tests/delegated_osv.rs` installs the pinned osv-scanner and runs the fixtures and the CLI against it; it needs the network
  (`CODERIPPER_SKIP_NETWORK_TESTS=1` skips it). **Pull-request CI does not depend on the day's database for a clean answer**: the clean
  twin's one package is a name in the fixtures' own scope that no registry holds (so no advisory can ever list it), and the defective
  twin pins lodash 4.17.15 (advisories for years; `many = true` absorbs new ones). A real package with no advisory today is checked by
  a canary test (`#[ignore]`) that only the new scheduled, non-required workflow `.github/workflows/live-tools.yml` runs; its failure is a signal.
- Library: `DelegatedModule` now declares `needs_network` (its osv-scanner rules do).

### Changed
- **A rule that needs the network no longer runs in a `fast` run under `--profile extended`**; before, no rule delegated to a tool needed
  one. `check <id>` naming such a rule gives it the network, as naming a network check always has.

### Known limits
- Only gitleaks and osv-scanner are pinned. lychee, zizmor and buf follow, one per release; checkov (PyPI only) needs a Python-prerequisite decision.
- The advisory database is queried live, so a result is true of the day it was read; a lockfile's packages are judged by exact version
  and osv-scanner's extractors (Cargo.lock, package-lock.json, yarn/pnpm, poetry/pip, go.mod, Gemfile.lock, and the rest it supports).
  A manifest without a lockfile may be resolved through deps.dev (osv-scanner's default), which is not deterministic.
- CodeRipper runs osv-scanner with a scrubbed environment, which has no proxy variables (not measured): a machine that reaches osv.dev
  only through `HTTPS_PROXY` should get `tool_failed`, never a clean rule.

## 0.4.1 - 2026-10-09 (proposed)

### Added
- **The delegation framework, and the first delegated rule: SEC-002 (no committed secrets), run by [gitleaks](https://github.com/gitleaks/gitleaks)**
  (multi-language P3, PR 3b). `coderipper::module::DelegatedModule` runs rules through tools the cache installs. It resolves the tool
  through a `tools::ToolEnv` (lock, cache, consent, fetcher), runs it with a scrubbed environment, an empty scratch directory as its working
  directory and the run's limits (the process tree is killed on a timeout), and reads only its machine-readable output. A tool whose
  output cannot be read is `tool_output_unreadable`, never "no findings"; a non-zero exit is `tool_failed` with the tail of stderr.
- **SEC-002 under `--profile extended`**: `gitleaks git` scans the whole history (a secret committed and later deleted is still
  reported), with `--redact`, so the value of a secret is never read into CodeRipper and cannot reach a finding, a log or the JSON output.
  Each leak is a `High`-severity finding at `file:line`, subject the file (so the allowlist can name `check` + `file`), confidence
  `Medium` (`Low` for gitleaks' generic entropy rule). It sees gitleaks' own rule set at the pinned version, and nothing outside git.
- **A missing tool is a coverage gap, never a failure.** Not pinned, no build for this platform, or not installed and not allowed to be
  (`consent_not_given`): the rule is reported as not run (`coderipper: note: SEC-002 not run: ... run: coderipper tools install gitleaks
  --install-tools`), counted as skipped in the coverage line, and the exit code is untouched. An error is reserved for a tool that was
  asked for and could not be had or trusted: a `checksum_mismatch`, a refused archive, an install that failed after `--install-tools`.
  The coverage figure does not count the claim as covered while the tool is not installed on that machine.
- **The analysed repository cannot silence SEC-002** (design 5.2): gitleaks is run with its default rules only, `--ignore-gitleaks-allow`,
  and the repository's **git directory** as its source, so a committed `.gitleaksignore`, `.gitleaks.toml` or `gitleaks:allow` comment is not
  honoured. The project's way to suppress a finding is the `.coderipper.toml` allowlist (check + file), which is visible in review.
- **Scope**: a project in a subdirectory of a repository gets the leaks under it, named relative to it (history is the repository's);
  a path that is not a git repository with a commit is `tool_failed` (exit 3), never a clean rule; a relative `project_root` is made absolute.
- **A scan that did not read the history is a failure**: gitleaks exits 0 with an empty report when the `git` it runs fails (a repository
  git calls unsafe, say). Its log is checked as a guard: an `ERR` line, no commit count, or "0 commits scanned" in a repository that has
  commits makes the rule `tool_failed` (exit 3). The log can only turn "nothing found" into a failure, never the reverse.
- **A shallow clone is a gap too**: gitleaks sees only the commits that were fetched, so an empty report from a shallow repository (CI's
  default checkout) is reported as not run (`git fetch --unshallow`), never as clean. Findings in a shallow clone are still reported.
- A run in which a rule did not run for want of its tool no longer prints a bare `coderipper: no issues found`: it says
  `no issues found by the rules that ran (N not run: see the notes on stderr)`, and the JSON summary line gains a `notes` array
  **only then** (every other run keeps exactly its keys). The coverage line's `not applicable here` count now reads `not run here`.
- **`--install-tools` and `--tools-lock FILE` on `fast`, `sweep`, `check` and `conformance`** (and so `cargo coderipper`). Without
  `--install-tools` a run downloads and writes nothing.
- **gitleaks 8.30.1 is pinned** for `x86_64-windows`, `x86_64-linux`, `aarch64-linux`, `aarch64-macos` and `x86_64-macos`. The archive
  hashes are those in the publisher's `gitleaks_8.30.1_checksums.txt`; each member's hash was computed from the verified archive.
- `coderipper conformance --module delegated` runs the SEC-002 fixtures (`conformance/SEC-002/`, a seeded committed key and a clean twin
  holding a placeholder) against the real tool. Without the tool the rule is `unproven`, not failed. `tests/delegated_gitleaks.rs` installs
  the pinned gitleaks and runs the fixtures and the CLI against it; it needs the network once (`CODERIPPER_SKIP_NETWORK_TESTS=1` skips it).
- Library: `RuleStatus::Unavailable`, `RuleResult::tool_unavailable`, `TOOL_UNAVAILABLE` (only a built-in, in-process module may report a
  tool gap; from an external module it is a `protocol_mismatch`), `RunResult::notes`, `tools::ToolEnv`, `run_checks_in_with_tools` and
  `run_workspace_in_with_tools`. `run_checks_in` and `run_workspace_in` keep their signatures and use `ToolEnv::from_environment()`,
  which has no consent to install.

### Changed
- `coderipper tools list` now lists gitleaks (the shipped lock is no longer empty).

### Known limits
- Only gitleaks is pinned. osv-scanner, lychee, zizmor and buf follow, one per release; checkov (PyPI only) needs a Python-prerequisite decision.
- SEC-002 reads history through git, so it needs a git repository (a project outside git is `tool_failed`); a secret gitleaks has no pattern for is not seen.
- A `Composite` of a `DelegatedModule` with an external module counts as not in process, and then refuses a tool gap as a protocol mismatch: compose built-in modules only.

## 0.4.0 - 2026-10-09 (proposed)

### Breaking
- `coderipper::tools::ToolEntry` and `ToolError` are now `#[non_exhaustive]`, and gained fields (`archive`, `member`, `file_sha256`) and a
  variant (`ArchiveRefused`): struct-literal construction and exhaustive matches outside the crate stop compiling. Pre-1.0, so the
  second number moves (0.3.x was never published). Later additions are non-breaking.

### Added
- **Tools can be installed from an archive** (multi-language P3, PR 3a): a lock entry may name `archive = "tar.gz"` or `"zip"`, the
  `member` to take out (a `/`-separated path of safe components) and `file_sha256`, the member's SHA-256; the three go together or the
  lock is `tools_lock_invalid`. `sha256` is then the archive's (what a publisher's checksum file lists). The archive is hashed before it
  is opened, unpacked in memory, and the member is hashed against `file_sha256` before anything is written; the installed file is
  re-checked against `file_sha256` each time it is resolved. Only the member is written.
- **Archives are refused whole** (`archive_refused`, exit 3 from the CLI) if any entry, wanted or not, has a name that could leave the
  directory (`..`, absolute, a drive, a backslash, a NUL, not UTF-8) or is a symlink, hardlink, device or fifo; so is an archive with two
  entries of the member's name (tar only: the zip reader folds a repeated name into the last entry, so a zip duplicate is not
  reported, but the member's hash still binds what is written) or whose member is not a regular file. A member over the size limit
  is `tool_install_failed`, not truncated; the decompressed tar stream is bounded too, and reaching its bound is an error (a cut on an
  entry boundary would otherwise leave later entries unchecked). An archive that is not the declared kind, or lacks the member, is `tool_install_failed`.
- New dependencies, all pure Rust: `flate2`, `tar` (without `xattr`), `zip` (the library only reads zips; the tests write them).
- `ToolEntry` and `ToolError` are now `#[non_exhaustive]` (they gained fields/variants; this makes the next addition non-breaking).
  Building `ring` needs a C compiler; nothing else here does.
- README: a note that `ring` (C and assembly, through `ureq`'s `rustls`, `cli` feature only) is the one non-Rust dependency, and that
  replacing it is wanted.

### Changed
- `coderipper tools install NAME` with a name the lock does not have is now exit **2** (usage), not 3, and nothing is installed even for
  the valid names given beside it. The message still begins `tool_missing`. A tool known for other platforms only stays exit 3.

### Known limits
- The shipped lock is still empty: the delegations (gitleaks, osv-scanner, lychee, zizmor, buf; checkov needs a pip installer) follow.
- `--install-tools` is still only on `tools install`; it joins the run commands with the first delegation.

## 0.3.7 - 2026-10-09 (proposed)

### Added
- **The tool cache** (multi-language P3, PR 2): the isolated place, and the policy, for the external tools delegated rules will use.
  `coderipper::tools` (`ToolsLock`, `ToolCache`, `Consent`, `Fetcher`, `DefaultFetcher`, `ToolError`) and `coderipper tools list` /
  `coderipper tools install [NAME...] --install-tools [--tools-lock FILE]`.
  - Tools live at `<tools dir>/<tool>/<version>/<file>` (an absolute path); the tools directory is `CODERIPPER_TOOLS_DIR`, else
    `tools` beside the build cache. Nothing is written to a `PATH` or any system location.
  - `tools.lock` pins, per tool and platform, version, source, SHA-256 and SPDX licence. Names that become path components are
    validated (no separators, no `..`, no Windows reserved names, unique ignoring case); a source is `https://`, `http://` on this
    machine (userinfo and backslashes refused), or an absolute `file://` path (no percent-decoding). An `https://` download may
    redirect but never down to `http://`.
  - Nothing is fetched, written or deleted without `--install-tools`; otherwise the error is `consent_not_given` with the exact
    command (naming the same `--tools-lock` when one was given). A download is hashed before anything is written, so a mismatch is
    `checksum_mismatch` and leaves no file. An installed file that no longer matches its lock entry is reported and left alone
    without consent, and replaced with it. Other codes: `tool_missing`, `tool_unavailable_for_platform`,
    `download_failed`, `tool_install_failed`, `tools_lock_invalid`.
  - New dependencies: `sha2`, and `ureq` (rustls) behind the `cli` feature for the download.

### Known limits (deliberate for this PR)
- The shipped lock is empty: no tool is pinned until the delegation PR that needs it. The installer handles a single-file binary
  only; archives, `cargo install`, `npm` and `pip` installers come with the first tool that needs them.
- There is no interactive prompt and no user configuration file yet; `--install-tools` is the only consent. `tools bundle` and
  `tools install --from` (offline sets) are not built; a `file://` source covers a mirror for now.
- `--install-tools` is accepted by `coderipper tools install` only; the run commands do not take it until a delegated rule uses a tool.

## 0.3.6 - 2026-10-09 (allocated by the PM)

### Added
- **The language-neutral module and its first five rules** (multi-language P3, PR 1), behind `--profile extended`: `SUP-001` (a
  committed lockfile for an application; CI installs in the strict mode), `SUP-011` (vendored code excluded from analysis
  configuration), `DOC-005` (decision-record status and supersession links), `DOC-009` (a glossary exists; no term defined twice),
  `WSP-001` (a default code owner). Each reads the tracked files at `HEAD`, reports under its catalog id, honours the
  `.coderipper.toml` allowlist, and is proven by a seeded-defect fixture and a clean twin under `conformance/<rule>/`. Each is a
  narrow reading of a broader rule; the module documents what it does not see (for example, `WSP-001` judges the owner, not an
  inventory with importance and stage of life, and `DOC-009` does not judge how terms are used). The `DOC-009` fixture proves the
  missing-glossary reading; the duplicate-term reading is covered by unit tests only.
- `coderipper::module::NeutralModule`, `coderipper::module::Composite` (modules asked as one, with one allowlist and one rule-id set),
  `coderipper::Profile`, `run_checks_in` and `run_workspace_in` (the existing `run_checks` and `run_workspace` are `Classic`),
  `coverage::for_missing_module_with`.
- `coderipper check <RULE> --profile extended` runs one neutral rule; `coderipper conformance --module neutral` judges them.
- Coverage is derived per rule and language from what each claim really reads. A claim may name its languages
  (`RuleClaim::languages`); `SUP-001` reads Cargo and npm-family manifests only, so a Python or Go project shows it as not yet
  implemented, while the other four (which read file kinds, not languages) are covered for every language. A workspace run takes the
  rules once, at the workspace root.
- Catalog records gain `checked_today`: what the check judges now and what it does not. The five records say so (`WSP-001` judges a
  default owner, not an inventory with importance and stage of life; `DOC-009` a glossary's existence and duplicate terms, not
  usage; `DOC-005` status and supersession links, not references to enforcing rules; `SUP-001` Cargo and npm only).

### Known limits (found by the independent audit; deliberate for this PR)
- A tracked file that cannot be read is skipped by the rule that wanted it, not reported as an error (only a project that is not a
  git repository with a commit is an error for every rule).
- `check <RULE> --profile extended` for a rule that does not apply here (for example `DOC-005` in a repository with no decision
  records) fails the run as "no verdict", because the host treats a module that skips every requested rule as having given none.
- Files are read one `git show` at a time; a project below the repository root sees only its own directory (so a repository-level
  `CODEOWNERS` above it is not seen).

### Changed
- `--profile extended` now also runs these rules, so it can report findings (and, with `--deny`, fail) where it only printed the
  coverage report before. `classic`, the default, is byte-for-byte what it was.

## 0.3.5 - 2026-10-09 (proposed; the PM allocates the number at gate time)

### Added
- **The coverage report and `--profile`** (multi-language design sections 4.4, 6.4, 10.2). `coderipper::coverage` joins the rule
  catalog with what a module claims and has *proven* (a claim with a conformance proof is covered; one without is counted as a
  gap, not as coverage) and with this run's outcomes (clean, findings, skipped, could not run). `--profile classic|extended`
  (default `classic`) and `--coverage[=full]` print it: one line per language, a "Not yet implemented" section, and one
  `coderipper-coverage` JSON line per language before the summary line.
- **A gap never fails a run** (the owner's ruling): coverage is information about CodeRipper's own incomplete implementation, worded
  as such, and no exit code depends on it. Exit codes are exactly as before.
- **One stderr line for a language with no module** under `classic`: `coderipper: typescript: 14 source files found, not
  checked (classic profile; see --profile extended)`, for a manifest plus at least one source file among the files git tracks.
  Stdout and JSON are unchanged, so nothing that reads them changes.
- `RunResult::outcomes` (how each requested rule fared). The built-in Rust module marks the four claims its conformance fixtures
  prove; a test fails if that list and the fixtures disagree.
- No behaviour change under `classic` apart from the stderr line.

## 0.3.4 - 2026-10-08 (proposed; the PM allocates the number at gate time)

### Added
- **`coderipper::conformance` and `coderipper conformance`**: how a module earns a claim to cover a rule (multi-language design
  section 6.2). Each rule has a seeded-defect project and a clean twin under `conformance/<rule>/`, each with an `expect.toml`
  naming where the rule must report (or, for the twin, nothing). The runner copies each into a throwaway git repository, runs the
  one rule, and calls it `proven` only if every expectation is met, nothing unexplained is reported, and the twin is silent.
  A claim with no complete pair is `no fixture`; one that needs the network is `unproven` unless `--network`. `--require-proven`
  turns anything short of proven into exit 1 (for a CI job).
- Fixtures for the four original checks that can run offline: `reachability`, `unused-parameters`, `unused-return-values`,
  `version-consistency`. `ci-protection-presence` needs a GitHub repository and stays claimed but not earned. A test puts the defect
  into a clean twin and requires the real module to fail it, so the passes are not vacuous.
- No behaviour change for the other commands or `run_checks`.

## 0.3.3 - 2026-10-08 (proposed; the PM allocates the number at gate time)

### Added
- **The whole rule catalog**: `Catalog::builtin()` now holds 221 rules: the 216 of the owner's knowledge base (informed by it, written
  in CodeRipper's own words: statement, rationale, remediation, applicability, related rules; every one `experimental`) and the five
  original checks. Records are in `rules/<domain>.toml` (the concurrency domain is `concurrency.toml`: `con` is a reserved device name
  on Windows).
- **`docs/rules/`**: a guide page per domain (the problem, the practices, the cautions, and a table of where each rule is checked, which
  says "no check yet" for everything that is not implemented), the verification model, the contested-guidance register and language
  profiles, the lessons behind the rules, and a reading list.
- Nothing the command or `run_checks` does has changed: the catalog is read by nothing yet, and no new rule runs.

## 0.3.2 - 2026-10-08 (proposed; the PM allocates the number at gate time)

### Added
- **`coderipper::catalog`**: the rule catalog of the multi-language design (P2, first PR). A `Rule` is a record in CodeRipper's own
  words (statement, rationale, scope, network, unit, default severity, `kb_refs`, aliases, lifecycle); `Catalog::builtin()` loads the
  records under `rules/`, and `Catalog::parse` loads any set of record files strictly (an unknown or missing field, a blank statement, an
  ID or alias claimed twice is an error naming the file). The five existing checks have records, and a test fails if a record and its
  check disagree about scope, network or unit.
- `Scope`, `Unit` and `Network` can be deserialized (`local` / `network` for `Network`).
- No behaviour change for the command or `run_checks`: nothing reads the catalog yet.

## 0.3.1 - 2026-10-08 (proposed; the PM allocates the number at gate time)

### Added
- **`coderipper::module`**: the module protocol of the multi-language design (P1). A `Module` answers `describe` and `check`; the five
  built-in checks now run behind `RustModule`, and `ExternalModule` speaks the protocol to a child process (JSON lines, a scrubbed
  environment, wall-clock and output limits, the whole process tree killed on a timeout). `reconcile` is what the host believes: a rule
  that got no verdict (crash, hang, silence, a wrong count, a missing summary) is an error, never a clean run. `run_module` runs any
  module through the same validation and allowlist as `run_checks`.
- No behaviour change for the command or `run_checks`: every existing test passes unedited and the JSON output of a fixed fixture is
  byte-identical before and after. Nothing selects an external module yet (discovery and the catalog are later phases).

## 0.3.0 - 2026-10-06

CodeRipper becomes three things at once: a library, a command that is also a cargo subcommand, and (planned, not in this
crate) a hosted service. This is the library's first release.

### Breaking
- **The data types are `#[non_exhaustive]`**: `Finding`, `Location`, `Severity`, `Confidence`, `FindingError` (and its variant),
  `CheckContext`, `Scope`, `Unit`, `Network`, `Tier`, `ApiError`, `CacheConfig`, `RunResult`, `WorkspaceRun`, `RepoRef`, `GhCli` and the
  four unit-struct checks, so a field or variant can be added later without breaking anyone. Build them with `Finding::new` +
  `.location()` / `.subject()` / `.positive_control()` / `.member()`, `Location::new`, `CheckContext::new`, `ApiError::new`,
  `RunResult::new`, `RepoRef::new`, `CacheConfig::new` + `.with_wait()` / `.with_max_bytes()`, and `ReachabilityCheck::new()` (and the
  other built-in checks), and match enums with a wildcard arm.
- **`Check` and `Github` are `Send + Sync`**, so checks run on a thread pool or in a service. A method added to either later will
  have a default body.
- **`CheckContext::new(project_root)`** takes the project alone; the portfolio root (which no built-in check reads) defaults to the
  project's parent and is set with `.portfolio_root(path)`. `Check::scope()` has a default (`Scope::Project`).
- **An unknown check id is an error**, no longer a clean empty run: the library returns it in `errors`, the command exits 2 with the
  list of checks. Two checks sharing an id are refused.
- **Exit codes.** `coderipper` now exits 0 (clean), 1 (a finding at or above `--deny`), 2 (usage error: bad flag, unknown check id,
  a project path that cannot be read) or 3 (the audit could not be completed: a check could not run, or the command failed). Before, a
  check that could not run and a bad project path both exited 1, and findings could not fail a run at all.
- The command-line plumbing in the library (`UnitFilter`; in `build_cache`: `config_from_env`, `status`, `prune_to_cap`, `take_stats`,
  `render_stats`, `MARKER`, `RepoDirInfo`, `BuildStats`) is no longer public (it was only ever for the binaries).

### Added
- **`run_checks_with`**: run your own `Check` (or any list of checks) through the host's validation and the project's allowlist.
  `run_checks` is now a wrapper over it.
- **`cargo coderipper`**: a second binary; a bare `cargo coderipper` is `fast`.
- **`--deny <info|low|medium|high|critical>`** on `fast`, `sweep` and `check`. Off by default (findings print but never fail the run, like
  clippy warnings); CI writes `--deny medium`.
- **`--message-format json`**: one JSON object per line with a `"reason"` (`coderipper-finding`, `coderipper-summary`).
- `--version`; `coderipper::anyhow` and `coderipper::serde_json` (re-exports of the types in the trait signatures); `Debug` / `Clone` /
  `PartialEq` / `Hash` where a library user expects them.
- A `cli` cargo feature (default on) gates `clap` and the two binaries: `default-features = false` is the library alone.
- Crate documentation, `#![warn(missing_docs)]`, three runnable examples (each run by a test), golden files for the `Finding` JSON and
  the `.coderipper.toml` format, and `rust-version = "1.89"` (where `File::try_lock`, used by the build cache's lock, was stabilised;
  1.88 fails to compile it, measured).
- CI jobs: docs (`-D warnings`), the library alone, MSRV, `cargo package`, and cargo-semver-checks on pull requests.

### Changed
- The absence-claim rule in `Finding::validate` matches whole words: "10 threads", "version 1.0" and "casino" are no longer rejected as
  claims of an absence.
- The `serve` subcommand, which only ever said "not implemented", is hidden from `--help`.
- The package no longer ships `docs/`, `.github/`, `codecov.yml` or `tests/`; the README, the package description and the command's
  `--help` no longer promise dependency checking or a server, which do not exist.

### Fixed
- Windows: the `\?\` prefix of a canonicalized path no longer appears in messages and JSON.

## 0.2.13 - 2026-10-04

### Changed
- Dependency `toml` 0.9 to 1.

## 0.2.12 - 2026-10-03

### Added
- **`--workspace`** on `fast`, `sweep` and `check`: runs the checks over every member of the cargo workspace containing the project (the root or any
  member's directory). Checks that judge the whole repository (`version-consistency`, `ci-protection-presence`) run once, at the workspace root;
  checks that judge a package run once per member, in sorted order, each exactly as `--project <member>` runs them. Findings carry a new optional
  `Finding.member` (the cargo package name) and lead with it. A member that fails does not stop the others (the run still exits non-zero). stderr shows
  `coderipper: member <name> (i/n)` per member and a one-line summary.
- **Cost to know about:** while a `--workspace` run is in progress it holds the build cache's lock for that repository, so another coderipper run on the
  same repository builds without the cache (correct, slower) and says so. Not measured yet on a large workspace.

## 0.2.11 - 2026-10-03

### Added
- The session checkout used by `--workspace` (no command used it yet in this version): one git checkout for a whole run, each member rewritten in place and
  restored with `git checkout`, never with an old mtime (which would let a dependent link against the rewritten build); a failed restore is retried, then
  stops the run; the session holds the cache lock for the run and builds in `<cache dir>/target`.

### Fixed
- Two tests that CI found over-strict: one matched a random temporary directory name (a flake that could fail any run, not caused by this version), and one
  assumed a git behaviour (a file rewritten with identical bytes gets a new mtime on restore) that holds on git 2.55 but not on CI's git versions.

## 0.2.10 - 2026-10-03

### Added
- `Check::unit()` (`Unit::Package` or `Unit::Repository`) says whether a check judges one cargo package or the whole repository
  (`version-consistency` and `ci-protection-presence` judge the repository), `UnitFilter` lets the host run one kind or the other, and
  `package::workspace_members` lists a workspace's members in a stable order. Groundwork for `--workspace`; no CLI change yet.

## 0.2.9 - 2026-10-03

### Fixed
- **A build could be served another CodeRipper run's compiled copy of the package it was analysing (affects 0.2.7 and 0.2.8
  only).** Each check makes its checkout and rewrites it *before* taking the build-cache lock, and cargo calls a unit fresh when
  no source file is newer than the cached artifact. A run that waited for the lock (or was slow to reach it) while another run
  built the same unit into the shared cache therefore reused that run's compile, rewrite and diagnostics, and reported that
  run's findings with no error. The merged code was **reproduced** to do this (a test with two checkouts of one repository and
  a shared cache: the second build reported the first build's unit as fresh, for two builds of the same kind and for a
  `--lib` build followed by an `--all-targets` build). It needs two separate `coderipper` processes overlapping on the same
  repository; one process running several checks in a row, and any run with `CODERIPPER_CACHE=off`, were not affected.
  Right after taking the lock a run now sets every file of its checkout to the current time, so cargo recompiles the package.
  If that is impossible the run builds without the cache, releases the lock, and says why.
  **If you ran two overlapping runs on one repository with 0.2.7 or 0.2.8, discard the later run's findings and re-run it alone.**

## 0.2.8 - 2026-10-03

### Changed
- Codecov's pull-request statuses are informational: coverage is a signal, not a gate (`codecov.yml`). `coverage.yml` says what the
  number covers.

## 0.2.7 - 2026-10-03

### Added
- **Shared dependency-build cache.** The checks that compile your package build in a persistent target directory per repository and
  toolchain, outside your project (`CODERIPPER_CACHE_DIR`, else `%LOCALAPPDATA%\coderipper\build`, `$XDG_CACHE_HOME/coderipper/build`
  or `~/.cache/coderipper/build`), guarded by CodeRipper's own lock with a bounded wait, with a size cap (`CODERIPPER_CACHE_MAX_GB`,
  20) and `coderipper cache status|prune`. Measured on `fuel-core`: 234 s cold, 90 s warm. `CODERIPPER_CACHE=off` disables it. Each run
  that built something ends with one stderr line (`coderipper: cache <dir> - N units fresh, M compiled`).
  *Known defect in this version: see 0.2.9.*

## 0.2.6 - 2026-10-02

### Added
- A separate, non-required `Coverage` workflow (cargo-llvm-cov, uploaded to Codecov).

## 0.2.5 - 2026-10-02

### Added
- **`ci-protection-presence`** (sweep tier, network): reports a repository whose default branch requires no status checks. Reads
  `enforcement_level` and the required contexts, and repository rulesets, never GitHub's `protected` flag (which is true for branches that
  enforce nothing).

## 0.2.4 - 2026-10-02

### Added
- **`version-consistency`**: the packages of a project share one version, except a package that tracks another project's (`[[tracks]]`).

## 0.2.3 - 2026-10-02

### Added
- A workspace member can be a project (`--project <member directory>`): the checkout holds the whole repository, only the member is
  rewritten and built, and findings are package-relative.

## 0.2.2 - 2026-10-02

### Changed
- `reachability` analyses packages with a library plus binaries: it builds only the library and does not report an item that a bin, test,
  example or bench reaches by name.

## 0.2.1 - 2026-10-02

### Added
- **`unused-parameters`** (Rust): function parameters rustc's `unused_variables` reports as unused.

## 0.2.0 - 2026-10-02

### Added
- Allowlist entries that no longer suppress anything are reported as `Info` findings (stale-this-run detection).

## 0.1.0 - 2026-10-01

### Added
- The host (the `Check` trait, the `Finding` schema, the allowlist, the CLI: `fast`, `sweep`, `check`) and the first checks:
  **`reachability`** (dead code, including `pub` items rustc skips) and **`unused-return-values`**.
