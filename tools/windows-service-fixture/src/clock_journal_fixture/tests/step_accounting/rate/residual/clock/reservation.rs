// SPDX-License-Identifier: GPL-2.0-only
//! Carry a proven unattempted residual from the original locked file to
//! the original Core owner. A new command spends a new slot and charge.

use super::super::{
    ActiveAwakeNs, AttemptCount, BASELINE, BackendPlan, ClockChange, ClockOperation, Execution,
    FILE_BYTES, FenceReason, FixtureAffineChart, FixtureChartFrames, FixturePhaseBaseline,
    FixturePhaseError, FixturePhaseNow, FixturePhasePlanOwner, FixturePhaseResidualPermission,
    FixturePhaseRetirement, FixturePhaseSettlement, FixtureRateCursorStatus,
    FixtureRateDeliveryError, FixtureRateSettlement, FixtureRateSettlementCursor, Journal,
    JournalOwner, KnownOutcome, Lab, LabFile, LockedFileBytes, MonotonicNs, NoEffectReason,
    OperationError, OperationId, POSITIVE, Pending, RateDelivery, RateInterval, SECOND,
    SimulatedBackend, TestError, WriteFault, assert_status, check_rate_history, checked,
    current_guard, funded_successor, installation, issued_request, label, monitored, observed,
    replay_terminal, require_unchanged, second_actual, verify_unresolved, with_second,
};
use super::{
    BrokerClockChanges, ClockRevision, CurrentAuthority, Edge, FixturePhaseRetirementReason,
    Notice, ReadFailure, StopNotification, Watched, blocked,
};

use time_core::{FixturePhaseProposal, FixtureRateClock, FixtureRateClockContext};

mod remainder;
use remainder::Fourth;

/// Both four-second requests cost 4 × 13/512 s each. Operation one
/// reserved 8 × 9/512 s, including its undelivered portion.
const FULL: u64 = 3_437_500;
/// Confirmation describes a spent reservation that never reached the recorder.
const UNATTEMPTED: KnownOutcome =
    KnownOutcome::NoEffect(NoEffectReason::ReservationNotAcknowledged);

/// Funding and persistence of the newly issued third command. The original
/// reservation remains charged in every case.
#[derive(Clone, Copy)]
enum Third {
    /// Refuse admission one tick below the gross allowance.
    Short,
    /// Confirm movement before closing the file.
    Confirmed,
    /// The lab recorded movement but only the reservation reached the journal.
    Missing,
    /// Both records reached the journal before the writer lost the reply.
    LostReply,
    /// Recover the lost reply, then submit the remaining debt on another writer.
    Continue(Fourth),
    /// Confirm the lost reply under the issuing lock, then signal before settlement.
    Readback(Notice),
    /// Refuse live synchronization. Signal only after a fresh reader recovers feedback.
    FailedBarrier(Notice),
}

impl Third {
    /// Arm the lab only for the storage failure selected at the third issue.
    const fn outcome_fault(self) -> WriteFault {
        match self {
            Self::Missing => WriteFault::AbsentOutcome,
            Self::LostReply | Self::Continue(_) | Self::Readback(_) => WriteFault::UncertainOutcome,
            Self::FailedBarrier(_) => WriteFault::UncertainOutcomeReadbackSyncRefused,
            Self::Short | Self::Confirmed => WriteFault::None,
        }
    }

    /// Send the selected late notice after receipt binding and before Core settlement.
    /// The remaining cases carry the issuing revision with no intervening notice.
    /// # Panics
    /// Panic if the actual revision and the injected notice disagree.
    fn recheck(self, signal: &impl Fn(Notice) -> bool) -> bool {
        match self {
            Self::Readback(late) | Self::FailedBarrier(late) => {
                let current: bool = signal(late);
                assert_eq!(current, matches!(late, Notice::Unrelated));
                current
            }
            _ => true,
        }
    }

    /// Construct the journal limit before the first command. No charge is reset.
    const fn allowance(self) -> u64 {
        match self {
            Self::Short => FULL - 1,
            Self::Continue(case) => case.allowance(),
            _ => FULL,
        }
    }
}

