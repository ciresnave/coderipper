kind: Additive: an opt-in rule reads a third language
---
**COR-002 now reads TypeScript.** `coderipper check COR-002` reports a class whose `/** .. */` comment has an `@invariant` tag (or an
`Invariants:` section) while its body has no `throw`, no `assert(..)` or `invariant(..)` call and no schema `.parse(..)` call.
A file the grammar cannot parse is named in a note.
