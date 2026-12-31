// SPDX-License-Identifier: GPL-2.0-only
//! Settle signed corrections against one durable allowance. Only the
//! original chart owner must survive journal reopens. The catalogue
//! path has separate, terminal authority and is never resumed here.

use super::super::super::super::{
    storage::{FILE_BYTES, LockedFileBytes},
    support::AttemptCount,
};
use super::{
    ActiveAwakeNs, ActiveRateSpan, BASELINE, BackendPlan, ClockChange, ClockOperation, Execution,
    FenceReason, FixtureAffineChart, FixtureChartFrames, FixturePhaseBaseline, FixturePhaseError,
    FixturePhaseNow, FixturePhasePlanOwner, FixturePhaseProposal, FixturePhaseResidualPermission,
    FixturePhaseRetirement, FixturePhaseSettlement, FixtureRateCursorStatus, FixtureRateSettlement,
    FixtureRateSettlementCursor, FixtureRateSpan, FixtureSettledRateInterval, JournalHeader,
    JournalLimits, JournalOwner, KnownOutcome, Lab, LabFile, MonotonicNs, MonotonicRateSpan,
    NoEffectReason, OperationError, OperationId, Pending, RateDelivery, RateInterval, SECOND,
    SimulatedBackend, TestError, WriteFault, assert_status, check_rate_history, check_rate_trace,
    checked, current_guard, installation, issued_request, label, lose_reply, observed, with_rate,
};
use time_core::FixtureRateDeliveryError;
use windows_platform::clock_journal::CurrentGuard;

mod clock;

/// One locked journal at a time, backed by the original lab file.
type Journal = JournalOwner<LabFile, SimulatedBackend>;

/// Observe actual backend entries independently of journal status or trace size.
/// # Errors
/// Propagate setup or recovery failure. Never release the original file lock
/// into another owner on success.
fn monitored(
    lab: &Lab,
    file: LabFile,
    guard: CurrentGuard,
    plan: BackendPlan,
) -> Result<(Journal, AttemptCount), TestError> {
    let backend: SimulatedBackend = SimulatedBackend::open(&lab.trace(), guard, plan)?;
    let calls: AttemptCount = backend.attempts();
    let journal: Journal = checked(JournalOwner::recover(file, backend, installation()?))?;
    Ok((journal, calls))
}

/// Independent expectations for a partial first delivery and a shorter second
/// one. Charges are absolute requested displacement in 100 ns ticks. The
/// chart includes baseline movement, while debt excludes it.
#[derive(Clone, Copy)]
struct Example {
    /// Sign of the one-eighth second reference.
    sign: i8,
    /// Delivered aggregate over four active seconds of the first request.
    first_rate: f64,
    /// First reservation for eight active seconds.
    first_charge: u64,
    /// Second requested aggregate, delivered for only one active second.
    second_rate: f64,
    /// Gross reservation for eight plus four requested active seconds.
    total_charge: u64,
    /// Net displacement in seconds after both partial deliveries.
    movement: f64,
}

/// Positive baseline adds to the requested movement.
const POSITIVE: Example = Example {
    sign: 1,
    first_rate: 5.0 / 512.0,
    first_charge: 1_406_250,
    second_rate: 13.0 / 512.0,
    total_charge: 2_421_875,
    movement: 33.0 / 512.0,
};
/// Positive baseline offsets part of the negative requested movement.
const NEGATIVE: Example = Example {
    sign: -1,
    first_rate: -3.0 / 512.0,
    first_charge: 1_093_750,
    second_rate: -11.0 / 512.0,
    total_charge: 1_953_125,
    movement: -23.0 / 512.0,
};

/// Expected second movement begins at the first actual ends. Its active
/// duration is one second, while two monotonic seconds elapse.
/// # Errors
/// Reject an unsupported lab interval.
fn second_actual(example: Example) -> Result<RateInterval, TestError> {
    checked(RateInterval::new(
        checked(ActiveRateSpan::new(5 * SECOND, 6 * SECOND))?,
        checked(MonotonicRateSpan::new(9 * SECOND, 11 * SECOND))?,
        example.second_rate,
        BASELINE,
    ))
}