/// Withhold feedback while a funded, nonoverlapping probe is still fenced.
/// # Errors
/// Propagate malformed probes and trace or feedback errors.
/// # Panics
/// Panic on a second attempt, invented receipt or missing gross charge.
fn reserved(
    lab: &Lab,
    pending: &Pending<'_, '_>,
    live: &mut JournalOwner<LabFile, Watched<'_>>,
) -> Result<(), TestError> {
    let fence: FenceReason = FenceReason::ReservationUncertain;
    assert_status(live.status(), POSITIVE.total_charge, 2, 3);
    assert_eq!(live.status().fence(), Some(fence));
    assert_eq!(
        live.execute(pending.request),
        Err(OperationError::UnknownOutcome)
    );
    let (probe, _): (ClockOperation, RateInterval) = funded_successor()?;
    assert_eq!(live.execute(probe), Err(OperationError::Fenced(fence)));
    assert!(matches!(
        pending.feedback(lab, live),
        Err(TestError::Recovery)
    ));
    assert_eq!(
        live.reconcile_uncertain_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    assert_eq!(
        live.retry_known_outcome(),
        Err(OperationError::SettlementUnavailable)
    );
    Ok(())
}

/// Consume only the live owner's proof. No new movement may be inferred
/// from an outcome whose acknowledgement also went missing.
/// # Errors
/// Return original read, setup or feedback failures.
/// # Panics
/// Panic on an incorrect charge, duplicate result or unauthorized guard read.
fn confirm(
    lab: &Lab,
    pending: &Pending<'_, '_>,
    live: &mut JournalOwner<LabFile, Watched<'_>>,
    locked: &LockedFileBytes,
    fault: WriteFault,
) -> Result<(), TestError> {
    let unavailable: Result<Execution, OperationError> = Err(OperationError::SettlementUnavailable);
    let first: Result<Execution, OperationError> = live.reconcile_unattempted_reservation();
    if fault == WriteFault::UncertainReservationThenOutcome {
        assert_eq!(first, Err(OperationError::OutcomeUncertain));
        let written: [u8; FILE_BYTES] = checked(locked.read())?;
        blocked(lab, pending, live, 4)?;
        assert_eq!(live.reconcile_unattempted_reservation(), unavailable);
        assert_eq!(live.retry_known_outcome(), unavailable);
        require_unchanged(locked, &written)?;
        assert_eq!(
            live.reconcile_uncertain_outcome(),
            Ok(Execution::Replayed(UNATTEMPTED))
        );
        require_unchanged(locked, &written)?;
    } else {
        assert_eq!(fault, WriteFault::UncertainReservation);
        assert_eq!(first, Ok(Execution::Committed(UNATTEMPTED)));
    }
    assert_eq!(live.reconcile_unattempted_reservation(), unavailable);
    assert_eq!(live.retry_known_outcome(), unavailable);
    assert_eq!(live.reconcile_uncertain_outcome(), unavailable);
    assert_eq!(live.status().fence(), None);
    assert_eq!(
        live.execute(pending.request),
        Ok(Execution::Replayed(UNATTEMPTED))
    );
    assert_status(live.status(), POSITIVE.total_charge, 2, 4);
    Ok(())
}

/// Read back a durable third delivery under the original lock. Either barrier
/// result spends the expectation. Only an acknowledged read permits live feedback.
/// # Errors
/// Return a label error if the pending third ordinal cannot be represented.
/// # Panics
/// Panic on a second proof, an early receipt, a lost fence or an incorrect charge.
fn readback(
    lab: &Lab,
    pending: &Pending<'_, '_>,
    second: ClockOperation,
    live: &mut JournalOwner<LabFile, Watched<'_>>,
    booked: KnownOutcome,
    tail: Third,
) -> Result<(), TestError> {
    let unavailable: Result<Execution, OperationError> = Err(OperationError::SettlementUnavailable);
    assert_eq!(live.retry_known_outcome(), unavailable);
    if matches!(tail, Third::FailedBarrier(_)) {
        assert_eq!(
            live.reconcile_uncertain_outcome(),
            Err(OperationError::OutcomeReadback(ReadFailure::Unavailable))
        );
        assert_eq!(live.status().fence(), Some(FenceReason::OutcomeUncertain));
        assert_eq!(
            live.execute(pending.request),
            Err(OperationError::UnknownOutcome)
        );
        assert!(matches!(
            pending.feedback_after(lab, live, Some(second)),
            Err(TestError::Recovery)
        ));
        assert_eq!(pending.core.cursor().next_ordinal(), Some(label(3)?));
        assert!(pending.core.proposal().is_some());
    } else {
        assert_eq!(
            live.reconcile_uncertain_outcome(),
            Ok(Execution::Replayed(booked))
        );
        assert_eq!(live.status().fence(), None);
        assert_eq!(
            live.execute(pending.request),
            Ok(Execution::Replayed(booked))
        );
    }
    assert_eq!(live.retry_known_outcome(), unavailable);
    assert_eq!(live.reconcile_uncertain_outcome(), unavailable);
    assert_status(live.status(), FULL, 3, 6);
    Ok(())
}

/// Check the separately issued command against the recovered file and
/// original veto. Settle once under the first eligible lock. Check both reopens.
/// # Errors
/// Propagate file, backend, interval, feedback or trace failures.
/// # Panics
/// Panic if settlement refunds a charge or the fresh command repeats either effect.
fn spend(
    lab: &Lab,
    original: &ClockRevision<'_>,
    second: ClockOperation,
    prior: FixtureRateSettlement,
    next: Pending<'_, '_>,
    tail: Third,
    signal: &impl Fn(Notice) -> bool,
) -> Result<(), TestError> {
    let context: FixtureRateClockContext = next.context;
    let third: ClockOperation = next.request;
    let actual: RateInterval = second_actual(POSITIVE)?;
    let booked: KnownOutcome = KnownOutcome::Rate(checked(RateDelivery::new(third, actual))?);
    let funded: bool = !matches!(tail, Third::Short);
    let mut edges: Vec<Edge> = Vec::with_capacity(4);
    let mut observe = |edge: Edge| -> () {
        edges.push(edge);
    };
    let inner: SimulatedBackend =
        SimulatedBackend::open(&lab.trace(), current_guard()?, BackendPlan::Rate(actual))?;
    let calls: AttemptCount = inner.attempts();
    let backend: Watched<'_> = Watched {
        original,
        request: third,
        inner,
        first: true,
        observe: &mut observe,
    };
    let cut: WriteFault = tail.outcome_fault();
    let file: LabFile = LabFile::recover(&lab.journal())?.with_fault(cut);
    let locked: LockedFileBytes = file.observe_bytes();
    let before: [u8; FILE_BYTES] = checked(locked.read())?;
    let mut live: JournalOwner<LabFile, Watched<'_>> =
        checked(JournalOwner::recover(file, backend, installation()?))?;
    assert!(original.admits());
    assert_eq!(live.execute(second), Ok(Execution::Replayed(UNATTEMPTED)));
    let outcome: Result<Execution, OperationError> = live.execute(third);
    let saved: [u8; FILE_BYTES] = checked(locked.read())?;
    match tail {
        Third::LostReply
        | Third::Continue(_)
        | Third::Missing
        | Third::Readback(_)
        | Third::FailedBarrier(_) => {
            assert_eq!(outcome, Err(OperationError::OutcomeUncertain));
            assert_eq!(live.status().fence(), Some(FenceReason::OutcomeUncertain));
            assert_status(live.status(), FULL, 3, 6);
            assert_eq!(live.execute(third), Err(OperationError::UnknownOutcome));
            assert!(matches!(
                next.feedback_after(lab, &live, Some(second)),
                Err(TestError::Recovery)
            ));
            assert_eq!(next.core.cursor().next_ordinal(), Some(label(3)?));
            assert!(next.core.proposal().is_some());
        }
        Third::Confirmed => {
            assert_eq!(outcome, Ok(Execution::Committed(booked)));
            assert_eq!(live.execute(third), Ok(Execution::Replayed(booked)));
        }
        Third::Short => {
            assert_eq!(outcome, Err(OperationError::ChargeLimit));
            assert_eq!(live.replay(third), Ok(None));
            require_unchanged(&locked, &before)?;
        }
    }
    let first: ClockOperation = next.previous.ok_or(TestError::Recovery)?;
    assert!(original.admits());
    if matches!(tail, Third::Readback(_) | Third::FailedBarrier(_)) {
        readback(lab, &next, second, &mut live, booked, tail)?;
    }
    require_unchanged(&locked, &saved)?;
    let recipient: Option<Pending<'_, '_>> = if matches!(tail, Third::Readback(_)) {
        assert!(settle_third(lab, &live, next, second, prior, tail, signal)?.is_none());
        require_unchanged(&locked, &saved)?;
        None
    } else {
        Some(next)
    };
    drop(live);
    verify_attempt(&edges, calls.get(), funded);
    let continuation: Option<FixturePhaseRetirement<'_>> = replay_third(
        lab,
        [first, second, third],
        prior,
        recipient,
        tail,
        &saved,
        signal,
    )?;
    if let Third::Continue(case) = tail {
        assert!(original.admits());
        return remainder::run(
            lab,
            original,
            context,
            continuation.ok_or(TestError::Recovery)?,
            case,
            signal,
        );
    }
    assert!(continuation.is_none());
    assert_eq!(
        original.admits(),
        !matches!(
            tail,
            Third::Readback(Notice::Change) | Third::FailedBarrier(Notice::Change)
        )
    );
    Ok(())
}

