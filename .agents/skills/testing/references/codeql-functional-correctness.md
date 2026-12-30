# Explore functional correctness with CodeQL for Rust

Use with [data-flow analysis](../qa-data-flow-analysis/SKILL.md) when correct
local calculations could still produce a wrong result together. Follow the
requested change or question through its callers. A local edit with clear
behavior and adequate tests needs no scan.

## Allocate a broad review by outcome

Use the existing task. Rank requested outcomes by consequence, recent changes
and uncertainty after checking current callers, tests and prior evidence.
Choose at least two open questions when the scope supports them. Describe how
one result could be wrong while the other stays correct. For example, a caller
can forward both deadlines correctly while a retry renews an expired deadline.
Two selectors, a broken control and a path rendering for the same forwarding
decision still answer one question. A focused reproduction can stop at its case.

For a broad CodeQL request, reserve analyzer time for the next independent
question before refining the first. Use the smallest distinguishing query and
its controls for each tractable question. Move on at the answer or the time
limit. If a required macro, caller or dependency is missing, record the exact
gap, check that outcome through source or a direct test where possible, and
use remaining query time on the next feasible question. Preserve the overall
budget. If only one question was analyzed with CodeQL, say which one and why.
On continuation resume the highest-ranked open outcome. Revisit a pilot or
known vector only for a changed input, new distinction or necessary control.

## Start with a result that can distinguish two explanations

1. Pick one returned field, reported outcome or state transition. Derive its
   expected value, unit, origin and error behavior from the contract before
   reading query results. Choose two plausible implementations and an input
   or event order on which they disagree. Keep a neighboring case where both
   work. Existing tests and [CI checks](../../../../tools/codeql-correctness/README.md)
   tell you what is already observed.
2. Trace backward from the actual consumer to candidate producers, then forward
   from each producer through its callers. Include alternate returns, defaults,
   partial completion and recovery where relevant. If a query starts inside
   a wrapper, identify callers that invoke the underlying function directly.
   Check their argument sources separately or leave those routes open.
   Distinguish shipped, experimental and fixture paths for the target and features.
