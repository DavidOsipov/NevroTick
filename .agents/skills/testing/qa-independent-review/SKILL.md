---
name: "qa-independent-review"
description: "Independently review NevroTick verification claims, tests and candidate changes against requirements and actual evidence."
---

# Review evidence independently

Read [testing contract](../CONTRACT.md).

Receive bounded requirements/scope, frozen inputs, raw evidence. Implementer
conclusion is no oracle. Inspect changed paths, selection, expectations, valid
controls, reached effects and platform gaps.

For results sensitive to data origin, branch choice or event order, apply
[data-flow analysis](../qa-data-flow-analysis/SKILL.md). Independently choose
a case where two plausible interpretations predict different outcomes.
For long chains, challenge the [flow/invariant audit](../references/flow-audit.md)
against actual callers, complete relevant bodies, boundary contracts. Independently
seek omitted roots, alternate constructors, bypasses, errors, changing context.
Trace checked versus consumed object, exact units, ownership, acknowledgements,
original failure through cleanup. Require source-backed continuation obligations;
review slice integration, not just local verdicts. Check reuse against callers,
callee contracts, configuration/evidence identity. Ledger proves no correctness
and adds no approval gate.

For material conclusions, distinguish inspected source, attributed task results,
raw artifacts actually inspected and checks rerun on the selected candidate;
retain planned checks and host/native scope separately. Unavailable raw artifacts
leave independent verification open; preserve recorded results and their exact
scope. Inspect effective generated policy, target/features and exceptions before
describing enforcement; name first-party, generated and dependency scope.

Text/regex counts and framework-name searches locate questions. Establish claimed
guarantees or missing coverage from actual declarations, callers, test inputs,
reached effects and independent expectations. Deterministic tests can cover a
property without the named framework. Reconcile recommendations with current
source and existing task owners before adding work.

Challenge zero selection, setup-as-RED, shared-oracle round trips, mocks-as-authority,
stale identity and omitted cleanup/retries.

## Compare verification criteria with the accepted baseline

Compare candidate with accepted baseline/requirements, not merely passing output:
expected values/tolerances; tests/features/targets/jobs; critical files, thresholds,
denominators; mutation exclusions/equivalences; incomplete-to-pass changes;
checker/workflow acceptance. Record in existing review/task:

| Surface | Accepted baseline | Candidate | Authority and independent evidence |
| --- | --- | --- | --- |
| Source/hash binding | Exact admitted inputs | Exact new inputs | Existing re-admission; unchanged acceptance criteria. |
| Acceptance criterion | Exact old value, selection or rule | Exact proposed value, selection or rule | Authoritative reason, counterexample, healthy control. |

Separate hash/source rebinding from acceptance changes. Compare old/new criteria;
never apply stale source-bound verifier blindly or weaken custody rejection.
Execute authorized current binding. Changed/candidate checker cannot authorize
itself: inspect semantic delta/authority. Inherited failure, timeout or missing
required evidence stays incomplete absent supporting requirement/evidence.
Existing owner/decision rules govern material changes; no universal human approval
or server-policy change.

## Review lint-suppression changes

