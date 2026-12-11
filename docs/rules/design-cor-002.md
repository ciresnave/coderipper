# COR-002 design note: invariant types enforce invariants in code

> The Rust, Python and TypeScript halves are built (`src/module/neutral/cor002.rs`, `cor002/python.rs`, `cor002/typescript.rs`). Written by the coderipper lane at `origin/main` 809293d, 2026-12-11. COR-002 stays separate from
> MOD-010 (ruled 2026-12-10, board 606 A).

## The line between COR-002 and MOD-010

| Rule | Question | Needs |
| :--- | :--- | :--- |
| MOD-010 | There is a check. Can a caller go around it? | a declared type, or a validating-looking constructor |
| COR-002 | The type says it has an invariant. Is there a check at all? | a written claim on the type |

COR-002 reports only a type with **no** enforcement anywhere. A type that has a check and also a public field is MOD-010's finding, so the
two never report the same thing about one type.

## The claim

A type claims an invariant when its own doc comment has one of:

- a heading `# Invariant` or `# Invariants` (any level, trailing words allowed);
- a paragraph that **starts** with a capitalised label `Invariant:` or `Invariants:`, bold or not. The line must be first in the comment or
  follow a blank doc line, so a wrapped sentence ("... not an / invariant: it can be exceeded") is not a claim;
- TypeScript: a JSDoc `@invariant` tag. Python: a docstring section `Invariants:`.

The word "invariant" elsewhere in prose is not a claim.

## What counts as enforcement

Any one of these, in the file that declares the type, passes it. The rule errs toward silence.

- **Rust:** in any `impl` block of the type (inherent or trait): `assert!`, `assert_eq!`, `assert_ne!` or the `debug_` forms, `panic!`,
  `Err(..)`, `None` as a returned value, `bail!`, `ensure!`; an `impl TryFrom<..>` or `FromStr` for it; a `const` assertion that names it.
- **TypeScript:** in the class body: `throw`, an `assert(..)` or `invariant(..)` call, a `.parse(` or `.parseAsync(` call on a schema (any object but `JSON`, `Date`,
  `path` and `url`).
- **Python:** in the class body: `raise`, `assert`, a `@validator`, `@field_validator` or `@model_validator` decorator, an attrs
  `validator=` argument.

A field type that carries the invariant (`NonZeroU32`, `NonEmpty<T>`) is not recognised. That is a false positive the allowlist handles
until a measured read says it is common.

## Finding

Medium severity, Low confidence (the catalog record), opt-in (`coderipper check COR-002`). One finding per type: the file, the line, the
type name and the first line of the claim. It reports an absence of enforcement in that file, and says so. It does not judge whether a
check that exists matches the documented invariant; that half needs a model and is not built.

## Measured

A regex estimate, not the check: `origin/main` of 75 Git checkouts under `C:\Projects` (worktrees excluded), Rust structs only,
test, vendor, fixture, example and bench directories excluded, enforcement read from same-file `impl` blocks.

| Claim predicate | Structs matched | With no enforcement |
| :--- | :--- | :--- |
| "invariant" anywhere in the doc | 20 | 13 |
| heading or line-start label | 5, in 2 distinct claims and 1 wrapped sentence (copies of one repository counted each) | 1 distinct |

- The wide predicate is unusable: its unenforced matches include "scale-invariant feature transform" and several sentences about an
  invariant held by some other code.
- The narrow predicate's one distinct unenforced match is a session record whose own doc says its invariants are not enforced at the type
  level. That is the finding the rule exists for.
- The wrapped sentence is why the label must start a paragraph.

So the expected yield on our code today is about one finding. The rule is cheap and quiet; it is worth building as a small check, not as a
priority over rules with a larger yield.

Python, with the built check, 2026-12-11: the 47 Git checkouts under `C:\Projects` that track a `.py` file, at their checked-out `HEAD`.
The word "Invariant" appears in the Python of 3; the check reported 0 findings.

## Not measured

TypeScript claims; enums; a claim on a module or a field rather than a type.

## Before building

- Patent sweep: done for the Rust half (`docs/PATENT-SWEEP.md`, the COR-002 addendum).
- Conformance fixtures `conformance/COR-002/{clean,defective}`; the clean one must hold a wrapped-sentence "invariant:" and a
  "scale-invariant" doc.

## Build order

Rust first (`syn`; reuse the type and `impl` collection in `src/checks/architecture/invariants.rs`), then Python, then TypeScript.
