kind: Change
---
**SUP-013 is built, opt-in: only audited versions in sensitive tiers.** With `[sup013] sensitive = ["<package dir>"]` and `[[audited_dependency]]` entries (`name`, `version`, `by`) in `.coderipper.toml`, every registry or git version of a dependency that a sensitive Cargo package declares directly needs an entry naming that exact version and an auditor; a version without one is a Medium finding at its dependency line. It trusts the list (it cannot see an audit), skips dev-dependencies and transitive dependencies, and runs only when asked for by id (`check SUP-013`).