/// Replay the earlier result and check the complete corresponding trace.
/// # Errors
/// Propagate missing history, invalid setup and trace disagreement.
/// # Panics
/// Panic if the earlier operation points to a different result.
fn history(
    lab: &Lab,
    journal: &Journal,
    pending: &Pending<'_, '_>,
    example: Example,
    second: Option<RateInterval>,
) -> Result<(), TestError> {
    let first: ClockOperation = pending.previous.ok_or(TestError::Recovery)?;
    let actual: RateInterval = observed(
        ActiveAwakeNs::new(5 * SECOND),
        MonotonicNs::new(9 * SECOND),
        example.first_rate,
        BASELINE,
    )?;
    let delivery: RateDelivery = checked(RateDelivery::new(first, actual))?;
    assert_eq!(format!("{actual:?}"), "RateInterval { .. }");
    assert_eq!(
        journal.replay(first),
        Ok(Some(Execution::Replayed(KnownOutcome::Rate(delivery))))
    );
    if let Some(next) = second {
        let prefix: (OperationId, RateInterval) = (first.id(), actual);
        let suffix: (OperationId, RateInterval) = (pending.request.id(), next);
        check_rate_history(&lab.trace(), &[prefix, suffix])?;
        assert_eq!(
            check_rate_history(&lab.trace(), &[suffix, prefix]),
            Err(TestError::Trace)
        );
        assert_eq!(
            check_rate_history(&lab.trace(), &[suffix]),
            Err(TestError::Trace)
        );
    } else {
        check_rate_trace(&lab.trace(), first.id(), actual)?;
    }
    Ok(())
}

/// Lose the storage acknowledgement, reopen, and deliver the first terminal
/// result once. The chart must retain its original source coordinates.
/// # Errors
/// Propagate ownership, observation, recovery or settlement failure.
/// # Panics
/// Panic on a wrong chart, signed residual or deadline.
fn first_delivery<'p>(
    lab: &Lab,
    mut first: Pending<'p, '_>,
    example: Example,
    limits: JournalLimits,
    now: FixturePhaseNow,
) -> Result<FixturePhaseRetirement<'p>, TestError> {
    let actual: RateInterval =
        observed(now.active(), now.monotonic(), example.first_rate, BASELINE)?;
    let journal: Journal = lose_reply(
        lab,
        &mut first,
        actual,
        example.first_charge,
        checked(JournalHeader::new(installation()?, limits))?,
        None,
        WriteFault::UncertainOutcome,
    )?;
    let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
        first.feedback(lab, &journal)?;
    assert!(matches!(event, FixtureRateSettlement::Cancelled(_)));
    let FixturePhaseSettlement::Known(retired) = first.core.settle(event, baseline, now) else {
        return Err(TestError::Execution);
    };
    assert_status(journal.status(), example.first_charge, 1, 2);
    let chart: &FixtureAffineChart = checked(retired.replacement())?;
    assert_eq!(
        chart.frames(),
        checked(FixtureChartFrames::new(
            label(17)?,
            label(23)?,
            label(31)?,
            label(37)?
        ))?
    );
    assert_eq!(chart.phase_at_reference_seconds(), 4.0 * example.first_rate);
    assert_eq!(
        retired.remaining_phase_seconds(),
        Some(f64::from(example.sign) * 3.0 / 32.0)
    );
    assert_eq!(
        retired.active_deadline(),
        Some(ActiveAwakeNs::new(9 * SECOND))
    );
    assert_eq!(
        retired.monotonic_deadline(),
        Some(MonotonicNs::new(20 * SECOND))
    );
    Ok(retired)
}

