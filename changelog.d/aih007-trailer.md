kind: Change
---
**AIH-007 is built, opt-in: AI-assisted commits are marked in their trailers.** With `[ai_assistance] trailer = "Assisted-by"` (any key) in `.coderipper.toml`, each commit of the branch since the merge-base must end with a `<key>: <value>` trailer line; a commit without one is Info. It never reads the value, never judges whether an assistant was used, and runs only when asked for by id (`check AIH-007`). The conformance fixtures can now set the message of the commit that holds them (`commit_message` in `expect.toml`).
