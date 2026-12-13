# Speed by design: budgets and measurement

Informed by the owner's knowledge base v2 (October 2026); paraphrased, not quoted.

## Why it matters

Performance is a requirement, and architecture settles most of it: the choice of algorithms, data layout, allocation habits, the
shape of I/O and the concurrency model are all costly to change late. Yet optimising too early wastes effort and harms clarity.
The way through combines stated budgets with measurement: say what each critical path must achieve, and keep watching for regressions. The
evidence is strong for measurement-driven work and weak, or folklore, for broad claims that a coding style is fast or slow.

## How to apply

### Decide what matters

- Declare budgets for paths tagged as critical: latency percentiles, throughput, memory, start-up time, and utilisation targets for
  code bound to an accelerator.
- Report tail latency alongside means, because averages hide what users feel.

### Measure before changing anything

- Profile first, and deal with algorithmic complexity and choice of data structure before micro-tuning.
- Make benchmarks part of every CI run, with noise controlled. Prefer deterministic instruction counts (callgrind-style) where they fit; otherwise
  compare statistically on dedicated hardware.
- Inspect query plans for the queries that matter.

### Spend effort only where it pays

- Eliminate allocation, copying, virtual calls and contended locks only in places where measurement shows they cost something, and
  record each speed-motivated departure from ordinary structure with a link to its benchmark.
- Watch for accidental quadratic behaviour and per-row query patterns.
- Bound growth: caches evict, and collections that take outside input have limits.

## Background and lineage

Knuth (1974) and Michael Jackson's rules set the stance on optimisation, and Pike's rules (1989) restated it. The tooling lineage
runs from gprof through modern profilers and flame graphs, with allocation profilers for memory. Thompson's mechanical sympathy (2011)
and Acton's data-oriented design (2014) explain why layout matters; Dean and Barroso's study of tail latency (2013) explains why
percentiles do. Compilers and databases benchmark continuously, and callgrind-based instruction counting gives noise-free CI runs.
Query-plan analysis plays the same role for databases.

## Measures and numbers

The material gives no fixed figures. The numbers are the project's own: percentile targets such as p95 and p99, throughput, memory
and start-up limits per tagged path, and the noise threshold that separates a real regression from jitter.

## Cautions

Style versus speed is contested: one camp defaults to polymorphism and small objects, the data-oriented camp says the price of
abstraction on hot paths is large. The default is clean code with documented, benchmarked exceptions, which is why PRF-006 is marked
contested. Do not optimise code nobody measured, do not gate merges on noisy wall-clock timings, and do not give up clarity for a
gain that no benchmark confirms. Most of these rules depend on tagging the paths that matter (a declaration the project must make)
and on running benchmarks, tests or telemetry, so a static scan can offer only partial help.

## Where it is checked

| Rule | Title | Class | Checked by |
| :--- | :--- | :--- | :--- |
| PRF-001 | Hot paths have budgets enforced by benchmarks | X | no check yet (catalog record only; needs benchmarks to run and a budget in a spec) |
| PRF-002 | Statistically detected benchmark regressions | X | no check yet (catalog record only; needs benchmark comparison tooling) |
| PRF-003 | Algorithmic red flags in code | P | built in part, **opt-in** (`coderipper check PRF-003`, in no profile): native, Rust only, `syn`, outside tests; per function, one Medium finding at low confidence for four shapes inside a loop: a linear search (`contains`, `iter().any/find/position`) of a `Vec` or slice declared outside it, `s = format!(.. s ..)`, a `SELECT` query call, and a copy of such a collection made only to be read (`.clone().len()`, a `for` over `.clone()` in a loop). Types are read from declarations only. Not read: collections whose type is not declared, a search in a called function, per-row INSERT/UPDATE/DELETE, other languages |
| PRF-004 | Hot loops tagged for speed allocate nothing | P | built, default on, silent until a loop is tagged: native, Rust (`syn`) and TypeScript (`tree-sitter`), outside tests; tag a loop with a comment beginning `PERF-HOT:` directly above it; one Low finding at low confidence per tagged loop for code written as an allocation (Rust calls; in TypeScript array and object literals, `new`, template literals with a substitution, spread arguments, `map`/`filter`/`slice`/`concat` and function expressions). A tag above no loop is noted. Not read: JavaScript, called functions, macro arguments, growth by `push`, types (a cheap `clone` is reported too) |
| PRF-005 | Caches and collections lacking growth bounds | P | built in part, **opt-in** (`coderipper check PRF-005`, in no profile): native, Rust only, `syn`, outside tests; one Medium finding at low confidence per growable collection that is a `static` or `thread_local!` static, or a field named like a cache (or in a struct named like one), that is inserted into or pushed to and that nothing in the repository removes from, evicts, clears, reassigns, `mem::take`s or compares by `len()`. Not read: whether the collection takes external input, growth or bounds through a returned reference, macro or unfollowed alias, types that bound themselves (LRU types), other languages |
| PRF-006 | Performance exceptions documented with benchmark link | P | built in part, **opt-in** (`coderipper check PRF-006`, in no profile): a source comment (`//`, `/* */`, `#`, `--`) that **begins** with `PERF-EXCEPTION:` must give a benchmark reference on its line or the next two (an `http(s)` link, a `benches/`-style path, or a `bench::` name), else one Info finding per file at the first, low confidence. **To adopt:** write `// PERF-EXCEPTION: <what, why> see benches/decode.rs` next to the deviation; a repository with no marker is not applicable. Whether a link resolves or the benchmark shows what the comment says, and a deviation with no marker, are not judged |
| PRF-007 | Critical query plans avoid full table scans | X | no check yet (catalog record only; needs a live database) |
| PRF-008 | Tail latency tracked beside averages | X | no check yet (catalog record only; needs runtime telemetry) |
| PRF-009 | Regular expressions are compiled outside loops | P | built, **default on**, advisory: Rust only; `Regex::new` or `RegexSet::new` inside a loop, one Low finding |
| PRF-015 | A collection is not built only to be iterated | P | built, **default on**, advisory: Rust only; `collect::<Vec<_>>()` followed at once by `iter()` or `into_iter()`, one Low finding |
| PRF-019 | repr(C) structs do not waste padding | P | built, **default on**, advisory: Rust only; a primitive-only `#[repr(C)]` struct at least 25% larger than its best field order, one Low finding |
| PRF-020 | Performance claims have a benchmark | P | built, **default on**, advisory: Rust only; `#[inline(always)]`, `*_unchecked` calls and `unsafe` commented as for speed, in a package with no benchmark, one Low finding per file. A benchmark kept elsewhere is declared with `[perf] benchmarks = ["<package>: <path>"]`; a waiver needs a benchmark link |

The legacy checks do not overlap with this domain.

## Further reading

- "Structured Programming with go to Statements", Donald Knuth (1974).
- Michael Jackson's rules of optimization.
- Rob Pike's rules of programming (1989).
- "The Tail at Scale", Jeffrey Dean and Luiz Barroso (2013).
- "Mechanical Sympathy", Martin Thompson (2011).
- Data-oriented design, Mike Acton (2014).
- Flame graphs, Brendan Gregg.
