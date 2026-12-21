kind: Change
---
**TYP-008 is built, opt-in: invariants are written down and checked.** With `[[invariant]]` entries (`name`, `written`, `enforced_in`) in `.coderipper.toml`, an invariant whose `written` file never names it is a Low finding, and so is one that none of its `enforced_in` Rust files both names and enforces with an assertion (`assert!` family, `debug_assert!`) or a property test (`proptest!`, `quickcheck!`). It does not read the condition, so it is low confidence; enforcement by a type alone is not seen; it runs only when asked for by id (`check TYP-008`).