/// Hold the original producer through one explicitly resumed grant. Issuance
/// separately requires permission and consumes only the remaining horizon.
/// # Errors
/// Propagate the actual Core and file journey, action or cleanup failures.
/// # Panics
/// Panic on silent replay, implicit authority, a new time budget or wrong rate.
fn with_second(
    example: Example,
    cap: u64,
    slots: u32,
    action: impl for<'p, 'c> FnOnce(&Lab, Pending<'p, 'c>) -> Result<(), TestError>,
) -> Result<(), TestError> {
    let limits: JournalLimits = checked(JournalLimits::new(1_406_250, cap, slots))?;
    with_rate(
        example.sign,
        |lab: &Lab, first: Pending<'_, '_>| -> Result<(), TestError> {
            let previous: ClockOperation = first.request;
            let context: super::FixtureRateClockContext = first.context;
            let now: FixturePhaseNow = FixturePhaseNow::new(
                context,
                ActiveAwakeNs::new(5 * SECOND),
                MonotonicNs::new(9 * SECOND),
            );
            let mut retired: FixturePhaseRetirement<'_> =
                first_delivery(lab, first, example, limits, now)?;
            let old: FixtureRateSettlement = *retired.event();
            assert!(matches!(
                retired.resume(now, FixturePhaseResidualPermission::Deny),
                Err(FixturePhaseError::ResidualPermission)
            ));
            let resumed: FixturePhasePlanOwner<'_, '_> =
                checked(retired.resume(now, FixturePhaseResidualPermission::Allow))?;
            let FixturePhaseSettlement::OuterRejected {
                owner: mut core,
                error,
            } = resumed.settle(
                old,
                Some(checked(FixturePhaseBaseline::new(BASELINE))?),
                now,
            )
            else {
                return Err(TestError::Execution);
            };
            assert_eq!(error, FixturePhaseError::NoOutstandingOperation);
            assert!(matches!(
                core.issue(now, FixturePhaseResidualPermission::Deny),
                Err(FixturePhaseError::ResidualPermission)
            ));
            assert!(core.proposal().is_none());
            assert_eq!(core.cursor().next_ordinal(), Some(label(2)?));
            let proposal: FixturePhaseProposal<'_> =
                checked(core.issue(now, FixturePhaseResidualPermission::Allow))?;
            assert_eq!(proposal.ordinal(), label(2)?);
            assert_eq!(
                proposal.requested_active_duration().nanoseconds(),
                4 * SECOND
            );
            assert_eq!(
                proposal.transient_rate(),
                f64::from(example.sign) * 3.0 / 128.0
            );
            let (request, interval): (ClockOperation, RateInterval) =
                issued_request(&proposal, context, now)?;
            assert_eq!(interval.active().endpoints_ns(), (5 * SECOND, 9 * SECOND));
            assert_eq!(
                interval.monotonic().endpoints_ns(),
                (9 * SECOND, 20 * SECOND)
            );
            assert_eq!(interval.aggregate(), example.second_rate);
            assert_eq!(interval.baseline(), BASELINE);
            assert_eq!(request.change(), ClockChange::Rate(interval));
            assert_eq!(request.id().value(), 2);
            action(
                lab,
                Pending {
                    core,
                    request,
                    context,
                    previous: Some(previous),
                },
            )
        },
    )
}

/// Check every byte under the original file lock without printing the file.
/// # Errors
/// Propagate a failed snapshot or report changed durable state.
fn require_unchanged(
    locked: &LockedFileBytes,
    original: &[u8; FILE_BYTES],
) -> Result<(), TestError> {
    if &checked(locked.read())? != original {
        return Err(TestError::Recovery);
    }
    Ok(())
}

