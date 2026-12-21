# Repository skill alignment and QA

Reviewer 3 owns this comparison. Use one table in the existing audit record.
Reuse the source and evidence already collected. A second campaign or report
is unnecessary.

## Select the rules

For each commit and the combined head, compare the changed guarantees and
actual callers with [AGENTS.md](../../../../../AGENTS.md), the
[phase and stage map](../../../../../docs/plans/development-plan.md#5-required-skill-reading-and-use-by-phase)
and the [live skill index](../../../README.md). Enumerate the actual
`SKILL.md` descriptions across all groups, including new or unlisted skills.
Account for every skill by trigger, grouping common exclusions with reasons.
Read the full applicable instructions, shared contracts and triggered references.
Distinguish requirements in force at the commit from later guidance and check
authority for any changed rule. A recommendation alone cannot justify a violation.

- **Code standards.** For Rust, apply the [implementation contract](../../../implementation/CONTRACT.md)
  and [Rust standards](../../../implementation/implement-rust/SKILL.md).
  Check source-visible types and permitted exceptions, units, ownership,
  checked arithmetic, error handling, resource bounds and lint justifications.
- **Contracts.** Trace changed functions, modules and helpers through their
  consumers. Check input requirements, postconditions, failure, effects and
  lifecycle against the enforcing type, construction, checked operation or
  current guard. Pair each obligation with a detecting check. Apply
  [Rust contracts](../../../implementation/implement-rust-contracts/SKILL.md),
  [contract enforcement](../../../implementation/implement-rust-contracts/references/contract-enforcement.md)
  and [contract QA](../../qa-contract-tests/SKILL.md). Verify release behavior,
  use of checked results and preservation of prior state on refusal where required.
  For compatibility changes, check [data evolution](../../../implementation/evolve-data-contracts/SKILL.md).
- **Other skills.** Follow the actual trigger into planning, environment,
  dependencies, platform, UI, compatibility, security and upstream guidance.
  Check docs, tooling and workflow changes against their own obligations.
- **QA groups.** Reconcile every group below with the [testing index](../../README.md)
  and current testing skills. Include newly discovered owners. Inspect the
  real cases, oracles, harnesses, runner selection, thresholds, exclusions and
  evidence consumers. Check documentation and completion claims against results.
  Count this audit once as a workflow. Never start a recursive audit.

## Record alignment

| SHA and consumer | Skill or group, rule location and trigger | Expected behavior and controls | Actual source, test or receipt | Alignment | Check status and next action |
| --- | --- | --- | --- | --- | --- |

Use **met** for demonstrated compliance, **deviation** for a concrete
contradiction, and **unverified** for insufficient evidence. Mark a later
stage **not due** with its trigger, **deferred** with the accepted decision
or **N/A** with the reason. Group only identical dispositions and rationale.
Keep deviations and unverified requirements visible together. Avoid averages
that hide a missed mandatory rule. A standards deviation stands even when
the program currently produces the right result.

Separate rule alignment from check status. Retain planned, executed with
result, qualified reuse, blocked/incomplete, justified N/A or accepted deferral.
Inspect actual entry points, independent healthy and refusal cases, assertions
and observed effects.
A missing required test can violate a test obligation while the behavior
remains unverified. A missing receipt alone proves neither a defect nor
a pass. Distinguish attributed results from inspected artifacts and reruns.
Classifying every group does not require running every technique.

## Strategy owners and questions

| Group | Existing skill owners | What the audit must challenge when applicable |
| --- | --- | --- |
| Scope and omitted requirements | [Planning](../../qa-test-planning/SKILL.md), [coverage gaps](../../qa-coverage-gap-analysis/SKILL.md), [regression selection](../../qa-regression-selection/SKILL.md) | Derive obligations independently of existing tests. Include indirect consumers, versions/features/targets and release-relevant effects; explain exclusions. |
| Pure logic and component behavior | [Unit](../../qa-unit-tests/SKILL.md), [component](../../qa-component-tests/SKILL.md), [positive paths](../../qa-positive-paths/SKILL.md) | Independent numerical/domain truth, decision combinations, useful healthy neighbors and actual component effects. Mocks cannot establish the replaced boundary. |
| Contracts and representations | [Contract](../../qa-contract-tests/SKILL.md) | Constructor/transform/mutation bypasses, strict raw admission, units/owner/generation mismatch, direct consumers, external or sibling compile-fail plus legal-use controls. Attributes and type annotations alone establish no runtime validation. |
| Rejection and limits | [Negative](../../qa-negative-paths/SKILL.md), [boundary](../../qa-boundary-edge-cases/SKILL.md), [adversarial](../../qa-adversarial-inputs/SKILL.md) | Reach the intended guard; test below/exact/above bounds, valid-shaped unauthorized inputs, aggregate pressure and late failure after valid progress. Preserve old state and forbid premature effects. |
| Module-to-product composition | [Integration](../../qa-integration-tests/SKILL.md), [E2E](../../qa-e2e-tests/SKILL.md), [black-box acceptance](../../qa-black-box-acceptance/SKILL.md) | Real producer/adapter/consumer, wrong-but-well-typed inputs, actual entrypoints and independently expected outputs. Separate fixture, cross-build, native and delivered-product evidence. |
| Generated input invariants | [Property testing](../../qa-property-based-testing/SKILL.md) | Independent invariants/metamorphic relations, realistic and extreme domains, useful shrinking and concrete replay. Existing deterministic cases may establish a property without a named generator. |
| State, schedules and recovery | [Model-based](../../qa-model-based-testing/SKILL.md), [state/concurrency/lifecycle](../../qa-state-concurrency-lifecycle/SKILL.md), [fault recovery](../../qa-fault-recovery/SKILL.md) | Independent transition oracle, intermediate effects, event ordering, interleavings, retry/cancel/restart, invalidation and lost acknowledgements. Trace actual native completion and preservation of spent authority. Final state alone can hide transient violations. |
| Fuzz exploration | [Structured fuzzing](../../qa-structured-fuzzing/SKILL.md), [state-guided fuzzing](../../qa-state-guided-fuzzing/SKILL.md) | Actual boundary reachability, valid/invalid seeds, real feedback, independent oracles, bounded aggregate cost and fresh replay. Line novelty and semantic-state novelty differ. Preserve scoped holds without treating them as blanket exemptions. |
| Oracle independence | [Golden/differential parity](../../qa-golden-fixture-parity/SKILL.md) | Pinned independent reference, meaningful tolerances, actual delivered input and comparator sensitivity. Shared algorithms, round trips or self-generated expected output can agree incorrectly. |
| Assertion strength and metric honesty | [Mutation](../../qa-mutation-testing/SKILL.md) | Per-critical-file denominator, viable/generated/completed outcomes, real kills, domain-grounded equivalence and incomplete runs. Inspect skipped unsafe functions, macros/build-generated behavior and other ungenerated guards; retain independent alternatives without inventing mutation credit. |
| Static enforcement and logical flow | [Static checks](../../qa-static-checks/SKILL.md), [data-flow analysis](../../qa-data-flow-analysis/SKILL.md) | Effective lint/type/configuration scope, suppressions, unchecked conversions, actual source-to-effect paths and analyzer controls. An empty alert set or successful compilation does not establish semantic correctness. |
| Security boundaries | [Security QA](../../qa-security-boundaries/SKILL.md) and affected [security owner](../../../security/README.md) | Actual identities/current authorization, lower-trust data, protected sinks, same-input healthy controls, confidentiality/integrity/availability consequences and forbidden effects. Admin/local/authenticated origin grants no payload safety. |
| Artifact and native behavior | [Package artifacts](../../qa-package-artifacts/SKILL.md), [Windows evidence](../../references/windows-evidence.md) | Actual emitted/loaded/installed bytes, role/publisher/release identity, provisioning, mitigation and servicing/recovery. Preserve distinct source, build, signed, distributed and installed identities. |
| Memory, performance and resource lifetime | [Performance/resources](../../qa-performance-resources/SKILL.md), [sanitizer qualification](../../qa-sanitizer-qualification/SKILL.md), [Windows memory diagnostics](../../references/windows-memory.md) | Bounded CPU/memory/queues/wakeups, sustained and hostile loads, measured retained allocations/handles/tasks, real cleanup. Reconcile module/pre-V1 sanitizer applicability, actual product instrumentation and controls; distinguish semantic controls from detector-specific faults and scope each platform/tool. |
| Native UI and language | [Accessibility](../../qa-accessibility/SKILL.md), [visual/DPI](../../qa-visual-dpi/SKILL.md), [i18n](../../qa-i18n-localization/SKILL.md) | Keyboard/Narrator/UIA, scaling/contrast/layout, critical wording and typed data presentation, hostile catalog admission and real freshness/authority. Keep accepted milestone deferrals and their restoration triggers. |
| Changed instructions and discovery | [Skill evaluations](../../qa-skill-evaluations/SKILL.md) | Realistic fresh-agent task, hidden independent expected result, healthy/false-positive control, actual method compliance and truthful outcome. Structural package validation proves no review quality. |
| Execution and integrated closeout | [Orchestrator](../../qa-test-orchestrator/SKILL.md), [preflight](../../qa-environment-preflight/SKILL.md), [triage](../../qa-failure-triage/SKILL.md), [stabilization](../../qa-system-stabilization/SKILL.md), [independent review](../../qa-independent-review/SKILL.md), [dispatch](../../qa-subagent-dispatch/SKILL.md), [checkpoint](../../qa-context-checkpoint/SKILL.md), [final qualification](../../qa-final-qualification/SKILL.md), [pre-commit](../../qa-pre-commit/SKILL.md) | Review their applicability as workflows, not extra test types. Preserve actual selection, exit/failure/skip/retry/cleanup results and complete candidate identity. A committed audit does not authorize staging; integrated acceptance must observe integrated behavior. |

## Cross-cutting evidence discipline

Use [case design](../../references/case-design.md) for decision/condition influence
and semantic control selection. Require observed discriminating cases; do not
infer tool-supported MC/DC from a hand-written decision table. Use
[numerical/protocol truth](../../references/numerical-protocol.md) for mathematical
and wire expectations, and [harness qualification](../../references/harness-qualification.md)
for actual-input forwarding, observer sensitivity, failure propagation, order
pollution and fresh-output isolation.

Preserve the [testing contract](../../CONTRACT.md)'s 90% executable-line gate for
security-primitive modules and 95% mutation gate for each critical source file.
Those metrics supplement semantic, branch, adversarial and integration evidence;
they do not prove all requirements. A docs-only change does not require unrelated
product campaigns. Changed test/verifier criteria must retain accepted authority.

Apply current [OD-10](../../../../../docs/nevrotick-owner-decisions.md#141-first-release-deferral--6-november-2026):
formal compiler/solver/proof work and pending proof admission/metadata repairs
resume after V1. Record affected obligations in their existing owners; missing
proofs are no V1 blocker. Read current task/incident authority for each Windows,
fuzz, storage, UI or analyzer scope; general permission, one admitted fixture or
one blocked lane cannot silently authorize or prohibit all neighboring work.
