# Adding behaviour safely: the EXT rules

Informed by the owner's knowledge base v2 (October 2026); paraphrased, not quoted.

## Why it matters

Needs change, and editing code that is stable and tested carries risk. Yet flexibility added on a
guess costs about as much as rigidity does. Two things follow. Extension points belong where
variation has actually been observed, and every implementation sitting behind an abstraction must
keep that abstraction's promises. Agreement is strong that substitutability in Liskov's sense is
a correctness condition; evidence for the open-closed principle as a design rule is weaker.

## How to apply it

**Choose how the code may vary**

- For an open set of variants use interfaces, traits or plugins. For a closed set use an enum or
  sealed hierarchy with exhaustive matching, so adding a variant turns every spot needing an
  edit into a compile error.
- Object-oriented designs let you add types cheaply but operations dearly, and sum types do the
  reverse; both cannot be had at once (the expression problem).
- Use whatever mechanism the language offers: interfaces, traits, protocols, abstract base
  classes, sum types, higher-order functions, generics, configuration or data-driven behaviour,
  plugin registries, message passing. Openness to extension is something to aim for; it
  never obliges you to use inheritance.

**Wait for evidence**

- Both the rule of three and YAGNI advise: hold off until a second or third real variant exists,
  unless an outside force such as an unstable vendor or a published plugin interface justifies going earlier.
- Metz's point is that duplication costs less than the wrong abstraction.
- Do not make an interface for every class.

**Keep implementations honest**

- An implementation must take every input the abstraction allows, give back everything the
  abstraction guarantees, preserve its invariants, and fail only in declared ways. Warning signs
  are "not supported" errors, empty overrides, and clients that switch on the concrete type.
- Run one shared contract suite against every implementation.
- Keep interfaces narrow: clients should depend on the small role they use, judged by actual
  client usage as well as member count.

**Inheritance**

- Prefer holding a collaborator to inheriting its code. Inherit only where a true is-a relation
  holds, with a written-down extension contract, and close types to subclassing unless told otherwise. Bloch's
  advice is to design for inheritance or forbid it.

## Background and lineage

Meyer's 1988 open-closed principle relied on inheritance; Martin's 1996 reading rests on abstract
interfaces instead. Other threads are behavioural subtyping (Liskov, 1987; Liskov and Wing,
1994), interface segregation, the Gang of Four patterns (Strategy, Template Method, Decorator,
Visitor), composition over inheritance, Wadler's expression problem, and Metz (2014).

## Measures and numbers

Depth of inheritance, which base classes are visible across modules, per-client member usage of
interfaces, count of empty implementer bodies, and the number of files touched when a variant is
added (the limit is configurable).

## Cautions

An interface for every class, layers of factories and type parameters that never vary are the
failure on the other side. The checker should be as willing to call an abstraction unjustified as to call
one missing. Several rules are advisory or low confidence because they
depend on judgment about intent (EXT-010) or on history (EXT-007 to EXT-009).

## Where it is checked

| Rule | Title | Class | Checked by |
| :--- | :--- | :--- | :--- |
| EXT-001 | Exhaustive matching on closed variant sets | P | built in part (Rust, `syn`, outside tests; a `match` over one enum of the package, in another file than its definition, ending in a catch-all arm that absorbs variants no other arm lists, Medium; opt-in (`check EXT-001`); a bare variant name after `use`, `Self::` patterns, other crates' enums and other languages are not read; the Clippy restriction lint `wildcard_enum_match_arm`, typescript-eslint `switch-exhaustiveness-check` and pyright `reportMatchNotExhaustive` remain the tools for those) |
| EXT-002 | No downcasts on abstractions | P | built in part (Rust, `syn`, outside tests; `downcast_ref`, `downcast_mut`, `downcast`, `is::<T>`, `type_id` and `TypeId::of`, a downcast to an error type excepted, Medium; opt-in (`check EXT-002`); the receiver's type is not resolved; other languages not read) |
| EXT-003 | Implementations honour their contract | P | check `EXT-003` (Rust, `syn`, Medium): a method of a non-test trait impl whose body calls `todo!` or `unimplemented!`, or is a short straight-line body holding "not supported" or "not implemented"; trait default bodies, `panic!` stubs, silent empty overrides and macro-generated impls are not seen; other languages not covered |
| EXT-004 | Fat interfaces | P | built in part (Rust, `syn`, outside tests; the implementer half: a trait of six or more methods with an `impl` in the package that stubs three or more of them (empty, `unimplemented!()` or `todo!()`), reported at the trait, Low severity and confidence; opt-in (`check EXT-004`); a default method left alone is not counted; the per-client usage half is deliberately not built: it needs a call graph resolved through generics and `dyn` values, which this syntax-only reader cannot do honestly) |
| EXT-005 | Bounded inheritance | P | built in part (TypeScript and Python, `tree-sitter`: more than three ancestors declared in the repository, and a mutable `protected` field of an exported TypeScript class; Low; opt-in (`check EXT-005`); cross-module subclassing is not judged; Rust has no implementation inheritance) |
| EXT-006 | Shared contract tests for every implementation | X | catalog record; no check yet, presence is static but passing needs running tests (Pact for cross-component) |
| EXT-007 | Speculative generality | P | built in part (Rust, `syn`: a crate-private trait with exactly one implementation, for a type the package defines, and no test double; extension traits on foreign types, blanket impls, marker traits and traits named in a `macro_rules!` are not reported; Low severity and confidence; unused type parameters, always-the-same-argument parameters and history are not built) |
| EXT-008 | Shotgun surgery when adding a variant | H | catalog record; no check yet, needs history mining |
| EXT-009 | Stable components edited for new variants | H | catalog record; no check yet, needs history and stable tags |
| EXT-010 | Abstraction cuts along the true dimension of variation | L | catalog record; no check yet, needs a model or human; advisory |

Classes: P parser-level facts, X needs executing tests, H needs history, L needs a language model.

## Further reading

- Bertrand Meyer, *Object-Oriented Software Construction*
- Robert C. Martin, writings on the open-closed and interface segregation principles
- Barbara Liskov, "Data Abstraction and Hierarchy" (OOPSLA 1987 keynote); Liskov and Wing, "A Behavioral Notion of Subtyping"
- Gamma, Helm, Johnson and Vlissides, *Design Patterns*
- Joshua Bloch, *Effective Java*
- Philip Wadler, the "expression problem" note
- Sandi Metz, "The Wrong Abstraction"

## EXT-005: measured before shipping (2026-12-14)

`check EXT-005` over the 53 repositories under `C:\Projects` that track a `.ts`, `.tsx` or `.py` file: 8 findings, all in `cutlass` (Python,
third-party code), all of them chains of four ancestors; no TypeScript finding of either kind. Two chains were checked against the source and
hold. That is under the 30-finding sample needed before a rule is on by default, so it stays opt-in; the limit of three is chosen, not measured.
