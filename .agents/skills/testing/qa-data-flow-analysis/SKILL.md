---
name: "qa-data-flow-analysis"
description: "Investigate Rust functional correctness across callers, including Engine timing, numerical provenance, conditional results and lifecycle ordering. Trace data and control paths, use CodeQL or targeted DFSan where applicable, and check behavior at the consumer."
---

# Trace Rust values and decisions to observable results

Formal/Kani proofs, pending proof admission/metadata repairs: post-V1 under
[OD-10 §14.1](../../../../docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026).
Tools below grant no pre-V1 proof execution or acceptance gate.

Read the [testing contract](../CONTRACT.md) and
[source-backed flow audits](../references/flow-audit.md). Preserve requested
review, test or implementation scope and current candidate identity.
Record the revision of the guidance actually used alongside the product
revision. On continuation, check which instructions or runners changed.
Keep earlier results attached to their original inputs.

For exploratory correctness work or a review where units, branch choice,
data origin or event order could change an observed result, use
[functional analysis with CodeQL](../references/codeql-functional-correctness.md).
Start with the affected consumer even if CI is green. Keep a focused request
on its stated case. For broad exploration, rank independent questions from
current callers and gaps in existing assertions. Reserve time for a second
distinct outcome, [direct behavioral checks](../qa-regression-selection/SKILL.md)
and [preserving original evidence](../references/codeql-data-flow.md#preserve-the-first-run).
For an explicit CodeQL investigation, run a discriminating query when admitted.
Otherwise use the smallest adequate method. For a broad CodeQL request
spanning callers, prioritize an unresolved
[value crossing a call](../references/codeql-functional-correctness.md#check-what-crossed-the-call)
when that distinction affects the result.
Move on when the question is answered or reaches its limit.
Keep applicable input, lifecycle and disclosure reviews in scope.

For recurring time, interval, service and presentation invariants, inspect the
[Rust correctness checks](../../../../tools/codeql-correctness/README.md).
Require matching product sites and healthy/faulty controls. A changed formula
or missing row needs consumer review. Keep this source-only projection separate
from the default setup logs and any admitted full-graph flow investigation.

When CodeQL is selected, read [CodeQL data-flow analysis](../references/codeql-data-flow.md);
queries use [pinned Rust recipe](../references/codeql-rust-query.md).
Application boundaries, missing library summaries, conditional guards or AI
model proposals: use [Rust domain models and semantic challenges](../references/codeql-rust-domain-models.md).
Prefer smallest model justified by current source. Propagation alone proves no
vulnerability; name violated property before reporting one.

For a named dynamic information-flow question, use the conditional
[DFSan manual](../qa-sanitizer-qualification/references/dataflow.md). This owner
defines sources, labels, permitted transformations, current guards and sink
oracles; [sanitizer qualification](../qa-sanitizer-qualification/SKILL.md) owns
profile admission, mechanism controls and checkpoint timing. Rust has a supported
portable analysis route; the recorded native Windows target does not. Verify
label propagation and the application oracle separately. A clean sink with
missing tagging, unmodeled boundaries or label loss supplies no absence claim;
ancestry alone establishes neither authorization nor complete implicit-flow
security. Conditional guidance adopts no blanket campaign or execution profile.

Logical/long chains: reuse existing task's flow/invariant ledger. Inventory real
inputs, protected effects, alternate callers independently of CodeQL models. Prioritize high-impact,
poorly modeled boundaries; expose unaudited frontiers. Read complete relevant
functions/types in bounded slices; retain boundary contracts and integration review.
Diagrams locate evidence.

Before repeating work, compare source, caller wiring, callee contracts, configuration,
query/model/evidence identities. Reuse unchanged qualified segments; invalidate
changed dependencies and affected transitive consumers. Check new callers even
with unchanged callees. Record reuse reasons/gaps; claim no measured speed or
exhaustive paths.

1. Name the path question, allowed and forbidden results, originating value
   or event, derived representations, stored state, guards and final effect. Trace actual
   producers/consumers, consumed fields/values and enforcing owners. Include
   errors, callbacks, async and alternate constructors. Separate value flow,
   taint, call reachability and current authorization.
2. When using CodeQL, inspect exposed MCP tools/resources and admitted CLI/packs.
   Freeze source/database, extractor, target/features/dependencies, query/models.
   Compare [effective extraction](../references/codeql-data-flow.md#rust-extraction-scope)
   with the requested callers before interpreting results. Check launcher
   settings, resolved bodies and call targets. Map excluded modules and
   failed macro expansions to affected outcomes. Keep one owner and bound outputs.
3. Use admitted Rust pack's primary API/source for appropriate local/global
   value/taint models; online examples may be newer. Inventory sources/sinks
   separately; independently validate extra steps/barriers. Select by resolved
   identity/location, not shared name. AST/CFG/call graphs prove no taint flow.
   Put the [inventory check](../references/codeql-data-flow.md#before-a-dependent-query)
   in the runner before dispatch. A dependent query must stay unstarted until
   its exact prerequisites match. Unconfirmed cleanup stops all further
   analyzer launches in that environment.
4. Barrier only for exact protected property/value. Serde, authentication or earlier
   authorization grants no universal safety. Trace checked result versus original
   DTO, secret copies/formatting, stale state after awaits and guard/effect order.
   For garde, require mandatory constructor invocation and success path to consumed
   object. `Validate`, `validate` or `Valid<T>` alone proves no complete invariant;
   inspect custom rules, exemptions, alternate construction, later mutation/context.
5. Challenge intended seam with reachable faulty/clean controls and exact expected
   endpoint pairs/absences. New query/model: broken selector or overbroad barrier
   must fail those endpoint expectations. Diagnose missing paths via selectors, local
   edges, bounded partial flow before adding models. Retain exits, result/path
   counts, exclusions, pagination/path limits; reconcile full decode with BQRS.
   Setup errors, zero selection, unmodeled sinks prove no absence; retain failure.
6. Inspect paths in current callers; challenge competing explanation. State
   reachability, violated guarantee, consequence, uncertainty; independently
   reproduce credible defects with bounded behavior. Map actual IPC seams; retain
   macro/generated/dependency/native FFI gaps.

Preserve raw query results before AI triage. Reuse independent reviewer: challenge
model proposals and dismissals against exact values, accepting branches, current
callers. Unsupported dismissals cannot become barriers, neutral models,
suppressions or changed expectations. Retain existing ledger, finite query budget
and open frontier; additional agents authorize no second ledger or held analysis.

No product Cargo source: authorized isolated query/runner fixtures only; no app
scaffolding or fixture-as-product scan. The four repository SAST jobs stay deferred.
Rust source proves no native Windows token/pipe/clock/package enforcement.
Unavailable CodeQL/configuration: deliver possible bounded source trace, name
missing stage; unavailability proves no absent flow.

Needed execution: bounded cargo-fuzz for raw inputs, Miri for portable memory,
Loom for instrumented synchronization, post-V1 Kani for finite invariants through
[configured analysis](../references/configured-tooling.md#additional-rust-analysis).
Protected effects: [security boundaries](../qa-security-boundaries/SKILL.md).
Use compact reference record in existing task; one-off receipts outside skill pack.
Report tool controls separately from what each consumer actually did.
For each requested outcome name the caller, branch and strongest evidence.
Separate success, error and early exits when their effects differ. Link the
source, resolved or modeled path and executed assertion where available.
For focused nextest evidence, [check the reported observations](../references/codeql-data-flow.md#check-reported-test-observations)
against the reviewed rows and original run before export. Keep a missing
assertion open even when the enclosing test passed.
Name affected extraction gaps and the next decisive observation if still open.
Empty alerts establish no whole-system safety.
