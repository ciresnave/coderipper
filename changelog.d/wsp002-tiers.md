kind: Breaking: a new default-on rule
---
**WSP-002 is built.** With a `[tiers]` table (`own`, and `order`, lowest first) and a `tier` on each `[[sibling_repository]]`, it reports a repository that depends on a sibling of a higher tier, a lower-tier sibling that depends on it, and same-tier repositories that depend on each other in a cycle (Medium). A repository with no `[tiers]` is not affected: the rule is not applicable there. `[tiers]` is a key a repository's own file may set.