/// Rebuild two owners from the same bytes before settling Core. An exact
/// terminal request can only replay, even on a backend armed to move.
/// # Errors
/// Propagate malformed terms, failed reopen, changed bytes or trace disagreement.
/// # Panics
/// Panic on any backend attempt, wrong replay, charge or authority.
fn replay_terminal(
    lab: &Lab,
    pending: &Pending<'_, '_>,
    example: Example,
    expected: KnownOutcome,
    stored: &[u8; FILE_BYTES],
) -> Result<Journal, TestError> {
    let actual: RateInterval = second_actual(example)?;
    let movement: Option<RateInterval> =
        matches!(expected, KnownOutcome::Rate(_)).then_some(actual);
    let reopen = || -> Result<Journal, TestError> {
        let file: LabFile = LabFile::recover(&lab.journal())?;
        let locked: LockedFileBytes = file.observe_bytes();
        let (mut journal, calls): (Journal, AttemptCount) =
            monitored(lab, file, current_guard()?, BackendPlan::Rate(actual))?;
        assert_eq!(journal.status().fence(), None);
        assert_eq!(
            journal.execute(pending.request),
            Ok(Execution::Replayed(expected))
        );
        assert_status(journal.status(), example.total_charge, 2, 4);
        history(lab, &journal, pending, example, movement)?;
        require_unchanged(&locked, stored)?;
        assert_eq!(calls.get(), 0);
        Ok(journal)
    };
    drop(reopen()?);
    reopen()
}

/// Settle only the exact second result. Keep the interval, chart and clocks
/// fixed while challenging the operation identity directly at Core.
/// # Errors
/// Propagate unexpected settlement, cursor, chart and setup failures.
/// # Panics
/// Panic on incorrect identity checks, phase, displacement or chronology.
fn settle_known(
    lab: &Lab,
    journal: &Journal,
    pending: Pending<'_, '_>,
    example: Example,
) -> Result<(), TestError> {
    let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
        pending.feedback(lab, journal)?;
    assert!(matches!(event, FixtureRateSettlement::Cancelled(_)));
    let now: FixturePhaseNow = FixturePhaseNow::new(
        pending.context,
        ActiveAwakeNs::new(6 * SECOND),
        MonotonicNs::new(11 * SECOND),
    );
    let wrong: FixtureSettledRateInterval = checked(FixtureSettledRateInterval::new(
        pending.context,
        label(1)?,
        checked(FixtureRateSpan::new(
            (ActiveAwakeNs::new(5 * SECOND), now.active()),
            (MonotonicNs::new(9 * SECOND), now.monotonic()),
        ))?,
        example.second_rate,
        checked(FixtureChartFrames::new(
            label(31)?,
            label(37)?,
            label(43)?,
            label(47)?,
        ))?,
        pending.core.chart().domain(),
    ))?;
    let FixturePhaseSettlement::OuterRejected { owner, error } =
        pending
            .core
            .settle(FixtureRateSettlement::Cancelled(wrong), baseline, now)
    else {
        return Err(TestError::Execution);
    };
    assert_eq!(
        error,
        FixturePhaseError::Delivery {
            source: FixtureRateDeliveryError::OrdinalMismatch
        }
    );
    assert_eq!(owner.cursor().next_ordinal(), Some(label(2)?));
    assert_eq!(
        owner.remaining_phase_seconds(),
        Some(f64::from(example.sign) * 3.0 / 32.0)
    );
    let FixturePhaseSettlement::Known(mut retired) = owner.settle(event, baseline, now) else {
        return Err(TestError::Execution);
    };
    let chart: &FixtureAffineChart = checked(retired.replacement())?;
    assert_eq!(
        chart.frames(),
        checked(FixtureChartFrames::new(
            label(17)?,
            label(23)?,
            label(43)?,
            label(47)?
        ))?
    );
    assert_eq!(chart.phase_at_reference_seconds(), example.movement);
    assert_eq!(chart.rate_seconds_per_second(), 0.0);
    assert_eq!(retired.debt_error(), None);
    assert_eq!(
        retired.remaining_phase_seconds(),
        Some(f64::from(example.sign) * 9.0 / 128.0)
    );
    assert!(matches!(
        retired.resume(now, FixturePhaseResidualPermission::Deny),
        Err(FixturePhaseError::ResidualPermission)
    ));
    let cursor: &FixtureRateSettlementCursor = retired.cursor().ok_or(TestError::Execution)?;
    assert_eq!(cursor.next_ordinal(), Some(label(3)?));
    assert_eq!(cursor.last_active_end(), Some(now.active()));
    assert_eq!(cursor.last_monotonic_end(), Some(now.monotonic()));
    Ok(())
}

