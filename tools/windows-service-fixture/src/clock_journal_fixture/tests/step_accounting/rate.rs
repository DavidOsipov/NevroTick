// SPDX-License-Identifier: GPL-2.0-only
//! Recover a simulated rate by its exact issued operation. The original Core
//! owner survives the lost reply. The ledger supplies the result, while a
//! separate lab trace can disprove a claimed effect but cannot supply one.

use super::super::super::support::{check_rate_history, check_rate_trace, current_guard};
use super::{
    ActiveAwakeNs, BackendPlan, ClockOperation, Execution, FenceReason, FixtureAffineChart,
    FixtureChartFrames, FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow,
    FixturePhasePlanOwner, FixturePhaseResidualPermission, FixtureRateClockContext,
    FixtureRateCursorStatus, FixtureRateSettlement, FixtureRateSettlementCursor, FixtureRateSpan,
    FixtureSettledRateInterval, JournalHeader, JournalLimits, JournalOwner, KnownOutcome, Lab,
    LabFile, MonotonicNs, NoEffectReason, OperationError, SECOND, SimulatedBackend, TestError,
    WriteFault, assert_status, checked, finish, installation, label, observed_effects, owner,
    with_reference,
};
use std::num::NonZeroU64;
use time_core::{
    FixturePhaseProposal, FixturePhaseRetirement, FixturePhaseRetirementReason,
    FixturePhaseSettlement,
};
use windows_platform::clock_journal::{
    ActiveRateSpan, ClockChange, CurrentAuthority, MonotonicRateSpan, OperationId, RateDelivery,
    RateInterval,
};

mod residual;

/// Stable contribution to the aggregate, in seconds per active second.
const BASELINE: f64 = 1.0 / 512.0;

/// The only pending Core owner, with the immutable binding retained even when
/// retirement hides its proposal. No durable record reconstructs this owner.
struct Pending<'producer, 'chart> {
    /// Holds exclusive access to the original combination state.
    core: FixturePhasePlanOwner<'producer, 'chart>,
    /// Captured from the issued terms, including both clock bounds and rates.
    request: ClockOperation,
    /// This lab has a fixed pair of clock origins per clock epoch.
    context: FixtureRateClockContext,
    /// Prior measured operation. An unattempted gap has a separate identity.
    previous: Option<ClockOperation>,
}

/// Bind the actual issued ordinal, time bounds and aggregate to one lab request.
/// This fixture uses the same fixed baseline and clock origins across all issues.
/// # Errors
/// Reject unrepresentable intervals, identities or an unexpected clock context.
fn issued_request(
    proposal: &FixturePhaseProposal<'_>,
    context: FixtureRateClockContext,
    now: FixturePhaseNow,
) -> Result<(ClockOperation, RateInterval), TestError> {
    let interval: RateInterval = checked(RateInterval::new(
        checked(ActiveRateSpan::new(
            now.active().nanoseconds(),
            proposal.requested_active_deadline().nanoseconds(),
        ))?,
        checked(MonotonicRateSpan::new(
            now.monotonic().nanoseconds(),
            proposal.monotonic_deadline().nanoseconds(),
        ))?,
        proposal.aggregate_rate(),
        BASELINE,
    ))?;
    let request: ClockOperation = checked(ClockOperation::rate(
        checked(OperationId::new(proposal.ordinal().get()))?,
        current_guard()?,
        interval,
    ))?;
    if context
        != FixtureRateClockContext::new(
            label(101)?,
            label(103)?,
            label(request.expected_guard().clock_epoch())?,
        )
    {
        return Err(TestError::Construction);
    }
    Ok((request, interval))
}

