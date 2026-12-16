kind: Additive
---
**`API-008` reads a declaration key (ROADMAP M17, ruling 2026-11-13).** A repository declares the third-party types its public API names on purpose in its own `.coderipper.toml`: `[[api.allowed_external]]` with `crate`, `types` (the last path segment, `"Value"` for `serde_json::Value`, matched under the name before any `as`) and a required `reason`. A declared type is left out of the finding (a note says how many sites), the rest of the crate is still reported, and an entry with no type or a blank reason is not applied and is named in a note. `[api]` joins the keys a repository may set. API-008 stays opt-in: the flip to default-on waits for the sampled false-positive rate with the key, which this PR does not measure.

— lane: coderipper