/// Compare the independent backend counter and guard sequence after dropping
/// the live writer. A readback or a failed sync must never repeat movement.
/// # Panics
/// Panic if the original command produced a different number or order of effects.
fn verify_attempt(edges: &[Edge], calls: u8, funded: bool) {
    if funded {
        assert_eq!(
            edges,
            [
                Edge::Admission,
                Edge::Reserved,
                Edge::Attempt,
                Edge::Movement
            ]
        );
        assert_eq!(calls, 1);
    } else {
        let refused: [Edge; 0] = [];
        assert_eq!(edges, refused.as_slice());
        assert_eq!(calls, 0);
    }
}

/// Recover the same bytes twice. Keep the second lock and the independent
/// backend counter through readback and settlement by the issuing owner.
/// Return the sole requested continuation only after validating the snapshot.
/// # Errors
/// Propagate missing history, invalid terms, reopen or feedback errors.
/// # Panics
/// Panic on a changed byte, repeated attempt, wrong fence or invented outcome.
fn replay_third<'p>(
    lab: &Lab,
    [first, second, third]: [ClockOperation; 3],
    prior: FixtureRateSettlement,
    recipient: Option<Pending<'p, '_>>,
    tail: Third,
    saved: &[u8; FILE_BYTES],
    signal: &impl Fn(Notice) -> bool,
) -> Result<Option<FixturePhaseRetirement<'p>>, TestError> {
    let initial: RateInterval = observed(
        ActiveAwakeNs::new(5 * SECOND),
        MonotonicNs::new(9 * SECOND),
        5.0 / 512.0,
        BASELINE,
    )?;
    let actual: RateInterval = second_actual(POSITIVE)?;
    let booked: KnownOutcome = KnownOutcome::Rate(checked(RateDelivery::new(third, actual))?);
    // The trace is an independent oracle. It must not decide which feedback Core receives.
    let reopen = |receiver: Option<Pending<'p, '_>>| -> Result<Option<FixturePhaseRetirement<'p>>, TestError> {
        let file: LabFile = LabFile::recover(&lab.journal())?;
        let snapshot: LockedFileBytes = file.observe_bytes();
        let (mut reopened, repeats): (Journal, AttemptCount) =
            monitored(lab, file, current_guard()?, BackendPlan::Rate(actual))?;
        assert_eq!(
            reopened.execute(second),
            Ok(Execution::Replayed(UNATTEMPTED))
        );
        let delivered: RateDelivery = checked(RateDelivery::new(first, initial))?;
        assert_eq!(
            reopened.replay(first),
            Ok(Some(Execution::Replayed(KnownOutcome::Rate(delivered))))
        );
        let ClockChange::Rate(old): ClockChange = first.change() else {
            return Err(TestError::Execution);
        };
        let conflict: ClockOperation = checked(ClockOperation::rate(
            third.id(),
            third.expected_guard(),
            old,
        ))?;
        let funded: bool = !matches!(tail, Third::Short);
        if funded {
            assert_eq!(
                reopened.replay(conflict),
                Err(OperationError::IdentityConflict)
            );
        } else {
            assert_eq!(reopened.replay(conflict), Ok(None));
        }
        match tail {
            Third::Missing => {
                let fence: FenceReason = FenceReason::UnresolvedReservation;
                assert_eq!(reopened.status().fence(), Some(fence));
                assert_eq!(reopened.execute(third), Err(OperationError::UnknownOutcome));
                // A fresh ID reaches the fence before the exhausted quota or slot check.
                let (_, interval): (ClockOperation, RateInterval) = funded_successor()?;
                let fourth: ClockOperation = checked(ClockOperation::rate(
                    checked(OperationId::new(4))?,
                    third.expected_guard(),
                    interval,
                ))?;
                assert_eq!(reopened.execute(fourth), Err(OperationError::Fenced(fence)));
                assert_status(reopened.status(), FULL, 3, 5);
            }
            Third::LostReply | Third::Continue(_) | Third::Confirmed | Third::Readback(_) | Third::FailedBarrier(_) => {
                assert_eq!(reopened.status().fence(), None);
                assert_eq!(reopened.execute(third), Ok(Execution::Replayed(booked)));
                assert_status(reopened.status(), FULL, 3, 6);
            }
            Third::Short => {
                assert_eq!(reopened.status().fence(), None);
                assert_eq!(reopened.execute(third), Err(OperationError::ChargeLimit));
                assert_status(reopened.status(), POSITIVE.total_charge, 2, 4);
            }
        }
        let closed: Option<FixturePhaseRetirement<'p>> = if let Some(pending) = receiver {
            settle_third(lab, &reopened, pending, second, prior, tail, signal)?
        } else {
            None
        };
        let prefix: (OperationId, RateInterval) = (first.id(), initial);
        if funded {
            check_rate_history(&lab.trace(), &[prefix, (third.id(), actual)])?;
        } else {
            check_rate_history(&lab.trace(), &[prefix])?;
        }
        assert_eq!(repeats.get(), 0);
        require_unchanged(&snapshot, saved)?;
        Ok(closed)
    };
    assert!(reopen(None)?.is_none());
    reopen(recipient)
}