/// Issue through the same reference producer as the step tests. Exercise the
/// supplied journey under this owner and release all handles before cleanup.
/// # Errors
/// Propagate preparation, request, action and lab ownership failures.
/// # Panics
/// Panic on an incorrect signed proposal, deadline, context or operation.
fn with_rate(
    sign: i8,
    action: impl for<'p, 'c> FnOnce(&Lab, Pending<'p, 'c>) -> Result<(), TestError>,
) -> Result<(), TestError> {
    let lab: Lab = Lab::new()?;
    let baseline: FixturePhaseBaseline = checked(FixturePhaseBaseline::new(BASELINE))?;
    with_reference(
        sign,
        ActiveAwakeNs::new(SECOND),
        baseline,
        |mut core: FixturePhasePlanOwner<'_, '_>,
         context: FixtureRateClockContext,
         now: FixturePhaseNow|
         -> Result<(), TestError> {
            let proposal: FixturePhaseProposal<'_> =
                checked(core.issue(now, FixturePhaseResidualPermission::Deny))?;
            assert_eq!(proposal.ordinal(), NonZeroU64::MIN);
            assert_eq!(proposal.transient_rate(), f64::from(sign) / 64.0);
            assert_eq!(
                proposal.requested_active_duration().nanoseconds(),
                8 * SECOND
            );
            let (request, interval): (ClockOperation, RateInterval) =
                issued_request(&proposal, context, now)?;
            assert_eq!(interval.active().endpoints_ns(), (SECOND, 9 * SECOND));
            assert_eq!(
                interval.monotonic().endpoints_ns(),
                (4 * SECOND, 20 * SECOND)
            );
            assert_eq!(
                interval.aggregate(),
                if sign == 1 { 9.0 / 512.0 } else { -7.0 / 512.0 }
            );
            assert_eq!(interval.baseline(), 1.0 / 512.0);
            assert_eq!(request.change(), ClockChange::Rate(interval));
            assert_eq!(request.id().value(), 1);
            assert_eq!(core.remaining_phase_seconds(), Some(f64::from(sign) / 8.0));
            action(
                &lab,
                Pending {
                    core,
                    request,
                    context,
                    previous: None,
                },
            )
        },
    )?;
    finish(lab)
}

/// Both signed requests must fit once. More than one replay creates no charge.
/// # Errors
/// Propagate invalid limits, identity or header.
fn header() -> Result<JournalHeader, TestError> {
    checked(JournalHeader::new(
        installation()?,
        checked(JournalLimits::new(1_406_250, 2_812_500, 2))?,
    ))
}

/// Simulate movement at a known fraction of the requested transient. Active
/// and elapsed end times are independent of both the request and the reply.
/// # Errors
/// Reject unsupported intervals and rates.
fn observed(
    end: ActiveAwakeNs,
    elapsed_end: MonotonicNs,
    aggregate: f64,
    baseline: f64,
) -> Result<RateInterval, TestError> {
    checked(RateInterval::new(
        checked(ActiveRateSpan::new(SECOND, end.nanoseconds()))?,
        checked(MonotonicRateSpan::new(
            4 * SECOND,
            elapsed_end.nanoseconds(),
        ))?,
        aggregate,
        baseline,
    ))
}

impl Pending<'_, '_> {
    /// Read an exact historical match without reissuing. Reconstruct only the
    /// event bound to this pending instance. The independent trace is a test
    /// assertion before claiming known movement. It never supplies feedback.
    /// # Errors
    /// Refuse absence, conflict, nonterminal live errors, mismatched evidence
    /// or an unrepresentable event. Only a recovered unresolved reservation
    /// emits Unknown. No read advances the Core cursor.
    fn feedback<B: CurrentAuthority>(
        &self,
        lab: &Lab,
        journal: &JournalOwner<LabFile, B>,
    ) -> Result<(FixtureRateSettlement, Option<FixturePhaseBaseline>), TestError> {
        self.feedback_after(lab, journal, None)
    }

