# Surviving partial failure: the REL rules

Informed by the owner's knowledge base v2 (October 2026); paraphrased, not quoted.

## Why it matters

Once a system spans processes and networks, some parts fail while others carry on. Advice that sounds
protective can backfire: retries pile extra load on a dependency that is already struggling, a queue
relocates a failure instead of preventing it, and an unbounded buffer turns delay into memory exhaustion.
The evidence is practice-based, drawn from many incident analyses. The lesson is that resilience means
choosing trade-offs openly, building them in, and then testing them. The claim that asynchronous messaging
on its own stops cascading failure is wrong as a general statement.

## How to apply it

**Calls leaving the process**
- Put a timeout on every external call and carry the remaining deadline from hop to hop.
- Retry only what is safe to repeat, with exponential backoff and jitter, a capped attempt count and an
  overall budget. Concentrate retrying in one layer so attempts do not multiply, and sort errors into retryable and
  permanent.
- Isolate shared dependencies with circuit breakers and bulkheads, and protect capacity with load shedding
  and backpressure.

**Queues and messages**
- Bound every queue. Expect growing backlog, poison messages, duplicate delivery, lost ordering,
  saturation and retry storms, and answer them with a dead-letter policy, handlers that tolerate repeats and
  deduplication keys.

**Running and stopping**
- Distinguish liveness from readiness, and drain in-flight work when shutting down.
- Measure durations with monotonic clocks, and give persistent components a defined durability protocol.

**Planning for failure**
- Take each component that relies on outside services and list its failure modes, their effects, how they
  are detected and how they are handled (a light failure-mode analysis).
- Design and test degraded modes: say what the service offers while a dependency is down, such as stale
  cache data or fewer features.
- Exercise all of this with fault injection and chaos experiments, including recovery after a hard kill.

## Background and lineage

Fault-tolerant design traces back to Tandem's systems and Jim Gray's analysis of them (1985), and to
Erlang/OTP with its supervision trees. Nygard's *Release It!* (2007) gathered the stability patterns:
timeouts, circuit breakers, bulkheads and a steady state. Netflix's Hystrix put breakers in a library; it
has since entered maintenance, and Resilience4j and service-mesh policies have taken over. Chaos engineering
grew out of Netflix in the 2010s. Google's SRE book contributed service-level objectives, error budgets
and guidance on overload and cascading failure. For transactions across services, the saga idea dates to
1987, with idempotency keys and the outbox pattern as supporting techniques. Backoff with jitter came from
AWS engineers, "The Tail at Scale" addressed latency variance, and deterministic simulation testing is a
newer way to explore failures.

## Measures and numbers

The source gives no fixed thresholds for this domain. The tunable quantities are the timeout, the retry
attempt cap and budget, queue capacity, and the error budget implied by a service-level objective; each
should be chosen per dependency and recorded, not copied from a default.

## Cautions

- Over-application: retries in every layer (retry storms), circuit breakers that nobody tuned, and
  resilience machinery wrapped around in-process calls where returning an error is the right answer.
- REL-003 is an alias of CON-004 (the same bounded-buffer concern, one record, one finding).
- REL-012 judges service-level objectives from live telemetry, so it needs network access to a data source.

## Where it is checked

No rule in this domain has a CodeRipper check yet; they are catalog records. Some name outside tools the
triage considered (Semgrep-style patterns for REL-001; OPA, Kyverno, Conftest or Checkov for REL-005;
Toxiproxy for REL-008).

| Rule | Title | Class | Checked by |
| :--- | :--- | :--- | :--- |
| REL-001 | Outbound calls have deadlines | P | built in part (Rust, `syn`, outside tests; an HTTP client built without a timeout, an awaited or blocking `TcpStream::connect` with no deadline, Medium; opt-in (`check REL-001`); database and RPC clients, wrappers and other languages are not read) |
| REL-002 | Retries follow a safe policy | P | built in part (Rust, `syn`, outside tests; a loop that sleeps and looks at a failure, reported for no cap on its attempts and for a fixed delay with no backoff, Medium severity at Low confidence; opt-in (`check REL-002`); idempotency, jitter, shared budgets, stacked layers and retry crates not read; judging idempotency needs a model) |
| REL-003 | Bounded channels with overflow policy | P | alias of CON-004 (2026-11-07): one finding, under `CON-004`; `check REL-003` and an allowlist entry naming `REL-003` still work |
| REL-004 | Idempotent message handlers | L | catalog record; no check yet (needs a human decision or a model, plus replay tests) |
| REL-005 | Probes and resource limits in manifests | N | built: delegated to checkov, asked for four checks (`CKV_K8S_8` liveness probe, `_9` readiness probe, `_11` CPU limits, `_13` memory limits), Medium, one finding per failed check at the resource; requests (`_10`, `_12`) are not this rule's; Helm templates are not rendered; needs checkov installed |
| REL-006 | Graceful shutdown | P | built in part (Rust and TypeScript, opt-in `check REL-006`): a server started in a package with no shutdown mechanism in its source, Medium severity, Low confidence; whether the handler drains is the runtime tier, unbuilt. Measured 2026-12-14 on our repositories at HEAD (one reader, the lane that built it): 10 unique sites, 5 worth changing (50%); skipping benchmark crates leaves 7, 5 worth changing (71%, fitted to that sample, so it stays opt-in) |
| REL-007 | Failure model per component | N | check `REL-007` (opt-in, Info): a failure model file or a failure-modes heading in the architecture document is tracked; presence only, one document satisfies the per-component wording |
| REL-008 | Fault-injection tests for declared failures | X | catalog record; no check yet (needs execution of tests; Toxiproxy-style tooling) |
| REL-009 | Monotonic clocks for durations | P | built in part (Rust, `syn`, outside tests; `.elapsed()` on a local bound from `SystemTime::now()`, or `.duration_since()` between two such readings, never `duration_since(UNIX_EPOCH)` or the age of a stored timestamp, Low severity, Medium confidence; opt-in (`check REL-009`); a start time held in a field or passed in is not followed, other clock crates and languages are not read) |
| REL-010 | Crash-recovery tests for stateful components | X | catalog record; no check yet (needs execution of a crash harness) |
| REL-011 | Breakers and bulkheads where required | A | built, opt-in: with `[[isolated_dependency]]` entries (crate, through, exempt), a Rust file that uses the crate and never names the declared breaker is Low |
| REL-012 | SLO conformance checked at runtime | X | catalog record; no check yet (needs execution and live telemetry) |

## Further reading

- *Release It!* by Michael Nygard
- *Site Reliability Engineering* (Google)
- "Principles of Chaos Engineering"
- "Exponential Backoff and Jitter" (AWS Architecture Blog) and the Amazon Builders' Library
- "The Tail at Scale" by Jeffrey Dean and Luiz Andre Barroso
- "Sagas" by Hector Garcia-Molina and Kenneth Salem
- "Why Do Computers Stop and What Can Be Done About It?" by Jim Gray