/// Settle the fresh operation on the issuing owner. Transfer the confirmed
/// debt only for a funded successor journey. The earlier no-effect
/// receipt matches the terms and guard but belongs to a spent ordinal.
/// # Errors
/// Propagate binding, readback, settlement or chart construction failures.
/// # Panics
/// Panic on a substituted receipt, unexpected debt or a renewed horizon.
fn settle_third<'p, B: CurrentAuthority>(
    lab: &Lab,
    journal: &JournalOwner<LabFile, B>,
    next: Pending<'p, '_>,
    second: ClockOperation,
    prior: FixtureRateSettlement,
    tail: Third,
    signal: &impl Fn(Notice) -> bool,
) -> Result<Option<FixturePhaseRetirement<'p>>, TestError> {
    let now: FixturePhaseNow = FixturePhaseNow::new(
        next.context,
        ActiveAwakeNs::new(6 * SECOND),
        MonotonicNs::new(11 * SECOND),
    );
    let FixturePhaseSettlement::OuterRejected { mut owner, error }: FixturePhaseSettlement<'_, '_> =
        next.core.settle(prior, None, now)
    else {
        return Err(TestError::Execution);
    };
    assert_eq!(
        error,
        FixturePhaseError::Delivery {
            source: FixtureRateDeliveryError::OrdinalMismatch
        }
    );
    assert_eq!(owner.cursor().next_ordinal(), Some(label(3)?));
    assert_eq!(owner.remaining_phase_seconds(), Some(3.0 / 32.0));
    let allow: FixturePhaseResidualPermission = FixturePhaseResidualPermission::Allow;
    assert!(matches!(
        owner.issue(now, allow),
        Err(FixturePhaseError::OutstandingOperation)
    ));
    let pending: Pending<'_, '_> = Pending {
        core: owner,
        ..next
    };
    assert!(matches!(
        pending.feedback(lab, journal),
        Err(TestError::Recovery)
    ));
    assert!(matches!(
        pending.feedback_after(lab, journal, Some(pending.request)),
        Err(TestError::Recovery)
    ));
    let ClockChange::Rate(initial): ClockChange =
        pending.previous.ok_or(TestError::Recovery)?.change()
    else {
        return Err(TestError::Execution);
    };
    let substituted: ClockOperation = checked(ClockOperation::rate(
        second.id(),
        second.expected_guard(),
        initial,
    ))?;
    assert_eq!(
        journal.replay(substituted),
        Err(OperationError::IdentityConflict)
    );
    assert!(matches!(
        pending.feedback_after(lab, journal, Some(substituted)),
        Err(TestError::Recovery)
    ));
    if matches!(tail, Third::Short) {
        assert_eq!(journal.replay(pending.request), Ok(None));
        assert!(pending.core.proposal().is_some());
        assert!(matches!(
            pending.feedback_after(lab, journal, Some(second)),
            Err(TestError::Recovery)
        ));
        return Ok(None);
    }
    let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
        pending.feedback_after(lab, journal, Some(second))?;
    if matches!(tail, Third::Missing) {
        fence_third(pending, event, baseline, now)?;
        return Ok(None);
    }
    assert!(matches!(event, FixtureRateSettlement::Cancelled(_)));
    let early: FixturePhaseNow = FixturePhaseNow::new(
        pending.context,
        now.active(),
        MonotonicNs::new(11 * SECOND - 1),
    );
    let FixturePhaseSettlement::OuterRejected { owner, error }: FixturePhaseSettlement<'_, '_> =
        pending.core.settle(event, baseline, early)
    else {
        return Err(TestError::Execution);
    };
    assert_eq!(
        error,
        FixturePhaseError::TimeRegression {
            clock: FixtureRateClock::Monotonic
        }
    );
    assert_eq!(owner.cursor().next_ordinal(), Some(label(3)?));
    assert_eq!(owner.remaining_phase_seconds(), Some(3.0 / 32.0));
    assert!(owner.proposal().is_some());
    // Readback has produced a bound receipt. Check the original revision again
    // just before settlement, even if the recorder has already moved.
    let admitted: bool = tail.recheck(signal);
    let mut closed: FixturePhaseRetirement<'p> =
        finish_receipt(owner, event, baseline, now, admitted)?;
    if let Third::Continue(_) = tail {
        assert!(admitted);
        return Ok(Some(closed));
    }
    verify_continuation(&mut closed, now, admitted, baseline)?;
    Ok(None)
}