    /// Accept a gap only for the exact, charged second reservation that the
    /// original owner proved unattempted. It contributes no delivery or frame.
    /// # Errors
    /// Apply the normal feedback checks and reject a missing or mismatched prefix.
    /// # Panics
    /// Panic on a disagreement with the independent movement trace.
    fn feedback_after<B: CurrentAuthority>(
        &self,
        lab: &Lab,
        journal: &JournalOwner<LabFile, B>,
        skipped: Option<ClockOperation>,
    ) -> Result<(FixtureRateSettlement, Option<FixturePhaseBaseline>), TestError> {
        let ordinal: NonZeroU64 = label(self.request.id().value())?;
        let context: FixtureRateClockContext = self.context;
        let previous: Option<(OperationId, RateInterval)> = match self.previous {
            Some(first) if first.id().value() == 1 => {
                match (ordinal.get(), skipped) {
                    (2, None) => {}
                    (3, Some(second))
                        if second.id().value() == 2
                            && second.change() == self.request.change()
                            && second.expected_guard() == self.request.expected_guard()
                            && journal.replay(second)
                                == Ok(Some(Execution::Replayed(KnownOutcome::NoEffect(
                                    NoEffectReason::ReservationNotAcknowledged,
                                )))) => {}
                    _ => return Err(TestError::Recovery),
                }
                let Ok(Some(Execution::Replayed(KnownOutcome::Rate(delivered)))) =
                    journal.replay(first)
                else {
                    return Err(TestError::Recovery);
                };
                Some((first.id(), checked(delivered.achieved_for(first))?))
            }
            None if ordinal == NonZeroU64::MIN && skipped.is_none() => None,
            _ => return Err(TestError::Recovery),
        };
        let report: RateDelivery = match journal.replay(self.request) {
            Ok(Some(Execution::Replayed(KnownOutcome::Rate(delivered)))) => delivered,
            Ok(Some(Execution::Replayed(KnownOutcome::NoEffect(_)))) => {
                check_rate_history(&lab.trace(), previous.as_slice())?;
                return Ok((
                    FixtureRateSettlement::ProvenNoEffect { context, ordinal },
                    None,
                ));
            }
            Err(OperationError::UnknownOutcome)
                if journal.status().fence() == Some(FenceReason::UnresolvedReservation) =>
            {
                return Ok((FixtureRateSettlement::Unknown { context, ordinal }, None));
            }
            _ => return Err(TestError::Recovery),
        };
        let actual: RateInterval = checked(report.achieved_for(self.request))?;
        let (target, generation): (u64, u64) = if let Some(first) = previous {
            check_rate_history(&lab.trace(), &[first, (self.request.id(), actual)])?;
            (43, 47)
        } else {
            check_rate_trace(&lab.trace(), self.request.id(), actual)?;
            (31, 37)
        };
        rate_feedback(
            self.core.chart(),
            context,
            ordinal,
            actual,
            report.completed(),
            (target, generation),
        )
    }
}

/// Project one identity-checked journal delivery into the issuing Core chart.
/// Its observed interval supplies movement. The caller checks the lab trace separately.
/// # Errors
/// Reject unsupported spans, frame labels, rate or observed baseline.
fn rate_feedback(
    chart: &FixtureAffineChart,
    context: FixtureRateClockContext,
    ordinal: NonZeroU64,
    actual: RateInterval,
    completed: bool,
    (target, generation): (u64, u64),
) -> Result<(FixtureRateSettlement, Option<FixturePhaseBaseline>), TestError> {
    let (a0, a1): (u64, u64) = actual.active().endpoints_ns();
    let (m0, m1): (u64, u64) = actual.monotonic().endpoints_ns();
    let frames: FixtureChartFrames = chart.frames();
    let interval: FixtureSettledRateInterval = checked(FixtureSettledRateInterval::new(
        context,
        ordinal,
        checked(FixtureRateSpan::new(
            (ActiveAwakeNs::new(a0), ActiveAwakeNs::new(a1)),
            (MonotonicNs::new(m0), MonotonicNs::new(m1)),
        ))?,
        actual.aggregate(),
        checked(FixtureChartFrames::new(
            frames.target_frame(),
            frames.target_generation(),
            label(target)?,
            label(generation)?,
        ))?,
        chart.domain(),
    ))?;
    let event: FixtureRateSettlement = if completed {
        FixtureRateSettlement::Completed(interval)
    } else {
        FixtureRateSettlement::Cancelled(interval)
    };
    Ok((
        event,
        Some(checked(FixturePhaseBaseline::new(actual.baseline()))?),
    ))
}