Inspect new/widened inner `#![allow(...)]`, outer `#[allow(...)]`,
`#[expect(...)]`, groups/module scope and active `cfg_attr`.
[Clippy's `allow_attributes`](https://clippy.rust-lang.org/rust-1.100.0/index.html#allow_attributes)
misses inner allows. Rust [reason-bearing lint attributes](https://doc.rust-lang.org/reference/attributes/diagnostics.html#lint-reasons)
include allows; reason proves neither necessity nor narrowness.
Check lint, item/target/features, justification, stale-expectation behavior.
Group/module expectations can remain fulfilled while hiding other findings;
warning-free proves no narrow exception. Preserve legitimate `cfg_attr` and
generated Slint's named scoped expectations; neither blanket group replacements
nor rejection solely for generated-code exception.

Recurring suppression/acceptance drift: bounded source-aware existing-tool checks,
paired bad/healthy controls. Account for comments/strings, nesting, conditional
activation, generated ownership. Substrings prove no effective policy. Name syntax/
coverage gaps; claim no implementation, require no new parser/dependency framework.

## Challenge the changed guarantee

Generated histories/schedules: inspect delivered actions, instrumented primitives,
observed state/effects, independent oracle. Require healthy/requirement-linked
fault controls, fresh concrete replay, exact source/configuration, honest selected/
completed counts. Seeds/sampled schedules/minimized model traces prove neither
untouched production nor missing real-runtime/native behavior. Select relevant
[state-machine](../references/proptest-state-machines.md),
[Shuttle](../references/shuttle-concurrency.md) or
[Python admission](../references/hypothesis-admission.md) reference.
Use [result classification](../references/generated-testing-selection.md#classify-results-before-changing-anything)
for product, oracle, adapter, selection, resource and replay failures.

Changed contracts: follow [contract enforcement](../../implementation/implement-rust-contracts/references/contract-enforcement.md)
from requirement to enforcing owner/actual consumer. Challenge missing garde call,
original DTO, constructor/mutation bypass, unchecked transformed output,
release-disabled rejection, stale context. Review each `skip`; reject
`allow_unvalidated`. Require legitimate neighbors and intended external compile
diagnostics; attributes/manual prevalidation of unchecked APIs are insufficient.

Analyzer claims: separate tool controls from actual product/database execution;
inspect bounds, assumptions, excluded paths. Proof claims: [proof workflow](../references/formal-verification.md)
for semantic strength, actual-operation reachability, constructor/callee composition,
expected/completed scope independent of harness names. Name useful product guarantee
and independent specification. Helpers must close requirement/necessary declared
dependency with credible composition route. Preserve local results; parent remains
open, no bug required for value. Account total prep/tooling/solver effort/stops;
reject unrelated easy theorem/green infrastructure as completion.
Check consumers against genuine emitted fixtures/pinned exporter schema, not mutually
confirming mocks. Separate attempts/completions/qualified jobs, unique guarantees,
semantic controls, tooling. Historical fixed campaign is no current repeatable gate.
Retain [post-V1 debt](../../../../tasks/development-backlog.md#product-guarantees-still-open);
review lifts no V1 execution/consumer-repair deferral.

For CodeQL reviews, check [extraction scope](../references/codeql-data-flow.md#rust-extraction-scope)
against the actual callers. For paths and empty results, verify the database,
query, endpoints and guards yourself. Identify modeled steps and unresolved
branches. Report which conclusions the extraction diagnostics limit.
Verify the [inventory comparison](../references/codeql-data-flow.md#before-a-dependent-query)
ran before dependent dispatch. Check for a launch after a failed prerequisite
or unconfirmed cleanup, even if the final report correctly awards no credit.
Verify the [original evidence](../references/codeql-data-flow.md#preserve-the-first-run)
and label replays. Compare discovery with the [executed assertions](../qa-regression-selection/SKILL.md).
For each claimed origin, keep the expected result fixed and predict the
output if a different owner supplied that field. If the assertion still
passes, narrow the claim. Check the event order and return branch too.
For each material gap, name the most direct omitted test if available and
the result it would distinguish. Credit a passing tool control only for
the capability it demonstrated. Report any requested product outcome still open.

When assessing failure retention, inspect the runner that actually ran.
Check whether a failed exit or an XML validation error could trigger cleanup
before the raw report is saved. A successful run or a later replay helper
leaves this question open without evidence from the failure path.

Check the final summary for implicit as well as explicit universal claims.
Try a direct caller that skips a wrapper, an error or an early exit.
For a [conditional decision](../references/codeql-functional-correctness.md#check-which-condition-takes-precedence),
look for a configuration where the same event gets a different reason or
state. Check whether the test also exercises the next operation claimed.
For retries, identify the first deciding guard. A return on invalidation
can precede the next time or policy check. Credit only checks reached.
Compare the exact assertions with the claim even when a test name repeats it.
For [focused nextest reports](../references/codeql-data-flow.md#check-reported-test-observations),
derive observation rows from raw evidence independently of the proposed prose.
Check the object, schedule and branch at each assertion. Verify the final block
against those frozen rows. Challenge unmarked statements throughout the report
and summary. A green comparison cannot establish branch execution.
Narrow unsupported wording and distinguish a reporting error from a violated
product contract. For broad reviews, count distinct decisions investigated.
Identify any requested area covered only by source, tests or tool controls.

Plausible finding: location, violated guarantee, reachable scenario, consequence,
evidence, uncertainty. Use authorized bounded discriminating check. No speculative
unrelated repair or reviewer-agreement-as-statistical-independence claim.

Return scoped verdict, unresolved required evidence, material findings. Support
[final qualification](../qa-final-qualification/SKILL.md); do not multiply executions
or replace missing runtime checks.
