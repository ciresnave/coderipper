# WSP-006: copied code across repositories (design)

Status: swept and designed, nothing built. Rule record: `WSP-006` in `rules/wsp.toml`.

## Sweep (2026-12-10)

jscpd 5.4.0, `--min-tokens 100 --min-lines 30`, over the `.rs`, `.ts`, `.tsx` and `.py` files at
`origin/main` of 34 local repositories, with fixture, conformance, vendor, third-party and generated
directories ignored. The run took 18 s.

992 clones in total, 80 of them between two different repositories. By the path of one side:

| Kind | Clones | What it is |
| :--- | ---: | :--- |
| shared tooling script (`tools/`, `scripts/`, `.github/`) | 53 | one CI helper copied into many repositories |
| product source | 16 | modules or tables copied from one repository into another |
| test | 11 | test files and test support copied along with the code |

So the earlier guess of "low value, low confidence" is too low: at these thresholds a match is a real textual
copy. Whether a copy is *wanted* is the open judgment, which is why the finding is advisory. The clones were
classified by path; they were not each read.

## What is judged

A repository declares the checkouts to compare itself with. Without a declaration the rule is not applicable.

```toml
[[sibling_repository]]
checkout = "../other"                 # a local checkout of another repository
reason = "split out of this one"      # required, as for [[tracks]]
```

Only clones with one side in this repository and the other in a declared sibling are reported. Clones inside
one repository belong to the duplication rules, not this one.

## How

Delegated to jscpd, as the triage already records. Both sides are listed from `git ls-files`, never by walking
the disk, so a sibling's worktrees and build output are not compared. Thresholds are the swept ones: 30 lines
and 100 tokens.

## Findings

One finding per pair of files (not per matched block: one copied module showed as several blocks), severity Low,
confidence High, located at the first block in this repository, naming the sibling file and the matched lines.

A sibling that is missing or is not a git repository, or jscpd being unavailable, is "cannot be judged", never a
pass.

## Not judged

Rewritten copies that do the same thing (needs a model); which side is the original.

## Slices

1. Config table, parsed and validated, listed among the known keys in `src/config.rs`. It follows the shape of
   WSP-003's `[[internal_library]]`.
2. jscpd adapter over the two file lists; keep cross-repository pairs; merge blocks per file pair.
3. Catalog `checked_today`, the row in `docs/rules/wsp.md`, README row, conformance fixtures, changelog fragment.

## Open

- As with WSP-003, whether the hosted runner's isolation allows reading a path outside the repository is not
  checked.
- Deliberately shared scripts are two thirds of the hits. They are covered by the existing waiver mechanism;
  whether they deserve their own ignore list is better decided after the first real use.