/// Independently authored expectations. Elapsed end is the same for both
/// cancellations. Full active delivery reaches its exclusive renewal bound.
#[derive(Clone, Copy)]
enum History {
    /// One second at the observed rate.
    Short,
    /// Three active seconds across the same five elapsed seconds.
    Long,
    /// The entire eight seconds at the lower observed rate.
    Completed,
    /// Receive the same early cancellation at the monotonic deadline.
    Late,
    /// Lose current authority while waiting for the original terminal result.
    Stopped,
    /// A different stable contribution invalidates debt decomposition.
    ChangedBaseline,
}

/// Drive the one effect to an unacknowledged result and recover the file.
/// Each call uses a new lab. No live retry is possible across the cut.
/// # Errors
/// Propagate access, settlement, cleanup or observation failure.
/// # Panics
/// Panic on a feedback leak, wrong charge, movement or lost fence.
fn lose_reply(
    lab: &Lab,
    pending: &mut Pending<'_, '_>,
    actual: RateInterval,
    charge: u64,
    limits: JournalHeader,
    retirement: Option<FixturePhaseRetirementReason>,
    fault: WriteFault,
) -> Result<JournalOwner<LabFile, SimulatedBackend>, TestError> {
    let request: ClockOperation = pending.request;
    let mut live: JournalOwner<LabFile, SimulatedBackend> = owner(
        LabFile::create_new(&lab.journal(), limits)?.with_fault(fault),
        &lab.trace(),
        BackendPlan::Rate(actual),
    )?;
    assert!(matches!(
        pending.feedback(lab, &live),
        Err(TestError::Recovery)
    ));
    assert_status(live.status(), 0, 0, 0);
    assert_eq!(live.execute(request), Err(OperationError::OutcomeUncertain));
    assert_eq!(live.status().fence(), Some(FenceReason::OutcomeUncertain));
    assert_status(live.status(), charge, 1, 2);
    check_rate_trace(&lab.trace(), request.id(), actual)?;
    assert!(matches!(
        pending.feedback(lab, &live),
        Err(TestError::Recovery)
    ));
    drop(live);
    if let Some(reason) = retirement {
        pending.core.retire(reason);
        assert!(pending.core.proposal().is_none());
    }
    owner(
        LabFile::recover(&lab.journal())?,
        &lab.trace(),
        BackendPlan::Reject,
    )
}

/// Relinquish the first recovered owner and use an independent second one.
/// Repeating the old ID may only read history. Compare an unresolved fence
/// against a distinct, otherwise fresh operation too.
/// # Errors
/// Propagate setup, storage and observation failure.
/// # Panics
/// Panic on any changed charge, status, permitted action or movement.
fn verify_reopen(
    lab: &Lab,
    previous: JournalOwner<LabFile, SimulatedBackend>,
    request: ClockOperation,
    expected: Option<KnownOutcome>,
    actual: Option<RateInterval>,
    charge: u64,
) -> Result<(), TestError> {
    drop(previous);
    let file: LabFile = LabFile::recover(&lab.journal())?;
    if let Some(outcome) = expected {
        let plan: BackendPlan = actual.map_or(BackendPlan::Stable, BackendPlan::Rate);
        let mut journal: JournalOwner<LabFile, SimulatedBackend> = owner(file, &lab.trace(), plan)?;
        assert_eq!(
            journal.replay(request),
            Ok(Some(Execution::Replayed(outcome)))
        );
        assert_eq!(journal.execute(request), Ok(Execution::Replayed(outcome)));
        assert_status(journal.status(), charge, 1, 2);
        assert_eq!(journal.status().fence(), None);
    } else {
        // Arm the fresh effect itself so stale backend readings cannot mask
        // a missing fence in the independent trace.
        let interval: RateInterval = checked(RateInterval::new(
            checked(ActiveRateSpan::new(10 * SECOND, 11 * SECOND))?,
            checked(MonotonicRateSpan::new(21 * SECOND, 23 * SECOND))?,
            1.0 / 512.0,
            0.0,
        ))?;
        let fresh: ClockOperation = checked(ClockOperation::rate(
            checked(OperationId::new(2))?,
            current_guard()?,
            interval,
        ))?;
        let mut journal: JournalOwner<LabFile, SimulatedBackend> =
            owner(file, &lab.trace(), BackendPlan::Rate(interval))?;
        assert_eq!(journal.replay(request), Err(OperationError::UnknownOutcome));
        assert_eq!(
            journal.execute(request),
            Err(OperationError::UnknownOutcome)
        );
        assert_eq!(journal.replay(fresh), Ok(None));
        assert_eq!(
            journal.execute(fresh),
            Err(OperationError::Fenced(FenceReason::UnresolvedReservation))
        );
        assert_eq!(
            journal.status().fence(),
            Some(FenceReason::UnresolvedReservation)
        );
        assert_status(journal.status(), charge, 1, 1);
    }
    if let Some(observed) = actual {
        check_rate_trace(&lab.trace(), request.id(), observed)?;
    } else {
        assert_eq!(observed_effects(&lab.trace())?, []);
    }
    Ok(())
}

