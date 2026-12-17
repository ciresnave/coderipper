kind: Fix
---
**The cargo-deny composite action takes the Docker action's defaults and argument order.** `arguments` defaults to `--all-features` (it was empty, which narrowed a repository's check to the default feature graph), the arguments go before the command as in the Docker action's entrypoint, and `command-arguments` is supported. A repository that passed `arguments: ""` or `--all-features` is unchanged.

— lane: coderipper
