# Design note: the next TypeScript rules, and the PRF-004 marker

> Proposal; PRF-004, ERR-005, ERR-007, EFX-005 and ERR-002 are built (Rust and TypeScript). Written by the coderipper lane at `origin/main` 1cd58cab, 2026-12-13 (ROADMAP items 8, 11 and 12).

## Where TypeScript stands

`src/module/typescript.rs` claims ERR-001, TYP-006, ERR-011, EXT-003, COR-007, SEC-004 and ERR-009; COR-002 reads TypeScript in the neutral
module. Four rules that are built for Rust and need only a syntax tree have no TypeScript half: **ERR-005, ERR-002, ERR-007 and EFX-005**.
This note designs them on `tree-sitter-typescript`, the parser the module already uses, so they need no `node_modules` and run no project code.

## Corpus

Files and line counts, not findings: `git ls-tree` and `git grep` at each checkout's `origin/main` under `C:\Projects` on 2026-12-13, without
paths holding `test`, `spec`, `fixture`, `conformance`, `vendor`, `node_modules` or `dist`, and without `.d.ts`. A line count is not a clause count.

| repository | `.ts`/`.tsx` files | `catch` lines | `for`/`while` lines |
| :--- | ---: | ---: | ---: |
| ThinkersJournal-Community | 293 | 296 | 143 |
| fam | 93 | 118 | 57 |
| HumboldtUnifiedKidTracker | 26 | 13 | 9 |
| authframework (GitHub advisory forks included, 3 copies) | 13 | 2 | 1 |
| the other repositories with TypeScript | 1 to 7 | 0 to 5 | 0 to 7 |

Almost all the evidence will come from ThinkersJournal-Community and fam. **No finding count has been measured**: the first step of each
build is the check run over these repositories, and a 30-finding sample against the 70% bar before anything is default on.

## ERR-005: an error's cause is dropped when it is rewrapped

**Site:** a `throw_statement` inside a `catch_clause` that throws a `new_expression` of a class whose name ends in `Error` (or `Exception`),
where the arguments do not mention the clause's parameter anywhere (not as `{ cause: e }`, not inside the message).

- A clause with no parameter (`catch {`) that throws a new error is a site: the cause cannot be carried.
- Not a site: rethrowing the binding (`throw e`), any argument that mentions it (including `e.message`, which keeps the text if not the
  chain), and a comment on the `throw` line or the line above (the stated reason, as in the Rust half).
- Not seen: `Promise.catch(..)` callbacks, `return`-ed error objects, an error built on an earlier line and thrown later.

Low severity, Low confidence, opt-in, one finding per `throw`.

**Against the triage table:** `docs/superpowers/triage/cells.tsv` assigns this cell to ESLint `preserve-caught-error`. That needs ESLint installed,
new enough, and reading the project's configuration. The syntactic site above is small, so this note recommends native. ESLint's rule also
counts an error that only uses `e.message` as dropped; this design does not, which is the looser side.

