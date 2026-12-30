# Continuation KE receiving selection

Candidate/guidance remain `9066f0f68a06b3d213f63395ec0c3af233e5513b`.
The prior evidence area is unchanged. `focused_tests.py` here is a byte-identical
copy; its temporary staging now belongs to this continuation. Root owns all
Cargo/analyzer launches. No product test or dependency row has been executed by
this worker.

Hash readiness passed for the same 883 product inputs, 29,772 vendor files and
2,313 advisory/index files. The default receipt matches those product bytes and
the advisory receipt was about 7.21 hours old. The shared verifier admits portable
`engine-ke-association` and its frozen target/feature dependency row. A successful
matching KE receipt still has to be obtained; the default receipt supplies no KE
execution credit. Roughtime and Windows setup are not retried.

`readiness.json` retains the exact dependency command and tool/input identities.
The new `ke-dependencies/metadata.json` is a byte-identical copy of the current
receipt pointing to the unchanged admitted snapshot. The standard dependency
verifier will re-admit that complete snapshot and both target/feature rows before
writing `ke-dependencies/results/dependencies.json`.

## Eight exact cases

All are Engine library tests. Their module prefix is
`nts_ke_experiment::datagram::tests::recovery_tests::worker_tests::`.
The path is derived from `datagram/tests.rs` importing `recovery/tests.rs`, which
imports `worker_tests.rs`; it is not guessed from the source directory name.
The `persistent_source::` cases use its separately imported child module.
Discovery must still confirm every exact identity in `ke-selection.json` before
execution.

| Suffix | Distinguishing observation and actual consumer |
| --- | --- |
| `history_worker_commits_guarded_core_history` | Three original protected receipts feed actual `FixtureConditionedSource`/`ConditionedHistory`. Healthy, middle-root, distinct newest-root, age and narrow-profile cases separate successful three-row Core commit from refusal retaining only private warmup. `CoreDraft::inspect` checks original/decision rows, contributor timing, projection terms and fit eligibility. Middle-root expectations are independently reconstructed from wall captures and literal wire claims. |
| `history_worker_guarded_core_rechecks_receipt_ages` | Nine closing controls distinguish equality from expiry, receive versus acceptance age, reversed chronology, and original job/mapping end boundaries. The already prepared Core append must not commit after a late refusal. Row population, timing and publication state are inspected after the real attempted commit. |
| `history_worker_guarded_core_rechecks_authority` | Original receipt identities, declarations, quality inputs, mapping withdrawal/reissue/foreign owner, policy, Stop, Resume and precision are challenged after preparation. A separate late Resume occurs with the Core append already borrowed. An occupied destination must preserve the first publication's identities, phase, root terms and time. These are real Core objects in a controlled fixture, not Windows/native authority. |
| `persistent_source::persistent_source_history_refuses_withdrawal_and_reissues` | A live source accepts its first row, refuses withdrawal during the next append, then admits fresh evidence after reissue on the same chart. Actual committed source state is unchanged on refusal; a new association and mapping revision do not reset the source chart. Provider/worker retention and eventual release are also observed. |
| `persistent_source::persistent_source_history_loses_clock_at_publication` | With unwind enabled, the test poisons the original history clock after a second append is prepared. Both that close and a later attempt must refuse while the first committed snapshot remains identical. This is deterministic Rust clock-owner failure, not an induced OS clock fault. |
| `persistent_source::persistent_source_history_refuses_foreign_and_invalid_mapping` | Equal-looking but foreign mapping ownership, unavailable/withdrawn mapping, uncertainty, crossed calendar and final deadline preserve the previous committed row. A healthy restored owner succeeds on the same chart. The foreign closing case uses equal reads to distinguish the consumed opportunity from chronology. |
| `persistent_source::persistent_source_history_rechecks_closing_lifetimes` | Receive and acceptance ages at their limits are accepted; one nanosecond beyond refuses. Mapping end is exclusive, with end-minus-one accepted and end refused. The accepted closing coordinate is checked directly and a later healthy update retains the same chart. |
| `persistent_source::persistent_source_history_rechecks_closing_authority` | After a real prior commit, late Resume, Stop and source restriction each preserve the entire prior Core snapshot. Repeated opportunities cannot alter the floor. Re-enable followed by fresh evidence advances admission on the original chart. |

The persistent tests' `run_trial_with_worker` acquires the real source history
slot and SourceAttempt, receives the actual joined worker, calls
`receive_managed_joined`, then reads `owner.committed()`. `Snapshot::inspect`
reads the actual Core row/timing owner. `assert_commit` independently derives the
signed phase numerator from original wall and literal peer coordinates, checks
the half-tick midpoint, generation labels, peer distance and root geometry, and
reconstructs the inclusive lifetime. Some forwarding assertions compare against
the producer; they do not independently establish all floating-point arithmetic.

The CoreDraft cases have a private two-row warmup before their final append;
unchanged two-row state on refusal is failure atomicity for that prepared draft.
The persistent-source cases separately test preservation of an already committed
live source across later refusal. Do not conflate these two observations.

These eight identities were not executed in the prior fourteen-case default
selection. Iterations and scripted histories inside a case are not extra test
identities. Optional Linux controlled acquisition/Core observations establish
neither production eligibility, original Broker mapping withdrawal, real TLS/CNG,
Windows resource enforcement nor physical timing accuracy.

## Root execution recipe

Run the exact `ke_dependency_command` array from `readiness.json`, from
`/workspace/NevroTick`, retaining its original stdout/stderr/exit. It invokes only
the existing configured verifier with `--profile engine-ke-association`, the new
scratch/output paths, and copied current advisory receipt. On success verify the
receipt profile/status and source map before starting the focused runner.

Then use activation and the unchanged copied runner with these arguments:

```text
--selection /workspace/engine-analysis/9066f0f6/continuation-01/validation/ke-selection.json
--dependencies /workspace/engine-analysis/9066f0f6/continuation-01/validation/ke-dependencies
--output /workspace/engine-analysis/9066f0f6/continuation-01/validation/ke-run-01
```

The runner requires the successful matching KE receipt, fresh exact discovery,
configured feature row and exact JUnit identities. It retains original failed or
successful outputs and XML before postchecks/cleanup. No direct-Cargo substitute,
tool installation, source rewrite or profile-policy change is proposed.