/// Observe durable movement with a lost reply and only then supply feedback.
/// # Errors
/// Propagate issuance, file, replay, observation and settlement failures.
/// # Panics
/// Panic on an incorrect charge, amount, cursor, feedback or renewed grant.
fn known(sign: i8, case: History) -> Result<(), TestError> {
    let (aggregate, charge): (f64, u64) = if sign == 1 {
        (5.0 / 512.0, 1_406_250)
    } else {
        (-3.0 / 512.0, 1_093_750)
    };
    let (active_end, monotonic_end, movement, residual): (u64, u64, f64, f64) = match case {
        History::Completed => (
            9,
            12,
            if sign == 1 {
                40.0 / 512.0
            } else {
                -24.0 / 512.0
            },
            f64::from(sign) / 16.0,
        ),
        History::Long => (
            4,
            9,
            if sign == 1 {
                15.0 / 512.0
            } else {
                -9.0 / 512.0
            },
            f64::from(sign) * 13.0 / 128.0,
        ),
        History::Short | History::Late | History::Stopped | History::ChangedBaseline => {
            (2, 9, aggregate, f64::from(sign) * 15.0 / 128.0)
        }
    };
    let active: ActiveAwakeNs = ActiveAwakeNs::new(active_end * SECOND);
    let elapsed: MonotonicNs = MonotonicNs::new(monotonic_end * SECOND);
    let stable: f64 = if matches!(case, History::ChangedBaseline) {
        0.0
    } else {
        BASELINE
    };
    let actual: RateInterval = observed(active, elapsed, aggregate, stable)?;
    with_rate(
        sign,
        |lab: &Lab, mut pending: Pending<'_, '_>| -> Result<(), TestError> {
            let request: ClockOperation = pending.request;
            let expected: KnownOutcome =
                KnownOutcome::Rate(checked(RateDelivery::new(request, actual))?);
            let expected_replay: Result<Option<Execution>, OperationError> =
                Ok(Some(Execution::Replayed(expected)));
            let reopened: JournalOwner<LabFile, SimulatedBackend> = lose_reply(
                lab,
                &mut pending,
                actual,
                charge,
                header()?,
                matches!(case, History::Stopped).then_some(FixturePhaseRetirementReason::Stop),
                WriteFault::UncertainOutcome,
            )?;
            assert_eq!(reopened.replay(request), expected_replay);
            assert_eq!(reopened.status().fence(), None);
            let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
                pending.feedback(lab, &reopened)?;
            if matches!(case, History::Completed) {
                assert!(matches!(event, FixtureRateSettlement::Completed(_)));
            } else {
                assert!(matches!(event, FixtureRateSettlement::Cancelled(_)));
            }
            let received: MonotonicNs = if matches!(case, History::Late) {
                MonotonicNs::new(20 * SECOND)
            } else {
                elapsed
            };
            let now: FixturePhaseNow = FixturePhaseNow::new(pending.context, active, received);
            let FixturePhaseSettlement::Known(mut retired) =
                pending.core.settle(event, baseline, now)
            else {
                return Err(TestError::Execution);
            };
            let chart: &FixtureAffineChart = checked(retired.replacement())?;
            assert_eq!(chart.phase_at_reference_seconds(), movement);
            assert_eq!(chart.rate_seconds_per_second(), 0.0);
            assert_eq!(chart.frames().target_frame(), label(31)?);
            assert_eq!(chart.frames().target_generation(), label(37)?);
            let cursor: &FixtureRateSettlementCursor =
                retired.cursor().ok_or(TestError::Execution)?;
            assert_eq!(cursor.next_ordinal(), Some(label(2)?));
            assert_eq!(cursor.last_active_end(), Some(active));
            assert_eq!(cursor.last_monotonic_end(), Some(elapsed));
            check_continuation(&mut retired, case, now, residual)?;
            assert_eq!(reopened.replay(request), expected_replay);
            assert_status(reopened.status(), charge, 1, 2);
            verify_reopen(lab, reopened, request, Some(expected), Some(actual), charge)
        },
    )
}

