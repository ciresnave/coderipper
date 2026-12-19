# Design note: the next batch of item 11 rules, ranked by what they read

> Proposal. Written by the coderipper lane at `origin/main` 28e8dec6, 2026-12-19, for the pm-platform task `row11-and-E6-scope`.
> `design-item11-next.md` (WSP-008, SUP-003, RDB-001) is fully built, so this is the next note.

## What was measured

83 catalog ids in `rules/*.toml` have no reference in `src/`, `conformance/` or `build.rs` (`git grep -o -w` of each id; 239 catalog ids
in all). Control: the same query finds `API-008` and `WSP-013`, which are built. `REMAINING.md` (2026-11-07) is stale and is not used here.

Each id's catalog fields were tabulated (`network`, `executes_project_code`, `unit`, `evidence_tiers`):

| group | ids | count | why it is not next |
| :--- | :--- | ---: | :--- |
| runs project code (`executes_project_code = true`) | API-002 API-003 API-005 API-011 CON-001 CON-007 COR-004 COR-005 COR-008 COR-009 COR-010 DOC-002 EFX-004 ERR-008 EXT-006 OPS-004 OPS-005 OPS-008 PRF-001 PRF-002 PRF-007 REL-004 REL-008 REL-010 TST-002 TST-005 TST-011 TST-012 TST-013 WSP-004 WSP-007 AIH-002 | 32 | needs a build slot and the project's own toolchain |
| network (registry or forge) | AIH-010 EVO-007 EVO-008 REL-012 SUP-007 SUP-012 | 6 | reads the forge or a registry |
| history (`V3` evidence: churn, co-change, ownership) | EVO-001 EVO-002 EVO-004 EVO-005 EVO-006 EVO-009 EXT-008 EXT-009 PRF-008 TST-007 WSP-009 | 11 | needs commit history, not the tree |
| judgement (`V4` evidence only, a reader decides) | AIH-006 CON-009 DOC-006 ERR-010 EXT-010 RDB-009 RDB-012 RDB-013 SEC-010 TST-008 AIH-003 AIH-004 AIH-008 API-012 DOC-004 EFX-006 RDB-005 RDB-011 | 18 | the catalog names no mechanical test; MODEL items (item 17) |
| rules about CodeRipper itself or the org | GOV-003 GOV-004 GOV-005 GOV-006 GOV-007 GOV-009 WSP-005 AIH-001 | 8 | the subject is the tool, not a project tree |
| **read only the tree, bounded, and have a mechanical reading** | **DOC-008 REL-011 SUP-013 TYP-008 TYP-009 WSP-002 AIH-007 SEC-003** | 8 | candidates below |

(The groups overlap by id where a rule fits two; each id is listed once, in the first group that applies. 32 + 6 + 11 + 18 + 8 + 8
= 83.)

## The eight candidates, ranked

1. **DOC-008, changes users can see get changelog entries** (Low, tree only). **Already covered in substance, so not built.** The
   slug check `version-and-changelog` (`src/module/neutral/version_changelog.rs`) reports a branch whose changed version has no
   changelog entry (or no changelog file at all), and accepts a `changelog.d` fragment. What it lacks is the catalog id: the id-grep
   above counts a slug rule as no reference, so DOC-008 is an alias candidate, not a build. A second check over the same text would
   only repeat it. Recommend mapping DOC-008 to `version-and-changelog` the way `DOC-001` became an alias of `MOD-001` (#350).
2. **TYP-009, state machines list their legal transitions** (Low). Needs a definition of "state machine" in Rust source (an enum
   matched on `(state, event)`); medium, high false-positive risk.
3. **WSP-002, repository dependency direction and cycles** (portfolio scope). Needs a declared tier per repository, which no key
   carries yet: a new config key first.
4. **SEC-003, authorization on every entry point.** TypeScript and Python only, so it does not apply to Rust.
5. **REL-011, SUP-013, TYP-008, AIH-007.** Each needs something the tree does not hold (a specification naming the breaker, an audit
   record format, an invariant list, commit trailers). Not designed.

## Subject coverage (E6)

Of 108 files in `src/` that construct a `Finding`, 103 set a `subject`; the other five are not rule files. See ROADMAP E6.

## Decision

**No build starts from this note.** The smallest candidate, DOC-008, is already covered by a slug check (above); the next, TYP-009,
needs a definition of a Rust state machine and will be noisy; WSP-002 needs a per-repository tier that no config key carries. The
83 is an upper bound on what is unbuilt, not a count of it: a rule covered by a slug-id check has no id reference (DOC-008 is one;
how many more is unmeasured). Blocker, named: a ruling on (a) DOC-008 as an alias, (b) a new `[[sibling_repository]]` tier key for
WSP-002, or (c) a state-machine definition for TYP-009.

— lane: coderipper