/// Record delivered movement after a late revision check. A retired revision
/// keeps its historical debt and cursor but grants neither transfer path.
/// # Errors
/// Return a lost delivery, invalid replacement or missing baseline.
/// # Panics
/// Panic on a missing terminal rate or an invalid continuation.
fn finish_receipt<'p>(
    mut issuer: FixturePhasePlanOwner<'p, '_>,
    event: FixtureRateSettlement,
    baseline: Option<FixturePhaseBaseline>,
    now: FixturePhaseNow,
    admitted: bool,
) -> Result<FixturePhaseRetirement<'p>, TestError> {
    if !admitted {
        issuer.retire(FixturePhaseRetirementReason::Generation);
    }
    let FixturePhaseSettlement::Known(closed): FixturePhaseSettlement<'_, '_> =
        issuer.settle(event, baseline, now)
    else {
        return Err(TestError::Execution);
    };
    verify_settlement(&closed, now)?;
    Ok(closed)
}

/// Exercise the original resume controls on the settled chart.
/// # Errors
/// Propagate setup, transfer or history errors.
/// # Panics
/// Panic on invented debt, lost veto or premature issuance.
fn verify_continuation(
    closed: &mut FixturePhaseRetirement<'_>,
    now: FixturePhaseNow,
    admitted: bool,
    baseline: Option<FixturePhaseBaseline>,
) -> Result<(), TestError> {
    let allow: FixturePhaseResidualPermission = FixturePhaseResidualPermission::Allow;
    if admitted {
        let resumed: FixturePhasePlanOwner<'_, '_> = checked(closed.resume(now, allow))?;
        assert_eq!(resumed.remaining_phase_seconds(), Some(9.0 / 128.0));
        assert_eq!(resumed.cursor().next_ordinal(), Some(label(4)?));
        assert!(resumed.proposal().is_none());
    } else {
        let refusal: FixturePhaseError = FixturePhaseError::Retired {
            reason: FixturePhaseRetirementReason::Generation,
        };
        assert!(matches!(closed.resume(now, allow), Err(e) if e == refusal));
        assert!(matches!(
            closed.resume_fresh(now, baseline.ok_or(TestError::Execution)?),
            Err(e) if e == refusal
        ));
        verify_settlement(closed, now)?;
    }
    Ok(())
}