/// The old command may change history after expiry or Stop. Only an eligible
/// continuation may take the remaining debt, and cannot consume that event again.
/// # Errors
/// Propagate lost retirement, unexpected settlement or bad labels.
/// # Panics
/// Panic on incorrect debt, refusal, duplicated movement or cursor change.
fn check_continuation(
    retired: &mut FixturePhaseRetirement<'_>,
    case: History,
    now: FixturePhaseNow,
    residual: f64,
) -> Result<(), TestError> {
    let expected: Option<FixturePhaseError> = match case {
        History::Completed | History::Late => Some(FixturePhaseError::Expired),
        History::ChangedBaseline => Some(FixturePhaseError::BaselineChanged),
        History::Short | History::Long | History::Stopped => None,
    };
    assert_eq!(retired.debt_error(), expected.as_ref());
    assert_eq!(
        retired.remaining_phase_seconds(),
        if matches!(case, History::ChangedBaseline) {
            None
        } else {
            Some(residual)
        }
    );
    assert_eq!(
        retired.active_deadline(),
        Some(ActiveAwakeNs::new(9 * SECOND))
    );
    assert_eq!(
        retired.monotonic_deadline(),
        Some(MonotonicNs::new(20 * SECOND))
    );
    let duplicate: FixtureRateSettlement = *retired.event();
    let result: Result<FixturePhasePlanOwner<'_, '_>, FixturePhaseError> =
        retired.resume(now, FixturePhaseResidualPermission::Allow);
    match case {
        History::Completed | History::Late => {
            assert!(matches!(result, Err(FixturePhaseError::Expired)));
        }
        History::Stopped => assert!(matches!(
            result,
            Err(FixturePhaseError::Retired {
                reason: FixturePhaseRetirementReason::Stop
            })
        )),
        History::ChangedBaseline => assert!(matches!(result, Err(FixturePhaseError::NoReference))),
        History::Short | History::Long => {
            let resumed: FixturePhasePlanOwner<'_, '_> = checked(result)?;
            assert_eq!(resumed.remaining_phase_seconds(), Some(residual));
            let phase: f64 = resumed.chart().phase_at_reference_seconds();
            let FixturePhaseSettlement::OuterRejected { owner, error } = resumed.settle(
                duplicate,
                Some(checked(FixturePhaseBaseline::new(BASELINE))?),
                now,
            ) else {
                return Err(TestError::Execution);
            };
            assert_eq!(error, FixturePhaseError::NoOutstandingOperation);
            assert_eq!(owner.remaining_phase_seconds(), Some(residual));
            assert_eq!(owner.chart().phase_at_reference_seconds(), phase);
            assert_eq!(owner.cursor().next_ordinal(), Some(label(2)?));
        }
    }
    Ok(())
}

/// Identical reported elapsed intervals must not lead to identical movement.
/// # Errors
/// Propagate any signed accounting or lab failure.
#[test]
fn cancelled_delivery_uses_active_time_and_preserves_the_full_charge() -> Result<(), TestError> {
    for sign in [-1_i8, 1] {
        known(sign, History::Short)?;
        known(sign, History::Long)?;
    }
    Ok(())
}

/// Settlement and continuation are independent, including at both exact limits.
/// # Errors
/// Propagate a missed historical amount or wrong disposition.
#[test]
fn completed_expired_or_retired_requests_still_account_for_actual_movement() -> Result<(), TestError>
{
    for case in [
        History::Completed,
        History::Late,
        History::Stopped,
        History::ChangedBaseline,
    ] {
        known(1, case)?;
        known(-1, case)?;
    }
    Ok(())
}

