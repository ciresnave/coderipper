kind: Additive: an opt-in rule reads a second language
---
**COR-002 now reads Python.** `coderipper check COR-002` reports a class whose docstring has an `Invariants:` section (or a paragraph
that starts `Invariant:`) while its body has no `raise`, no `assert`, no pydantic or attrs validator decorator and no `validator=`
argument. A file the grammar cannot parse is named in a note. This adds the `tree-sitter-python` dependency (MIT). TypeScript is not built.
