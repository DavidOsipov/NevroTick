---
name: "qa-context-checkpoint"
description: "Checkpoint or resume substantial verification with scope, evidence, owners, live effects and consumed budgets intact."
---

# Preserve verification continuity

Read [the testing contract](../CONTRACT.md).

For multi-worker, multi-phase or interrupted work, keep one discoverable
coordinator index and one current state note per active worker. Reuse the
owning task. Small local tasks need no extra report tree.

On resume, start with the [current work](../../../../tasks/README.md#current-work)
and the assigned checkpoint. Search the owner's record by ID and read the
relevant section, later corrections and linked evidence. Expand the search
if identity, dependencies, authority or cleanup remain unclear.

Edit the current handoff in place. Reference unchanged evidence by stable
ID and path. Keep material changes and first failures in the durable record
before replacing any summary. Update navigation only when the owner, status
or next action changes. Never copy a run narrative across the plan, indexes
and task.

Record requirements/acceptance set, source/dirty/configuration/fixture/candidate identities, admitted effects, resource owners, exact completed commands/results, raw evidence paths, first failures/retries, unresolved findings, live processes/tasks and consumed time/attempt/case budgets. State the next concrete action.

For delegated work, retain assignments/interface dependencies, exclusive writable scopes/resources, actual context/completion status, returned patch/candidate identity, integration disposition and affected checks still due. Follow [development delegation](../../planning/references/testable-slices.md#development-delegation) for implementation workers. Keep worker completion distinct from integrated acceptance; blocked, interrupted or missing returns remain explicit.

For repeated review findings, use the shared
[finding lifecycle](../../planning/references/review-and-handoff.md#preserve-finding-identity-and-resolution-evidence)
in this record: stable issue IDs, raw-result links, disposition, verification and
invalidation conditions. Retain reviewer completion and unresolved work; preserve
the distinction between an applied edit, a verified fix and an owner decision.

Interrupted diagnosis: retain last discriminating observation/open hypotheses/evidence-ruled-out approaches. Carry observed method/harness failures with avoidance/recovery action; distinguish untested concerns. Before repeating approach, recheck next action against constraints.

Recurring operational lessons remain evidence-linked candidates in this task
record: include applicability, source/wrapper/tool/environment identity,
contradictions and invalidation. Follow
[workflow observation](../references/workflow-observation.md) before promoting
one into repository guidance. Pattern matches do not prove a rule; automatic
memory writes or changed acceptance policy require their own authorization.

On resume reconcile actual files/index/running jobs/machine/service/clock state/ownership/artifacts before continuing. Reconcile worker writes and dependency/interface changes before reassigning scopes or integrating patches; do not restart work still running elsewhere. Revalidate only changed prerequisites; old reports prove no unchanged candidate bytes. Preserve aggregate budget consumption/pending cleanup.

Keep unfinished recovery state/evidence available. Coordinator may remove only registered disposable coordination notes after accepted handoff/closeout and required-result retention. No deleting user receipts/forced compaction/restarting completed work merely at phase end.

The observed-failure handoff detail adapts GSD's pinned
[pause-work method](https://github.com/gsd-build/get-shit-done/blob/bdcaab2c752d9a33a1a1ca9acf3a3c81fb991815/get-shit-done/workflows/pause-work.md); retain its
[MIT notice](../../provenance/GSD-LICENSE.txt).
