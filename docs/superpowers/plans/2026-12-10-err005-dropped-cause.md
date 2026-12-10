# ERR-005 design: an error's cause is dropped when it is rewrapped

Status: slice 1 built. Base: `origin/main` 809293d.

## What the check reads (slice 1: Rust, native, `syn`)

`x.map_err(|_| <expr>)`, and the same with a named but unused-by-convention parameter (`|_e|`): the closure cannot
use the original error, so the new error cannot carry it as its cause. That is the half of the rule that is
decidable from the source. Whether the new message says what was being attempted is not judged.

One finding per site, Low severity, Low confidence, **opt-in** (`coderipper check ERR-005`), test items skipped.

Silenced:
- a comment on the same line or the line above (the stated reason, as ERR-001 does);
- receivers whose error carries nothing worth keeping, by the last method before `map_err`: `strip_prefix`,
  `try_into` / `try_from` (slice and integer conversions), `send` / `try_send` (the error is the unsent value),
  `lock` / `read` / `write` returning a poison error, `timeout` (`Elapsed`). `read` and `write` are only skipped
  with no arguments, so I/O calls stay reported.

Not read: `match` arms `Err(_) => Err(..)`, `.ok().ok_or(..)`, a closure that binds the error and ignores it under
an ordinary name, macro bodies, whether the two sides are in different components.

## Why not wait for components

The catalog statement is about a component boundary. A dropped cause loses the same information anywhere, and
requiring an `[architecture]` table would make the check "not run" on most repositories.

## Corpus, before any filter

`git grep -E 'map_err\(\|_[a-z_]*\|' HEAD -- '*.rs' ':!*test*'`, line counts at each local checkout's HEAD on
2026-12-10: coderipper 10, analysant 6, PersistAnt 38, baracuda 59, synapse 84, fuel 176, auth-framework 261.
The path filter does not remove in-file test modules, and one line is counted once.

That volume is why it is opt-in. A hand reading of a sample shows both kinds: parse and system-call failures
replaced by a fixed message (true: the reason is lost), and `strip_prefix` (nothing to lose).

## Acceptance for the build

1. Unit tests: each reported shape, each silenced receiver, the comment silencer, a `#[cfg(test)]` module.
2. Re-run over the same repositories; read 30 random findings and record the true share here. Below 70% true,
   add silencers or keep the rule unbuilt.
3. README row, `docs/rules/err.md` row, `checked_today` in `rules/err.toml`, `changelog.d/` fragment.

## Result (2026-12-10)

Same seven repositories, one finding per site, 30 random findings read by hand each time. "True" means the dropped error
held a reason that the new one does not say.

- As designed: 373 findings, 18 of 30 true (60%). Below the bar. The false ones were mostly errors that hold nothing:
  a random generator's `fill`, `env::var`, `Regex::new` on a literal, a NUL byte found by `CString` / `CStr`.
- With those silenced: 304 findings, 21 of 30 true (70%) on a new sample that excluded the first. The bar is met with no
  margin. `SecureRandom::fill(..)` written as a path (two of the false ones) was silenced after this reading.
- The commonest false finding left: a number parse whose new message already shows the rejected input.

## Later slices

TypeScript: ESLint `preserve-caught-error`. Python: Ruff `B904`. Both need a delegate adapter that does not
exist yet (there is no ESLint or Ruff adapter in `src/module/delegate/`).