/// Reserve only within the original durable cap. Reopening after the second
/// lost acknowledgement must make identical execution a historical read.
/// # Errors
/// Propagate setup, observation, reopen, feedback and cleanup failures.
/// # Panics
/// Panic on a charge, identity, replay, displacement or debt mismatch.
#[test]
fn two_partial_rates_recover_with_one_exact_gross_budget() -> Result<(), TestError> {
    for example in [POSITIVE, NEGATIVE] {
        for cap in [example.total_charge - 1, example.total_charge] {
            with_second(
                example,
                cap,
                3,
                |lab: &Lab, pending: Pending<'_, '_>| -> Result<(), TestError> {
                    let actual: RateInterval = second_actual(example)?;
                    let file: LabFile =
                        LabFile::recover(&lab.journal())?.with_fault(WriteFault::UncertainOutcome);
                    let locked: LockedFileBytes = file.observe_bytes();
                    let (mut live, calls): (Journal, AttemptCount) =
                        monitored(lab, file, current_guard()?, BackendPlan::Rate(actual))?;
                    let before: [u8; FILE_BYTES] = checked(locked.read())?;
                    let request: ClockOperation = pending.request;
                    let ClockChange::Rate(terms) = request.change() else {
                        return Err(TestError::Execution);
                    };
                    let reused: ClockOperation = checked(ClockOperation::rate(
                        checked(OperationId::new(1))?,
                        request.expected_guard(),
                        terms,
                    ))?;
                    assert_eq!(live.execute(reused), Err(OperationError::IdentityConflict));
                    assert_eq!(calls.get(), 0);
                    require_unchanged(&locked, &before)?;
                    if cap < example.total_charge {
                        assert_eq!(live.execute(request), Err(OperationError::ChargeLimit));
                        assert_eq!(calls.get(), 0);
                        assert_eq!(live.replay(request), Ok(None));
                        require_unchanged(&locked, &before)?;
                        assert_status(live.status(), example.first_charge, 1, 2);
                        assert!(matches!(
                            pending.feedback(lab, &live),
                            Err(TestError::Recovery)
                        ));
                        return history(lab, &live, &pending, example, None);
                    }
                    assert_eq!(live.execute(request), Err(OperationError::OutcomeUncertain));
                    assert_eq!(calls.get(), 1);
                    assert_eq!(live.status().fence(), Some(FenceReason::OutcomeUncertain));
                    assert!(matches!(
                        pending.feedback(lab, &live),
                        Err(TestError::Recovery)
                    ));
                    let stored: [u8; FILE_BYTES] = checked(locked.read())?;
                    if stored == before {
                        return Err(TestError::Execution);
                    }
                    drop(live);
                    let expected: KnownOutcome =
                        KnownOutcome::Rate(checked(RateDelivery::new(request, actual))?);
                    let journal: Journal =
                        replay_terminal(lab, &pending, example, expected, &stored)?;
                    settle_known(lab, &journal, pending, example)
                },
            )?;
        }
    }
    Ok(())
}

