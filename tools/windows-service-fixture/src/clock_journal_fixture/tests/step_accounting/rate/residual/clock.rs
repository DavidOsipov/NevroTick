// SPDX-License-Identifier: GPL-2.0-only
//! Interleave real Broker control delivery with one simulated residual.
//! The original process-local revision adds a veto. It supplies neither the
//! journal's durable epoch nor permission to change a system clock.

use super::{
    ActiveAwakeNs, AttemptCount, BackendPlan, ClockOperation, Execution, FILE_BYTES, FenceReason,
    FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow, FixturePhaseResidualPermission,
    FixturePhaseSettlement, FixtureRateSettlement, FixtureRateSettlementCursor, Journal,
    JournalOwner, KnownOutcome, Lab, LabFile, LockedFileBytes, MonotonicNs, NoEffectReason,
    OperationError, POSITIVE, Pending, RateDelivery, RateInterval, SECOND, SimulatedBackend,
    TestError, WriteFault, assert_status, checked, current_guard, history, installation, label,
    monitored, replay_terminal, require_unchanged, second_actual, with_second,
};
use crate::broker_clock_change::{BrokerClockChanges, ClockRevision, deliver};
use time_core::FixturePhaseRetirementReason;
use windows_platform::{
    clock_journal::{
        AuthorityUnavailable, CurrentAuthority, CurrentGuard, EffectAttempt, EffectResult,
        ReadFailure,
    },
    scm::StopNotification,
};

mod reservation;

/// The order of these observations is checked independently of the notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    /// Before the first guard can authorize a charge.
    Admission,
    /// On the second guard, with the full charge durable.
    Reserved,
    /// Last opportunity to refuse before entering the recorder.
    Attempt,
    /// The recorder has returned its actual result.
    Movement,
    /// Historical feedback is available before Core consumes the event.
    Receipt,
}

/// A single issued operation under its original mailbox and lab backend.
struct Watched<'a> {
    /// Captured before Core issues the command, never refreshed during recovery.
    original: &'a ClockRevision<'a>,
    /// The only admitted command, including its immutable expected guard.
    request: ClockOperation,
    /// Sole writer of the independent effect trace.
    inner: SimulatedBackend,
    /// Distinguish the two journal checks without inferring the outcome.
    first: bool,
    /// Synchronous test input only. No change to the journal or its requests.
    observe: &'a mut dyn FnMut(Edge),
}

impl CurrentAuthority for Watched<'_> {
    /// Read the simulated live guard and veto a stale or closed revision.
    fn current_guard(&mut self) -> Result<CurrentGuard, AuthorityUnavailable> {
        let edge: Edge = if std::mem::take(&mut self.first) {
            Edge::Admission
        } else {
            Edge::Reserved
        };
        (self.observe)(edge);
        let guard: CurrentGuard = self.inner.current_guard()?;
        self.original
            .admits()
            .then_some(guard)
            .ok_or(AuthorityUnavailable)
    }

    /// Consume the sole attempt now. Recheck the full guard at the simulated
    /// effect and preserve the actual result even on late withdrawal.
    fn apply_once(&mut self, attempt: EffectAttempt) -> EffectResult {
        (self.observe)(Edge::Attempt);
        if attempt.operation() != self.request
            || self.inner.current_guard() != Ok(self.request.expected_guard())
            || !self.original.admits()
        {
            return EffectResult::NoEffect;
        }
        let result: EffectResult = self.inner.apply_once(attempt);
        (self.observe)(Edge::Movement);
        result
    }
}

/// The injected notice is independent of the predicted journal outcome.
#[derive(Clone, Copy)]
enum Notice {
    /// New clock generation without a power transition.
    Change,
    /// Even restored readiness cannot authorize the old issue.
    SleepAndWake,
    /// Irreversible owner shutdown.
    Stop,
    /// Loss of wake delivery before the separate close.
    LostWake,
    /// An equally numbered mailbox belonging to a different Broker.
    Unrelated,
}