/// Consume only the unresolved reservation. The independent recorder saw
/// movement, but Core must preserve the last confirmed endpoints and debt.
/// # Errors
/// Refuse any settlement other than a terminal block on the original cursor.
/// # Panics
/// Panic on fabricated feedback, forward progress or a changed historical result.
fn fence_third(
    pending: Pending<'_, '_>,
    event: FixtureRateSettlement,
    baseline: Option<FixturePhaseBaseline>,
    now: FixturePhaseNow,
) -> Result<(), TestError> {
    assert!(matches!(event, FixtureRateSettlement::Unknown { .. }));
    assert!(baseline.is_none());
    let FixturePhaseSettlement::Unknown(blocked) = pending.core.settle(event, baseline, now) else {
        return Err(TestError::Execution);
    };
    assert_eq!(
        blocked.cursor().status(),
        FixtureRateCursorStatus::Unresolved
    );
    assert_eq!(blocked.cursor().next_ordinal(), None);
    assert_eq!(
        blocked.cursor().last_active_end(),
        Some(ActiveAwakeNs::new(5 * SECOND))
    );
    assert_eq!(
        blocked.cursor().last_monotonic_end(),
        Some(MonotonicNs::new(9 * SECOND))
    );
    assert_eq!(blocked.last_known_phase_seconds(), Some(3.0 / 32.0));
    Ok(())
}

