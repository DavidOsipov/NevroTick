# Numerical and conditional continuation questions

Candidate and unchanged guidance: `9066f0f68a06b3d213f63395ec0c3af233e5513b`.
Read-only source exploration. No product edit, analyzer, compiler or Cargo launch.
The first investigation report and evidence remain untouched. No credible new
product defect has emerged from these inspected paths.

## 1. Whole receive-bracket chronology before policy effects

**Independent outcome.** A correlated managed DENY/RSTR/RATE may mutate source
and endpoint restrictions only if the complete original receive bracket is
ordered and starts no earlier than the actual reserved send. An invalid bracket
must preserve Pending, original send/debit/cutoff and both policy records; a
subsequent equal/ordered reply on that same outstanding request must still work.
This differs from merely refusing a numerical measurement.

**Actual path.** `stage_correlated_reply` in Engine `lib.rs:1934` produces the
sealed candidate, `LivePolicy::stage` at `source_policy.rs:4488` retains the
actual request correlation and recognized code, then
`try_commit_managed_reply` at `source_policy.rs:4671` reacquires current custody.
Its closure checks request/epoch identity and `now >= stamp.sent_at`, then
rejects `read.mono < stamp.sent_at || read.mono > read.mono_after` before the
`PolicyState::control` call. The latter publishes each record's own direct
restriction at `source_policy.rs:1952`. The parent commits the terminal control
only on `Ok(true)`.

**Competing explanation.** Checking just receive completion or just fresh
processing would admit a bracket beginning before send; treating every capture
refusal as terminal would prevent the healthy subsequent control. Conversely,
ordinary headers deliberately retain inert history with CaptureOrder instead
of acquiring a policy effect. This conditional distinction is explicit source
behavior, not a defect by itself.

**Discriminating tests already in source, not executed by this worker.**
`source_policy::tests::managed_plain_reversed_receive_leaves_control_pending_until_ordered_reply`
at private/source_policy.rs:1776 uses actual loopback sends, injects only the
capture chronology, checks one receive/rejection with unchanged Pending and
policy, then admits the next DENY. Its second helper checks pre-send refusal
versus exact equality. Pair with
`managed_plain_reversed_receive_before_cutoff_keeps_header_history` at line 1636
and `managed_plain_receive_cutoff_charges_once_before_policy_effect` at 1530 to
separate chronology from deadline/control precedence. The first result alone
does not prove native Windows clock behavior.

## 2. Exact receive-work boundary and original fallback time

**Independent outcome.** Sixty-three rejected datagrams plus a valid sixty-fourth
may commit a reply. Sixty-four rejections must stop further parsing, retain the
original request cutoff, and become Budget only when that cutoff expires. A
successor address must not be sent early, and no third address is needed after
the second replies. This can fail while control-bracket admission remains right.

**Actual path.** `charge_selected_datagram` (`lib.rs:1732`) increments consumed
datagrams once before owner decisions; `stage_selected_series_reply`
(`series.rs:1336`) preserves that charge through rejection/retirement.
`LiveSlot::can_receive` (`lib.rs:1467`) requires Pending and `received < 64`.
`LiveSlot::expire` (`lib.rs:1494`) selects Budget at exactly 64; it does not
itself determine when the trusted owner calls it. The real
`address_round::run_attempt` (`address_round.rs:867`) retains one timer and
waits after read exhaustion; `terminal_round_end` at 1152 permits fallback for
Budget while a Header ends the round.

**Competing explanation.** Immediate retirement on the sixty-fourth rejection
would permit an earlier fallback; rejecting before staging the sixty-fourth
datagram would discard a valid boundary reply. Refunding malformed work could
permit unbounded parsing. The counter's actual origin and real driver timer
must be checked separately from an AST comparison with 64.

**Discriminating test.**
`series::address_round::tests::real_receive_budget_boundary_distinguishes_valid_sixty_fourth_from_all_rejected`
at private/address_round.rs:4700 drives two real loopback histories. It checks
received/rejected counts, one versus two actual attempts, second peer receive
time at/after the original first cutoff, no third peer traffic, and zero live
runtime tasks. The lower-level
`source_policy::tests::actual_repeated_unknown_controls_spend_the_original_receive_allowance`
at 1987 calls `expire()` itself after checking `can_receive == false`; that
test cannot alone establish the real driver's automatic Budget timing.

## 3. Re-enable selection atomicity and retained numerical restrictions

**Independent outcome.** A target selection containing a valid endpoint followed
by a stale/foreign/duplicate source must leave the valid prefix unchanged. A
complete accepted selection may clear only the selected refusal flags while
preserving each record's own RATE interval and floor; every selected revision
and epoch advances. Ordinary receiving must reject prior epochs afterward.

**Actual path.** Public `SourcePolicyAuthority::reenable`
(`source_policy.rs:2989`) checks complete selection bounds, cell identity,
duplicates, availability, exact revision and arithmetic while staging an inert
plan array. Only after that validation loop does it apply mutations at line
3025. `PolicyState::receiving` at 1923 checks the current epochs independently
of future send floors.

**Competing explanation.** Applying each target during validation could clear a
current endpoint before a later stale source refuses. Clearing RATE/floors or
restoring a previous epoch would make re-enable an allowance/currentness reset.
Selecting an already-enabled record intentionally advances its epoch too, as
the maximal-selection test explicitly expects; that behavior is not a new bug.

**Discriminating tests.**
`source_policy::tests::targeted_reenable_is_atomic_for_stale_foreign_duplicate_and_partial_selections`
at private/source_policy.rs:1061 exercises real reservation/control kernels and
checks all retained facts after invalid prefixes. Its valid source-only and
endpoint-only selections are useful accepted neighbors.
`public_reenable_96_distinct_current_targets_preserves_all_record_facts` at 3221
checks 32 sources plus 64 endpoint records with different own RATE histories.
Prior investigation covered rejection after individually re-enabled epochs,
which is a different outcome from selection atomicity itself.

## Prior-evidence comparison

Literal identity searches found none of the seven main/control test names above
in the completed fresh 14-test selection or the archived `test-identities.json`
indexes for `engine-595ac2ef`, `engine-7a6a69cf`, and `engine-c4babfb0`. Those
archives contain related RATE/epoch/deadline tests but not these assertions.
This is a bounded selection-index comparison, not proof that no earlier CI or
external investigation ever ran them. The old source-only observations retain
their original identities and supply no fresh execution credit.

Recommend questions 1 and 2 first. They have different allowed/refused outcomes,
actual consumer observations and complementary hostile-input obligations.
Question 3 is an independent reserve if the selected analyzer/behavioral budget
allows it. Do not work around the original measurement field-resolution gap.
