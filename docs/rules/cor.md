# COR: being right, not just tidy

Informed by the owner's knowledge base v2 (October 2026); paraphrased, not quoted.

## Why it matters

A codebase can be neatly modular, simple and well layered, and still compute the wrong answer. Tests only
sample behavior. To know a program is right you also need written-down expectations: invariants,
preconditions, postconditions, permitted state transitions, guarantees about ordering and repeated
application, and numeric tolerances. This was the largest gap in the first edition of the knowledge base. The
evidence is strong (E) that contracts and generated-input tests uncover faults which hand-picked examples
overlook, and weaker (C) when it comes to the cost and benefit of heavy formal methods.

## How to apply

**Write expectations where they will be enforced.**
- Begin with types; next come assertions at the edges of modules (`debug_assert`, contract checks); after those, tests, and finally
  prose. API docs name the preconditions, the error behavior, the panics and the safety obligations.
- Keep `unsafe` rare. Forbid it by default; where it stays, keep the scope small, give a `SAFETY` rationale
  and cover it with Miri or a sanitizer.
- Treat numbers with care: declare tolerances, never compare floats for equality, set a policy for NaN and
  infinity, and decide whether results must match across platforms.

**Test properties and compare against oracles.**
- Use property tests for algebraic laws: round trips between encode and decode, idempotence, commutativity,
  monotonicity, conserved totals, stable ordering.
- Differential testing checks a fast implementation against a trusted or deliberately simple one. Where no
  oracle exists, metamorphic testing transforms the input and predicts how the output must relate. Both
  are most valuable when a component is being rewritten.

**Go further only where the risk justifies it.**
- Model the protocols that matter most, such as concurrent or distributed ones, using TLA+ or Alloy, and link
  the code to the model.
- Prove small critical kernels, including `unsafe` ones, using bounded model checkers or deductive verifiers.

## Background and lineage

The lineage runs from Floyd-Hoare logic and Dijkstra's weakest preconditions, through Meyer's design by
contract in Eiffel, to assertions and specification languages such as JML. Property-based testing arrived
with QuickCheck and spread to Hypothesis, proptest, jqwik and fast-check. For models and proofs there are
TLA+ and Alloy, refinement types, and verifiers such as Dafny and, for Rust, Kani, Prusti, Creusot and
Verus. Miri and the sanitizers detect undefined behavior at run time, and differential and metamorphic
testing cover cases without an easy oracle.

## Measures and numbers

No numeric thresholds apply. Rigor is tiered by component criticality as declared in the project's
specification.

## Cautions

Formal methods applied everywhere cost more than they return, and assertions that repeat what the type
system already guarantees add noise. Scale rigor to risk, and let the specification tier components by
criticality.  The cost of formal modelling and proof is the reason these two rules are low severity and low confidence.

## Where it is checked

Only five checks exist today (none for this domain), so no rule below is run by the current release. Every row is a catalog record with no check yet; "planned" names the tool or native check the triage proposes.

| Rule | Title | Class | Checked by |
| :--- | :--- | :--- | :--- |
| COR-001 | Public API docs state errors, panics and safety | P | built in part, opt-in (`coderipper check COR-001`): a Rust `pub fn` that returns `Result` with no `# Errors` section, a `pub unsafe fn` with no `# Safety` section, or a `pub fn` whose body names `panic!`, `unreachable!`, `unimplemented!`, `todo!` or `assert!` with no `# Panics` section (Low); other languages: Clippy `missing_errors_doc`, `missing_panics_doc`, `missing_safety_doc` (Rust), `jsdoc/require-throws` (TypeScript), Ruff `DOC501` and `DOC201` (Python, preview) |
| COR-002 | Invariant types enforce invariants in code | P | **Rust built, opt-in** (`coderipper check COR-002`): a documented invariant with no enforcing code in the file (`design-cor-002.md`). TypeScript and Python not built; comparing a check with the documented invariant needs an LLM |
| COR-003 | Codec pairs have round-trip property tests | P | built in part (Rust, `syn`, outside tests; a public encoder and decoder of one scope named as a verb pair, with no property test in the package naming both, Medium/Low; opt-in (`check COR-003`); the round trip is not judged to be asserted, idempotence is not read, other languages not read) |
| COR-004 | Reference-implementation algorithms get differential tests | X | catalog record; no check yet, needs a spec tag and a test harness |
| COR-005 | Requirements and doc claims traced to asserting tests | L | catalog record; no check yet, needs an LLM to judge whether assertions imply the claim |
| COR-006 | Unsafe confined, justified and run under Miri | P | built in part (Rust, `syn`, outside tests; the static half: a package with an `unsafe` block or `unsafe impl` that has no `SAFETY` comment, High severity, Medium confidence; opt-in (`check COR-006`); one scan with `SEC-005`; a package with no `unsafe` passes; the Miri half is a run of the project's tests on nightly and is deliberately not built) |
| COR-007 | No float equality; tolerances declared | P | built in part (Rust, `syn`, outside tests; `==` and `!=` against a non-zero float literal, a cast to a float or a float constant, and `assert_eq!` style macros with a float literal, Medium; opt-in (`check COR-007`); two float variables, whether a tolerance is declared and other languages are not read) |
| COR-008 | Critical protocols modelled and code traced to model | A | catalog record; no check yet, needs a declared specification and model artifacts |
| COR-009 | Critical functions have proof harnesses in CI | X | catalog record; no check yet, which functions are critical comes from the spec |
| COR-010 | Idempotency and ordering claims tested with replay | X | catalog record; no check yet, needs a fault and replay harness |
| COR-012 | `Send` and `Sync` impls are sound | P | built in part, opt-in (Rust, `syn`, outside tests: an `unsafe impl Send` or `Sync` for a type with an `Rc` field, a `Sync` impl for a type with a `Cell` or `RefCell` field, or an impl type parameter with no trait bound at all that a non-`PhantomData` field uses (a bound on a project trait is not read, it may imply `Send`); Medium; a raw pointer field is not reported, `SEC-005` asks for the `SAFETY` comment; types from other packages or macros are not seen) |

## Further reading

- C. A. R. Hoare, "An Axiomatic Basis for Computer Programming"
- Edsger Dijkstra, *A Discipline of Programming*
- Bertrand Meyer, *Object-Oriented Software Construction*
- Koen Claessen and John Hughes, "QuickCheck: A Lightweight Tool for Random Testing of Haskell Programs"
- Leslie Lamport, *Specifying Systems*
- Daniel Jackson, *Software Abstractions*