/// Check movement and remaining debt independently of journal charge.
/// # Errors
/// Return invalid frame labels, a missing chart or a missing cursor.
/// # Panics
/// Panic on changed source identity, invented movement, cursor or deadline.
fn verify_settlement(
    closed: &FixturePhaseRetirement<'_>,
    now: FixturePhaseNow,
) -> Result<(), TestError> {
    let chart: &FixtureAffineChart = checked(closed.replacement())?;
    assert_eq!(
        chart.frames(),
        checked(FixtureChartFrames::new(
            label(17)?,
            label(23)?,
            label(43)?,
            label(47)?
        ))?
    );
    assert_eq!(chart.phase_at_reference_seconds(), 33.0 / 512.0);
    assert_eq!(chart.rate_seconds_per_second(), 0.0);
    assert_eq!(closed.debt_error(), None);
    assert_eq!(closed.remaining_phase_seconds(), Some(9.0 / 128.0));
    assert_eq!(
        closed.active_deadline(),
        Some(ActiveAwakeNs::new(9 * SECOND))
    );
    assert_eq!(
        closed.monotonic_deadline(),
        Some(MonotonicNs::new(20 * SECOND))
    );
    let cursor: &FixtureRateSettlementCursor = closed.cursor().ok_or(TestError::Execution)?;
    assert_eq!(cursor.next_ordinal(), Some(label(4)?));
    assert_eq!(cursor.last_active_end(), Some(now.active()));
    assert_eq!(cursor.last_monotonic_end(), Some(now.monotonic()));
    Ok(())
}

/// Settle the original receipt after the journal has been reopened and checked.
/// Retirement keeps historical debt but disallows a new issue.
/// # Errors
/// Return settlement, identity, interval, admission or readback errors.
/// # Panics
/// Panic on incorrect debt, cursor, deadlines, permission or observed movement.
fn resume(
    lab: &Lab,
    original: &ClockRevision<'_>,
    mut pending: Pending<'_, '_>,
    event: FixtureRateSettlement,
    baseline: Option<FixturePhaseBaseline>,
    tail: Third,
    signal: &impl Fn(Notice) -> bool,
) -> Result<(), TestError> {
    if !original.admits() {
        pending
            .core
            .retire(FixturePhaseRetirementReason::Generation);
    }
    let now: FixturePhaseNow = pending.core.current_time();
    assert!(matches!(
        event,
        FixtureRateSettlement::ProvenNoEffect { .. }
    ));
    assert!(baseline.is_none());
    let FixturePhaseSettlement::ProvenNoEffect(mut held) =
        pending.core.settle(event, baseline, now)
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
    assert_eq!(held.active_deadline(), Some(ActiveAwakeNs::new(9 * SECOND)));
    assert_eq!(
        held.monotonic_deadline(),
        Some(MonotonicNs::new(20 * SECOND))
    );
    let allow: FixturePhaseResidualPermission = FixturePhaseResidualPermission::Allow;
    if !original.admits() {
        assert!(matches!(
            held.issue(now, allow),
            Err(FixturePhaseError::Retired {
                reason: FixturePhaseRetirementReason::Generation
            })
        ));
        return Ok(());
    }
    assert!(matches!(
        held.issue(now, FixturePhaseResidualPermission::Deny),
        Err(FixturePhaseError::ResidualPermission)
    ));
    assert!(held.proposal().is_none());
    let proposal: FixturePhaseProposal<'_> = checked(held.issue(now, allow))?;
    let (third, interval): (ClockOperation, RateInterval) =
        issued_request(&proposal, pending.context, now)?;
    assert_eq!(third.id().value(), 3);
    assert_eq!(third.expected_guard(), pending.request.expected_guard());
    assert_eq!(third.change(), pending.request.change());
    assert_eq!(interval.active().endpoints_ns(), (5 * SECOND, 9 * SECOND));
    assert_eq!(
        interval.monotonic().endpoints_ns(),
        (9 * SECOND, 20 * SECOND)
    );
    assert_eq!(interval.aggregate(), 13.0 / 512.0);
    assert_eq!(interval.baseline(), BASELINE);
    let next: Pending<'_, '_> = Pending {
        core: held,
        request: third,
        context: pending.context,
        previous: pending.previous,
    };
    spend(lab, original, pending.request, event, next, tail, signal)
}

