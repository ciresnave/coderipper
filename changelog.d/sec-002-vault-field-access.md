kind: Additive: SEC-002 precision fix
---
**`SEC-002` and `OPS-006` no longer report a Rust field access as a Vault token** (#394). In a `.rs` file, a `vault-service-token`
match shaped like a camelCase field access is not a finding. The one waiver for such a line (vulkane) is removed.
