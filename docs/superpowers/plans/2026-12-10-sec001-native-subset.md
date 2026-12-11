# SEC-001: a native floor (Rust, opt-in)

SEC-001 (no unsanitised taint flow to dangerous sinks) needs dataflow. The security plan (`2026-10-24-security-crypto-rules.md`, section 2)
delegates it and names a syntactic subset that was "not built or measured". This builds that subset. It is a floor: a pass says only that
these two shapes were not seen.

## Shape 1: a shell script built from values

`Command::new` of a literal shell (`sh`, `bash`, `zsh`, `cmd`, `cmd.exe`, `powershell`, `powershell.exe`, `pwsh`, with or without a path)
whose argument after `-c`, `/C`, `/c` or `-Command` is built from values: `format!` with an argument or an inline capture, `+`, or a local of
the same function bound to one of these (or extended with `push_str`). Both `.arg(..)` and `.args([..])`, chained or through a local.

Not reported: a literal script, a script that arrives as a parameter (the caller built it), `-File`, `-EncodedCommand`.

## Shape 2: an archive entry's name joined to a path

In one function: an entry comes from `by_index`, `by_name` or a loop over `entries()`; its `name()`, `name_raw()`, `path()` or `link_name()`
(directly or through a local) is the argument of `.join(..)`. Silent when the function also has a sign of a traversal check:
`enclosed_name`, `unpack_in`, `ParentDir`, or a `".."` literal.

## Both

Production Rust only (tests, tooling, vendored trees skipped). A comment on the line or the line above is the stated reason and silences
the site. **High** severity, **Low** confidence: whether the value is attacker-controlled is not read.

## Why opt-in

A census of the shell and archive call sites at `origin/main` of the local repositories found almost nothing of either shape outside test
code, so there is no population to sample for precision. The evidence is the fixtures. Default-on is not proposed.

## Not seen

Other languages and sinks (SQL, outbound URLs, deserialisers), a script built in another function, a shell named by a variable, an
extraction helper that receives the entry name, a check that exists but is wrong.

## Result of the first run (2026-12-10)

`check SEC-001` on ten local repositories: one finding, a shell script built with `format!` whose values go through a correct quoting
helper (read by hand: right shape, nothing to fix, a comment silences it). The other nine reported nothing. The extraction sites read in
the census were guarded or never joined the entry name.
