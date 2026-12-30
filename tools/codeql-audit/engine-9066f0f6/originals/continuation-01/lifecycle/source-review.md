# Default Engine policy and address-round continuation

Source-only review by lifecycle worker at product/guidance
`9066f0f68a06b3d213f63395ec0c3af233e5513b`. No analyzer, Cargo, Windows or public-peer
execution occurred. No product files were edited. This note supplies source
observations and pre-execution expectations to the root-owned investigation;
it awards no behavioral pass or replacement ledger.

The previous six cadence tests, retry-worker question, whole-object query and
unchanged optional/native prerequisite failures were excluded from this slice.
All test identities below were checked against the historical 50-test identity
list and are distinct from it.

## Question 1: retain a charged control across policy contention

An actual read may already have consumed one of the original 64 receive slots
when the final policy cell is busy. Does the serial owner preserve that exact
candidate, its newest processing lower bound and the original request cutoff,
while allowing Stop/expiry to refuse the effect and forbidding duplicate policy
mutation or receive charges?

The actual owner is `series::drive_serial_read` (`series.rs:1410`), reached from
the series loop and address-round `run_attempt` (`address_round.rs:864`). It
charges/stages once before the retained loop. Inside that loop only Control,
the original pinned timer and the already-enrolled policy-release waiter can
wake it; no second socket receive occurs. Every retry goes directly to
`try_publish_under_control` (`series.rs:1259`) with the same request deadline.
Stop and nonzero epoch precede reply commitment under the live watch guard.

`try_commit_reply` (`lib.rs:2142`) checks actual request/run/peer/local/profile
identities, current Pending state, the original receive bracket, the exclusive
cutoff and monotonic progression before entering the policy leaf. On contention
`ReplyCommit::Contended(processing)` is transferred by `ReplyCommit::retain`
(`lib.rs:2094-2112`), replacing the candidate's `processing_floor` with the
latest successful processing check. This distinguishes a current check from
the original lower bound after two separate releases.

The final `try_commit_managed_reply` (`source_policy.rs:4671`) enrolls before
trying the lock and returns `Contended` without consuming the candidate or
adding rejection charge. Under acquired policy custody it takes a fresh
reading, checks the original deadline and processing/read order, revalidates
both current epochs and every original stamp field, and only then applies a
recognized control. `PolicyState::receiving` (`source_policy.rs:1923`)
deliberately ignores the advanced next-send floor for an already sent request.

Competing explanations checked:

- A stale initial processing read cannot authorize a later reversed read:
  `retain` raises the lower bound on every contended attempt.
- Waiting cannot renew the deadline: every call receives `window.deadline`
  and the same pinned request timer.
- Contention does not read/charge another datagram or publish a restriction.
- An unknown stratum-zero code is rejected by `ControlKind::from_code` before
  acquiring a staged control; it leaves the actual Pending request intact.

No source-confirmed defect was found in this trace. Selected assertions can
discriminate the alternatives:

| Exact default lib identity | Independent expected observations |
| --- | --- |
| `source_policy::tests::managed_serial_retry_transfers_latest_control_across_two_releases` | Eight histories: first/repeated contention; equal/later processing accepts once, reversed processing rejects once and a fresh real DENY can subsequently succeed, deadline/Stop rejects without policy mutation. Each history keeps one send; counters distinguish one retained read from a second read. Test clock samples are modeled while datagrams/locks/driver are real. |
| `series::address_round::tests::configured_address_round_keeps_rate_through_final_policy_contention` | Real free, prompt-release and held-past-cutoff schedules. First two publish one RATE with received=1/rejected=0 and both intervals doubled; held-past-cutoff returns original Timeout/Deadline with received=1/rejected=1, no RATE, unchanged intervals, retained send floors and no alternative-peer query. |
| `source_policy::tests::actual_repeated_unknown_controls_spend_the_original_receive_allowance` | Each of 64 actual unknown replies advances received and rejected exactly once, preserves the original deadline and policy facts, leaves Pending until explicit cutoff retirement; this test calls `expire` itself and does not independently observe driver timing. |
| `source_policy::tests::actual_recognized_replay_cannot_apply_rate_or_publish_facts_twice` | A real RATE yields Control without time facts; replay cannot mutate the already changed records or publish facts. |
| `series::address_round::tests::real_receive_budget_boundary_distinguishes_valid_sixty_fourth_from_all_rejected` | Actual driver: 63 rejected reads plus valid read 64 yield first-peer Header and prevent fallback; 64 rejected reads retain work until original cutoff, then Budget followed by a second-peer Header. No third send and zero live runtime tasks. This covers the generic read cap using wrong-mode packets, not recognized policy controls. |