**Measured at build, 2026-12-13** (three of our TypeScript repositories at their checkouts' `HEAD`; one reader, the lane that built it):
17 sites, of which 11 lose a cause worth keeping (65%, under the bar). Three of the other six were a failed `new URL(..)`, which the check
now ignores: 14 sites, 11 worth keeping (79%). The other three throw after testing what was caught. It stays opt-in.

## ERR-002: a catch-all handler sits only at a boundary

Every TypeScript `catch` catches everything, so the Rust test (find the rare catch-all) does not carry over: ThinkersJournal-Community alone
has some 296 `catch` lines. The narrow form that is still a catch-all problem:

**Site:** a `catch_clause` that neither narrows (no `instanceof`, no `.code` or `.name` comparison on the binding) nor propagates (no `throw`
in the block), in a function that is not a boundary.

**Boundary:** the Rust word list over the `_`-words **and camel-case words** of the enclosing function, method or bound-variable name; plus an
exported handler object (`export default { fetch, queue, scheduled }`, the Cloudflare Worker entry shape); plus the justifying comment words.

This will fire widely. It ships opt-in, and stays opt-in unless a sample clears the bar. An empty block is ERR-001's and is not reported twice.

**Measured at build, 2026-12-13** (the same three repositories at their checkouts' `HEAD`; one reader, the lane that built it): 128
sites. A sample of 32 (every fourth) holds far fewer than 70% that a reader would change: most turn a failed parse or verification into
`false` or `null`, or log a failure of best-effort work on purpose. Five were exported HTTP route handlers, which are boundaries and are
now accepted, which leaves 111 sites. It stays opt-in.

## ERR-007: resources released on error paths

The Rust half's shape, with `try`/`finally` as the accepted release. **Site:** in one `statement_block`, a binding `const x = ...`, then a
statement containing `await` or `throw` or `return` that can skip it, then a manual release (`x.close()`, `end()`, `release()`, `unlock()`,
`destroy()`, `disconnect()`, `dispose()`, or `clearInterval(x)` / `clearTimeout(x)`), where the release is not in a `finally` block.
`using` / `await using` declarations are never sites. Medium severity, Low confidence, opt-in.

**Measured at build, 2026-12-13** (the same three repositories at their checkouts' `HEAD`): **no TypeScript site**. Their release calls
outside tests sit in a `finally`, in a callback, or release what the block did not bind. So nothing is known about precision, and it
stays opt-in. Also not counted as skipping, added at build: an `await` of a `.catch(..)` call, and an `await` or `throw` in a `try` whose
`catch` takes it.

## EFX-005: a method that both changes state and answers a query

TypeScript has no `&mut self`, so the receiver proxy becomes a body test: **a class method that assigns to `this.<field>`** (assignment,
compound assignment, `++`/`--`, or a mutating call `this.<field>.push/pop/set/delete/splice(..)`) **and** has a `return` with a value
that is not `this`. The Rust half's idiom name list applies (`pop`, `take`, `next`, ...), plus `get`-prefixed lazy caches (`this.x ??= ..`
alone is not a change). Constructors, accessors and React components are not read. Info, Low, opt-in.

This is stricter than the Rust half (it looks at the body), and it misses mutation through a local alias of a field.

**Measured at build, 2026-12-13** (the same three repositories at their checkouts' `HEAD`; one reader, the lane that built it): 4
sites. All have the shape; all look meant (a rate limiter that consumes and answers, a login that keeps its session and returns the
reply, an append that says whether it fitted, a count of what was removed). It stays opt-in.

## PRF-004: hot loops allocate nothing (Rust and TypeScript)

The catalog statement is about **tagged** loops, so the tag comes first and there is no heuristic for "hot".

**Tag:** a comment that begins `PERF-HOT:` on the line above a `for`, `while` or `loop` (the PERF-EXCEPTION convention of PRF-006, so one
style of marker). No configuration key. A repository with no tag gets `not run`, never clean.

**Allocation sites inside the tagged loop:**

- Rust: `Vec::new`, `vec![]`, `with_capacity`, `Box::new`, `String::new`/`from`, `format!`, `.to_string()`, `.to_owned()`, `.to_vec()`,
  `.collect()`, `.clone()` (reported as "may allocate").
- TypeScript: array and object literals, `new X(..)`, template literals with substitutions, spread, `.map`/`.filter`/`.slice`/`.concat`, and
  a function expression created in the loop.

Not seen: allocation inside a called function. Low, Low, on by default only because nothing fires without a tag; the catalog's
`evidence_tiers` V2 (allocation counters) stays unbuilt and the claim says "syntactic".

## Order

PRF-004 (fires only where asked, no sample needed beyond fixtures), then ERR-005, ERR-007, EFX-005, ERR-002. One conformance pair
(`conformance/<ID>/{clean,defective}`) per language half, and the language is added to the rule's claim, not to a new id.

## Not designed here

RDB-001, SUP-003 and WSP-008 are in `design-item11-next.md`. RDB-005 (jscpd clone groups; the delegation already exists for WSP-006),
EFX-006 and WSP-002 (need resolution or a declared architecture) are not designed.

— lane: coderipper
