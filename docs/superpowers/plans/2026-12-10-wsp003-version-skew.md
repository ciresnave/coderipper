# WSP-003: internal library version skew (design)

Status: slices 1 and 2 built for Rust. Rule record: `WSP-003` in `rules/wsp.toml`.

## What is judged

A repository declares which of its dependencies are internal, and how far behind it may fall. Without a
declaration the rule is not applicable: nothing in a manifest says "this library is ours", and guessing from
names or authors would report third-party dependencies.

```toml
[[internal_library]]
package = "synapse-core"             # the dependency's package name
checkout = "../synapse"              # a local checkout of the library's repository
max_behind = 2                       # releases the consumer may trail; required, no default
reason = "ours; kept close"          # required, as for [[tracks]]

[[internal_library]]
package = "old-bus"
retired = "2027-01-01"               # depending on it from this date on is a finding
reason = "replaced by synapse-core"
```

An entry has either `checkout` with `max_behind`, or `retired`, or all three.

## Where the two versions come from

- **What the consumer uses:** every version of `package` in the root `Cargo.lock`. With no lock file the
  verdict is "not applicable": a requirement such as `^0.4` does not say which release is built.
- **What exists:** the library checkout's `v<version>` tags (`git tag --list`). Local, no network, matching the
  record's `network = "local"`. The checkout can be stale; that only ever hides a finding, never invents one,
  and the finding names the newest tag it saw.

"Releases behind" is the number of tagged releases with a higher version than the one in use. Pre-releases
count only when the version in use is itself a pre-release.

## Findings

| Case | Severity | Confidence |
| :--- | :--- | :--- |
| more than `max_behind` releases behind | Medium | High |
| a dependency on a library whose `retired` date has passed | High | High |

One finding per package and version in use, located at `Cargo.lock`.

## Cannot be judged: a Medium finding, never a pass

A checkout that is missing, is not a git repository or has no `v*` tag; an entry naming a package the lock file
does not have (stale declaration); two entries for one package; a `retired` value that is not a date.

## Not judged

`package.json` and `pyproject.toml` (a later slice, same table); time-based skew ("no older than 90 days");
whether the upgrade would compile.

## Slices

1. Config table, parsed and validated, listed among the known keys in `src/config.rs`.
2. Neutral module `wsp003.rs`: lock file against tags. The conformance fixtures cover `retired` only (a
   fixture cannot carry a second repository); the tag comparison is covered by unit tests.
3. Catalog `checked_today`, the row in `docs/rules/wsp.md`, README row, changelog fragment.

## Open

- The declaration names a path outside the repository, as `[[tracks]]` already does. Whether the hosted
  runner's isolation allows that is not checked.