## Question 2: joined refresh publication versus original round history

Does a precredited changed address answer become current only after original
UDP exhaustion, with no renewal of the original operation cutoff, and does a
same-set reordered answer preserve the original membership/order?

`refresh::run` (`address_round/refresh.rs:294`) starts one selected lookup and
executes the original round. It calls `collect`/`successor` only when the actual
original `report.round_end` is `Exhausted`. Other terminal outcomes retire the
lookup as `NotNeeded`; they retain the actual original report. `collect`
(`refresh.rs:204`) checks current control, deadline and original resolution
currentness before waiting. `prepare_successor` (`refresh.rs:237`) reacquires
the live control guard for adoption, retaining the original absolute deadline.

`configuration::adopt_resolution` (`source_policy.rs:582`) validates the actual
original source/binding, retained availability, membership and configuration.
It refuses out-of-envelope keys, stages endpoint slots before publishing and
checks the original cutoff immediately before mutation. Equal canonical
membership returns `None` and retains the original allocation/order. A changed
set publishes a new membership allocation and its pre-staged bindings, leaving
old bindings stale; restriction intervals, floors and epochs are not reset.
`RoundBindingPlan::stage`/`publish` (`source_policy.rs:3322/3387`) run under that
same policy transaction.

Competing explanations checked:

- A ready changed answer does not supersede an already successful original
  reply, because `run` selects adoption on original Exhausted only.
- Collection-time currentness is not the final permission: adoption rechecks
  under both the current control guard and policy transaction.
- Same-set reordering does not mint new membership or spend the successor.
- Endpoint-capacity refusal cannot partially publish earlier planned keys:
  `stage` is immutable and `publish` follows all checks plus the cutoff.

No source-confirmed defect was found. Distinct default lib discriminators:

| Exact identity | Independent expected observations |
| --- | --- |
| `series::address_round::tests::joined_refresh_changes_membership_after_original_udp_round_exhausts` | Seed actual RATE; both original peers time out; successor produces one real Header under original source configuration, new token, unchanged intervals and monotonically retained floors; an old plan refuses and old membership cannot be prepared again. |
| `series::address_round::tests::joined_refresh_discards_changed_answer_when_original_udp_round_replies` | Original first-peer Header, refresh NotNeeded, no pending native resolver, no tail/successor traffic or successor endpoint publication; original membership still binds and successor-only membership refuses. |
| `series::address_round::tests::reordered_refresh_leaves_the_original_membership_and_order_in_force` | Reordered same set yields Unchanged, original ordered timeouts, reordered preparation refuses, and an old original-order plan still runs; same configuration identity remains installed. |
| `series::address_round::tests::refresh_preparation_requires_credit_for_both_rounds` | Two 200 ms attempts: 399,999,999 ns total refuses and exactly 400 ms admits; neither preparation emits UDP. |

These laboratory refresh cases do not exercise Windows DNS worker behavior.
They do exercise the default cooperative resolver and actual managed membership
consumer; no repeated unavailable Windows/Roughtime prerequisite was attempted.

## Additional atomicity checks and open frontier

`PolicyState::reserve` (`source_policy.rs:1862`) stages both record-specific
floor/revision changes before mutation. An unrepresentable plan marks only
affected records unavailable, debiting neither allowance. `PolicyState::control`
(`source_policy.rs:1952`) differs deliberately: a valid direct restriction
still publishes if the other direct destination exhausts, while the exhausted
destination closes. Earlier own-interval and arithmetic tests belong to the
historical 50-test selection and were not proposed as new executions here.

`SourcePolicyAuthority::reenable` (`source_policy.rs:2989`) validates the complete
selection before mutation, retaining floors/intervals and advancing both revision
and correlation epoch only for selected records. The fresh test
`source_policy::tests::targeted_reenable_is_atomic_for_stale_foreign_duplicate_and_partial_selections`
checks current-source partial success plus stale/foreign/duplicate transaction
refusals and untouched neighbors. The actual-socket
`source_policy::tests::actual_old_reply_cannot_reenter_after_both_correlation_epochs_advance`
checks a historical pending reply after later refusal/re-enable, with policy facts
unchanged by stale rejection. These are distinct from the earlier
individually-reenabled-epoch fixture test.

Remaining frontier: no newly authored behavioral scenarios, no static call-path
query for this slice, no measured native DNS/Windows clock/AFD behavior, and no
whole-system or exhaustive conditional-path claim. Root owns selection, admission,
execution, independent result validation and the integrated report.
