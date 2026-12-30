# Clock journal behavior under interruption

**30 December 2026.** The portable journal reserves a signed step or
a finite rate and returns exact historical results. The
[rate recovery checkpoint](../tasks/development-backlog.md#c401-to-c407-recover-delivered-rate-and-settle-the-original-request--28-december-2026)
uses a test-only file adapter and simulated effects. Production Broker
integration and native Windows power-loss recovery remain open.

This guide describes the implemented behavior. The technical contracts remain
[architecture §10.2.1](windows-time-architecture.md#1021-durable-authority-reservation-and-uncertain-outcomes)
and [§12.1.4](windows-time-architecture.md#1214-mandatory-state-lifetime-and-bounded-recovery).
The [S3.3 task](../tasks/development-backlog.md#s33-broker-ledger-proof--29-november-2026)
owns implementation and qualification; its
[merged checkpoint](../tasks/development-backlog.md#merged-source-checkpoint--3-december-2026)
and the [build closeout](../tasks/build-optimization.md#pr-41-source-checkpoint-closeout--3-december-2026)
retain the exact evidence and next work.

## Implemented components

- [`windows_platform::clock_journal`](../crates/windows-platform/src/clock_journal.rs)
  owns operation identity, current-guard checks, gross allowance accounting,
  reservation/outcome ordering, recovery and exact replay.
- The [service fixture](../tools/windows-service-fixture/src/clock_journal_fixture.rs)
  supplies a strict versioned file adapter and an independently observed simulated
  effect. Its module is compiled only under `#[cfg(test)]`; normal service
  executables acquire no clock-setting path.
- The storage adapter owns exclusive custody and durability acknowledgements.
  The same trusted backend supplies current authority and performs the effect.
  Checked request fields and recovered history do not establish operating-system
  authority.

A step is a signed displacement in **100 ns ticks**. Positive values
advance the simulated clock. A rate binds distinct active-awake and
monotonic intervals in nanoseconds, with aggregate and baseline rates
in seconds per active second. Only active time contributes movement.

## Operation and acknowledgement order

For a new operation, the owner:

1. Checks for an existing operation identity. Exact completed content returns its
   historical outcome; different content under that identity is refused.
2. Requires an unfenced owner, the correct installation, available paired record
   capacity, a permitted correction, remaining gross allowance and a matching
   current backend guard.
3. Charges the full absolute step or rounds the absolute requested
   aggregate rate times requested active duration up to a whole budget
   tick. It reserves both records, records uncertainty before storage
   entry and requires a reservation durability barrier before any effect.
4. Reads the backend guard again. Changed or unavailable authority produces a
   known no-effect result that must itself be durably settled.
5. Hands the backend one noncloneable effect attempt. The backend must serialize
   mutable authority with the effect and recheck the complete expected guard
   inside the effect call if facts can change between the preceding check and
   that call.
6. Persists the known outcome and completes its durability barrier before
   returning `Execution::Committed(...)`.

`Applied` and `PartiallyApplied` distinguish full and partial steps.
`Rate` retains the actual aggregate, baseline and ends of both spans.
The report must start at both requested starts, stay within both limits
and preserve the aggregate sign without exceeding its magnitude.
Completion means the entire active interval was delivered. The
[Core consumer](../tools/windows-service-fixture/src/clock_journal_fixture/tests/step_accounting/rate.rs)
accounts for actual movement separately from phase debt. A changed
baseline can preclude resumption even with a known historical result.

In the [two-request fixture](../tasks/development-backlog.md#c466-and-c467-settle-a-second-rate-under-the-original-broker-observation--30-december-2026), actual endpoints set the
next start. The second request needs fresh permission and pays its full
absolute charge at reservation. A clock change can still prevent movement
after that charge. If it arrives after delivery, Core records the movement
and refuses further use of the old authority. Only the journal reopens.
The original Core owner and Broker mailbox stay live in this case.

[The same-owner check](../tasks/development-backlog.md#c475-recover-the-second-rate-result-under-the-original-lock--30-december-2026) separates
recovering the receipt from issuing another correction. A withdrawn
Broker revision still permits confirmation of the original delivery.
After a failed barrier the live owner withholds the receipt, even if
the file already contains the result. Only a validated reopen can
recover that result in this case.

[A confirmed reservation without delivery](../tasks/development-backlog.md#c477-keep-the-charge-when-a-rate-reservation-never-reaches-the-clock--30-december-2026) still
uses its full reservation. Proving that the second request never ran
preserves the end times of the first delivery. The third request needs
current permission and enough budget to pay its own charge. Neither
deadline moves.

[The third settlement](../tasks/development-backlog.md#c478-settle-the-third-rate-result-after-an-unattempted-reservation--30-december-2026) uses the
original Core owner and the reopened journal. An unattempted reservation
has a receipt and no measured interval. A budget refusal leaves no journal
entry to settle. In that case Core retains the outstanding proposal.

[When the reply is lost](../tasks/development-backlog.md#c482-recover-the-third-rate-after-a-lost-reply--30-december-2026), the journal must
contain the matching outcome before Core can account for delivery.
A reservation alone leaves the operation unresolved. Even a separate
trace of movement cannot authorize settlement or another request.

`NoEffect` records a durable refusal. `JournalOwner::replay` only reads
history. It distinguishes an unused ID, an exact terminal result, a
content conflict and an unresolved outcome. None grants a new effect.

## Failure and restart behavior

The safety path relies on durable records and conservative uncertainty handling.
It does not require a shutdown callback to run.

| Failure or interruption | Current invocation | Subsequent recovery or retry |
| --- | --- | --- |
| Input, installation, capacity or current guard is refused before reservation | No effect or new charge is admitted. | A later valid request can be considered under current guards and remaining limits. |
| Reservation append proves `NoWrite` | Prior in-memory state and allowance are restored; `ReservationNotWritten` is returned. | Retrying is permitted because no reservation bytes or durability state changed and no effect was attempted. |
| Reservation append has an uncertain result | No effect is attempted. Full charge is retained and new effects are blocked in that invocation. | Recovery uses the fully admitted file. A retained reservation stays charged and unresolved; a malformed partial record is refused. A proven absent reservation contributes no recovered charge, since no effect was permitted before its acknowledgement. |
| Process stops after a durable reservation but before a durable outcome | No successful terminal acknowledgement exists. | A trailing reservation returns an owner fenced by `UnresolvedReservation`. Its exact retry returns `UnknownOutcome`; a fresh operation is refused. Recovery does not infer whether an effect happened. |
| Ownership, policy, clock epoch or readiness changes after reservation | The effect is withheld and a no-effect outcome is settled. | After durable settlement, exact replay returns that refusal. Its gross charge remains consumed. |
| Backend reports an uncertain effect | `EffectUncertain` is returned; the reservation remains charged and further effects are blocked. | There is no blind repeat or wall-clock-based inference. Persisted unresolved work remains blocked. |
| Known effect or refusal cannot be durably settled | `OutcomeUncertain` is returned even when the outcome append proves `NoWrite`. In-memory knowledge does not become a successful reply. | A valid complete outcome can become replayable after full recovery admission and a fresh durability barrier. A lone reservation stays unresolved; malformed storage is refused. |
| Outcome is durable but the reply is lost, or the process stops after replying | The operation already has a terminal record. | An exact retry returns that record without another effect or another charge. |
| A callback unwinds after reservation has started | Reservation, effect and outcome paths latch conservative state before entering external callbacks. | If the caller catches the unwind, the existing owner cannot reuse that authority. After restart, only admitted persisted records determine the result. |
| Mandatory storage is missing, malformed, incompatible or cannot be safely recovered | Startup/recovery is refused. | Recovery never creates an empty replacement, truncates a bad tail or substitutes fresh allowances. |
| Journal capacity or gross allowance is exhausted | New protected work is refused before its effect. | Existing exact terminal replay remains available. Restart does not replenish the stored limits or erase consumption. |

A **fence** blocks fresh effects while preserving the evidence and charged
allowance. The current API has no arbitrary reset, retirement, migration or
unknown-effect reconciliation operation. Recovery of a valid trailing reservation can
therefore remain blocked indefinitely pending a separately implemented and
qualified reconciliation path.

The file fixture also refuses a second cooperating writer while its exclusive
lock is held. Disk-full or other write failures are classified by what the
adapter can establish: `NoWrite` requires proof that nothing changed; partial
writes, failed synchronization and ambiguous completion are uncertain.
Every observer error after an actual write and synchronization is classified as
`Uncertain`, even if the observer incorrectly supplies `NoWrite`.

### Same-owner known-outcome persistence retry

A conclusive backend result followed by proven outcome `NoWrite` retains one
exact, private, volatile settlement witness. `execute` still returns
`OutcomeUncertain`, without acknowledging durability. An explicit
`retry_known_outcome()` attempts that exact append once while the same owner
retains the required fence, unresolved reservation and reserved slot. It reads
no current authority, repeats no effect, creates no operation and neither charges
again nor refunds consumption. Success reports the original historical result;
later fresh work still needs normal current-guard admission.

Eligibility is consumed before storage. Proven `NoWrite` restores it and returns
`OutcomeNotWritten`. Uncertainty or unwind exhausts append eligibility. Absent
knowledge or invalid bookkeeping returns `SettlementUnavailable` without
storage/backend calls. Restart recreates no volatile witness.

### Same-owner confirmation of an uncertain outcome append

When an outcome append explicitly returns `Uncertain` after a conclusive
result, the live owner retains the exact expected terminal record.
`reconcile_uncertain_outcome()` consumes that expectation before entering storage.
The adapter uses the original locked handle to check the unchanged header and
full acknowledged prefix, the exact canonically encoded outcome in the original
slot, and the empty remainder. Only a fresh synchronization barrier allows
historical replay. The charge, operation count and consumed slot stay accounted
for. Confirmation calls no append, current-guard check or backend effect.

Absent, partial or different records and failed synchronization leave the
owner fenced. The file adapter classifies unexpected EOF at the booked extent
as corrupt and other read or synchronization I/O failures as unavailable.
A readback failure or unwind spends the expectation. A proven
`NoWrite` allows only the append path above. An unknown effect, append unwind
or restart supplies no live expectation. A restarted owner can still recover a
complete terminal record through ordinary validated recovery.

The fixture deliberately replaces an applied outcome with a well-formed
`NoEffect(BackendRejected)` record for the same operation. The live owner
rejects it during exact readback and stays fenced. After restart, recovery
replays the persisted no-effect result, retains the original charge and clears
the fence. The independent trace still contains the one applied effect.
Production storage must preserve the integrity and authorized provenance of the
exact booked outcome across restart. Shape checks and a fresh durability barrier
alone cannot establish that the bytes describe the actual effect. The fixture
trace serves as a test oracle, and production storage qualification remains open.

### Same-owner reconciliation of an unattempted reservation

An explicit uncertain reservation return ends `execute` before the second
guard read and before the effect backend. The live owner retains single-use
proof of that fact. `reconcile_unattempted_reservation()` consumes the proof
before asking the original storage adapter to rescan. The adapter holds the
same file lock while it checks the unchanged header, prior record bytes,
exact trailing reservation and empty remainder. It must complete a fresh
synchronization barrier before allowing the reserved outcome append.

Successful settlement records `ReservationNotAcknowledged`. The acknowledgement
describes durable historical no effect. No current guard is queried, no effect
is attempted and the original charge remains consumed. Fresh work goes through
ordinary current admission. Failed readback or unwind consumes the live proof
and keeps the fence. After successful reservation readback, proven outcome
`NoWrite` returns `OutcomeNotWritten` and permits the existing known-outcome
retry. An explicitly uncertain outcome append permits only the confirmation
above. Successful confirmation after both uncertain appends returns the
durable historical no-effect result with the original charge. Restart never reconstructs
the live proof, including when it finds an intact reservation with no outcome.

## Identity, authority and retained allowances

An operation ID is unique for the journal lifetime. Matching includes the
step or rate payload, installation, ownership epoch, policy epoch and clock
epoch. Different content returns `IdentityConflict`. Within a clock epoch,
each new rate must start at or after **both** corresponding actual ends
of every prior delivery. This holds on admission and recovery even after
ownership or policy changes. Unused reserved time does not extend that
floor. A new clock epoch needs separate current authority.

The header binds the installation and its original limits. Partial delivery,
opposite movement and durable no-effect results do not refund charge.
Only a proven reservation `NoWrite` restores the prior allowance.

Exact terminal replay is checked before readiness, fence and capacity admission.
Consequently, an earlier completed operation can still be reported when current
authority is unavailable, capacity is exhausted or a later operation is
unresolved. That is historical reporting, with no new backend effect.

## Storage format and finite bounds

The portable owner is generic over storage. The concrete format below belongs to
the laboratory adapter and is not a selected production file profile.

| Boundary | Implemented limit or rule |
| --- | --- |
| Portable owner | At most 1,024 operations and 2,048 logical records; recovery requests at most 2,049 record positions. Explicit header limits can be smaller. |
| Record meaning | One reservation followed by its matching known outcome. Both carry the full operation content. Only one operation may remain pending. |
| Laboratory journal | Exactly 8,704 logical bytes: one 512-byte header slot and sixteen 512-byte record slots; at most eight operations. |
| Slot framing | Two-byte big-endian JSON length, at most 510 JSON bytes, then zero padding. Unused slots are entirely zero. |
| Compatibility | The header and original step forms keep schema 1. Schema 2 records a no-effect outcome for an unacknowledged step reservation. Schema 3 records a partial step outcome. Rate reservations and all rate outcomes use schema 4, with the exact bits of each binary64 rate stored as an unsigned integer. The previous reader rejects that version. No production migration is selected. |
| Logical case family | Journal, effect trace, marker and reply are bounded to 8,843 bytes per admitted case. Filesystem allocation/metadata and runner outputs are outside this logical bound. |

The [codec](../tools/windows-service-fixture/src/clock_journal_fixture/codec.rs)
requires complete, bounded, object-only JSON with the exact allowed fields.
It refuses duplicate keys, including escaped-equivalent keys, unknown or missing
fields, nulls, non-integer numeric representations, overflow, invalid domain
values and trailing data. Checked domain construction is mandatory after parsing.

The [file adapter](../tools/windows-service-fixture/src/clock_journal_fixture/storage.rs)
separates explicit new-file creation from recovery. Recovery opens existing
storage, acquires the exclusive lock, checks the exact extent and every slot,
rejects gaps and malformed unused tails, then completes a fresh `sync_all`
before exposing recovered records. The portable owner separately checks
installation, record ordering, duplicates, complete outcome matches and original
allowances. Recovery never asks the simulated effect observer what actually ran.
The live readback keeps one bounded file snapshot and reads one bounded
candidate snapshot. Each holds the physical image and its decoded record roster.

Pre-sizing the file reserves logical space; it does not guarantee physical disk
allocation or protection from external disk exhaustion. A cooperating-writer lock
does not establish protected Windows path custody, ACL enforcement, resistance to
path substitution or rollback resistance.

## Evidence checked after merge

The reviewed main revision was
[`9d0656e2`](https://github.com/DavidOsipov/NevroTick/commit/9d0656e2a5e7d5d767a0fb0fd19f363b1716f3e8).
PR #41's merge `3f3bb803`, final PR head `765ed036` and tested virtual merge
`c44faca3` share tree `42e92483c25979bc8f2d3e3a87704cdb1855ebfb`.
The subsequent main revision added documentation only.

The retained [fixture checkpoint](https://github.com/DavidOsipov/NevroTick/actions/runs/46980395014/job/143819725643)
passed its six graph commands and twelve source commands, covering format,
Clippy (including the Windows target), Linux debug/release tests, doctests
and rustdoc. In each debug/release profile, 87 platform cases passed, including
17 public journal cases; the fixture library passed 223 cases, including
18 journal parents, plus one external case. Its one ignored internal worker was
invoked seven times by the parent cases. Platform doctests passed 37, including
eight journal compile-fail controls and one valid-use neighbor; fixture doctests
discovered zero.

The process cases exercise four forced-stop boundaries around reservation,
effect, outcome and reply, a healthy reply, a concurrent writer and an ordinary
error discriminator. Recovery assertions use persisted records, while a separate
observer checks effects. Parent execution uses one test thread and the admitted
outer runner's deadline and cleanup; blocking I/O and fallback reaping still
depend on that containment. These are process-interruption observations under a
Linux host persistence model, not physical power-cut or native Windows results.

The post-merge review re-read current source and the retained artifact, including
its collection hashes and command results. It found no new material defect in
this slice. It did not rerun the product tests. Main's
[ordinary Rust run](https://github.com/DavidOsipov/NevroTick/actions/runs/46985480835)
and [repository security run](https://github.com/DavidOsipov/NevroTick/actions/runs/46985480970)
passed; the additional PR-only fixture job was skipped on that main push.

**Existing scanner limitation:** the separate
[CodeQL aggregate check](https://github.com/DavidOsipov/NevroTick/runs/143819896217)
remains failed with 17 alerts classified high severity. The
[prior source/SARIF disposition](../tasks/build-optimization.md#pr-41-source-checkpoint-closeout--3-december-2026)
records no actionable defect within the controlled private test-path contract.
This review confirmed the live failed check and inspected the relevant source;
it did not reopen all raw SARIF flows. The alerts remain unsuppressed and
undismissed. Neither the merge nor this guide claims a clean CodeQL result.

## Remaining work and operational meaning

The journal accounts for individual step and rate requests during recovery.
It does not yet provide a deployed power-shortage handler or complete ER-C01.
Existing owners retain:

- Production Broker integration, trustworthy current epoch/ownership suppliers
  and real bounded clock actuation.
- Protected Windows storage and namespace custody, actual write/flush and
  power-loss durability, and native supported-platform observations.
- Qualified reconciliation of unknown effects, lawful history retirement and
  any future migration without renewed authority.
- Active-slew cleanup and an independently surviving W32Time restoration path.
- Separate emergency behavior for NTS restoration, acquisition/freshness,
  statistics-storage failure and the other ER-C scenarios.
- Current-source metric admission, 90% executable-line coverage and 95% per-file
  mutation gates, followed by the remaining native, package and release gates.

**Earlier portable checkpoint — 4 December 2026.** The baseline journal checkpoint
now has configured subject/worker admission, 391/398 executable lines, 72
assertion-backed mutation kills, 26 compiler-unviable variants, one reviewed
exact-source equivalence and no unresolved survivors. Its selected compiler
contracts and exact-index secret scan have their recorded scope. Production
storage, Windows durability and complete emergency recovery remain open.

**Historical same-owner retry checkpoint — 4 December 2026.** Two private
bookkeeping controls passed the configured metric gate for the reviewed source
at `d62bc0d68d66e234c25ee6b74ebe46db6526d9d9`. Coverage reached **439/447
executable lines**. The 114 mutants yielded **80 assertion-backed catches**, 32
compiler-unviable variants and two exact independently reviewed equivalent
misses. The raw score was 80/82 and the adjusted score was 80/80, with zero
unresolved survivors or timeouts. Compiler controls passed for the recorded
candidate. The archived Python fixture exercises evidence receiving for these
exact review inputs. Current source metrics and compiler evidence require their
own candidate binding. The results leave production storage, Windows durability,
complete function and guard semantics, and integrated clock authority open. The
[S3.3 continuation](../tasks/development-backlog.md#same-owner-known-outcome-persistence-retry--4-december-2026)
retains the patch, original failed checkpoint and corrective controls. The
[development queue](plans/development-plan.md#7-next-executable-task-for-a-development-agent)
keeps its existing order and holds.