3. Choose the [direct tests](../qa-regression-selection/SKILL.md) and plan
   [evidence retention](codeql-data-flow.md#preserve-the-first-run) before
   execution. Set a finite total budget and reserve time for observing the
   result. Cap extraction, query and model work within that budget. Stop tuning
   once it answers the open question or reaches that limit. Record any
   unresolved edge and continue independent checks within scope.
4. Use the [current cloud handoff](../../../../tasks/codeql-cloud-handoff.md)
   for execution scope. Keep the local audit stopped. Preserve the frozen
   audit bundle and keep exploratory queries outside the recurring CI pack.

## Choose the method by the remaining question

| Question | What to inspect | What still needs checking |
| --- | --- | --- |
| Which implementation supplied this field? | Resolve types, fields, bindings, tuple positions and call targets. Compare AST selections with the actual callers in both directions. | A matching name or a call edge alone cannot identify the value. Check feature gates, traits and macro expansion. |
| Did the same value reach this argument or return? | Use local value flow for aliases within a function. Use global flow and inspect a path across helpers, modules and returns. | Check every relevant alternative producer. One path can coexist with a replacement on another branch. |
| Does a transformed measurement contribute? | Use derived influence tracking (`TaintTracking`) for supported transformations. Check a distinct observation and a constant replacement independently. | Influence alone leaves sign, units, precision, coefficient and identity open. Verify them separately. |
| Which condition selects the result? | Inspect control-flow blocks, branch successors, joins, early returns and dominance within the function. Follow the returned variant into its caller. | A comparison can dominate a use even if both branches reach it. Check the outcome and whether the input combination is feasible. |
| Which representation survives several steps? | Start with separate queries. If they lose a necessary distinction, qualify a finite state model such as raw versus rounded using the [state guidance](codeql-rust-domain-models.md#use-flow-states-only-for-a-remaining-property-gap). | Verify transitions on controls. Abstract flow states cannot reconstruct a runtime schedule. |

Use the [Rust library guide](https://codeql.github.com/docs/codeql-language-guides/codeql-library-for-rust/)
for concepts. Check actual APIs in the admitted pack. Follow the
[execution reference](codeql-data-flow.md) and [query recipe](codeql-rust-query.md).
Verify extraction of the needed bodies and independently selected endpoints.
Require the [inventory check](codeql-data-flow.md#before-a-dependent-query)
to pass before running a dependent query. Check expected pairs,
absences and a deliberately broken selector against independent expectations.
For missing results, locate the first unresolved edge with bounded partial
flow. A missing endpoint leaves the question open.

## Check what crossed the call

If the outcome depends on which value a helper receives or returns, choose
that boundary before adding variants of a local query. Identify the actual
call site and the relevant argument–parameter or return–use pair.
Inspect the decoded path for that transfer. Label any
modeled step. A linked database, a global API or separate local matches
in both functions can all leave the transfer unverified.

When only local matches exist, credit them separately. Name the missing
connection and keep the requested CodeQL trace partial. Check the caller
through source and a consumer assertion with distinguishable inputs where
possible. A passing test can settle that case while the static trace stays open.

## Check which condition takes precedence

Trace the raw observation through the first applicable guard to the typed
reason and final decision. Hold the event and other causes fixed while
varying a relevant setting. Check the outcome on both sides before stating
a general rule.

For example, compare [session.rs](../../../../crates/nevrotick-engine/src/session.rs)
with the [session tests](../../../../crates/nevrotick-engine/tests/private/session.rs).
In `mixed_series_capture_refusal_precedes_retained_healthy_facts_if_profiled`,
both cases have `Stopped`, a slot's `CaptureOrder` and all three failure
flags set to `false`.

| Experimental profile | Reason inside `SeriesCoherence::Unavailable` | `completion_state` |
| --- | --- | --- |
| Present | `Capture(CaptureOrder)` | `Retired` |
| Absent | `NoProfile` | `Idle` |

Without a profile, `series_coherence` returns before inspecting the slot.
A primary or cleanup failure would still retire the session. The paired
assertions cover classification. A claim about subsequent reuse needs a
test that attempts the next operation under the claimed conditions.

## Engine example · preserve a relative measurement

This optional example illustrates the method. Recheck current symbols in
[relative.rs](../../../../crates/nevrotick-engine/src/relative.rs) and
[session.rs](../../../../crates/nevrotick-engine/src/session.rs) if relevant.

- Trace the published row and anchor references and signed difference to
  their respective send/read pairs and shared run origin. Check the phase
  difference independently. Compare the separate session path through
  `AcquisitionReport::reference_at` using its own chart origin. A shared
  midpoint helper does not make those origins interchangeable.
- For ordered endpoint offsets in nanoseconds, compute the exact reference
  difference in half-nanosecond ticks as
  `(row_send + row_read) - (anchor_send + anchor_read)` in a wider signed type.
  For row (12, 15)
  and anchor (8, 10), expect +9 ticks. Swap roles for −9 and use equal pairs
  for zero. Truncating both midpoints first would give +8 in the first case.
  Check the actual seconds conversion against its rounding contract. These
  numbers are arithmetic controls. Establish reachable captures separately.
- Change one condition at a time. A reversed pair must preserve the specified
  refusal. For a series, distinguish a valid zero elapsed time from unavailable
  ordered timing in [series.rs](../../../../crates/nevrotick-engine/src/series.rs).
  Check whether each caller needs a diagnostic or an ordered duration.

Reuse the same method elsewhere. For a weighted Core calculation, permute
observations and their weights together, then compare with a case where only
the observations move. Choose unequal weights and values that distinguish
the pairings. Check the contract for ordering and rounding before using
permutation as an invariant.

## Confirm behavior and decide what to keep

Use [independent numerical expectations](numerical-protocol.md) for boundary
values, ties and cumulative rounding. For cancellation, timeout or cleanup,
use [deterministic histories](../qa-state-concurrency-lifecycle/SKILL.md).
Move one event across the decision, observe intermediate state and compare
the final report with the original decision. Check ordinary success and
failure after partial progress. Distinguish a reachable history from a
schedule merely suggested by source order.

For each outcome record what source inspection, query execution and a direct
assertion each establish. Mark missing evidence at the affected branch. A
modeled dependency can survive a reversed sign. An independent calculation
supplies an expectation until the same inputs reach the product and its output
is compared. For focused nextest runs, use the
[observation check](codeql-data-flow.md#check-reported-test-observations).
For example, if one test checks DENY after two lock releases and another
checks RATE after one release, RATE after two releases remains open.

Before saying “every return”, follow each relevant match arm, early return
and `?` into the caller. For example, an adapter may recheck a revision on
`Ok` and preserve an original I/O failure on `Err`. Check what each test
actually observes. Preserving an error alone cannot show whether a revision
check ran. If outcomes differ, state each rule and its evidence separately.

Reproduce credible discrepancies at the real consumer within task scope.
Challenge the strongest competing explanation. Use the existing
[flow record](flow-audit.md#record-results-in-the-existing-ledger) for the
candidate, controls, query evidence, affected callers, consequence and gaps.
Separate a static lead, source confirmation and executed reproduction.
If tools are unavailable, continue source review and permitted behavioral
checks. Name the missing stage and next discriminating observation. For a
clean result report the cases examined and what remains untested.

Keep a regression at the layer that exposed the error. Propose CI promotion
only for a repeatable invariant with independent healthy and faulty controls,
stable selection across equivalent rewrites and acceptable measured cost.
Check an unseen caller or equivalent rewrite before generalizing a rule.
Use the existing [pack procedure](../../../../tools/codeql-correctness/README.md#changing-a-check)
when a CI change is in scope. Avoid a second implementation of the calculation.