/// Reject a backend acknowledgement after movement, leaving no durable outcome.
/// # Errors
/// Always return an observation failure without another effect.
fn lost_after_effect() -> Result<(), TestError> {
    Err(TestError::Execution)
}

/// A trace cannot convert a stranded reservation into a known movement.
/// # Errors
/// Propagate ownership, recovery, observation and setup failures.
/// # Panics
/// Panic if uncertainty permits reuse, erases debt or refunds the reservation.
#[test]
fn a_lost_rate_outcome_fences_the_journal_and_the_core_cursor() -> Result<(), TestError> {
    with_rate(
        1,
        |lab: &Lab, pending: Pending<'_, '_>| -> Result<(), TestError> {
            let actual: RateInterval = observed(
                ActiveAwakeNs::new(2 * SECOND),
                MonotonicNs::new(9 * SECOND),
                5.0 / 512.0,
                BASELINE,
            )?;
            let backend: SimulatedBackend =
                SimulatedBackend::open(&lab.trace(), current_guard()?, BackendPlan::Rate(actual))?
                    .with_after_effect(lost_after_effect);
            let mut live: JournalOwner<LabFile, SimulatedBackend> =
                checked(JournalOwner::recover(
                    LabFile::create_new(&lab.journal(), header()?)?,
                    backend,
                    installation()?,
                ))?;
            assert_eq!(
                live.execute(pending.request),
                Err(OperationError::EffectUncertain)
            );
            assert_eq!(live.status().fence(), Some(FenceReason::EffectUncertain));
            assert_status(live.status(), 1_406_250, 1, 1);
            drop(live);
            let mut reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
                LabFile::recover(&lab.journal())?,
                &lab.trace(),
                BackendPlan::Rate(actual),
            )?;
            assert_eq!(
                reopened.status().fence(),
                Some(FenceReason::UnresolvedReservation)
            );
            assert_eq!(
                reopened.execute(pending.request),
                Err(OperationError::UnknownOutcome)
            );
            check_rate_trace(&lab.trace(), pending.request.id(), actual)?;
            let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
                pending.feedback(lab, &reopened)?;
            assert!(matches!(event, FixtureRateSettlement::Unknown { .. }));
            assert!(baseline.is_none());
            let now: FixturePhaseNow = FixturePhaseNow::new(
                pending.context,
                ActiveAwakeNs::new(2 * SECOND),
                MonotonicNs::new(10 * SECOND),
            );
            let FixturePhaseSettlement::Unknown(blocked) =
                pending.core.settle(event, baseline, now)
            else {
                return Err(TestError::Execution);
            };
            assert_eq!(
                blocked.cursor().status(),
                FixtureRateCursorStatus::Unresolved
            );
            assert_eq!(blocked.cursor().next_ordinal(), None);
            assert_eq!(blocked.cursor().last_monotonic_end(), None);
            assert_eq!(blocked.cursor().last_active_end(), None);
            assert_eq!(blocked.last_known_phase_seconds(), Some(0.125));
            assert_eq!(
                reopened.execute(pending.request),
                Err(OperationError::UnknownOutcome)
            );
            assert_status(reopened.status(), 1_406_250, 1, 1);
            verify_reopen(
                lab,
                reopened,
                pending.request,
                None,
                Some(actual),
                1_406_250,
            )
        },
    )
}

