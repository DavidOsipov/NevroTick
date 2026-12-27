---
name: "qa-independent-commit-audit"
description: "Audit commits or a commit range with parallel specialists and a fresh judge for logical bugs, vulnerabilities, testing gaps, overengineering, delivery priorities and compliance with code standards, contracts and applicable repository skills."
---

# Audit commits with independent specialists and a judge

Use for an explicitly requested or required independent audit of commits,
a range or a PR. A routine request such as “analyze new commits” starts with
[an incremental comparison](../../../../AGENTS.md#review-commits) unless the
request or applicable gate calls for this audit. Report the actual review
scope. Pre-commit checks and targeted diagnosis keep their own procedures.
Audits default to read-only. Repairs, commits and publication require their
own authorization. This procedure adds no product acceptance gate.

Apply the [testing contract](../CONTRACT.md),
[independent review](../qa-independent-review/SKILL.md) and
[subagent dispatch](../qa-subagent-dispatch/SKILL.md). Reuse one existing task or
coordinator record for scope, assignments, evidence, findings and completion.

## 1. Freeze the actual change and its authority

- Resolve repository/root, requested branch or PR, full base/head SHAs, selected
  commits/parents and dirty state. For "latest N", refresh the intended remote
  ref and state the traversal/merge-parent choice. Do not silently substitute a
  local branch, combine dirty content with committed source or chase a moving head.
- Inspect each commit and the combined result. Follow changed guarantees into
  complete relevant bodies, constructors, callers, consumers, configuration,
  generated artifacts and sibling paths. A repaired intermediate defect remains
  historical; unchanged reachable defects remain identifiable as pre-existing.
- Read current `AGENTS.md`, the [documentation guide](../../../../docs/README.md),
  affected task/phase/CHECK owners and accepted decisions. Enumerate current skill
  descriptions. Read each applicable skill, shared contract and triggered
  reference in full. Compare any edits to standards or acceptance criteria
  with the accepted baseline and authority. A patch cannot waive its own rules.
- Give the review a finite scope/budget, permitted checks and explicit frontier.
  Record unavailable raw artifacts and current task-specific execution holds.
  Source review continues when execution is unavailable; missing evidence is
  neither a pass nor a demonstrated defect. Preserve authorized deferrals.

## 2. Run parallel specialist reviews

Spawn **at least four distinct fresh reviewers**, one per row below, then
**one separate fresh judge**. Keep the coordinator and author outside these
roles. Run specialists concurrently within capacity or in bounded waves,
including sequential fresh calls when necessary. Disclose actual parallelism.
A missing or combined role leaves the full audit incomplete. Return the
available scoped evidence.

| Specialist | Required investigation |
| --- | --- |
| **Logic, contracts and integration** | Derive expected behavior independently of tests. Trace algorithms, numerical meaning, state transitions, constructors, helpers and actual consumers. Challenge wrong-but-well-typed values, omitted guards, error/cleanup ordering, freshness, generations, budgets and cross-module composition. |
| **Security, resources and effects** | Trace lower-trust input/caller through current authorization to effects. Inspect reached protocol, IPC, privilege, crypto, storage, diagnostics, build/dependency and package boundaries; bound aggregate work and actual native lifetimes. Establish actor, conditions and concrete consequence before calling a concern a vulnerability. |
| **Repository skills and QA** | Reviewer 3 owns the [skill alignment and QA assessment](references/qa-strategies.md). Independently check code standards, function and module contracts, every other applicable skill and every QA group against the actual change. Return a verdict for each commit and the combined result. |
| **Architecture and delivery** | Independently assess [overengineering and delivery alignment](#overengineering-and-delivery-alignment). Compare the actual change with the simplest design that preserves its guarantees and the work authorized at the time. |

Split large assignments further when useful. The coordinator owns combined
coverage and cross-component decisions. All four roles apply to docs-only
commits. Check instructions, dependencies, evidence and the next executable
step. Do not invent runtime tests.

Every reviewer receives the neutral request, frozen candidate, requirements,
assigned boundaries, evidence locations, operation/resource limits and return
contract. Use [fresh context and completion accounting](../../planning/references/review-and-handoff.md#freeze-review-inputs-and-account-for-completion):
explicitly disable conversation inheritance (`fork_turns: "none"` or the supported
equivalent). Do not supply the author's desired verdict, another reviewer's
findings or private discussion before the initial independent return. Shared files
remain shared; assign exclusive writable resources for any permitted checks.

Require actual results: inspected source/skill identities, scope, findings and
counterevidence, concrete test gaps, executed checks versus attributed receipts,
unresolved inputs, consumed budget and cleanup. A timeout, empty response or
launched task is not a completed review or a clean result.

### Overengineering and delivery alignment

The fourth reviewer follows [the simplification rules](../../../../AGENTS.md#simplify-as-you-deliver)
and [ownership guidance](../../planning/references/architecture-decisions.md).
Inspect the changed path and its direct dependencies. Use the same evidence
as the other reviewers without repeating their campaigns.

1. **Who owns the transition?** Trace the writer, lifetime and real consumer.
   Look for competing mutable state, per-job state replacing history that
   must survive across jobs, duplicate policy decisions and abstractions
   with no current use.
   Identify the requirement each layer protects. Keep distinct trust boundaries,
   typed units and fresh checks at each effect.
   For parallel paths, check whether the consumer uses the producer's decision
   or computes a second one. Distinguish wrappers over shared logic, independent
   oracles and temporary migration work from competing decision owners.
   For [platform experiments](../../../../docs/windows-time-architecture.md#experiments-and-product-decisions),
   credit a resolved uncertainty even when the design was rejected. Identify
   the question still open before recommending expansion or removal.
2. **What did the test actually exercise?** Compare ordinary and controlled
   paths through publication. Distinguish injected inputs and independent
   oracles from rewritten source or fixtures that implement the decision
   themselves. A numerical append alone cannot establish freshness.
3. **What forced the extra work?** Trace repeated pins, invalidation and
   reruns to actual dependencies. Check [reuse rules](../CONTRACT.md#execution-efficiency)
   and [campaign accounting](../references/campaign-budget.md). Reconcile
   completed, partial and unstarted work against consumed resources, remaining
   allowance and absolute deadlines. A changed prerequisite cannot reset a
   budget. Preserve mandatory fresh checks and exact provenance.
4. **What moved forward?** Compare the request, [development §7](../../../../docs/plans/development-plan.md#current-v1-continuation)
   and [task handoff](../../../../tasks/README.md#current-work) at base and head.
   Distinguish product behavior, prerequisite work, verification and documentation.
   Check whether a blocker actually holds the next source step. Allow authorized
   parallel work and account for guidance arriving during execution. Flag drift
   only with evidence of displaced work or a conflicting instruction. File
   counts, test totals and silence about other work cannot establish drift.
   Code size relative to Chrony alone establishes neither a defect nor a
   benefit. Check claimed gains against the baseline and the cost of
   refusals or recovery at the same consumer.

For each concern cite the decision, concrete cost or failure mode and
strongest justification. Before recommending simplification, name the
smallest alternative and a discriminating check that preserves the guarantee.
Keep optional cleanup separate from violations. Avoid speculative rewrites.

## 3. Challenge behavior, not just syntax or test totals

Apply [source-backed flow analysis](../qa-data-flow-analysis/SKILL.md) to the
logical lane and [contract QA](../qa-contract-tests/SKILL.md) to changed interfaces.
Inspect both input-to-effect and effect-to-caller paths. In particular:

- Check mathematical/domain assumptions, sign, units, clock/epoch, rounding,
  bounds and combinations of valid inputs. Compilation, explicit types and
  individually correct helpers cannot establish correct composition.
- Compare checked versus consumed values and authority at the actual effect.
  Challenge alternate constructors, defaults, mutations, stale snapshots, early
  returns, retries, cancellation, duplicate delivery and context changes at awaits.
- Observe failure after partial progress, not only first-item refusal: earlier
  valid work, later rejection, prior-state preservation, transient forbidden
  effects, charged resources and actual cleanup/completion. Include healthy
  neighbors so rejection-only implementations cannot satisfy the contract.
- Inspect tests/checkers changed alongside implementation for shared oracles,
  weakened expectations, lost cases, incomplete-to-pass conversion, source/byte
  substitution, bypassed consumers and incorrect evidence credit. Apply
  [harness qualification](../references/harness-qualification.md).
- Report code smells only with a concrete correctness, security or maintenance
  consequence and source evidence. Missing defense-in-depth, a framework name,
  or an unimplemented accepted future feature alone is not a current bug.

Validate plausible findings with the smallest authorized discriminating check or
an explicit source/domain argument. Reuse current adequate evidence; do not rerun
unrelated campaigns. Preserve [workstation isolation](../../../../docs/windows-time-development-hardening.md#33-agent-workstation-and-sandbox-rules),
current native/fuzz/storage permissions and the post-V1 formal-work deferral.
Unavailable execution stays recorded; changing runners or delegating cannot lift
a hold. Never claim a modeled counterexample or proposed mutant was executed.

## 4. Have the fresh judge challenge the combined review

The judge is distinct from the coordinator, author and specialists. Launch it with
conversation inheritance disabled and the same frozen request/source/authority.
First obtain its own source assessment and coverage questions without specialist
conclusions. For substantial plans/contracts, retain the two comprehension
paragraphs required by the [shared review procedure](../../planning/references/review-and-handoff.md#check-comprehension-before-critique).
Then give that judge the specialist results, raw evidence and applicability map.
Check reviewer 3's coverage against the live inventory. Verify triggers,
exceptions and claimed passes or deviations against the cited rules and
actual consumers. Preserve unresolved gaps. Missing required review coverage
leaves the audit incomplete, even when all four reviewers returned.
Have it challenge the fourth reviewer's comparison against the actual guarantees
and timing. Reject simplifications that weaken a required check. Merge duplicate
findings under one ID while retaining each reviewer's evidence.

Require it to inspect supporting source, seek counterexamples to the findings,
resolve contradictions, detect omitted logical/integration/QA obligations and
adjudicate every candidate. Agreement or majority vote is no evidence substitute.
Keep confirmed defects, test/evidence gaps, source-grounded unresolved hypotheses,
refutations and accepted deferrals separate. A missing test is not itself proof
that behavior is wrong. Priority follows demonstrated consequence; certainty and
execution limits remain explicit.

If the judge discovers a material new candidate, obtain a bounded independent
source challenge from the relevant specialist before final adjudication. Recheck
only affected conclusions after corrections. Preserve unresolved disagreements;
do not force consensus or require arbitrary repeated clean rounds. Wait for the
judge's actual final result; a missing judge leaves that stage incomplete.

## 5. Return one evidence-grounded result

For each finding retain a stable ID, category, new/pre-existing/repaired status,
reviewed SHA and exact location, violated requirement, reachable scenario or
missing discriminating test, consequence, counterevidence, smallest causal repair
and required verification. Separate code defects, vulnerabilities, test gaps,
skill deviations and uncertain external/native assumptions.

Include **Repository skill alignment** even when clean. For each commit and
the combined head, report code standards, contracts, other triggered skills
and QA groups separately. Summarize identical rows together and name the SHAs.
Cite decisive rules, evidence locations, open checks and the smallest correction.
Show repaired findings at their original commit and current disposition.
A single-commit audit needs only one assessment.

Include a brief **Architecture and delivery** verdict even with no findings.
State whether complexity was justified, avoidable or unresolved and whether
the change advanced the priority, supported allowed parallel work, conflicted
with the plan or lacks enough evidence to tell. Name the observable result
and next ready step. Support each judgment with evidence. Report a missing
reviewer as incomplete.

Report the frozen commits, scope/frontier, specialist and judge completion/context
modes, severity-ranked actionable findings, QA applicability/evidence gaps,
checks actually executed and remaining native/package/release qualifications.
Credit repaired historical findings and explain material refutations. A scoped
no-finding result is valid; invent no issue quota or whole-product safety claim.

Recheck worktree/candidate integrity and the requested remote head before closing.
If the remote advanced, identify the reviewed range and new unreviewed commits;
do not present stale work as the latest review or restart indefinitely. Reviewer
completion establishes review coverage, not runtime, phase or release acceptance.
