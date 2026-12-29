# Explore functional correctness with CodeQL for Rust

Use with [data-flow analysis](../qa-data-flow-analysis/SKILL.md) when correct
local calculations could still produce a wrong result together. For a change,
follow affected callers. For a broad review, inventory the requested outputs,
rank by consequence and uncertainty, and complete one investigation before
expanding. A local edit with clear behavior and adequate tests needs no scan.

## Start with a result that can distinguish two explanations

1. Pick one returned field, reported outcome or state transition. Derive its
   expected value, unit, origin and error behavior from the contract before
   reading query results. Choose two plausible implementations and an input
   or event order on which they disagree. Keep a neighboring case where both
   work. Existing tests and [CI checks](../../../../tools/codeql-correctness/README.md)
   tell you what is already observed.
2. Trace backward from the actual consumer to candidate producers, then forward
   from each producer through its callers. Include alternate returns, defaults,
   partial completion and recovery where relevant. Distinguish shipped,
   experimental and fixture paths in the selected target and feature set.
3. Name the unresolved link and set a finite budget. Use the
   [current cloud handoff](../../../../tasks/codeql-cloud-handoff.md) for
   execution scope. Keep the local audit stopped. Preserve the frozen audit
   bundle and keep exploratory queries outside the recurring CI pack.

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
Compile and run the smallest distinguishing query. Check expected pairs,
absences and a deliberately broken selector against independent expectations.
For missing results, locate the first unresolved edge with bounded partial
flow. A missing endpoint leaves the question open.

## Engine example · preserve a relative measurement

Recheck current symbols in [relative.rs](../../../../crates/nevrotick-engine/src/relative.rs)
and [session.rs](../../../../crates/nevrotick-engine/src/session.rs). For a broad
Engine review start here if applicable. A specific change takes priority.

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