/// A different valid delivery can be read after losing the original lock.
/// Prove the separate observer catches that disagreement before settlement.
/// # Errors
/// Propagate setup, execution, readback and cleanup failures.
/// # Panics
/// Panic on hidden substitution, lost pending state or a second movement.
#[test]
fn a_different_durable_interval_cannot_satisfy_the_observed_delivery() -> Result<(), TestError> {
    with_rate(
        1,
        |lab: &Lab, mut pending: Pending<'_, '_>| -> Result<(), TestError> {
            let elapsed: MonotonicNs = MonotonicNs::new(9 * SECOND);
            let actual: RateInterval = observed(
                ActiveAwakeNs::new(2 * SECOND),
                elapsed,
                5.0 / 512.0,
                BASELINE,
            )?;
            let substituted: RateInterval = observed(
                ActiveAwakeNs::new(4 * SECOND),
                elapsed,
                5.0 / 512.0,
                BASELINE,
            )?;
            let claim: KnownOutcome =
                KnownOutcome::Rate(checked(RateDelivery::new(pending.request, substituted))?);
            let journal: JournalOwner<LabFile, SimulatedBackend> = lose_reply(
                lab,
                &mut pending,
                actual,
                1_406_250,
                header()?,
                None,
                WriteFault::UncertainOutcomeWithReplacement(claim),
            )?;
            assert_eq!(
                journal.replay(pending.request),
                Ok(Some(Execution::Replayed(claim)))
            );
            assert!(matches!(
                pending.feedback(lab, &journal),
                Err(TestError::Trace)
            ));
            assert!(pending.core.proposal().is_some());
            assert_eq!(pending.core.cursor().next_ordinal(), Some(NonZeroU64::MIN));
            assert_eq!(pending.core.remaining_phase_seconds(), Some(0.125));
            assert_status(journal.status(), 1_406_250, 1, 2);
            check_rate_trace(&lab.trace(), pending.request.id(), actual)
        },
    )
}

/// Report a start one nanosecond late. This is a known refusal and the
/// unspent phase remains available only through an explicit fresh decision.
/// # Errors
/// Propagate setup, I/O or settlement failure.
/// # Panics
/// Panic on a trace, changed chart, charge loss or residual permission bypass.
#[test]
fn declined_start_preserves_the_debt_but_consumes_the_ordinal() -> Result<(), TestError> {
    with_rate(
        -1,
        |lab: &Lab, pending: Pending<'_, '_>| -> Result<(), TestError> {
            let stale: RateInterval = checked(RateInterval::new(
                checked(ActiveRateSpan::new(SECOND + 1, 2 * SECOND))?,
                checked(MonotonicRateSpan::new(4 * SECOND, 9 * SECOND))?,
                -3.0 / 512.0,
                BASELINE,
            ))?;
            let mut live: JournalOwner<LabFile, SimulatedBackend> = owner(
                LabFile::create_new(&lab.journal(), header()?)?,
                &lab.trace(),
                BackendPlan::Rate(stale),
            )?;
            let refusal: KnownOutcome = KnownOutcome::NoEffect(NoEffectReason::BackendRejected);
            assert_eq!(
                live.execute(pending.request),
                Ok(Execution::Committed(refusal))
            );
            drop(live);
            let reopened: JournalOwner<LabFile, SimulatedBackend> = owner(
                LabFile::recover(&lab.journal())?,
                &lab.trace(),
                BackendPlan::Stable,
            )?;
            assert_eq!(
                reopened.replay(pending.request),
                Ok(Some(Execution::Replayed(refusal)))
            );
            let (event, baseline): (FixtureRateSettlement, Option<FixturePhaseBaseline>) =
                pending.feedback(lab, &reopened)?;
            let now: FixturePhaseNow = FixturePhaseNow::new(
                pending.context,
                ActiveAwakeNs::new(SECOND + 1),
                MonotonicNs::new(4 * SECOND + 1),
            );
            let FixturePhaseSettlement::ProvenNoEffect(mut resumed) =
                pending.core.settle(event, baseline, now)
            else {
                return Err(TestError::Execution);
            };
            assert_eq!(resumed.cursor().next_ordinal(), Some(label(2)?));
            assert_eq!(resumed.cursor().last_active_end(), None);
            assert_eq!(resumed.cursor().last_monotonic_end(), None);
            assert_eq!(resumed.remaining_phase_seconds(), Some(-0.125));
            assert_eq!(resumed.chart().phase_at_reference_seconds(), 0.0);
            assert!(matches!(
                resumed.issue(now, FixturePhaseResidualPermission::Deny),
                Err(FixturePhaseError::ResidualPermission)
            ));
            assert!(resumed.proposal().is_none());
            assert_status(reopened.status(), 1_093_750, 1, 2);
            assert_eq!(observed_effects(&lab.trace())?, []);
            verify_reopen(
                lab,
                reopened,
                pending.request,
                Some(refusal),
                None,
                1_093_750,
            )
        },
    )
}