/// A stale guard leaves no second reservation. A later change consumes the
/// second ordinal and charge, but cannot erase the original debt or endpoints.
/// # Errors
/// Propagate unexpected storage, replay or settlement failures.
/// # Panics
/// Panic on a changed reservation, false movement or authorization.
#[test]
fn guard_loss_before_and_after_reserving_the_residual() -> Result<(), TestError> {
    for (plan, reason) in [
        (BackendPlan::GuardChanges, NoEffectReason::GuardChanged),
        (
            BackendPlan::AuthorityLost,
            NoEffectReason::AuthorityUnavailable,
        ),
    ] {
        with_second(
            NEGATIVE,
            NEGATIVE.total_charge,
            3,
            |lab: &Lab, pending: Pending<'_, '_>| -> Result<(), TestError> {
                let file: LabFile = LabFile::recover(&lab.journal())?;
                let locked: LockedFileBytes = file.observe_bytes();
                let changed: CurrentGuard = checked(CurrentGuard::new(installation()?, 7, 12, 13))?;
                let (mut stale, stale_calls): (Journal, AttemptCount) = monitored(
                    lab,
                    file,
                    changed,
                    BackendPlan::Rate(second_actual(NEGATIVE)?),
                )?;
                let before: [u8; FILE_BYTES] = checked(locked.read())?;
                assert_eq!(
                    stale.execute(pending.request),
                    Err(OperationError::GuardChanged)
                );
                assert_eq!(stale.replay(pending.request), Ok(None));
                assert_status(stale.status(), NEGATIVE.first_charge, 1, 2);
                require_unchanged(&locked, &before)?;
                history(lab, &stale, &pending, NEGATIVE, None)?;
                assert_eq!(stale_calls.get(), 0);
                drop(stale);

                let fresh: LabFile = LabFile::recover(&lab.journal())?;
                let snapshot: LockedFileBytes = fresh.observe_bytes();
                let (mut live, calls): (Journal, AttemptCount) =
                    monitored(lab, fresh, current_guard()?, plan)?;
                let refusal: KnownOutcome = KnownOutcome::NoEffect(reason);
                assert_eq!(
                    live.execute(pending.request),
                    Ok(Execution::Committed(refusal))
                );
                assert_eq!(calls.get(), 0);
                let stored: [u8; FILE_BYTES] = checked(snapshot.read())?;
                drop(live);
                let journal: Journal = replay_terminal(lab, &pending, NEGATIVE, refusal, &stored)?;
                let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
                    pending.feedback(lab, &journal)?;
                assert!(matches!(
                    event,
                    FixtureRateSettlement::ProvenNoEffect { .. }
                ));
                assert!(baseline.is_none());
                let now: FixturePhaseNow = pending.core.current_time();
                let FixturePhaseSettlement::ProvenNoEffect(mut resumed) =
                    pending.core.settle(event, baseline, now)
                else {
                    return Err(TestError::Execution);
                };
                assert_eq!(resumed.remaining_phase_seconds(), Some(-3.0 / 32.0));
                assert_eq!(resumed.chart().phase_at_reference_seconds(), -12.0 / 512.0);
                assert_eq!(resumed.cursor().next_ordinal(), Some(label(3)?));
                assert_eq!(resumed.cursor().last_active_end(), Some(now.active()));
                assert_eq!(resumed.cursor().last_monotonic_end(), Some(now.monotonic()));
                assert!(matches!(
                    resumed.issue(now, FixturePhaseResidualPermission::Deny),
                    Err(FixturePhaseError::ResidualPermission)
                ));
                Ok(())
            },
        )?;
    }
    Ok(())
}

/// Build a baseline-only successor at both actual ends. Its one active
/// second costs 19,532 ticks against 390,625 ticks still available.
/// # Errors
/// Return interval, identity or current-guard construction failure.
fn funded_successor() -> Result<(ClockOperation, RateInterval), TestError> {
    let next: RateInterval = checked(RateInterval::new(
        checked(ActiveRateSpan::new(6 * SECOND, 7 * SECOND))?,
        checked(MonotonicRateSpan::new(11 * SECOND, 12 * SECOND))?,
        BASELINE,
        BASELINE,
    ))?;
    let third: ClockOperation = checked(ClockOperation::rate(
        checked(OperationId::new(3))?,
        current_guard()?,
        next,
    ))?;
    Ok((third, next))
}