impl Notice {
    /// Deliver one bounded schedule through the original handler or its sticky
    /// failure recorder. Never refresh the original grant.
    /// # Panics
    /// Panic if the requested disturbance fails to reach its owner.
    fn send(
        self,
        clock: &BrokerClockChanges,
        stop: &StopNotification,
        original: &ClockRevision<'_>,
    ) {
        assert!(original.admits());
        match self {
            Self::Change => assert!(deliver(Some(clock), stop, 16, 0).wake),
            Self::SleepAndWake => {
                assert!(deliver(Some(clock), stop, 13, 4).wake);
                assert!(clock.revision().is_none());
                assert!(deliver(Some(clock), stop, 13, 18).wake);
                assert!(clock.revision().is_some());
            }
            Self::Stop => {
                assert!(deliver(Some(clock), stop, 1, 0).wake);
                assert!(stop.stop_requested());
            }
            Self::LostWake => clock.record_signal_failure_before_close_for_test(87),
            Self::Unrelated => {
                let other: BrokerClockChanges = BrokerClockChanges::new();
                assert!(other.arm());
                let earlier: Option<ClockRevision<'_>> = other.revision();
                assert_eq!(
                    earlier.as_ref().map(ClockRevision::number),
                    Some(original.number())
                );
                assert!(deliver(Some(&other), &StopNotification::new(), 16, 0).wake);
                assert!(earlier.is_some_and(|v: ClockRevision<'_>| !v.admits()));
            }
        }
    }
}

/// Independent terminal classification and allowed continuation.
#[derive(Clone, Copy)]
enum Expected {
    /// No durable second request.
    Absent,
    /// Full second charge, no recorder entry.
    Refused(NoEffectReason),
    /// Actual movement, historical only.
    Retired,
    /// Actual movement with the original authority still live.
    Current,
}

/// Read an absent request twice without executing it on either new owner.
/// # Errors
/// Return file, history, feedback or recovery failures.
/// # Panics
/// Panic on any second charge, durable answer, movement or attempt.
fn absent(
    lab: &Lab,
    pending: &Pending<'_, '_>,
    before: &[u8; FILE_BYTES],
) -> Result<(), TestError> {
    for _ in 0..2 {
        let file: LabFile = LabFile::recover(&lab.journal())?;
        let locked: LockedFileBytes = file.observe_bytes();
        let (journal, calls): (Journal, AttemptCount) = monitored(
            lab,
            file,
            current_guard()?,
            BackendPlan::Rate(second_actual(POSITIVE)?),
        )?;
        assert_eq!(journal.status().fence(), None);
        assert_status(journal.status(), POSITIVE.first_charge, 1, 2);
        assert_eq!(journal.replay(pending.request), Ok(None));
        assert!(matches!(
            pending.feedback(lab, &journal),
            Err(TestError::Recovery)
        ));
        history(lab, &journal, pending, POSITIVE, None)?;
        require_unchanged(&locked, before)?;
        assert_eq!(calls.get(), 0);
    }
    Ok(())
}

/// Settle only a confirmed terminal answer. An absent answer leaves the
/// retired original receiver pending. Neither case can renew a lost revision.
/// # Errors
/// Propagate a mismatched report, time, conversion or accounting result.
/// # Panics
/// Panic on wrong movement, debt, ordinal or successor authority.
fn close(
    mut pending: Pending<'_, '_>,
    receipt: Option<(FixtureRateSettlement, Option<FixturePhaseBaseline>)>,
    expected: Expected,
    original: &ClockRevision<'_>,
    stop: &StopNotification,
) -> Result<(), TestError> {
    let reason: FixturePhaseRetirementReason = if stop.stop_requested() {
        FixturePhaseRetirementReason::Stop
    } else {
        FixturePhaseRetirementReason::Generation
    };
    if !original.admits() {
        pending.core.retire(reason);
    }
    let prior: FixturePhaseNow = pending.core.current_time();
    let allow: FixturePhaseResidualPermission = FixturePhaseResidualPermission::Allow;
    let refusal: FixturePhaseError = FixturePhaseError::Retired { reason };
    let Some((event, baseline)) = receipt else {
        assert!(pending.core.proposal().is_none());
        assert_eq!(pending.core.remaining_phase_seconds(), Some(3.0 / 32.0));
        assert_eq!(pending.core.cursor().next_ordinal(), Some(label(2)?));
        assert!(matches!(pending.core.issue(prior, allow), Err(e) if e == refusal));
        return Ok(());
    };
    if matches!(expected, Expected::Refused(_)) {
        assert!(matches!(
            event,
            FixtureRateSettlement::ProvenNoEffect { .. }
        ));
        assert!(baseline.is_none());
        let FixturePhaseSettlement::ProvenNoEffect(mut held) =
            pending.core.settle(event, baseline, prior)
        else {
            return Err(TestError::Execution);
        };
        assert_eq!(held.chart().phase_at_reference_seconds(), 20.0 / 512.0);
        assert_eq!(held.remaining_phase_seconds(), Some(3.0 / 32.0));
        assert_eq!(held.cursor().next_ordinal(), Some(label(3)?));
        assert_eq!(
            held.cursor().last_active_end(),
            Some(ActiveAwakeNs::new(5 * SECOND))
        );
        assert_eq!(
            held.cursor().last_monotonic_end(),
            Some(MonotonicNs::new(9 * SECOND))
        );
        assert!(matches!(held.issue(prior, allow), Err(e) if e == refusal));
        return Ok(());
    }
    let now: FixturePhaseNow = FixturePhaseNow::new(
        pending.context,
        ActiveAwakeNs::new(6 * SECOND),
        MonotonicNs::new(11 * SECOND),
    );
    assert!(matches!(event, FixtureRateSettlement::Cancelled(_)));
    let FixturePhaseSettlement::Known(mut retired) = pending.core.settle(event, baseline, now)
    else {
        return Err(TestError::Execution);
    };
    assert_eq!(
        checked(retired.replacement())?.phase_at_reference_seconds(),
        33.0 / 512.0
    );
    assert_eq!(retired.debt_error(), None);
    assert_eq!(retired.remaining_phase_seconds(), Some(9.0 / 128.0));
    let cursor: &FixtureRateSettlementCursor = retired.cursor().ok_or(TestError::Execution)?;
    assert_eq!(cursor.next_ordinal(), Some(label(3)?));
    assert_eq!(cursor.last_active_end(), Some(now.active()));
    assert_eq!(cursor.last_monotonic_end(), Some(now.monotonic()));
    if matches!(expected, Expected::Current) {
        assert!(retired.resume(now, allow).is_ok());
    } else {
        assert!(matches!(retired.resume(now, allow), Err(e) if e == refusal));
        assert!(
            matches!(retired.resume_fresh(now, baseline.ok_or(TestError::Execution)?), Err(e) if e == refusal)
        );
    }
    Ok(())
}

/// How to establish the historical outcome for the second operation.
#[derive(Clone, Copy)]
enum Recovery {
    /// Lose the live expectation and rely on the next locked reader.
    Reopen,
    /// Confirm the existing append on the original file.
    Readback,
    /// The first outcome append provably wrote nothing.
    Retry,
    /// Confirmation loses its barrier. Only an independent reopen can settle.
    FailedBarrier,
}

/// Neither the trace nor an unresolved live expectation can pay the debt.
/// The original request tests identity lookup. Separately
/// challenge it with a funded interval starting at the actual endpoints.
/// # Errors
/// Propagate invalid probe construction.
/// # Panics
/// Panic on a usable receipt, a fresh attempt or an incorrect reservation.
fn blocked(
    lab: &Lab,
    pending: &Pending<'_, '_>,
    live: &mut JournalOwner<LabFile, Watched<'_>>,
    records: u32,
) -> Result<(), TestError> {
    assert_eq!(live.status().fence(), Some(FenceReason::OutcomeUncertain));
    assert_eq!(
        live.execute(pending.request),
        Err(OperationError::UnknownOutcome)
    );
    assert!(matches!(
        pending.feedback(lab, live),
        Err(TestError::Recovery)
    ));
    let (third, _): (ClockOperation, RateInterval) = super::funded_successor()?;
    assert_eq!(
        live.execute(third),
        Err(OperationError::Fenced(FenceReason::OutcomeUncertain))
    );
    assert_status(live.status(), POSITIVE.total_charge, 2, records);
    Ok(())
}

/// Resolve only the original record on the still locked file. Capture live
/// feedback before releasing the handle, or require an independent reader.
/// A failed barrier consumes the expectation despite readable bytes.
/// # Errors
/// Propagate setup, storage, settlement and receipt conversion failures.
/// # Panics
/// Panic on wrong settlement route, repeatable authority or an early receipt.
fn settle_live(
    lab: &Lab,
    pending: &Pending<'_, '_>,
    live: &mut JournalOwner<LabFile, Watched<'_>>,
    locked: &LockedFileBytes,
    route: Recovery,
    outcome: KnownOutcome,
) -> Result<Option<(FixtureRateSettlement, Option<FixturePhaseBaseline>)>, TestError> {
    if matches!(route, Recovery::Reopen) {
        assert_eq!(live.status().fence(), Some(FenceReason::OutcomeUncertain));
        assert_eq!(
            live.replay(pending.request),
            Err(OperationError::UnknownOutcome)
        );
        assert_status(live.status(), POSITIVE.total_charge, 2, 4);
        return Ok(None);
    }
    let stored: [u8; FILE_BYTES] = checked(locked.read())?;
    let unavailable: Result<Execution, OperationError> = Err(OperationError::SettlementUnavailable);
    let retry: bool = matches!(route, Recovery::Retry);
    blocked(lab, pending, live, if retry { 3 } else { 4 })?;
    if retry {
        assert_eq!(live.reconcile_uncertain_outcome(), unavailable);
        require_unchanged(locked, &stored)?;
        assert_eq!(
            live.retry_known_outcome(),
            Ok(Execution::Committed(outcome))
        );
    } else {
        assert_eq!(live.retry_known_outcome(), unavailable);
        if matches!(route, Recovery::FailedBarrier) {
            assert_eq!(
                live.reconcile_uncertain_outcome(),
                Err(OperationError::OutcomeReadback(ReadFailure::Unavailable))
            );
            assert_eq!(live.reconcile_uncertain_outcome(), unavailable);
            assert_eq!(live.retry_known_outcome(), unavailable);
            blocked(lab, pending, live, 4)?;
            require_unchanged(locked, &stored)?;
            return Ok(None);
        }
        assert_eq!(
            live.reconcile_uncertain_outcome(),
            Ok(Execution::Replayed(outcome))
        );
    }
    assert_eq!(live.retry_known_outcome(), unavailable);
    assert_eq!(live.reconcile_uncertain_outcome(), unavailable);
    assert_eq!(live.status().fence(), None);
    assert_eq!(
        live.execute(pending.request),
        Ok(Execution::Replayed(outcome))
    );
    assert_status(live.status(), POSITIVE.total_charge, 2, 4);
    if retry {
        assert_eq!(require_unchanged(locked, &stored), Err(TestError::Recovery));
    } else {
        require_unchanged(locked, &stored)?;
    }
    let confirmed: [u8; FILE_BYTES] = checked(locked.read())?;
    let direct: (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
        pending.feedback(lab, live)?;
    require_unchanged(locked, &confirmed)?;
    Ok(Some(direct))
}

/// Specify the complete permitted live path per terminal class. Replaying
/// an issued identity or confirming its outcome cannot contact authority.
fn expected_edges(expected: Expected) -> &'static [Edge] {
    use Edge::{Admission, Attempt, Movement, Receipt, Reserved};

    match expected {
        Expected::Absent => &[Admission],
        Expected::Refused(NoEffectReason::AuthorityUnavailable) => &[Admission, Reserved, Receipt],
        Expected::Refused(_) => &[Admission, Reserved, Attempt, Receipt],
        Expected::Retired | Expected::Current => &[Admission, Reserved, Attempt, Movement, Receipt],
    }
}

/// Lose the outcome acknowledgement or deny the append once. Compare
/// same-owner settlement against two independent reads after lock transfer.
/// # Errors
/// Return construction, ownership, journal, feedback and cleanup failures.
/// # Panics
/// Panic on missed injection, extra calls, a wrong terminal result or charge.
fn exercise(
    cut: Edge,
    notice: Notice,
    expected: Expected,
    route: Recovery,
) -> Result<(), TestError> {
    use Edge::Receipt;

    let clock: BrokerClockChanges = BrokerClockChanges::new();
    let stop: StopNotification = StopNotification::new();
    assert!(clock.arm());
    if matches!(notice, Notice::LostWake) {
        // The callback advances the mailbox before attempting its wake.
        // Sample that live successor while the signal result is pending.
        assert!(deliver(Some(&clock), &stop, 16, 0).wake);
    }
    let original: ClockRevision<'_> = clock.revision().ok_or(TestError::Execution)?;
    if matches!(notice, Notice::LostWake) {
        assert_eq!(original.number().get(), 2);
    }
    with_second(
        POSITIVE,
        if matches!(route, Recovery::Reopen) {
            POSITIVE.total_charge
        } else {
            2_812_500
        },
        3,
        |lab: &Lab, pending: Pending<'_, '_>| -> Result<(), TestError> {
            let mut seen: Vec<Edge> = Vec::with_capacity(5);
            let mut observe = |edge: Edge| {
                assert!(seen.len() < 5);
                seen.push(edge);
                if edge == cut {
                    notice.send(&clock, &stop, &original);
                    assert_eq!(stop.stop_requested(), matches!(notice, Notice::Stop));
                }
            };
            let actual: RateInterval = second_actual(POSITIVE)?;
            let fault: WriteFault = match route {
                Recovery::Retry => WriteFault::RefuseOutcomeOnce,
                Recovery::FailedBarrier => WriteFault::UncertainOutcomeReadbackSyncRefused,
                Recovery::Readback | Recovery::Reopen => WriteFault::UncertainOutcome,
            };
            let file: LabFile = LabFile::recover(&lab.journal())?.with_fault(fault);
            let locked: LockedFileBytes = file.observe_bytes();
            let inner: SimulatedBackend =
                SimulatedBackend::open(&lab.trace(), current_guard()?, BackendPlan::Rate(actual))?;
            let calls: AttemptCount = inner.attempts();
            let backend: Watched<'_> = Watched {
                original: &original,
                request: pending.request,
                inner,
                first: true,
                observe: &mut observe,
            };
            let mut live: JournalOwner<LabFile, Watched<'_>> =
                checked(JournalOwner::recover(file, backend, installation()?))?;
            let before: [u8; FILE_BYTES] = checked(locked.read())?;
            let result: Result<Execution, OperationError> = live.execute(pending.request);
            let receipt: Option<(FixtureRateSettlement, Option<FixturePhaseBaseline>)> =
                if matches!(expected, Expected::Absent) {
                    assert_eq!(result, Err(OperationError::AuthorityUnavailable));
                    assert_eq!(live.replay(pending.request), Ok(None));
                    assert_status(live.status(), POSITIVE.first_charge, 1, 2);
                    require_unchanged(&locked, &before)?;
                    drop(live);
                    absent(lab, &pending, &before)?;
                    None
                } else {
                    assert_eq!(result, Err(OperationError::OutcomeUncertain));
                    let outcome: KnownOutcome = if let Expected::Refused(reason) = expected {
                        KnownOutcome::NoEffect(reason)
                    } else {
                        KnownOutcome::Rate(checked(RateDelivery::new(pending.request, actual))?)
                    };
                    let current: bool = cut == Receipt || matches!(expected, Expected::Current);
                    assert_eq!(original.admits(), current);
                    let direct: Option<(FixtureRateSettlement, Option<FixturePhaseBaseline>)> =
                        settle_live(lab, &pending, &mut live, &locked, route, outcome)?;
                    assert_eq!(
                        direct.is_some(),
                        matches!(route, Recovery::Retry | Recovery::Readback)
                    );
                    assert_eq!(original.admits(), current);
                    let stored: [u8; FILE_BYTES] = checked(locked.read())?;
                    drop(live);
                    let journal: Journal =
                        replay_terminal(lab, &pending, POSITIVE, outcome, &stored)?;
                    let pair: (FixtureRateSettlement, Option<FixturePhaseBaseline>) = match direct {
                        Some(confirmed) => confirmed,
                        None => pending.feedback(lab, &journal)?,
                    };
                    assert_eq!(original.admits(), current);
                    observe(Receipt);
                    Some(pair)
                };
            assert_eq!(seen, expected_edges(expected));
            assert!(seen.contains(&cut));
            assert_eq!(original.admits(), matches!(expected, Expected::Current));
            assert_eq!(
                calls.get(),
                u8::from(matches!(expected, Expected::Retired | Expected::Current))
            );
            close(pending, receipt, expected, &original, &stop)
        },
    )
}

/// Only a post-reservation refusal consumes the second charge and ordinal.
/// # Errors
/// Return lab or journal failure.
/// # Panics
/// Panic on extra charges, movement or a reusable command.
#[test]
fn original_revision_controls_reservation() -> Result<(), TestError> {
    exercise(
        Edge::Admission,
        Notice::Change,
        Expected::Absent,
        Recovery::Reopen,
    )?;
    exercise(
        Edge::Reserved,
        Notice::SleepAndWake,
        Expected::Refused(NoEffectReason::AuthorityUnavailable),
        Recovery::Reopen,
    )
}

/// All three controls veto the movement after both journal guards succeeded.
/// # Errors
/// Return lab or journal failure.
/// # Panics
/// Panic if the recorder is entered or the original debt is lost.
#[test]
fn withdrawal_at_recorder_entry_prevents_movement() -> Result<(), TestError> {
    for notice in [Notice::Change, Notice::LostWake, Notice::Stop] {
        exercise(
            Edge::Attempt,
            notice,
            Expected::Refused(NoEffectReason::BackendRejected),
            Recovery::Reopen,
        )?;
    }
    Ok(())
}

/// A late change preserves actual movement but prevents both reuse paths.
/// A change in an unrelated mailbox cannot fence the original owner.
/// # Errors
/// Return lab or settlement failure.
/// # Panics
/// Panic on missing delivery, incorrect debt or a wrong permission decision.
#[test]
fn late_withdrawal_preserves_delivery_and_blocks_reuse() -> Result<(), TestError> {
    exercise(
        Edge::Movement,
        Notice::Change,
        Expected::Retired,
        Recovery::Reopen,
    )?;
    exercise(
        Edge::Receipt,
        Notice::SleepAndWake,
        Expected::Retired,
        Recovery::Reopen,
    )?;
    exercise(
        Edge::Attempt,
        Notice::Unrelated,
        Expected::Current,
        Recovery::Reopen,
    )
}

/// Confirm the stored delivery without issuing it again.
/// # Errors
/// Return setup, journal or settlement failures.
/// # Panics
/// Panic on an early receipt, extra movement, wrong debt or renewed authority.
#[test]
fn retired_owner_confirms_previous_movement() -> Result<(), TestError> {
    exercise(
        Edge::Movement,
        Notice::Change,
        Expected::Retired,
        Recovery::Readback,
    )?;
    exercise(
        Edge::Movement,
        Notice::Unrelated,
        Expected::Current,
        Recovery::Readback,
    )
}

/// A proven no-write permits exactly one append of the original result.
/// # Errors
/// Return setup, journal or settlement failures.
/// # Panics
/// Panic on an early receipt, extra movement, wrong debt or renewed authority.
#[test]
fn retired_owner_retries_only_a_missing_outcome() -> Result<(), TestError> {
    exercise(
        Edge::Movement,
        Notice::Change,
        Expected::Retired,
        Recovery::Retry,
    )?;
    exercise(
        Edge::Movement,
        Notice::Unrelated,
        Expected::Current,
        Recovery::Retry,
    )
}

/// A lost barrier consumes the live expectation without paying the debt.
/// # Errors
/// Return setup, journal or settlement failures.
/// # Panics
/// Panic on an early receipt, extra movement, wrong debt or renewed authority.
#[test]
fn failed_barrier_withholds_feedback_until_reopen() -> Result<(), TestError> {
    exercise(
        Edge::Movement,
        Notice::Change,
        Expected::Retired,
        Recovery::FailedBarrier,
    )?;
    exercise(
        Edge::Movement,
        Notice::Unrelated,
        Expected::Current,
        Recovery::FailedBarrier,
    )
}
