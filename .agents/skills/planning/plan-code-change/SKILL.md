---
name: "plan-code-change"
description: "Plan or resume development changes with uncertain impact across Rust, UI, dependencies, builds and packaging; give understood small changes a concise in-chat plan."
---

# Plan a NevroTick change

Produce concrete next action within existing request. Planning-only requests end with plan; implementation requests continue when next stage ready. No added approval round.

Read applicable `AGENTS.md`, `docs/README.md`, canonical architecture and affected source/checks. Inspect dirty state before writes; untracked docs/tooling may be sole implementation context. Read [the testing contract](../../testing/CONTRACT.md) before selecting checks.

Own the whole development change through the
[lifecycle skill map](../../../../docs/plans/development-plan.md#development-lifecycle-and-skill-ownership):
select stage/phase/guarantee owners and concrete decisions, source or artifacts
before assigning verification. Architecture/security/dependency work can recur
within any phase; QA orchestration owns the verification portion. Small changes
need only applicable stages, not a mandatory full lifecycle ritual.

For known local owner, unchanged trust/data/lifecycle contract and known focused check, record only: requested behavior, owner/files/callers, expected observation/check, unknowns, next action. Label correction needs no plan file or specialist review.

Start with the next observable change at the consumer. If behavior already
works, name the missing evidence, due gate or decision the work will settle.
Skip optional improvements that cannot affect that outcome. Honor explicit
research, review and documentation requests within their own scope.

Plan related boundary and recovery cases together when they share a consumer,
owner, fixture and due checkpoint. Keep each causal edit small and separately
testable. Split at a real dependency, isolation boundary or earlier required
gate. A new input value alone needs no second plan. Set the exit, prerequisites,
focused checks and cumulative limits under
[execution efficiency](../../testing/CONTRACT.md#execution-efficiency).
When the exit is met, advance to the next ready deliverable. Reopen a settled
question only for changed evidence, invalidation or an outstanding obligation.

If the next step would add another implementation, public mode or diagnostic,
identify the decision it changes and check whether an existing owner can
serve it. Prefer connecting the waiting consumer. A concrete Windows unknown
can justify a [bounded experiment](../../../../docs/windows-time-architecture.md#experiments-and-product-decisions)
before that consumer is available. Keep unrelated ready work moving.

When a material external or native prerequisite is unresolved, use the existing
task for one bounded feasibility pass: identify the required guarantee, actual method,
equipment or available evidence, responsible owner, qualified operating
conditions and next discriminating observation. Mark unknown availability,
calibration or ownership explicitly. If unavailable, record the precise missing
input and assess concrete alternatives against the same guarantee. Finish with
**viable for the scoped next step**, **blocked**, or **requires owner decision**;
feasibility is not qualification, and inability is never a pass. Record the
pass's evidence/work limit, stop and re-entry condition; retry only after a
relevant input or justified approach changes. Keep qualification references
separate from runtime suppliers, and hold only dependent actions/claims.
Continue authorized independent work. Use the existing
[material decision procedure](../../../../docs/nevrotick-owner-decisions.md#6-od-04--decisions-when-evidence-makes-them-concrete)
only when the next action needs that choice; add no recurring approval or
standalone report requirement.

For mathematical algorithms, apply [OD-10’s first-release deferral](../../../../docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026).
Continue ordinary product work; missing formal proofs do not block V1 acceptance.
Track affected proof obligations under the existing task/CHECK owners as post-V1
work. Preserve historical proof scope without extending it to changed source.
Do not plan or run pre-V1 formal campaigns, verifier extensions or pending
proof admission/metadata-consumer repairs. On post-V1 resumption use the
[proof workflow](../../testing/references/formal-verification.md).
Select a named [product guarantee](../../../../tasks/development-backlog.md#product-guarantees-still-open)
before choosing proof tools or helper lemmas. State the complete observable
contract, actual producer/callee/consumer dependencies, independent failure
controls and a finite completion/stop budget. A helper is a sub-obligation only
when its closure advances that contract; a failed pilot leaves the parent open.
Do not substitute unrelated easy proofs, verifier maintenance or larger check
counts for the selected result. Preserve the original budget across retries and
handoffs; replan only for a concrete cause and changed approach.

For multiple stages, uncertain impact, security-sensitive work or migration:

1. Reuse existing plan; otherwise use [the template](../templates/change-plan.md). Record request, non-goals, authorization, source/dirty identity, next question. Preserve unknowns.
2. Trace real producer → transformations/state → final consumer/effect. Include service registrations, IPC dispatch, generated package content, native UI consumers. Graphs/architecture proposals do not establish live callers. Reproduce defects or state evidence gap.
   For each changed function/module, map input and output guarantees, error/effect
   behavior and invalidation conditions to an enforcing type, mandatory shared
   constructor or current guard. Follow
   [contract enforcement](../../implementation/implement-rust-contracts/references/contract-enforcement.md);
   include direct-call/bypass and transformed-result checks in the next stage.
3. Use [plan-architecture](../plan-architecture/SKILL.md) only for changed/uncertain ownership, interfaces, dependency direction, data meaning or lifecycle. Use [plan-threat-model](../plan-threat-model/SKILL.md) for material/unknown protection change; otherwise record examined unchanged surfaces.
4. Give [qa-test-planning](../../testing/qa-test-planning/SKILL.md) requirements/independent expectations. Expand next stage: inputs, action, valid/invalid controls, environment, cleanup, exit. Read [testable slices](../references/testable-slices.md) for cross-process/delegated work. Proactively delegate useful independent work across the lifecycle through its [development workflow](../references/testable-slices.md#development-delegation); keep dependency and integration ownership explicit.
5. Obtain [independent plan review](../plan-independent-review/SKILL.md) for substantial plans; resolve material findings, recheck affected sections. Later stages may remain explicitly deferred; do not delay ready P0 experiment to invent full product.

Before a substantial revision or handoff, apply
[decision reconciliation](../references/review-and-handoff.md#reconcile-the-handoff-with-current-decisions)
in the existing plan. Name its predecessor/current authority and consequential
changed, added or removed obligations; preserve approved decisions and canonical IDs.

Separate pure Rust checks, Windows-native behavior, package lifecycle, final release evidence. Before Cargo source exists, report Cargo checks unavailable; no dummy project or documentation-as-passing-build claim. Real clock experiments: architecture section 14.9, disposable Windows VMs, bounded operations/recovery.

When step 2 cannot establish a cross-function source-to-sink path, use
[CodeQL data-flow analysis](../../testing/references/codeql-data-flow.md) for
current source, recording database coverage and unmodeled native/process seams.
An architecture-only plan needs no database; unavailable extraction is an
evidence gap, not grounds to create application scaffolding.

Return plan/location, named next stage, readiness, remaining blockers. A ready
stage has verified owners/prerequisites, observable acceptance and no unresolved
dependent decision. An exhausted feasibility pass ends with its scoped blocker
or owner decision and next observation; it does not restart planning indefinitely.
On resume recheck relevant source/environment; reuse evidence while its state
unchanged.