/// Keep Core alive across loss of either acknowledgement. Only a confirmed
/// terminal answer advances the ordinal. Resumption also needs current authority.
/// # Errors
/// Return setup, replay, readback, settlement or issuance failures.
/// # Panics
/// Panic on a replaced owner, a fabricated result, renewed time or authority.
fn recover(fault: WriteFault, notice: Notice, tail: Third) -> Result<(), TestError> {
    let clock: BrokerClockChanges = BrokerClockChanges::new();
    let stop: StopNotification = StopNotification::new();
    assert!(clock.arm());
    let original: ClockRevision<'_> = clock.revision().ok_or(TestError::Execution)?;
    with_second(
        POSITIVE,
        tail.allowance(),
        if matches!(tail, Third::Continue(_)) {
            4
        } else {
            3
        },
        |lab: &Lab, pending: Pending<'_, '_>| -> Result<(), TestError> {
            let mut edges: Vec<Edge> = Vec::with_capacity(1);
            let mut observe = |edge: Edge| -> () {
                edges.push(edge);
            };
            let file: LabFile = LabFile::recover(&lab.journal())?.with_fault(fault);
            let locked: LockedFileBytes = file.observe_bytes();
            let inner: SimulatedBackend = SimulatedBackend::open(
                &lab.trace(),
                current_guard()?,
                BackendPlan::Rate(second_actual(POSITIVE)?),
            )?;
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
            assert_eq!(
                live.execute(pending.request),
                Err(OperationError::ReservationUncertain)
            );
            notice.send(&clock, &stop, &original);
            reserved(lab, &pending, &mut live)?;
            let before: [u8; FILE_BYTES] = checked(locked.read())?;
            if fault == WriteFault::UncertainReservationReadbackSyncRefused {
                assert_eq!(
                    live.reconcile_unattempted_reservation(),
                    Err(OperationError::ReservationReadback(
                        ReadFailure::Unavailable
                    ))
                );
                assert_eq!(
                    live.reconcile_unattempted_reservation(),
                    Err(OperationError::SettlementUnavailable)
                );
                reserved(lab, &pending, &mut live)?;
                require_unchanged(&locked, &before)?;
                drop(live);
                assert_eq!(edges, [Edge::Admission]);
                assert_eq!(calls.get(), 0);
                return verify_unresolved(lab, pending, None, &before);
            }
            confirm(lab, &pending, &mut live, &locked, fault)?;
            let stored: [u8; FILE_BYTES] = checked(locked.read())?;
            let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
                pending.feedback(lab, &live)?;
            require_unchanged(&locked, &stored)?;
            drop(live);
            assert_eq!(edges, [Edge::Admission]);
            assert_eq!(calls.get(), 0);
            drop(replay_terminal(
                lab,
                &pending,
                POSITIVE,
                UNATTEMPTED,
                &stored,
            )?);
            assert_eq!(original.admits(), matches!(notice, Notice::Unrelated));
            let signal = |late: Notice| -> bool {
                late.send(&clock, &stop, &original);
                original.admits()
            };
            resume(lab, &original, pending, event, baseline, tail, &signal)
        },
    )
}

/// Charge the entire residual again. With the same two real trace rows, only
/// the durable third outcome allows Core to learn how much movement occurred.
/// # Errors
/// Propagate setup or settlement errors.
/// # Panics
/// Panic on a refund, repeated movement, premature feedback or missing fence.
#[test]
fn reservation_receipt_retains_the_full_charge() -> Result<(), TestError> {
    for fault in [
        WriteFault::UncertainReservation,
        WriteFault::UncertainReservationThenOutcome,
    ] {
        for tail in [
            Third::Short,
            Third::Confirmed,
            Third::Missing,
            Third::LostReply,
            Third::Readback(Notice::Unrelated),
            Third::Readback(Notice::Change),
            Third::FailedBarrier(Notice::Unrelated),
            Third::FailedBarrier(Notice::Change),
        ] {
            recover(fault, Notice::Unrelated, tail)?;
        }
    }
    Ok(())
}

/// Historical no movement does not grant a retired chart any fresh command.
/// # Errors
/// Propagate setup or settlement errors.
/// # Panics
/// Panic on renewed authority or loss of historical debt.
#[test]
fn retired_reservation_cannot_renew_a_residual() -> Result<(), TestError> {
    recover(
        WriteFault::UncertainReservation,
        Notice::Change,
        Third::Confirmed,
    )?;
    recover(
        WriteFault::UncertainReservationThenOutcome,
        Notice::Change,
        Third::Confirmed,
    )
}

/// A failed barrier consumes live proof. Reopen can only report unknown.
/// # Errors
/// Propagate setup or settlement errors.
/// # Panics
/// Panic on a second possible attempt or an invented durable refusal.
#[test]
fn failed_reservation_sync_spends_the_live_proof() -> Result<(), TestError> {
    recover(
        WriteFault::UncertainReservationReadbackSyncRefused,
        Notice::Unrelated,
        Third::Confirmed,
    )
}
