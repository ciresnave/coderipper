# cargo-deny composite action

Runs cargo-deny 0.20.2 from the publisher's release binary, checked against a pinned SHA-256, in place of the EmbarkStudios Docker
action (an image pulled from Docker Hub, which throttles). Linux x64 and arm64 are pinned; another runner fails with an error.
Reference it by full commit SHA: `ciresnave/coderipper/.github/actions/cargo-deny@<sha>`.

Inputs, with the Docker action's names and defaults:

| input | default | meaning |
|---|---|---|
| `command` | `check` | the cargo-deny command and its checks (`check advisories licenses bans sources`) |
| `arguments` | `--all-features` | global arguments, placed before the command |
| `command-arguments` | empty | arguments after the command |
| `manifest-path` | `./Cargo.toml` | the manifest to check |
| `log-level` | `warn` | cargo-deny's log level |
| `working-directory` | `.` | where cargo-deny runs and reads `deny.toml` from (not an input of the Docker action) |

## `arguments`: omitted and empty are different

- **Omitted** means `--all-features`, the Docker action's own default: every feature of the graph is checked, whatever `all-features`
  says in `deny.toml`.
- **An explicit empty string** (`arguments: ""`) passes nothing, so cargo-deny reads the graph `deny.toml` describes (default features
  unless it sets `all-features = true`). A repository that wants its gate to follow `deny.toml` sets it this way.

`.github/workflows/cargo-deny-action-control.yml` proves both on a crate whose non-default feature pulls in a banned dependency:
the omitted form must fail it, the empty form must pass it.

cargo-deny is MIT OR Apache-2.0 (https://github.com/EmbarkStudios/cargo-deny). The archive hashes are the ones in the publisher's own
`.sha256` files, as recorded in CodeRipper's `src/tools/tools.lock`.
