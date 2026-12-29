---
name: "qa-test-planning"
description: "Design a bounded test plan from requirements for a behavior or change before choosing fixtures, environments and tools."
---

# Plan Rust and Windows tests

Read [the testing contract](../CONTRACT.md).

Start from observable requirements/actual producer → state → consumer flow; no existing-test-directory default. For nontrivial unresolved architecture use current planning owner; no second plan.

Each selected obligation: preconditions, admitted input/action, independent expected result, forbidden effects, owner, cheapest adequate evidence layer, valid/invalid controls. Include affected recovery paths/indirect consumers/exact candidate identity. Use [numerical/protocol truth](../references/numerical-protocol.md) and [Windows evidence](../references/windows-evidence.md) only where relevant.

Schedule each obligation as a prerequisite, focused development check or required
qualification checkpoint through [execution efficiency](../CONTRACT.md#execution-efficiency).
Record which earlier evidence can satisfy it and its reuse justification in the
existing plan.

Inventory the changed function/module contracts and their enforcing types,
mandatory constructors and live guards. Plan direct-call/bypass and transformed
output checks through [contract QA](../qa-contract-tests/SKILL.md), including a
compiling external control for claimed privacy/type restrictions. Garde field
annotations and wrapper names alone cannot discharge the obligation.

For product mathematics, apply [OD-10’s first-release deferral](../../../../docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026):
formal work and pending proof admission/metadata repairs resume after V1.
Missing or invalidated proofs do not block V1 acceptance or release. Record
remaining obligations under the existing source/CHECK owners as post-V1 work;
retain completed evidence only within its exact historical scope. Continue
independent behavioral/property/boundary checks and all nonformal gates.
Use the [proof workflow](../references/formal-verification.md) on post-V1 resumption.
For each selected [product proof debt](../../../../tasks/development-backlog.md#product-guarantees-still-open),
plan an independent complete contract and a plausible defect in the actual
operation or caller that the contract must reject. Do not select only defects
already tailored to a helper harness. Track constructor/callee assumptions and
composition explicitly; a source-hash rejection is a custody control, not a
semantic kill. Reuse ordinary tests and completed exact-scope lemmas; neither
their count nor a tool-consumer mock closes the remaining product guarantee.

Use [case design](../references/case-design.md) for potentially hidden optional/default/state/interacting-rule cases. Record feasible combinations/independent decision-table outcomes; directly cover known higher-order interactions. Pairwise/count-based coverage proves no completeness.

Separate test discovery/compiler/static proof/simulated behavior/real Windows protected effects. Plan reproducible fixtures/fault seams early; identify assertions needing application-action observation before harness cleanup. Bound cases/generated sequences/time/concurrency/retries/writable resources.

For multiple profiles, candidates, fault controls or replay runs, use [campaign accounting](../references/campaign-budget.md) to distinguish per-invocation ceilings from complete planned and consumed work. Include product-reaching supervisor controls; keep validation-only work separate.

Use [configured analysis](../references/configured-tooling.md#additional-rust-analysis)
to select Miri for reached portable memory behavior, cargo-fuzz for hostile
parser inputs, Loom for instrumented schedules, Kani for finite properties after V1,
Lockbud for compiler-compatible static lock screening, or cargo-vet for actual
dependency-review obligations. Name a concrete missing observation before adding
a lane; tool controls and product harness execution are distinct plan items.
At coherent module completion and before V1 release, use
[sanitizer qualification](../qa-sanitizer-qualification/SKILL.md) to assign the
applicable matrix and checkpoint owner. Plan detector controls separately from
actual product instrumentation/execution, semantic checks and native resource
measurements. Routine local edits need no sanitizer campaign; an earlier bounded
diagnosis or prerequisite needs a named question. Schedule missing or invalidated
required rows and retain justified evidence reuse; holds remain incomplete.
For uncertain propagation or conditional results across functions, use
[data-flow analysis](../qa-data-flow-analysis/SKILL.md). Pair the static
question with an independent expected value or event history at the consumer.
Keep database, model and native coverage gaps in the same plan.

For changed native allocation, handle, callback or cancellation ownership, use
[Windows memory diagnostics](../references/windows-memory.md). Plan the reached
API/allocator paths, discriminating controls, intended test token and one owner
for profile setup/restoration. Separately define retained-resource bounds and
release observations across repeats/failure/recovery before process teardown;
instrumented fault detection does not replace uninstrumented CHECK-21 budgets.
Record unsupported paths and unavailable Windows execution as remaining gaps.

Use [regression selection](../qa-regression-selection/SKILL.md) to map each
behavioral claim to a distinguishing assertion before setting the test filter.
Add only missing evidence. Preserve release coverage and mutation obligations.
Finish with executable selections and explicit gaps. Proposed tests remain unrun.