/// Challenge the fence twice with a fresh, funded and nonoverlapping operation.
/// A reservation with no movement even leaves space for another trace row.
/// # Errors
/// Propagate setup, reopen, changed bytes, observation and settlement failures.
/// # Panics
/// Panic on any unfenced effect, invented delivery or wrong cursor.
fn verify_unresolved(
    lab: &Lab,
    pending: Pending<'_, '_>,
    movement: Option<RateInterval>,
    stored: &[u8; FILE_BYTES],
) -> Result<(), TestError> {
    let (third, next): (ClockOperation, RateInterval) = funded_successor()?;
    let reopen = || -> Result<Journal, TestError> {
        let reopened: LabFile = LabFile::recover(&lab.journal())?;
        let locked: LockedFileBytes = reopened.observe_bytes();
        let (mut journal, calls): (Journal, AttemptCount) =
            monitored(lab, reopened, current_guard()?, BackendPlan::Rate(next))?;
        assert_eq!(
            journal.status().fence(),
            Some(FenceReason::UnresolvedReservation)
        );
        assert_eq!(
            journal.execute(pending.request),
            Err(OperationError::UnknownOutcome)
        );
        assert_eq!(
            journal.execute(third),
            Err(OperationError::Fenced(FenceReason::UnresolvedReservation))
        );
        assert_status(journal.status(), POSITIVE.total_charge, 2, 3);
        require_unchanged(&locked, stored)?;
        history(lab, &journal, &pending, POSITIVE, movement)?;
        assert_eq!(calls.get(), 0);
        Ok(journal)
    };
    drop(reopen()?);
    let journal: Journal = reopen()?;
    let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
        pending.feedback(lab, &journal)?;
    assert!(matches!(event, FixtureRateSettlement::Unknown { .. }));
    assert!(baseline.is_none());
    let now: FixturePhaseNow = FixturePhaseNow::new(
        pending.context,
        ActiveAwakeNs::new(6 * SECOND),
        MonotonicNs::new(11 * SECOND),
    );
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

/// The recovered reservation alone cannot tell if the second effect occurred.
/// Neither the requested terms nor the trace can settle the original owner.
/// # Errors
/// Propagate ownership, delivery, observation and cleanup failures.
/// # Panics
/// Panic on a wrong execution cut or recovery decision.
#[test]
fn missing_residual_outcome_preserves_the_first_delivery_and_fences_both_owners()
-> Result<(), TestError> {
    for (fault, error) in [
        (
            WriteFault::UncertainReservation,
            OperationError::ReservationUncertain,
        ),
        (WriteFault::AbsentOutcome, OperationError::OutcomeUncertain),
    ] {
        with_second(
            POSITIVE,
            2_812_500,
            3,
            |lab: &Lab, pending: Pending<'_, '_>| -> Result<(), TestError> {
                let actual: RateInterval = second_actual(POSITIVE)?;
                let file: LabFile = LabFile::recover(&lab.journal())?.with_fault(fault);
                let locked: LockedFileBytes = file.observe_bytes();
                let (mut live, calls): (Journal, AttemptCount) =
                    monitored(lab, file, current_guard()?, BackendPlan::Rate(actual))?;
                assert_eq!(live.execute(pending.request), Err(error));
                assert_eq!(calls.get(), u8::from(fault == WriteFault::AbsentOutcome));
                assert!(matches!(
                    pending.feedback(lab, &live),
                    Err(TestError::Recovery)
                ));
                let stored: [u8; FILE_BYTES] = checked(locked.read())?;
                drop(live);
                let movement: Option<RateInterval> =
                    (fault == WriteFault::AbsentOutcome).then_some(actual);
                verify_unresolved(lab, pending, movement, &stored)
            },
        )?;
    }
    Ok(())
}
