# Design note: the next Rust mechanical rules of item 11 (WSP-008, SUP-003, RDB-001)

> Proposal; WSP-008 is built. Written by the coderipper lane at `origin/main` 1cd58cab, 2026-12-13. `REMAINING.md` marks all three `unswept`:
> each needs a sweep before it is built, recorded privately.

## WSP-008: repositories agree on their conventions

The catalog statement: formatter settings, lint strictness, minimum toolchain version and CI templates agree unless a recorded reason says
otherwise. The other repositories are the ones already declared with `[[sibling_repository]]` (WSP-006's list), read from their index and
committed `HEAD`, so no new key and no disk walk.

**Compared, this repository against each sibling:**

| item | read from |
| :--- | :--- |
| minimum Rust | `rust-version` in the root `Cargo.toml` (`[package]` or `[workspace.package]`) |
| formatter settings | the keys and values of `rustfmt.toml` / `.rustfmt.toml`; a missing file is the empty set |
| lint strictness | the `[lints]` / `[workspace.lints]` tables, lint name to level |
| pinned toolchain | `channel` of `rust-toolchain.toml` |

One finding per item and sibling, naming both values. CI templates are left out of the first build: two workflows that do the same work
differ in text, and no comparison of them has been tried.

**Recorded reason:** the existing `[[allow]]` entry for the rule, which already requires one. A declared sibling that cannot be read is a
finding, as in WSP-006 and WSP-003. No sibling declared: `not run`. Low severity, Medium confidence. The rule cannot say which side is
right, and says so.

## SUP-003: dependency licences satisfy policy

Two ways. **(a) Delegate `cargo-deny check licenses`** (planned in `sup.md`): reads the project's `deny.toml`, resolves the graph with cargo,
needs a `tools.lock` row. **(b) Native:** `licence_compat.rs` (SUP-026) already decides SPDX compatibility, but a dependency's licence is not
in `Cargo.lock`; it is in the registry sources or behind `cargo metadata`, which needs them downloaded.

**Recommend (a).** It is the tool the portfolio's Rust projects would use, the policy stays in the project's own file, and it adds no second
table to keep. No `deny.toml`: `not run`, never clean (a default policy of ours would be a licence decision made for the project). Before
building: check whether `cargo-deny` needs to run inside the project (the delegated runner never does) and take the answer to the delegate
design if so. TypeScript and Python stay uncovered and the claim says Rust only.

**Checked 2026-12-13 (cargo-deny 0.20.2):** it need not run in the project. From an empty directory, `cargo deny --format json --manifest-path
<project>/Cargo.toml --config <deny.toml> --frozen check licenses` reports one JSON diagnostic per rejected crate and a summary line (on
stderr), exit 4, and leaves the project unchanged. `--frozen` needs the registry sources already present; without them the result is a gap,
never clean. **Built 2026-12-13** (`src/module/delegate/cargo_deny.rs`), sweep recorded privately. A missing policy file makes
cargo-deny fall back to a reject-everything default, so the delegate chooses the file itself.

## RDB-001: the code matches the formatter

`rustfmt --check --edition <from Cargo.toml>` over the tracked `.rs` files copied into a scratch directory together with the tracked
`rustfmt.toml`, the same way jscpd gets a copy. One finding per file that differs, Low severity, High confidence. `rustfmt` comes from the
toolchain that runs the check, so results can differ between toolchains: the finding names the version. It runs no project code. A CI job
that already runs `cargo fmt --check` makes this a duplicate, so it is worth building mainly for repositories with no such job; it goes
last. Prettier and Ruff are not designed here.

**Built 2026-12-13** (`src/module/delegate/rustfmt.rs`), with one change: each file is fed to `rustfmt` on stdin instead of being copied, because
a missing module file aborts a whole `rustfmt --check` run. Sweep recorded privately.

## Order

WSP-008 (native, no new tool), SUP-003, RDB-001.

— lane: coderipper
