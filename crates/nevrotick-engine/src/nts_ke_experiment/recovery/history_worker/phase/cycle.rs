// SPDX-License-Identifier: GPL-2.0-only
//! Keep the correction sequence through one coordinate change. Measure again
//! after the second, with fresh support and no further controller permission.

mod handoff;

use std::cell::{Cell, OnceCell};
use std::num::{NonZeroU32, NonZeroU64};
use std::sync::Arc;
use std::time::Instant;

use time_core::{
    FixtureConditionedCombination, FixtureFrequencyClockAssociation, FixturePhaseBaseline,
    FixturePhaseError, FixturePhaseNow, FixturePhasePlanOwner, FixturePhaseProposal,
    FixturePhaseResidualPermission, FixturePhaseRetirementReason, FixturePhaseSettlement,
    FixtureRateClock, FixtureRateClockContext, FixtureRateCursorStatus, FixtureRateDeliveryError,
    FixtureRateSettlement, FixtureRateSpan, FixtureReferenceReadiness, FixtureSettledPrediction,
    FixtureSettledRateInterval, FixtureTerminalFeedback,
};
use time_domain::{ActiveAwakeNs, MonotonicDurationNs, MonotonicNs};

use super::super::collect_refresh;
use super::super::forecast::ExpectedClock;
use super::{
    Check, Delivery, Failure, HistoryClock, HistoryMappingLease, HistoryMappingOwner,
    ManagedProtectedCataloguePairReport, PassProbe, PhaseLeases, ProtectedOperatorObservation,
    ReferenceTurn, RefreshTrial, SECOND, SourceConfigurationSnapshot, SourcePolicyAuthority,
    Workers, authorize_successor, brief_movement, check_refresh_gates, issue, label, next_frames,
    observe_settlement, operator_catalogue, originals, phase_leases, phase_probe,
};
use crate::{
    ManagedProtectedTerminal, ProtectedHistoryError, ProtectedReceiptAdmission,
    SourcePolicySnapshot,
};

/// Sample the guarded worker on the same monotonic timeline. The delayed
/// proof arrives exactly on the sampled boundary.
const fn read_after(condition: Condition) -> u64 {
    match condition {
        Condition::Issued(Response::Delivered) => 4 * SECOND / 128,
        Condition::Issued(Response::Delayed) => 1,
        _ => SECOND / 32,
    }
}

/// Distinguish new work from a clock reading ahead of the current one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Condition {
    /// Timely reading and an actual new report on the admitted chart.
    Issued(Response),
    /// Same frames and successor but a different controller association.
    CrossedClock,
    /// Same active and monotonic context, wrong supplier revision.
    CrossedGeneration,
    /// A changed cap still admits every position on the new chart.
    WiderAfterMovement,
    /// Exact live supplier and unchanged addresses across a revised position.
    Revised,
    /// A new pass after an unsuccessful admission must have no loan.
    Replay,
    /// One tick before the active floor that operation 41 established.
    EarlyActive,
    /// Remove the original refreshed mapping after estimate preparation.
    Withdrawn,
}

/// Delivery of the second operation after the guarded handoff.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Response {
    /// The original acknowledgement arrives at issuance.
    Immediate,
    /// A stale response arrives before the actual proof of no effect.
    Delayed,
    /// A generation change retires the sender while the request is in flight.
    Retired,
    /// Account a partial interval and a delayed report under the current generation.
    Delivered,
    /// Retain identical movement without reserving another observation.
    DeliveredFinal,
    /// The receiver definitively reports that the effect cannot be established.
    Unknown,
    /// The turn closes with no terminal message at all.
    Lost,
    /// Only this outstanding request loses its controller generation.
    WithdrawnWhilePending,
}

/// Reject the historical reply through the active receiver and try to
/// issue again with explicit permission to spend a residual.
/// # Errors
/// Refuse a misattributed predecessor result or a missing proposal.
/// # Panics
/// Require the original pending sequence and the exact issuance refusal.
fn reject_predecessor<'a, 'b>(
    owner: FixturePhasePlanOwner<'a, 'b>,
    context: FixtureRateClockContext,
    response_time: FixturePhaseNow,
) -> Check<FixturePhasePlanOwner<'a, 'b>> {
    let ordinal: NonZeroU64 = label(42)?;
    let stale: FixtureRateSettlement = FixtureRateSettlement::ProvenNoEffect {
        context,
        ordinal: label(41)?,
    };
    let FixturePhaseSettlement::OuterRejected {
        owner: original,
        error:
            FixturePhaseError::Delivery {
                source: FixtureRateDeliveryError::OrdinalMismatch,
            },
    } = owner.settle(stale, None, response_time)
    else {
        return Err("accepted the predecessor receipt".into());
    };
    let mut pending: FixturePhasePlanOwner<'a, 'b> = original;
    assert_eq!(
        pending.proposal().ok_or("lost second request")?.ordinal(),
        ordinal
    );
    assert_eq!(
        pending
            .issue(response_time, FixturePhaseResidualPermission::Allow)
            .err(),
        Some(FixturePhaseError::OutstandingOperation)
    );

    Ok(pending)
}

/// Apply exactly 1/128 of an active second at the confirmed
/// rate. Monotonic time spans twice as much and publication may be later.
/// # Errors
/// Preserve endpoint, measurement and continuation refusals.
/// # Panics
/// Require the actual debt movement and independently check authority.
fn account_interval(
    mut owner: FixturePhasePlanOwner<'_, '_>,
    context: FixtureRateClockContext,
    response: Response,
) -> Check {
    let retire: bool = response == Response::Retired;
    let start: FixturePhaseNow = owner.current_time();
    let active: ActiveAwakeNs = ActiveAwakeNs::new(11 * SECOND + 3 * SECOND / 128);
    let monotonic: MonotonicNs = start
        .monotonic()
        .checked_add(MonotonicNs::new(SECOND / 64).duration_since(MonotonicNs::new(0))?)?;
    let observed: MonotonicNs = if retire {
        monotonic
    } else {
        start
            .monotonic()
            .checked_add(MonotonicNs::new(3 * SECOND / 128).duration_since(MonotonicNs::new(0))?)?
    };
    let end: FixturePhaseNow = FixturePhaseNow::new(context, active, observed);
    let before: f64 = owner
        .remaining_phase_seconds()
        .ok_or("missing original debt")?;
    // The plan sets a request. The actual short cancellation, reported
    // separately, delivered only one signed tick of 2^-17 s over baseline.
    let delivered: f64 = if retire {
        -1.0 / 1024.0
    } else if before > 0.0 {
        3.0 / 1024.0
    } else {
        1.0 / 1024.0
    };
    let event: FixtureRateSettlement =
        FixtureRateSettlement::Cancelled(FixtureSettledRateInterval::new(
            context,
            label(42)?,
            FixtureRateSpan::new((start.active(), active), (start.monotonic(), monotonic))?,
            delivered,
            time_core::FixtureChartFrames::new(label(53)?, label(59)?, label(61)?, label(67)?)?,
            owner.chart().domain(),
        )?);
    let reason: FixturePhaseRetirementReason = FixturePhaseRetirementReason::Generation;
    if retire {
        owner.retire(reason);
        assert!(owner.proposal().is_none());
        assert_eq!(
            owner
                .issue(end, FixturePhaseResidualPermission::Allow)
                .err(),
            Some(FixturePhaseError::Retired { reason })
        );
    }
    let baseline: FixturePhaseBaseline = FixturePhaseBaseline::new(1.0 / 512.0)?;
    let FixturePhaseSettlement::Known(historical) = owner.settle(event, Some(baseline), end) else {
        return Err("lost acknowledged partial delivery".into());
    };
    let cursor: &time_core::FixtureRateSettlementCursor =
        historical.cursor().ok_or("lost ordinal")?;
    assert_eq!(cursor.next_ordinal(), Some(label(43)?));
    assert_eq!(cursor.last_active_end(), Some(active));
    assert_eq!(cursor.last_monotonic_end(), Some(monotonic));
    let debt: f64 = historical
        .remaining_phase_seconds()
        .ok_or("no accounting")?;

    let paid: f64 = if retire {
        -3.0 / 131_072.0
    } else {
        before.signum() / 131_072.0
    };
    assert!((debt - (before - paid)).abs() <= f64::EPSILON);
    let movement: f64 = historical.replacement()?.phase_at_reference_seconds();
    assert_eq!(movement.to_bits(), (delivered / 128.0).to_bits());
    if retire {
        assert_eq!(
            historical.reserve_catalogue_handoff().err(),
            Some(FixturePhaseError::Retired { reason })
        );
    } else {
        assert!(historical.debt_error().is_none());
        assert!(debt.abs() < before.abs());
        if response == Response::Delivered {
            historical.reserve_catalogue_handoff()?;
        }
    }
    Ok(())
}

/// Only an answer for this ordinal can resolve the pending request. Loss of
/// authority forbids another proposal, even if historical accounting succeeds.
/// # Errors
/// Preserve receipt construction failures and unexpected settlement outcomes.
/// # Panics
/// Require exact cursor progress and the original delivered endpoints.
fn reconcile(
    mut owner: FixturePhasePlanOwner<'_, '_>,
    context: FixtureRateClockContext,
    response: Response,
) -> Check {
    let start: FixturePhaseNow = owner.current_time();
    let response_time: FixturePhaseNow = match response {
        Response::Immediate => start,
        _ => FixturePhaseNow::new(
            context,
            start.active(),
            start
                .monotonic()
                .checked_add(MonotonicNs::new(1).duration_since(MonotonicNs::new(0))?)?,
        ),
    };
    let ordinal: NonZeroU64 = label(42)?;
    let proof: FixtureRateSettlement = FixtureRateSettlement::ProvenNoEffect { context, ordinal };
    if response != Response::Immediate {
        owner = reject_predecessor(owner, context, response_time)?;
    }
    match response {
        Response::Lost => return Ok(()),
        Response::WithdrawnWhilePending => {
            owner.retire(FixturePhaseRetirementReason::Generation);
            assert!(owner.proposal().is_none());
            return Ok(());
        }
        Response::Unknown => {
            let unknown: FixtureRateSettlement =
                FixtureRateSettlement::Unknown { context, ordinal };
            let FixturePhaseSettlement::Unknown(blocked) =
                owner.settle(unknown, None, response_time)
            else {
                return Err("unknown effect did not block the sequence".into());
            };
            assert_eq!(
                blocked.cursor().status(),
                FixtureRateCursorStatus::Unresolved
            );
            assert!(blocked.cursor().next_ordinal().is_none());
            return Ok(());
        }
        Response::Retired | Response::Delivered | Response::DeliveredFinal => {
            return account_interval(owner, context, response);
        }
        Response::Delayed | Response::Immediate => {}
    }
    let active_end: Option<ActiveAwakeNs> = owner.cursor().last_active_end();
    let monotonic_end: Option<MonotonicNs> = owner.cursor().last_monotonic_end();
    let FixturePhaseSettlement::ProvenNoEffect(remaining) =
        owner.settle(proof, None, response_time)
    else {
        return Err("missing second response".into());
    };
    let FixturePhaseSettlement::OuterRejected {
        owner: mut closed,
        error: FixturePhaseError::NoOutstandingOperation,
    } = remaining.settle(proof, None, response_time)
    else {
        return Err("settled the same catalogue operation twice".into());
    };
    assert_eq!(closed.cursor().next_ordinal(), Some(label(43)?));
    assert_eq!(closed.cursor().last_active_end(), active_end);
    assert_eq!(closed.cursor().last_monotonic_end(), monotonic_end);
    assert_eq!(
        closed
            .issue(response_time, FixturePhaseResidualPermission::Allow)
            .err(),
        Some(FixturePhaseError::TerminalCatalogue)
    );
    Ok(())
}

/// Check the guarded outcome after the controller has gone out of scope.
/// # Errors
/// Refuse a missing terminal record or incomplete receipt identity.
/// # Panics
/// Distinguish an absent receipt, unknown effect and proof of no effect.
fn check_receipt(
    clock: &HistoryClock,
    response: Response,
    closing: MonotonicNs,
    forecast: Option<&FixtureSettledPrediction>,
) -> Result<(), Failure> {
    let state: std::sync::RwLockReadGuard<'_, super::ClockDisposition> =
        clock.terminal().ok_or(Failure::Control)?;
    if matches!(response, Response::Lost | Response::WithdrawnWhilePending) {
        assert_eq!(state.feedback, FixtureTerminalFeedback::Unsettled);
    } else {
        let readiness: FixtureReferenceReadiness = match response {
            Response::Unknown => FixtureReferenceReadiness::Unknown,
            Response::Retired | Response::Delivered | Response::DeliveredFinal => {
                FixtureReferenceReadiness::CoordinateChanged
            }
            Response::Lost
            | Response::WithdrawnWhilePending
            | Response::Immediate
            | Response::Delayed => FixtureReferenceReadiness::Ready,
        };
        let changed: bool = matches!(
            response,
            Response::Retired | Response::Delivered | Response::DeliveredFinal
        );
        let delay: u64 = match response {
            Response::Delivered | Response::DeliveredFinal => 3 * SECOND / 128,
            Response::Retired => SECOND / 64,
            _ => u64::from(response != Response::Immediate),
        };
        let received: u64 = closing
            .nanoseconds()
            .checked_add(delay)
            .ok_or(Failure::Control)?;
        assert_eq!(
            state.feedback,
            FixtureTerminalFeedback::Settled {
                ordinal: NonZeroU64::new(42).ok_or(Failure::Control)?,
                observed_at: MonotonicNs::new(received),
                replacement: if changed {
                    Some(
                        time_core::FixtureChartFrames::new(
                            label(43).map_err(|_| Failure::Control)?,
                            label(47).map_err(|_| Failure::Control)?,
                            label(61).map_err(|_| Failure::Control)?,
                            label(67).map_err(|_| Failure::Control)?,
                        )
                        .map_err(|_| Failure::Control)?,
                    )
                } else {
                    None
                },
                readiness,
                retirement: (response == Response::Retired)
                    .then_some(FixturePhaseRetirementReason::Generation),
                prediction: forecast.copied().map(Ok),
            }
        );
    }
    Ok(())
}

/// Inspect the acquired transfer at its real consumer, still under all original gates.
/// # Errors
/// Preserve the consumer's failure and any unavailable measurement.
/// # Panics
/// Require a distinct request with original charges and new evidence only.
fn next_request(
    report: &ProtectedOperatorObservation,
    turn: ReferenceTurn<'_, '_>,
    condition: Condition,
) -> Check {
    let actual: ReferenceTurn<'_, '_> = turn;
    let active: ActiveAwakeNs = ActiveAwakeNs::new(11 * SECOND + 2 * SECOND / 128);
    let association: FixtureFrequencyClockAssociation =
        FixtureFrequencyClockAssociation::new(label(43)?, label(47)?, label(101)?, label(107)?);
    if condition == Condition::EarlyActive {
        assert_eq!(
            actual
                .admit(
                    ActiveAwakeNs::new(11 * SECOND + 2 * SECOND / 128 - 1),
                    association
                )
                .err(),
            Some(FixturePhaseError::TimeRegression {
                clock: FixtureRateClock::ActiveAwake
            })
        );
        return Ok(());
    }
    if matches!(
        condition,
        Condition::CrossedClock | Condition::CrossedGeneration
    ) {
        let (revision, channel, cause): (u64, u64, time_core::FixtureFrequencyError) =
            match condition {
                Condition::CrossedClock => (
                    47,
                    109,
                    time_core::FixtureFrequencyError::ClockContextMismatch,
                ),
                _ => (
                    46,
                    107,
                    time_core::FixtureFrequencyError::ClockAssociationMismatch,
                ),
            };
        let other: FixtureFrequencyClockAssociation = FixtureFrequencyClockAssociation::new(
            label(43)?,
            label(revision)?,
            label(101)?,
            label(channel)?,
        );
        assert_eq!(
            actual.admit(active, other).err(),
            Some(FixturePhaseError::Frequency { source: cause })
        );
        return Ok(());
    }
    let estimate: &FixtureConditionedCombination = report
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or("new estimate")?;
    if condition == Condition::WiderAfterMovement {
        assert!(
            estimate
                .operator_support()
                .and_then(|support: time_core::FixtureOperatorSupport| support.bounds_q33())
                .is_some()
        );
        assert_eq!(
            actual.admit(active, association).err(),
            Some(FixturePhaseError::NoReference)
        );
        return Ok(());
    }
    let mut owner: FixturePhasePlanOwner<'_, '_> = actual.admit(active, association)?;
    let context: FixtureRateClockContext =
        FixtureRateClockContext::new(label(101)?, label(103)?, label(107)?);
    let now: FixturePhaseNow = FixturePhaseNow::new(context, active, report.closing_coordinate());
    assert_eq!(
        owner.current_time().monotonic(),
        report.closing_coordinate()
    );
    assert_eq!(
        owner.chart().frames(),
        next_frames(43, 47).map_err(|_| "unavailable successor chart")?
    );
    assert_eq!(
        owner.cursor().last_active_end(),
        Some(ActiveAwakeNs::new(11 * SECOND + SECOND / 128))
    );
    assert_eq!(owner.catalogue_reference().ok_or("new loan")?.1, estimate);
    let expected: f64 = estimate.phase_seconds();
    assert!(expected.abs() > 1.0 / 64.0);
    assert_eq!(
        owner.remaining_phase_seconds().ok_or("new debt")?.to_bits(),
        expected.to_bits()
    );
    let proposal: FixturePhaseProposal<'_> =
        owner.issue(now, FixturePhaseResidualPermission::Deny)?;
    assert_eq!(proposal.ordinal(), label(42)?);
    assert!((proposal.transient_rate() - expected / 4.0).abs() <= f64::EPSILON);
    assert!((proposal.aggregate_rate() - (expected / 4.0 + 1.0 / 512.0)).abs() <= f64::EPSILON);
    assert_eq!(
        owner.issue(now, FixturePhaseResidualPermission::Deny).err(),
        Some(FixturePhaseError::OutstandingOperation)
    );
    let Condition::Issued(response) = condition else {
        return Err("unexpected issue on refused handoff".into());
    };
    reconcile(owner, context, response)
}

/// Spend ordinal 41 and entrust its retirement to the actual clock allocation.
/// # Errors
/// Preserve pass preparation, execution and guarded issuance failures.
/// # Panics
/// Require a single transfer and a measured settlement under original custody.
fn move_once(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    clock: &Arc<HistoryClock>,
    passes: PhaseLeases,
    workers: &'static Workers,
) -> Result<(Instant, Arc<HistoryClock>), Failure> {
    use super::super::Readback;
    use std::time::Duration;
    let sample: Readback = Readback::Elapsed(Duration::from_millis(32));
    let mut probe: PassProbe<'_> =
        phase_probe(authority, positions, &passes.issuers, passes.cutoff);
    probe.accounting = Some(sample);
    let first: OnceCell<ProtectedOperatorObservation> = OnceCell::new();
    let settled: OnceCell<ProtectedOperatorObservation> = OnceCell::new();
    let charged: Cell<usize> = Cell::new(0);
    let first_read: ManagedProtectedCataloguePairReport = collect_refresh(
        &probe,
        RefreshTrial::Equal,
        passes.jobs,
        &passes.later,
        (&workers.slots[0], &workers.claims[0]),
        Some(&|report: &ProtectedOperatorObservation,
               terminal: Option<ReferenceTurn<'_, '_>>|
         -> () {
            if first.get().is_none() {
                assert!(first.set(*report).is_ok());
            }
            if let Some(reference) = terminal.and_then(ReferenceTurn::initial) {
                let result: Check = issue(
                    &probe,
                    &passes.later,
                    &clock.reference,
                    report,
                    reference,
                    Delivery::Continue,
                );
                assert!(result.is_ok(), "first close: {result:?}");
                assert!(settled.set(*report).is_ok());
                charged.set(charged.get() + 1);
            }
        }),
    )?;
    assert_eq!(charged.get(), 1);
    let reported: ProtectedOperatorObservation = first_read
        .second()
        .and_then(super::ManagedProtectedCatalogueReport::operator_decision)
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    let last: &ProtectedOperatorObservation = settled.get().ok_or(Failure::Control)?;
    let initial: &ProtectedOperatorObservation = first.get().ok_or(Failure::Control)?;
    assert_eq!(last.checked_at(), reported.checked_at());
    assert!(
        observe_settlement(clock, Delivery::Continue, initial, last).is_ok_and(|v| v.is_some())
    );
    verify_handoff(&reported, sample)?;
    let Some(crate::ProtectedCorrectionObservation::Acknowledged {
        ordinal,
        receipt_age,
        movement_age: Some(_),
        ..
    }) = reported.correction_at_handoff()
    else {
        return Err(Failure::Control);
    };
    assert_eq!(ordinal.get(), 41);
    let at: Instant = last
        .checked_at()
        .checked_add(Duration::from_nanos(3 * SECOND / 128))
        .and_then(|ack: Instant| ack.checked_add(Duration::from_nanos(receipt_age.nanoseconds())))
        .ok_or(Failure::Deadline)?;
    assert_eq!(
        last.checked_at()
            .checked_add(Duration::from_nanos(32_000_001)),
        Some(at)
    );
    // Both operators have renewed in this pass. The first one's final
    // packet arrived before the next operator, projection and movement.
    let pass: &super::ManagedProtectedCatalogueReport =
        first_read.second().ok_or(Failure::Control)?;
    let [older, newer] = pass.series() else {
        return Err(Failure::Control);
    };
    let (ManagedProtectedTerminal::Ordinary(early), ManagedProtectedTerminal::Ordinary(late)) =
        (older.terminal(), newer.terminal())
    else {
        return Err(Failure::Control);
    };
    assert!(early.received_at() < late.received_at());
    assert!(last.oldest_supporter_age_at_handoff().is_none());
    assert_eq!(
        reported.oldest_supporter_age_at_close(),
        last.oldest_supporter_age_at_close()
    );
    let elapsed: Duration = at
        .checked_duration_since(early.received_at())
        .ok_or(Failure::Deadline)?;
    let support: MonotonicDurationNs = reported
        .oldest_supporter_age_at_handoff()
        .ok_or(Failure::Control)?;
    assert_eq!(u128::from(support.nanoseconds()), elapsed.as_nanos());
    super::super::super::persistent_source::await_processing_floor(at)?;
    assert!(Instant::now() >= at);
    let issued: Arc<HistoryClock> =
        authorize_successor(authority, clock, Delivery::Continue, Some((positions, at)))?
            .ok_or(Failure::Control)?;
    Ok((at, issued))
}

/// Inspect the worker report after releasing the closing clock. The signed
/// aggregate includes baseline delivery. Effective age includes the delay
/// before the controller observed the cancellation.
/// # Errors
/// Preserve a missing receipt or support and invalid labels.
/// # Panics
/// Distinguish the second ordinal from the predecessor, acknowledgement
/// from effective end, and confirmed absence from either kind of uncertainty.
fn verify_readback(
    report: &ProtectedOperatorObservation,
    decision: Condition,
    sample: super::super::Readback,
) -> Result<(), Failure> {
    use super::super::Readback;
    use crate::ProtectedCorrectionObservation::{Acknowledged, Outstanding};
    use time_core::FixtureRateSettlementKind;
    let Condition::Issued(response) = decision else {
        assert_eq!(report.correction(), None);
        return Ok(());
    };
    if response == Response::WithdrawnWhilePending {
        assert_eq!(report.correction(), None);
        return Ok(());
    }
    if response == Response::Lost {
        assert_eq!(report.correction(), Some(Outstanding));
        return Ok(());
    }
    let acknowledgement: u64 = match response {
        Response::Delivered | Response::DeliveredFinal => 3 * SECOND / 128,
        Response::Retired => SECOND / 64,
        Response::Unknown | Response::Delayed => 1,
        Response::Immediate | Response::Lost | Response::WithdrawnWhilePending => 0,
    };
    if response == Response::Retired
        || matches!(sample, Readback::Expired | Readback::Deadline)
        || matches!(sample, Readback::Elapsed(delay) if delay.as_nanos() < u128::from(acknowledgement))
    {
        assert_eq!(report.correction(), None);
        return Ok(());
    }
    let Some(Acknowledged {
        ordinal,
        receipt_age,
        movement_age,
        receipt,
    }) = report.correction()
    else {
        return Err(Failure::Control);
    };
    assert_eq!(ordinal.get(), 42);
    assert_eq!(format!("{receipt:?}"), "FixtureRateReceipt { .. }");
    if matches!(response, Response::Delivered | Response::DeliveredFinal) {
        assert_eq!(receipt.kind(), FixtureRateSettlementKind::Cancelled);
        let elapsed: u64 = movement_age.ok_or(Failure::Control)?.nanoseconds();
        assert_eq!(elapsed, receipt_age.nanoseconds() + SECOND / 128);
        if matches!(
            sample,
            Readback::ReturnLast
                | Readback::ReturnExpired
                | Readback::ReturnDeadline
                | Readback::Reversed
                | Readback::Revoke
        ) {
            assert_eq!(receipt_age.nanoseconds(), 32_000_000 - 3 * SECOND / 128);
        } else if sample == Readback::Last {
            assert!(elapsed > SECOND / 4 && elapsed <= SECOND / 2);
        } else {
            assert_eq!(receipt_age.nanoseconds(), SECOND / 128);
            assert_eq!(elapsed, SECOND / 64);
        }
        let estimate: &FixtureConditionedCombination = report
            .reference_update()
            .and_then(|value: &time_core::FixtureReferenceUpdate| value.estimate())
            .ok_or(Failure::Control)?;
        let phase: f64 = if estimate.phase_seconds() > 0.0 {
            3.0 / 131_072.0
        } else {
            1.0 / 131_072.0
        };
        let (actual, bound): (f64, f64) = receipt
            .movement_seconds()
            .map_err(|_| Failure::Control)?
            .ok_or(Failure::Control)?;
        assert_eq!(actual.to_bits(), phase.to_bits());
        // Binary endpoints are exact here. Core still budgets for time
        // conversion, multiplication and affine coefficient rounding.
        let scale: f64 = phase.abs() * f64::EPSILON;
        assert!(bound > scale && bound < 2.0 * scale);
    } else {
        let expected: FixtureRateSettlementKind = if response == Response::Unknown {
            FixtureRateSettlementKind::Unknown
        } else {
            FixtureRateSettlementKind::ProvenNoEffect
        };
        assert_eq!(receipt.kind(), expected);
        assert_eq!(receipt.movement_seconds(), Ok(None));
        assert_eq!(movement_age, None);
        assert_eq!(
            receipt_age.nanoseconds(),
            read_after(decision) - acknowledgement
        );
    }
    Ok(())
}

/// Compare the later report against the original effective interval and
/// receipt. A one-tick reversal is still after the reply and before expiry.
/// # Errors
/// Preserve a missing admitted receipt or missing movement.
/// # Panics
/// Require the same operation, distinct age origins and explicit withdrawal.
fn verify_handoff(
    report: &ProtectedOperatorObservation,
    sample: super::super::Readback,
) -> Result<(), Failure> {
    use super::super::Readback;
    use crate::ProtectedCorrectionObservation::{Acknowledged, Outstanding};
    let current: Option<crate::ProtectedCorrectionObservation> = report.correction_at_handoff();
    let age: Option<MonotonicDurationNs> = report.oldest_supporter_age_at_handoff();
    assert_eq!(age.is_some(), current.is_some());
    let Some(original) = report.correction() else {
        assert_eq!(current, None);
        return Ok(());
    };
    if matches!(
        sample,
        Readback::ReturnExpired | Readback::ReturnDeadline | Readback::Reversed | Readback::Revoke
    ) {
        assert!(matches!(original, Acknowledged { .. }));
        assert_eq!(current, None, "late refusal {sample:?}");
        assert!(report.oldest_supporter_age_at_close().is_some());
        return Ok(());
    }
    let at_close: MonotonicDurationNs = report
        .oldest_supporter_age_at_close()
        .ok_or(Failure::Control)?;
    assert!(age.is_some_and(|value: MonotonicDurationNs| value >= at_close));
    let Acknowledged {
        ordinal,
        receipt_age,
        movement_age,
        receipt,
    } = original
    else {
        assert_eq!(current, Some(Outstanding));
        return Ok(());
    };
    let Some(Acknowledged {
        ordinal: later,
        receipt_age: since_ack,
        movement_age: since_end,
        receipt: historical,
    }) = current
    else {
        return Err(Failure::Control);
    };
    assert_eq!((later, historical), (ordinal, receipt));
    if sample == Readback::ReturnLast {
        let age: u64 = since_end.ok_or(Failure::Control)?.nanoseconds();
        assert!(age > SECOND / 4 && age <= SECOND / 2);
        assert_eq!(age, since_ack.nanoseconds() + SECOND / 128);
        return Ok(());
    }
    let advance: u64 = u64::from(sample != Readback::Last);
    assert_eq!(since_ack.nanoseconds(), receipt_age.nanoseconds() + advance);
    assert_eq!(
        since_end.map(MonotonicDurationNs::nanoseconds),
        movement_age.map(|age: MonotonicDurationNs| age.nanoseconds() + advance)
    );
    Ok(())
}

/// Challenge the successor before allocating any new worker leases.
/// Accept only the original ordered configuration identities. Keep the
/// changed-generation case distinct from a pending loan taken at close.
///
/// # Errors
/// Preserve failed authority creation, lock ownership or revision changes.
/// # Panics
/// Reject another authority, reversed order and an absent final entry.
fn check_successor(
    issued: &HistoryClock,
    positions: &[SourceConfigurationSnapshot],
) -> Result<(), Failure> {
    assert!(
        issued
            .closing()
            .map_err(|_| Failure::Control)?
            .pending_for(positions.iter())
    );
    let (_, foreign): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let closing: super::HistoryClockClosing<'_> = issued.closing().map_err(|_| Failure::Control)?;
    assert!(!closing.pending_for(foreign.iter()));
    assert!(!closing.pending_for(positions.iter().rev()));
    assert!(!closing.pending_for(positions.iter().take(1)));
    drop(closing);
    Ok(())
}

/// Replace the final source in place without changing its label or operator.
/// # Errors
/// Preserve the policy or history lock refusal.
/// # Panics
/// Require the newer generation to lose the prior catalogue loan.
fn replace_last(
    issued: &HistoryClock,
    authority: &mut SourcePolicyAuthority,
    positions: &mut [SourceConfigurationSnapshot],
) -> Result<(), Failure> {
    let [_, selected] = positions else {
        return Err(Failure::Control);
    };
    let previous: SourceConfigurationSnapshot = selected.clone();
    *selected = authority
        .replace_source_scale(&previous, crate::SourceScale::UnsmearedUtc)
        .map_err(Failure::SourcePolicy)?;
    assert_eq!(previous.declared_operator(), selected.declared_operator());
    assert!(
        previous
            .source_identity()
            .same_source(selected.source_identity())
    );
    assert_ne!(previous.generation(), selected.generation());
    assert!(
        !issued
            .closing()
            .map_err(|_| Failure::Control)?
            .pending_for(positions.iter())
    );
    Ok(())
}

/// Inspect the movement retained by Engine after releasing the close guard.
/// Match the actual learned state and compute the movement from the admitted
/// readings. The cancellation reports the delivered rate, never the proposal.
/// # Errors
/// Preserve absent evidence, missing closing fit or a failed rebase.
/// # Panics
/// Require the latest round, chart and age, signed movement and separate growth.
fn confirmed_prediction(
    clock: &HistoryClock,
    pair: &ManagedProtectedCataloguePairReport,
) -> Result<FixtureSettledPrediction, Failure> {
    let held: std::sync::RwLockReadGuard<'_, super::ClockDisposition> =
        clock.terminal().ok_or(Failure::Control)?;
    let FixtureTerminalFeedback::Settled {
        prediction: Some(Ok(actual)),
        ..
    } = &held.feedback
    else {
        return Err(Failure::Control);
    };
    let initial: ProtectedOperatorObservation = pair
        .first()
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    let last: ProtectedOperatorObservation = pair
        .second()
        .and_then(super::ManagedProtectedCatalogueReport::operator_decision)
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    let model: time_core::FixtureConditionedForecast = last
        .frequency()
        .and_then(time_core::FixtureConditionedFrequency::closing_forecast)
        .ok_or(Failure::Control)?;
    assert!(actual.follows(&model));
    assert_eq!(actual.emitted_round().get(), 3);
    assert_eq!(actual.ordinal().get(), 42);
    assert_eq!(
        actual.frames(),
        time_core::FixtureChartFrames::new(
            label(43).map_err(|_| Failure::Control)?,
            label(47).map_err(|_| Failure::Control)?,
            label(61).map_err(|_| Failure::Control)?,
            label(67).map_err(|_| Failure::Control)?
        )
        .map_err(|_| Failure::Control)?
    );
    assert_eq!(actual.projected_at(), last.projection_coordinate());
    let observed: u64 = last
        .closing_coordinate()
        .nanoseconds()
        .checked_add(3 * SECOND / 128)
        .ok_or(Failure::Deadline)?;
    assert_eq!(actual.evaluated_at(), MonotonicNs::new(observed));
    let receipt: MonotonicNs = last.emission().ok_or(Failure::Control)?.received_at();
    assert_eq!(actual.received_at(), receipt);
    assert_eq!(
        actual.evidence_age(),
        actual
            .evaluated_at()
            .duration_since(receipt)
            .map_err(|_| Failure::Deadline)?
    );
    let estimate: &FixtureConditionedCombination = last
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or(Failure::Control)?;
    // Effect is measured on the active clock. The separate report age
    // uses the monotonic acknowledgement, including the notification lag.
    let rate: f64 = if estimate.phase_seconds() > 0.0 {
        3.0 / 1024.0
    } else {
        1.0 / 1024.0
    };
    super::check_movement(actual, &initial, &last, observed, -rate / 128.0)
        .map_err(|_| Failure::Control)?;
    Ok(*actual)
}

/// Replay an actual acquisition against the closed chart. Fresh leases and
/// paid work cannot turn an unresolved effect or a changed chart into permission.
/// # Errors
/// Preserve worker and record failures.
/// # Panics
/// Require both receipt refusals, retained charges and unchanged history.
fn challenge_closed(
    current: &PassProbe<'_>,
    issued: &Arc<HistoryClock>,
    through: Instant,
    workers: &'static Workers,
    response: Response,
    latest: &ManagedProtectedCataloguePairReport,
    close: MonotonicNs,
) -> Result<(), Failure> {
    let forecast: Option<FixtureSettledPrediction> = if response == Response::Delivered {
        Some(confirmed_prediction(issued, latest)?)
    } else {
        None
    };
    check_receipt(issued, response, close, forecast.as_ref())?;
    let resume: Instant = if response == Response::Delivered {
        let last: ProtectedOperatorObservation = latest
            .second()
            .and_then(super::ManagedProtectedCatalogueReport::operator_decision)
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        // Pay for an actual pass whose first reservation cannot predate
        // the late receipt, even though publication has already stopped.
        brief_movement(Delivery::Brief, &last)?.ok_or(Failure::Control)?
    } else {
        through
    };
    assert_eq!(
        issued.closing().err(),
        Some(ProtectedHistoryError::MappingWithdrawn)
    );
    assert_eq!(
        issued
            .successor(current.authority, next_frames(43, 47)?)
            .err(),
        Some(if response == Response::Delivered {
            ProtectedReceiptAdmission::HistoryDuplicate
        } else {
            ProtectedReceiptAdmission::MappingWithdrawn
        })
    );
    assert!(
        super::after_movement(
            current,
            issued,
            resume,
            super::Reentry::Blocked,
            (&workers.slots[2], &workers.claims[2]),
        )?
        .is_none()
    );
    check_receipt(issued, response, close, forecast.as_ref())
}

/// Distinguish refusal before the loan from an issued operation whose
/// reply is missing. Compare the two historical reads of this exact decision.
/// # Errors
/// Preserve a missing report, decision or expected receipt.
/// # Panics
/// Require the exact close and observer counts on both turns.
fn check_turn(
    next_read: &ManagedProtectedCataloguePairReport,
    count: usize,
    outcome: Condition,
    condition: Condition,
    sample: super::super::Readback,
) -> Result<(), Failure> {
    let observed: Result<ProtectedOperatorObservation, ProtectedHistoryError> = next_read
        .second()
        .and_then(super::ManagedProtectedCatalogueReport::operator_decision)
        .ok_or(Failure::Control)?;
    assert_eq!(observed.is_ok(), outcome != Condition::Withdrawn);
    assert_eq!(
        count,
        usize::from(matches!(
            outcome,
            Condition::Issued(_)
                | Condition::EarlyActive
                | Condition::CrossedClock
                | Condition::CrossedGeneration
                | Condition::WiderAfterMovement
        )),
        "turn {outcome:?} original {condition:?}"
    );
    if let Ok(report) = observed {
        verify_readback(&report, outcome, sample)?;
        verify_handoff(&report, sample)?;
    }
    Ok(())
}

/// Observe the first source, whose interval has no RATE or principal deferral.
/// # Errors
/// Preserve a missing source or endpoint and policy contention.
fn first_debit(authority: &SourcePolicyAuthority) -> Result<SourcePolicySnapshot, Failure> {
    let peer: std::net::SocketAddr = std::net::SocketAddr::from(([127, 0, 0, 1], 123));
    authority
        .source(0)
        .and_then(|source: crate::SourceHandle| source.policy_snapshot(peer))
        .map_err(Failure::SourcePolicy)
}

/// Read the actual retained debit after both series and the sole close.
/// # Errors
/// Preserve a missing renewal, terminal receipt or policy observation.
/// # Panics
/// Require three paid sends twice at both the logical source and endpoint.
/// Neither close failure nor a withheld handoff can undo the reservations.
fn check_retired_debit(
    authority: &SourcePolicyAuthority,
    before: &SourcePolicySnapshot,
    pair: &ManagedProtectedCataloguePairReport,
) -> Result<(), Failure> {
    let pass: &super::ManagedProtectedCatalogueReport = pair.second().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(last) =
        pass.series().first().ok_or(Failure::Control)?.terminal()
    else {
        return Err(Failure::Control);
    };
    let sent: Instant = last.application_clock_captures()[0].monotonic_after();
    let after: SourcePolicySnapshot = first_debit(authority)?;
    let spacing: std::time::Duration = std::time::Duration::from_millis(2);
    for (old, new) in [
        (before.source(), after.source()),
        (before.endpoint(), after.endpoint()),
    ] {
        assert_eq!(new.revision(), old.revision() + 6);
        assert_eq!(new.interval(), spacing);
        assert_eq!(new.floor(), sent.checked_add(spacing));
    }
    Ok(())
}

/// Use the same worker authorities, two independent providers and one exact
/// successor allocation. Only the last new committed sample may issue.
/// # Errors
/// Reject absent worker, clock or guard evidence.
/// # Panics
/// Check spent ordinals after all borrowers are gone, including on refusal.
fn repeat(
    condition: Condition,
    workers: &'static Workers,
    sample: super::super::Readback,
    close_error: Option<NonZeroU32>,
) -> Result<(), Failure> {
    let original: Arc<HistoryClock> = super::super::super::persistent_source::history_clock()?;
    let (mut authority, mut positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let first: PhaseLeases = phase_leases(&positions, &original)?;
    let stop: Instant = first.cutoff;
    let (through, issued): (Instant, Arc<HistoryClock>) =
        move_once(&authority, &positions, &original, first, workers)?;
    check_successor(&issued, &positions)?;
    if condition == Condition::Revised {
        return replace_last(&issued, &mut authority, &mut positions);
    }
    let mut outcome: Condition = condition;
    let close: OnceCell<MonotonicNs> = OnceCell::new();
    for position in [1_usize, 2] {
        let acquire = || -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
            super::super::pass_leases_with(
                &positions,
                &issued,
                through..stop,
                super::INITIAL,
                47,
                |_: usize, _: &HistoryMappingOwner| -> () {},
            )
        };
        let mut jobs: Vec<Option<HistoryMappingLease>> = acquire()?;
        let renewed: Vec<Option<HistoryMappingLease>> = acquire()?;
        let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&jobs);
        let later: Vec<Arc<HistoryMappingOwner>> = originals(&renewed);
        jobs.extend(renewed);
        let mut current: PassProbe<'_> = phase_probe(&authority, &positions, &issuers, stop);
        current.expected_clock = ExpectedClock::Replacement;
        current.accounting = Some(sample);
        current.close_error = close_error;
        // Only the first successor asks for the wider limit. Restoring
        // the original request must not resurrect the consumed transfer.
        if outcome == Condition::WiderAfterMovement {
            current.decision = super::PassDecision::WiderAfterMovement;
        }
        let debit: SourcePolicySnapshot = first_debit(&authority)?;
        let calls: Cell<usize> = Cell::new(0);
        let trial: RefreshTrial = if outcome == Condition::Withdrawn {
            RefreshTrial::RenewedWithdrawn
        } else {
            RefreshTrial::Equal
        };
        let next_read: ManagedProtectedCataloguePairReport = collect_refresh(
            &current,
            trial,
            jobs,
            &later,
            (&workers.slots[position], &workers.claims[position]),
            Some(&|report: &ProtectedOperatorObservation,
                   input: Option<ReferenceTurn<'_, '_>>|
             -> () {
                check_refresh_gates(&current, &later, 2, true);
                assert!(issued.in_use());
                calls.set(calls.get() + 1);
                assert!(close.set(report.closing_coordinate()).is_ok());
                let decision: Check = input
                    .ok_or_else(|| "missing successor loan".into())
                    .and_then(|turn: ReferenceTurn<'_, '_>| next_request(report, turn, outcome));
                assert!(decision.is_ok(), "successor refusal: {decision:?}");
            }),
        )?;
        check_turn(&next_read, calls.get(), outcome, condition, sample)?;
        check_retired_debit(&authority, &debit, &next_read)?;
        let spent: Condition = if outcome == Condition::Replay {
            condition
        } else {
            outcome
        };
        if let Condition::Issued(response) = spent {
            let at: MonotonicNs = close.get().copied().ok_or(Failure::Control)?;
            if !matches!(response, Response::Immediate | Response::Delayed) {
                return challenge_closed(
                    &current, &issued, through, workers, response, &next_read, at,
                );
            }
            check_receipt(&issued, response, at, None)?;
        } else {
            assert_eq!(
                issued.terminal().ok_or(Failure::Control)?.feedback,
                FixtureTerminalFeedback::Unissued
            );
        }
        assert_eq!(
            issued
                .closing()
                .map_err(|_| Failure::Control)?
                .pending_for(positions.iter()),
            outcome == Condition::Withdrawn,
            "post {outcome:?}"
        );
        outcome = if outcome == Condition::Withdrawn {
            Condition::Issued(Response::Immediate)
        } else {
            Condition::Replay
        };
    }
    Ok(())
}

/// # Errors
/// Preserve worker failures.
/// # Panics
/// Require retained ordinal, exact neighbour refusals and guarded publication.
#[test]
fn history_worker_continues_settled_catalogue_sequence() -> Result<(), Failure> {
    use super::super::Readback;
    use std::time::Duration;
    static FAILED_CLOSE: [Workers; 5] = [const { Workers::new() }; 5];
    static READS: [Workers; 5] = [const { Workers::new() }; 5];
    static WORK: [Workers; 7] = [const { Workers::new() }; 7];
    static LATE: Workers = Workers::new();
    static EARLY: Workers = Workers::new();
    static LAST: Workers = Workers::new();
    static EXPIRED: Workers = Workers::new();
    for (response, workers) in [
        Response::Immediate,
        Response::Delayed,
        Response::Lost,
        Response::WithdrawnWhilePending,
        Response::Unknown,
        Response::Retired,
        Response::Delivered,
    ]
    .into_iter()
    .zip(&WORK)
    {
        let condition: Condition = Condition::Issued(response);
        repeat(
            condition,
            workers,
            Readback::Elapsed(Duration::from_nanos(read_after(condition))),
            None,
        )?;
    }
    // The controller has already consumed the acknowledgement. An early or
    // expired status sample withholds the projection without erasing history.
    let delivered: Condition = Condition::Issued(Response::Delivered);
    repeat(
        delivered,
        &EARLY,
        Readback::Elapsed(Duration::from_nanos(3 * SECOND / 128 - 1)),
        None,
    )?;
    repeat(delivered, &LAST, Readback::Last, None)?;
    repeat(delivered, &EXPIRED, Readback::Expired, None)?;
    repeat(delivered, &LATE, Readback::Deadline, None)?;
    for (sample, workers) in [
        Readback::ReturnLast,
        Readback::ReturnExpired,
        Readback::ReturnDeadline,
        Readback::Reversed,
        Readback::Revoke,
    ]
    .into_iter()
    .zip(&READS)
    {
        repeat(delivered, workers, sample, None)?;
    }
    // Unregistration happens after the provider has dropped. Check the
    // returned historical record and the spent chart even on a failed close.
    let failed: NonZeroU32 = NonZeroU32::new(995).ok_or(Failure::Control)?;
    let tick: Readback = Readback::Elapsed(Duration::from_nanos(read_after(delivered)));
    for ((response, sample), workers) in [
        (Response::Delivered, tick),
        (Response::Delivered, Readback::ReturnDeadline),
        (Response::Delivered, Readback::Revoke),
        (Response::Lost, tick),
        (Response::Unknown, tick),
    ]
    .into_iter()
    .zip(&FAILED_CLOSE)
    {
        repeat(Condition::Issued(response), workers, sample, Some(failed))?;
    }
    Ok(())
}

/// # Errors
/// Preserve worker failures.
/// # Panics
/// Check independent refusals, then present fresh eligible work after each.
#[test]
fn history_worker_spends_refused_sequences_under_renewed_gates() -> Result<(), Failure> {
    const CASES: [Condition; 6] = [
        Condition::EarlyActive,
        Condition::CrossedClock,
        Condition::CrossedGeneration,
        Condition::Revised,
        Condition::Withdrawn,
        Condition::WiderAfterMovement,
    ];
    static WORK: [Workers; CASES.len()] = [const { Workers::new() }; CASES.len()];
    for (case, workers) in CASES.into_iter().zip(&WORK) {
        repeat(
            case,
            workers,
            super::super::Readback::Elapsed(std::time::Duration::from_nanos(read_after(case))),
            None,
        )?;
    }
    Ok(())
}

/// The two turns below deliberately share all process and monotonic
/// authority. Only the measurement chart is replaced after settlement.
mod acquisition {
    use std::cell::{Cell, OnceCell, RefCell};
    use std::num::{NonZeroU32, NonZeroU64};
    use std::sync::{Arc, OnceLock, Weak};
    use std::time::{Duration, Instant, SystemTime};

    use super::super::super::super::next_capture_window;
    use super::super::super::super::persistent_source::await_processing_floor;
    use super::super::super::{
        Case, Config, GapCase, ManagedPowerObservation, ManagedWorker, PassBoundary::Ordered,
        PassEpoch, PassReplies, PassTrial, PassWorker, PowerTarget, ProcessAdmission,
        ProtectedRequests, Readback, ReturnTrial, SeriesTrial, SubmissionReservation, SubmitError,
        SubmittedJob, WorkerSlot, assert_quorum, check_epoch_prefix, check_same_epoch,
        check_series_evidence, correction_sample, pass_captures, pass_epochs, pass_leases_with,
        series_vector, submit_pass_member,
    };
    use super::super::{INITIAL, RESTRICTED};
    use super::{
        Check, Condition, Delivery, Failure, HistoryClock, HistoryMappingLease,
        HistoryMappingOwner, ManagedProtectedCataloguePairReport, PassProbe, PhaseLeases,
        ProtectedOperatorObservation, ProtectedReceiptAdmission, ReferenceTurn, RefreshTrial,
        Response, SourceConfigurationSnapshot, SourcePolicyAuthority, SourcePolicySnapshot,
        check_receipt, check_refresh_gates, check_successor, check_turn, first_debit, issue,
        next_frames, next_request, operator_catalogue, originals, phase_leases, phase_probe,
        verify_handoff,
    };
    use crate::nts_ke_experiment::job::Observation;
    use crate::nts_ke_experiment::managed_preview::{
        CatalogueContinuation, CatalogueInputs, CatalogueInstallation, CataloguePasses,
        CatalogueRead, CatalogueTransition,
    };
    use crate::nts_ke_experiment::power_target::PowerEvent;
    use crate::{ManagedProtectedCatalogueReport, SourcePolicyError, SourceProtectedProbeFailure};

    /// Two initial series followed by ordered replacement of both.
    const RENEW: Option<ReturnTrial> = Some(ReturnTrial::Refresh(RefreshTrial::Equal));
    /// A reading strictly after the acknowledged first delivery.
    const AFTER: Duration = Duration::from_millis(32);
    /// Smallest unit for the preparation boundary.
    const TICK: Duration = Duration::from_nanos(1);

    /// Trial at the missing timestamp, while the original watch is installed.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Request {
        /// Compare at the last joined processing read and ask for fresh work.
        AtProcessing,
        /// Compare one tick earlier. The caller must never receive the offer.
        BeforeProcessing,
        /// The caller observes the gap without requesting another pass.
        Decline,
        /// Reacquire all measurements on the already issued clock.
        Measure,
        /// Start one tick before the projection that refused the first pass.
        BeforeProjection,
        /// Start at that same reading, without waiting for another tick.
        AtProjection,
        /// The original observer is still suspended when preparation starts.
        Suspend,
        /// A resume alone invalidates the idle interval.
        Resume,
        /// A completed power cycle must not appear continuous.
        PowerCycle,
        /// Withdraw the new mapping after staging, before publication.
        Withdraw,
    }

    /// Change one condition at one of the two acquisition boundaries.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Gap {
        /// First new origin equals the final previous reading.
        AtHandoff,
        /// Move only that origin back one tick.
        BeforeHandoff,
        /// The acquisition starts on time but its leases begin one tick too soon.
        EarlyMapping,
        /// Lose a receive stamp on the first new clock. Only an explicit
        /// second request may restore support, subject to a fresh close.
        MissingStamp { withdraw_return: bool },
        /// A missing stamp with the original registration retained.
        Watched(Request),
        /// The delivered suspension still blocks a new preparation.
        IdleSuspend,
        /// A completed resume was observed before the next activation.
        IdleResume,
        /// No movement at the second settlement.
        Stationary,
        /// Settlement succeeded without reserving a successor.
        NoTransfer,
        /// No reply reached the first controller.
        Unconfirmed,
        /// The second status sample regresses.
        LostRead,
        /// The last mapping is withdrawn after accounting, before the guarded read.
        Revoked,
        /// One generation differs from the receipt.
        WrongChart,
        /// Same labels, but the installed clock was never issued by this sequence.
        Detached,
        /// Attempt to reuse an earlier chart label with correct new sources.
        RetiredTarget(u64, u64),
    }

    impl Gap {
        /// Only a completed, requested third pass can lend its Core owner.
        const fn permits_feedback(self) -> bool {
            matches!(
                self,
                Gap::Watched(Request::Measure | Request::AtProjection | Request::AtProcessing)
            )
        }

        /// Reverse the handoff alone, keeping the recorded delivery.
        const fn accounting(self, elapsed: Duration) -> Readback {
            match self {
                Self::LostRead => Readback::Reversed,
                Self::Revoked => Readback::Revoke,
                _ => Readback::Elapsed(elapsed),
            }
        }

        /// Bind leases to the issued clock unless exercising detached equality.
        /// # Errors
        /// Preserve a failed construction of the independent identity chart.
        fn supplier(self, issued: &Arc<HistoryClock>) -> Result<Arc<HistoryClock>, Failure> {
            if self != Self::Detached {
                return Ok(Arc::clone(issued));
            }
            let copied: time_core::FixtureAffineChart = time_core::FixtureAffineChart::new(
                issued.reference.frames(),
                issued.reference.domain(),
                0.0,
                0.0,
            )
            .map_err(|_| Failure::Control)?;
            Ok(Arc::new(
                HistoryClock::controlled(
                    issued.profile,
                    issued.calendar(),
                    issued.generation,
                    copied,
                )
                .map_err(|_| Failure::Control)?,
            ))
        }

        /// Script only the response under the second live controller.
        const fn response(self) -> Response {
            match self {
                Self::Stationary => Response::Immediate,
                Self::NoTransfer => Response::DeliveredFinal,
                _ => Response::Delivered,
            }
        }

        /// The second receipt supplies 61/67. Use fresh targets unless
        /// explicitly testing a label from either predecessor.
        /// # Errors
        /// Preserve a rejected label or invalid relationship.
        fn chart(self) -> Result<time_core::FixtureChartFrames, Failure> {
            let (target, revision): (u64, u64) = match self {
                Self::RetiredTarget(frame, generation) => (frame, generation),
                _ => (71, 73),
            };
            let id = |n: u64| -> Result<NonZeroU64, Failure> {
                NonZeroU64::new(n).ok_or(Failure::Control)
            };
            time_core::FixtureChartFrames::new(
                id(61)?,
                id(if self == Self::WrongChart { 47 } else { 67 })?,
                id(target)?,
                id(revision)?,
            )
            .map_err(|_| Failure::Control)
        }
    }

    /// Keep the original approvals and paid floors until after shutdown.
    struct Replacement<'a> {
        /// Original successor supplied by the retiring clock.
        issued: Arc<HistoryClock>,
        /// Earliest admissible next origin.
        at: Instant,
        /// All committed histories immediately before reacquisition.
        before: Vec<PassEpoch>,
        /// Original source and endpoint debits for both jobs.
        paid: [SourcePolicySnapshot; 2],
        /// Gates on the new measurement chart.
        probe: PassProbe<'a>,
        /// New ordered replacement leases observed independently.
        renewed: Vec<Arc<HistoryMappingOwner>>,
    }

    /// Snapshot both original sources and both independently charged endpoints.
    /// # Errors
    /// Preserve a missing handle or policy snapshot.
    fn charges(authority: &SourcePolicyAuthority) -> Result<[SourcePolicySnapshot; 2], Failure> {
        Ok([
            first_debit(authority)?,
            authority
                .source(1)
                .and_then(|source: crate::SourceHandle| source.policy_snapshot(RESTRICTED))
                .map_err(Failure::SourcePolicy)?,
        ])
    }

    /// A new measurement allocation can neither start a sequence nor
    /// borrow the next ordinal. Test before and after consuming the comparison.
    /// # Errors
    /// Refuse missing custody of the original allocation.
    /// # Panics
    /// A detached report or new support cannot supply a third controller.
    fn check_observer(
        clock: &HistoryClock,
        positions: &[SourceConfigurationSnapshot],
    ) -> Result<(), Failure> {
        let locked: super::super::HistoryClockClosing<'_> =
            clock.closing().map_err(|_| Failure::Control)?;
        assert!(!locked.unused());
        assert!(!locked.pending_for(positions.iter()));
        drop(locked);
        assert_eq!(
            clock.terminal().ok_or(Failure::Control)?.feedback,
            time_core::FixtureTerminalFeedback::Unissued
        );
        Ok(())
    }

    /// Supply four fresh leases on the actual replacement. Leave all
    /// previous leases behind and delay a possible resume until every
    /// handoff lock has been released.
    /// # Errors
    /// Propagate loss of the controller, measurement slots or observation budget.
    /// # Panics
    /// Check the exact late handoff against the first close before any retry.
    fn install<'a>(
        first: &'a PassProbe<'_>,
        issued: Arc<HistoryClock>,
        at: Instant,
        issuers: &'a OnceCell<Vec<Arc<HistoryMappingOwner>>>,
        jobs: &RefCell<Vec<Option<HistoryMappingLease>>>,
        gap: Gap,
        onward: Option<Gap>,
    ) -> Result<Replacement<'a>, Failure> {
        let checked: Instant = first.checked.get().ok_or(Failure::Control)?;
        let delay: Duration = if onward.is_some() {
            AFTER
        } else {
            Duration::from_micros(31_250)
        };
        assert_eq!(
            checked
                .checked_add(delay)
                .and_then(|t: Instant| t.checked_add(TICK)),
            Some(at)
        );
        assert!(at < first.cutoff);
        let target: &Arc<PowerTarget> = first.observer.get().ok_or(Failure::Control)?;
        assert!(!target.receiving_gate_is_held());
        let revision: u64 = if onward.is_some() {
            assert_eq!(issued.reference.frames(), next_frames(43, 47)?);
            check_successor(&issued, first.positions)?;
            47
        } else {
            assert_eq!(issued.reference.frames(), Gap::AtHandoff.chart()?);
            check_observer(&issued, first.positions)?;
            67
        };
        let before: Vec<PassEpoch> = pass_epochs(first.authority, first.positions)?;
        let paid: [SourcePolicySnapshot; 2] = charges(first.authority)?;
        let supplier: Arc<HistoryClock> = gap.supplier(&issued)?;
        assert_eq!(Arc::ptr_eq(&issued, &supplier), gap != Gap::Detached);
        let start: Instant = if gap == Gap::EarlyMapping {
            at.checked_sub(TICK).ok_or(Failure::Deadline)?
        } else {
            at
        };
        let fresh = || -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
            pass_leases_with(
                first.positions,
                &supplier,
                start..first.cutoff,
                INITIAL,
                revision,
                |_: usize, _: &HistoryMappingOwner| -> () {},
            )
        };
        let mut leases: Vec<Option<HistoryMappingLease>> = fresh()?;
        issuers
            .set(originals(&leases))
            .map_err(|_| Failure::Control)?;
        let next: Vec<Option<HistoryMappingLease>> = fresh()?;
        let renewed: Vec<Arc<HistoryMappingOwner>> = originals(&next);
        leases.extend(next);
        assert!(jobs.replace(leases).iter().all(Option::is_none));
        let mut probe: PassProbe<'a> = phase_probe(
            first.authority,
            first.positions,
            issuers.get().ok_or(Failure::Control)?,
            first.cutoff,
        );
        probe.accounting = onward.map(|next: Gap| -> Readback {
            let elapsed: u64 = super::read_after(Condition::Issued(next.response()));
            next.accounting(Duration::from_nanos(elapsed))
        });
        probe
            .observer
            .set(Arc::clone(target))
            .map_err(|_| Failure::Control)?;
        await_processing_floor(at)?;
        assert!(Instant::now() >= at);
        if gap == Gap::IdleResume {
            target.deliver(PowerEvent::AutomaticResume)?;
        }
        Ok(Replacement {
            issued,
            at,
            before,
            paid,
            probe,
            renewed,
        })
    }

    /// Observe the actual live gates on each decision and both reads of
    /// its receipt. A scripted age replaces only the final clock samples.
    /// # Panics
    /// Refuse a comparison on a wrong position or outside the active subscription.
    pub(super) fn read(
        probe: &PassProbe<'_>,
        later: &[Arc<HistoryMappingOwner>],
        position: usize,
        edge: CatalogueRead,
    ) -> Instant {
        probe.check_read(position, RENEW, false);
        if let Some(observed) = correction_sample(probe, later, edge) {
            assert_eq!(position, 4);
            return observed;
        }
        let closing: bool = edge == CatalogueRead::Closing;
        check_refresh_gates(probe, later, position - 2, closing);
        let at: Instant = Instant::now();
        if closing {
            probe.checked.set(Some(at));
        }
        at
    }

    /// All six sends charge both records. A supported renewal can also defer
    /// only the final logical source if its doubled floor is still ahead.
    /// # Errors
    /// Refuse missing receipts, deadlines or completed comparisons.
    /// # Panics
    /// Distinguish an extra debit from the one earned polling decision.
    fn check_charges(
        renewal: &Replacement<'_>,
        reports: &ManagedProtectedCataloguePairReport,
        index: usize,
        after: &SourcePolicySnapshot,
    ) -> Result<(), Failure> {
        use super::ManagedProtectedTerminal;
        let before: &SourcePolicySnapshot = &renewal.paid[index];
        let base: Duration = Duration::from_millis(2);
        for (logical, old, new) in [
            (true, before.source(), after.source()),
            (false, before.endpoint(), after.endpoint()),
        ] {
            assert_eq!(old.interval(), base);
            assert_eq!(new.interval(), old.interval());
            if reports.first().series().is_empty() {
                assert_eq!(new.revision(), old.revision());
                assert_eq!(new.floor(), old.floor());
                continue;
            }
            let last: &ManagedProtectedCatalogueReport =
                reports.second().unwrap_or_else(|| reports.first());
            let receipt: &crate::ManagedProtectedReceipt = reports.first().series()[index]
                .first()
                .ok_or(Failure::Control)?;
            let earliest: Instant = old.floor().ok_or(Failure::Control)?.max(renewal.at);
            assert!(receipt.application_clock_captures()[0].monotonic_after() >= earliest);
            let ManagedProtectedTerminal::Ordinary(terminal) = last.series()[index].terminal()
            else {
                return Err(Failure::Control);
            };
            let sent: Instant = terminal.application_clock_captures()[0].monotonic_after();
            if reports.second().is_none() {
                assert_eq!(new.revision(), old.revision() + 3);
                assert_eq!(new.floor(), sent.checked_add(base));
                continue;
            }
            let through: Instant = last
                .operator_decision()
                .and_then(Result::ok)
                .ok_or(Failure::Control)?
                .checked_at();
            let extended: Instant = sent
                .checked_add(Duration::from_millis(4))
                .ok_or(Failure::Deadline)?;
            let credit: bool = logical && index == 1 && through < extended;
            assert_eq!(
                new.revision(),
                old.revision() + 6 + u64::from(credit),
                "charge {index}, logical {logical}"
            );
            assert_eq!(
                new.floor(),
                if credit {
                    Some(extended)
                } else {
                    sent.checked_add(base)
                }
            );
        }
        Ok(())
    }

    /// At either replacement, preserve the original epochs and charged work.
    /// The next installation records the state before any of its own sends.
    /// # Errors
    /// Preserve a failed history or charge observation.
    /// # Panics
    /// One failed preparation spends an attempt and sends nothing.
    fn inspect(
        renewal: &Replacement<'_>,
        reports: &ManagedProtectedCataloguePairReport,
        later: Option<&Replacement<'_>>,
        gap: Gap,
        close: Option<NonZeroU32>,
    ) -> Result<(), Failure> {
        let authority: &SourcePolicyAuthority = renewal.probe.authority;
        let positions: &[SourceConfigurationSnapshot] = renewal.probe.positions;
        let accepted: bool = gap == Gap::AtHandoff;
        let initial: &ManagedProtectedCatalogueReport = reports.first();
        assert_eq!(initial.power_unregistration_error(), close);
        let live: Vec<PassEpoch>;
        let paid: [SourcePolicySnapshot; 2];
        let (rows, debits): (&[PassEpoch], &[SourcePolicySnapshot; 2]) = if let Some(next) = later {
            (&next.before, &next.paid)
        } else {
            live = pass_epochs(authority, positions)?;
            paid = charges(authority)?;
            (&live, &paid)
        };
        for (index, after) in debits.iter().enumerate() {
            check_charges(renewal, reports, index, after)?;
        }
        if matches!(gap, Gap::MissingStamp { .. } | Gap::Watched(_)) {
            return check_gap(renewal, reports, rows, gap);
        }
        check_epoch_prefix(&renewal.before, rows, if accepted { 2 } else { 0 });
        if matches!(gap, Gap::Detached | Gap::EarlyMapping) {
            assert_eq!(initial.series().len(), 2);
            assert!(reports.second().is_none() && initial.interruption().is_none());
            assert!(
                initial.idle_interruption().is_none()
                    && renewal.issued.prior_prediction().is_some()
            );
            assert!(
                initial
                    .operator_decision()
                    .is_some_and(|result| result.is_err())
            );
            return super::super::check_collection(
                &renewal.probe,
                initial,
                if gap == Gap::EarlyMapping {
                    ProtectedReceiptAdmission::MappingValidity
                } else {
                    ProtectedReceiptAdmission::MappingWithdrawn
                },
            );
        }
        if !accepted {
            assert!(initial.series().is_empty() && reports.second().is_none());
            let refusal: &SourceProtectedProbeFailure =
                initial.interruption().ok_or(Failure::Control)?;
            assert_eq!(refusal.labels(), ("currentness", "control"));
            assert_eq!(refusal.power_unregistration_error(), close);
            assert_eq!(
                initial.idle_interruption(),
                (gap == Gap::IdleResume).then_some(ManagedPowerObservation::Invalidated)
            );
            assert!(renewal.issued.prior_prediction().is_some());
            return Ok(());
        }
        check_pair(reports, close)?;
        assert!(renewal.issued.prior_prediction().is_none());
        assert!(
            reports
                .intermediate_decision(1)
                .ok_or(Failure::Control)?
                .settled_difference()
                .is_none()
        );
        let last: &ManagedProtectedCatalogueReport = reports.second().ok_or(Failure::Control)?;
        for (member, epoch) in last.series().iter().zip(rows) {
            check_series_evidence(member, epoch)?;
        }
        let end: ProtectedOperatorObservation = observation(last)?;
        assert_eq!(end.settled_difference(), None);
        let difference: time_core::FixtureForecastDifference = end
            .frequency()
            .and_then(time_core::FixtureConditionedFrequency::forecast_difference)
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        let (left, right): (i128, i128) = difference.bounds_q33();
        assert!(left <= 0 && right >= 0);
        Ok(())
    }

    /// Require the actual successful projection from this pass.
    /// # Errors
    /// Withhold credit on missing support or a closing refusal.
    fn observation(
        report: &ManagedProtectedCatalogueReport,
    ) -> Result<ProtectedOperatorObservation, Failure> {
        report
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)
    }

    /// Compare the first fresh support and the previous fit at one instant.
    /// # Errors
    /// Propagate a lost or ineligible original controller observation.
    /// # Panics
    /// Check the actual signed shift, age and support independently of the forecast.
    fn compare(
        previous: &ManagedProtectedCataloguePairReport,
        renewed: &ManagedProtectedCataloguePairReport,
        ordinal: u64,
    ) -> Result<(), Failure> {
        let initial: ProtectedOperatorObservation = observation(previous.first())?;
        let last: ProtectedOperatorObservation =
            observation(previous.second().ok_or(Failure::Control)?)?;
        let current: ProtectedOperatorObservation = observation(renewed.first())?;
        let support: time_core::FixtureOperatorSupport = current
            .reference_update()
            .and_then(time_core::FixtureReferenceUpdate::estimate)
            .and_then(time_core::FixtureConditionedCombination::operator_support)
            .ok_or(Failure::Control)?;
        let adjustment: f64 = if ordinal == 41 {
            3.0 / 65_536.0
        } else {
            let estimate: &time_core::FixtureConditionedCombination = last
                .reference_update()
                .and_then(time_core::FixtureReferenceUpdate::estimate)
                .ok_or(Failure::Control)?;
            assert_eq!(ordinal, 42);
            if estimate.phase_seconds() > 0.0 {
                -3.0 / 131_072.0
            } else {
                -1.0 / 131_072.0
            }
        };
        let result: Check = super::super::check_difference(
            &initial,
            &last,
            &current,
            support,
            (ordinal, adjustment),
        );
        assert!(result.is_ok(), "old prediction {ordinal}: {result:?}");
        let (low, high): (i128, i128) = current
            .settled_difference()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?
            .bounds_q33();
        assert!(low <= 0 && high >= 0);
        Ok(())
    }

    /// Retain the actual two histories at every full-pass projection.
    /// Empty before the original seed. No receipt, clock or lease is extended.
    #[derive(Default)]
    struct SettledWall {
        /// Signed sum of the admitted total deliveries, before grid rounding.
        delivered_seconds: Cell<f64>,
        /// Seed and renewal on the initial chart and both replacements.
        epochs: [OnceCell<Vec<PassEpoch>>; 6],
    }

    impl SettledWall {
        /// Add only the movement retained by the admitted receipt. Both
        /// fixture totals are exact dyadic seconds. Neither the transient
        /// rate nor elapsed time since delivery is an additional movement.
        /// # Errors
        /// Reject missing delivery, arithmetic failure or a lost bound.
        fn apply(&self, receipt: time_core::FixtureRateReceipt) -> Result<(), Failure> {
            let (delivered, error): (f64, f64) = receipt
                .movement_seconds()
                .map_err(|_| Failure::Control)?
                .ok_or(Failure::Control)?;
            // Each modeled interval has far less than 1 ns arithmetic
            // error. Even two such bounds cannot cross the closest rounding
            // tie (more than 3 ns away at −5/131072 s).
            let total: f64 = self.delivered_seconds.get() + delivered;
            if !total.is_finite() || !(0.0..1.0e-9).contains(&error) {
                return Err(Failure::Control);
            }
            self.delivered_seconds.set(total);
            Ok(())
        }

        /// Apply the cumulative signed displacement to the original era-one
        /// reading. Round at capture on a grid common to Linux and Windows.
        /// # Errors
        /// Refuse a missing origin, off-grid reading or arithmetic overflow.
        fn capture(&self, origin: Option<SystemTime>) -> Result<SystemTime, SubmitError> {
            let base: SystemTime = origin.ok_or(SubmitError::Control)?;
            let ticks: f64 = (self.delivered_seconds.get() * 10_000_000.0).round_ties_even();
            let offset: Duration = Duration::try_from_secs_f64(ticks.abs() / 10_000_000.0)
                .map_err(|_| SubmitError::Control)?;
            if !offset.subsec_nanos().is_multiple_of(100) {
                return Err(SubmitError::Control);
            }
            if ticks < 0.0 {
                base.checked_sub(offset)
            } else {
                base.checked_add(offset)
            }
            .ok_or(SubmitError::Control)
        }

        /// Sample before the comparison acquires the histories. An odd
        /// submission count is an incomplete pass, never a full pair.
        /// # Panics
        /// Require a single snapshot per complete pair with readable rows.
        fn snapshot(&self, probe: &PassProbe<'_>, sent: usize) {
            if sent.is_multiple_of(2) {
                assert!((2..=12).contains(&sent));
                let epochs: Result<Vec<PassEpoch>, Failure> =
                    pass_epochs(probe.authority, probe.positions);
                let recorded: bool = epochs.is_ok_and(|rows: Vec<PassEpoch>| -> bool {
                    self.epochs[sent / 2 - 1].set(rows).is_ok()
                });
                assert!(recorded, "full-pass measurement after job {sent}");
            }
        }

        /// Both intervals run for 1/128 active second. Ordinal 41 delivers
        /// −3/512 of that interval. Ordinal 42 delivers +1/1024, including
        /// baseline, even though the transient contribution is negative.
        /// Round cumulative movement once per capture to the nearest 100 ns.
        /// # Errors
        /// Reject a missing pass, projection, operator or ordinary receipt.
        /// # Panics
        /// Verify all 108 original readings, 36 rows and six combined phases.
        fn check(&self, pairs: [&ManagedProtectedCataloguePairReport; 3]) -> Result<(), Failure> {
            for (turn, (pair, retreat_ns)) in
                pairs.into_iter().zip([0_u32, 45_800, 38_100]).enumerate()
            {
                let wall: SystemTime = std::time::UNIX_EPOCH
                    .checked_add(Duration::from_secs(2_802_929_246))
                    .and_then(|t: SystemTime| -> Option<SystemTime> {
                        t.checked_sub(Duration::from_nanos(u64::from(retreat_ns)))
                    })
                    .ok_or(Failure::Control)?;
                let passes: [&ManagedProtectedCatalogueReport; 2] =
                    [pair.first(), pair.second().ok_or(Failure::Control)?];
                for (index, report) in passes.into_iter().enumerate() {
                    let rows: &[PassEpoch] = self.epochs[2 * turn + index]
                        .get()
                        .ok_or(Failure::Control)?;
                    assert_eq!((rows.len(), report.series().len()), (2, 2));
                    let decision: ProtectedOperatorObservation = observation(report)?;
                    let at: u64 = decision.projection_coordinate().nanoseconds();
                    let mut inputs: [(f64, f64); 2] = [(0.0, 0.0); 2];
                    for (position, (member, epoch)) in report.series().iter().zip(rows).enumerate()
                    {
                        check_series_evidence(member, epoch)?;
                        let super::ManagedProtectedTerminal::Ordinary(last) = member.terminal()
                        else {
                            return Err(Failure::Control);
                        };
                        for receipt in [
                            member.first().ok_or(Failure::Control)?,
                            member.middle().ok_or(Failure::Control)?,
                            last,
                        ] {
                            for reading in receipt.application_clock_captures() {
                                assert!(
                                    reading.utc() == wall,
                                    "wall at turn {turn}, operator {position}"
                                );
                            }
                        }
                        inputs[position] =
                            measured_input(epoch, at, retreat_ns, [1 << 23, -(1 << 22)][position])?;
                    }
                    let [(left, a), (right, b)]: [(f64, f64); 2] = inputs;
                    let expected: f64 = (left * b + right * a) / (a + b);
                    let estimate: &time_core::FixtureConditionedCombination = decision
                        .reference_update()
                        .and_then(time_core::FixtureReferenceUpdate::estimate)
                        .ok_or(Failure::Control)?;
                    let tolerance: f64 = 32.0 * f64::EPSILON * left.abs().max(right.abs()).max(1.0);
                    assert!(
                        (estimate.phase_seconds() - expected).abs() <= tolerance,
                        "settled phase at turn {turn}, pass {index}"
                    );
                }
            }
            Ok(())
        }
    }

    /// Recover phase at projection and root distance from each actual fit.
    /// The terminal authenticated pulse changes only the newest phase. Its
    /// fit reports a correction relative to that row, including half ticks.
    /// # Errors
    /// Refuse a projection earlier than the terminal observation.
    /// # Panics
    /// Check the exact signed phase numerator of every contributing row.
    fn measured_input(
        epoch: &PassEpoch,
        at: u64,
        retreat_ns: u32,
        pulse_q33: i32,
    ) -> Result<(f64, f64), Failure> {
        const BASE_Q33: i32 = -570_416_573;
        for (row, pulse) in epoch.rows.iter().zip([0, 0, pulse_q33]) {
            let expected: i128 =
                i128::from(BASE_Q33 + pulse) * 1_000_000_000 + (i128::from(retreat_ns) << 33);
            assert!(row.phase == expected, "settled observation numerator");
        }
        let elapsed: Duration = Duration::from_nanos(
            at.checked_sub(epoch.rows[2].midpoint_ns)
                .ok_or(Failure::Control)?,
        );
        let age: f64 = elapsed.as_secs_f64() - if epoch.rows[2].half { 0.5e-9 } else { 0.0 };
        assert!(age >= 0.0);
        let anchor: f64 = f64::from(BASE_Q33 + pulse_q33) / 8_589_934_592.0
            + f64::from(retreat_ns) / 1_000_000_000.0;
        let phase: f64 =
            anchor + f64::from_bits(epoch.fit[0][0]) + age * f64::from_bits(epoch.fit[1][0]);
        let [delay, dispersion, skew]: [f64; 3] = epoch.root_terms.map(f64::from_bits);
        Ok((phase, delay + dispersion + age * skew))
    }

    /// The scripted registrar may return a chosen close status. Windows
    /// owns the actual subscription and must confirm its own release.
    #[derive(Clone, Copy)]
    enum Watch {
        /// Keep the deliberate close failure separate from the job result.
        Scripted(Option<NonZeroU32>),
        /// Use the single process registration in a dedicated test process.
        #[cfg(windows)]
        Windows,
    }

    impl Watch {
        /// Only the scripted path permits a failed close in these trials.
        const fn expected_error(self) -> Option<NonZeroU32> {
            match self {
                Self::Scripted(error) => error,
                #[cfg(windows)]
                Self::Windows => None,
            }
        }
    }

    /// Observe the original process, provider and single retirement edge.
    struct Dispatch {
        /// Slot shared across every submission.
        slot: &'static WorkerSlot,
        /// One process-wide attempt for the entire sequence.
        admission: &'static ProcessAdmission,
        /// Identity observed inside each submitted job.
        witness: Arc<OnceLock<Weak<()>>>,
        /// Observe the moved-wall trial without changing the static cases.
        wall: Option<SettledWall>,
        /// Absolute submission count just before the current pair.
        start: Cell<usize>,
        /// Applied calls to the real submit edge.
        sent: Cell<usize>,
        /// Actual reading supplied to the first handoff, even on refusal.
        first_handoff: OnceCell<Instant>,
        /// Actual common reading returned on the first post-movement pass.
        gap_projection: OnceCell<Instant>,
        /// Independent handoff after the second response, even on reversal.
        second_handoff: OnceCell<Instant>,
        /// Observer closure after this invocation retires its worker loan or owner.
        closed: OnceCell<(Observation, Option<usize>)>,
        /// Binding selected before the first submission.
        watch: Watch,
    }

    impl Dispatch {
        /// Start with no provider, observed handoffs, submissions or cleanup.
        fn new(
            worker: &PassWorker<ManagedWorker>,
            watch: Watch,
            wall: Option<SettledWall>,
        ) -> Self {
            Self {
                slot: worker.slot,
                admission: worker.admission,
                witness: Arc::clone(&worker.witness),
                wall,
                start: Cell::new(0),
                sent: Cell::new(0),
                first_handoff: OnceCell::new(),
                gap_projection: OnceCell::new(),
                second_handoff: OnceCell::new(),
                closed: OnceCell::new(),
                watch,
            }
        }

        /// Install exactly once between completed turns under this provider.
        /// # Panics
        /// Require the same active worker and the full preceding pass.
        fn activate<'a>(
            &self,
            parent: Option<&'a PassProbe<'_>>,
            (issued, at, receipt): CatalogueInstallation,
            jobs: &RefCell<Vec<Option<HistoryMappingLease>>>,
            (issuers, destination): (
                &'a OnceCell<Vec<Arc<HistoryMappingOwner>>>,
                &OnceCell<Replacement<'a>>,
            ),
            (gap, onward): (Gap, Option<Gap>),
        ) {
            assert_eq!(self.sent.get(), if onward.is_some() { 4 } else { 8 });
            self.start.set(self.sent.get());
            let result: Result<(), Failure> = parent
                .ok_or(Failure::Control)
                .and_then(|probe: &'a PassProbe<'_>| {
                    self.between(probe.cutoff);
                    install(probe, issued, at, issuers, jobs, gap, onward)
                })
                .and_then(|next: Replacement<'a>| {
                    if let Some(wall) = &self.wall {
                        wall.apply(receipt)?;
                    }
                    destination.set(next).map_err(|_| Failure::Control)
                });
            assert_eq!(result, Ok(()));
        }

        /// Decide once after observing the missing stamp, before final cleanup.
        /// No new chart or accounting credit follows from requesting the work.
        /// # Errors
        /// Propagate an unavailable issuer, watch, lease or power delivery.
        /// # Panics
        /// Require the original live observer, debits and ordered final take.
        fn request<'a>(
            &self,
            reports: &ManagedProtectedCataloguePairReport,
            renewal: Option<&'a Replacement<'_>>,
            jobs: &RefCell<Vec<Option<HistoryMappingLease>>>,
            issuers: &'a OnceCell<Vec<Arc<HistoryMappingOwner>>>,
            fresh: &OnceCell<Replacement<'a>>,
            trial: Request,
        ) -> Result<bool, Failure> {
            let gap: &Replacement<'_> = renewal.ok_or(Failure::Control)?;
            self.between(gap.probe.cutoff);
            assert_eq!(self.sent.get(), 6);
            inspect(gap, reports, None, Gap::Watched(trial), None)?;
            check_successor(&gap.issued, gap.probe.positions)?;
            let target: &Arc<PowerTarget> = gap.probe.observer.get().ok_or(Failure::Control)?;
            assert!(target.lock_after_pass().is_ok());
            // At the join only the acquisition and the two observed passes
            // hold this target. The persistent callback owns one more claim.
            let owners: usize = match self.watch {
                Watch::Scripted(_) => 3,
                #[cfg(windows)]
                Watch::Windows => 4,
            };
            assert_eq!(Arc::strong_count(target), owners);
            match trial {
                Request::BeforeProcessing => return Err(Failure::Control),
                Request::Decline => return Ok(false),
                Request::Suspend => target.deliver(PowerEvent::Suspending)?,
                Request::Resume => target.deliver(PowerEvent::AutomaticResume)?,
                Request::PowerCycle => {
                    target.deliver(PowerEvent::Suspending)?;
                    target.deliver(PowerEvent::AutomaticResume)?;
                }
                Request::Measure
                | Request::AtProcessing
                | Request::BeforeProjection
                | Request::AtProjection
                | Request::Withdraw => {}
            }
            let projection: Instant = *self.gap_projection.get().ok_or(Failure::Control)?;
            let earliest: Option<Instant> = match trial {
                Request::BeforeProjection | Request::AtProjection => {
                    let lower: Instant = projection.checked_sub(TICK).ok_or(Failure::Deadline)?;
                    // Either origin would pass the preceding job's own guard.
                    for source in gap.probe.positions {
                        let floor: Instant = gap
                            .probe
                            .authority
                            .history_slot(source)
                            .map_err(Failure::SourcePolicy)?
                            .floor()
                            .ok_or(Failure::Control)?;
                        assert!(floor < lower);
                    }
                    Some(lower)
                }
                _ => None,
            };
            let (mut measured, leases): (Replacement<'a>, Vec<Option<HistoryMappingLease>>) =
                return_inputs(
                    gap,
                    self.wall.as_ref().ok_or(Failure::Control)?,
                    reports.first(),
                    issuers,
                    earliest,
                )?;
            // Both leases cover both neighbors. Move only the first job's
            // preparation, so mapping validity cannot explain the refusal.
            if trial == Request::AtProjection {
                measured.at = projection;
            }
            measured
                .probe
                .observer
                .set(Arc::clone(target))
                .map_err(|_| Failure::Control)?;
            fresh.set(measured).map_err(|_| Failure::Control)?;
            let unused: Vec<Option<HistoryMappingLease>> = jobs.replace(leases);
            assert_eq!(unused.len(), 4);
            assert!(unused[..2].iter().all(Option::is_none));
            assert!(unused[2..].iter().all(Option::is_some));
            assert_eq!(self.start.replace(self.sent.get()), 4);
            Ok(true)
        }

        /// Confirm that only this process's provider remains between jobs.
        /// # Panics
        /// Reject premature retirement or any outstanding worker.
        fn between(&self, cutoff: Instant) {
            assert!(self.closed.get().is_none());
            assert_eq!(self.slot.observer().poll_until(cutoff), Observation::Taken);
            assert_eq!(self.witness.get().map(Weak::strong_count), Some(1));
        }

        /// Route each clock sample to the active turn. Record the initial
        /// handoff before the consumer can accept or withhold it.
        /// # Panics
        /// Require the original provider and at most one first handoff.
        fn sample(
            &self,
            probe: &PassProbe<'_>,
            later: &[Arc<HistoryMappingOwner>],
            fresh: Option<&Replacement<'_>>,
            gap: Gap,
            edge: CatalogueRead,
        ) -> Instant {
            self.between(probe.cutoff);
            let sent: usize = self.sent.get();
            if edge == CatalogueRead::Projection
                && let Some(wall) = &self.wall
            {
                wall.snapshot(probe, sent);
            }
            let at: Instant = if let Some(next) = fresh {
                read(&next.probe, &next.renewed, sent - self.start.get(), edge)
            } else {
                read(probe, later, sent, edge)
            };
            if sent == 6 && edge == CatalogueRead::Projection {
                // Keep the missing first stamp and the healthy second fit.
                // Only the ordering of the projection against job six varies.
                let projected: Instant = match gap {
                    Gap::Watched(Request::AtProcessing | Request::BeforeProcessing) => {
                        let joined: Option<Instant> = probe
                            .authority
                            .history_slot(&probe.positions[1])
                            .ok()
                            .and_then(|slot| slot.floor());
                        let sample: Option<Instant> =
                            if gap == Gap::Watched(Request::BeforeProcessing) {
                                joined.and_then(|floor: Instant| floor.checked_sub(TICK))
                            } else {
                                joined
                            };
                        assert!(sample.is_some() && joined <= Some(at));
                        sample.unwrap_or(at)
                    }
                    _ => at,
                };
                assert_eq!(self.gap_projection.set(projected), Ok(()));
                return projected;
            }
            if edge == CatalogueRead::Handoff {
                assert!(
                    sent == self.start.get() + 4 && matches!(sent, 4 | 8 | 10),
                    "unexpected controller after {sent} jobs"
                );
                let record: &OnceCell<Instant> = if sent == 4 {
                    &self.first_handoff
                } else {
                    &self.second_handoff
                };
                assert_eq!(record.set(at), Ok(()));
            }
            at
        }

        /// Attach one original lease. Only the first job on the new clock
        /// can receive the one-tick reversal challenge.
        /// # Panics
        /// Require every previous job taken with provider ownership intact.
        fn prepare(
            &self,
            probe: &PassProbe<'_>,
            fresh: Option<&Replacement<'_>>,
            jobs: &mut [Option<HistoryMappingLease>],
            gap: Gap,
            index: usize,
            config: &mut Config,
        ) -> Option<HistoryMappingLease> {
            let count: usize = self.sent.get();
            let current: &PassProbe<'_> = fresh.map_or(probe, |next: &Replacement<'_>| &next.probe);
            let mapping: Option<HistoryMappingLease> = current.prepare_position(
                (self.slot, &self.witness),
                jobs,
                (count - self.start.get(), index),
                RENEW,
                config,
            );
            if count == self.start.get()
                && let Some(next) = fresh
            {
                self.between(probe.cutoff);
                config.fixture_origin = if gap == Gap::BeforeHandoff {
                    next.at.checked_sub(TICK)
                } else {
                    Some(next.at)
                };
                assert!(config.fixture_origin.is_some());
            }
            mapping
        }

        /// A missing-stamp trial requests a second invocation only after
        /// inspecting the first. Otherwise end provider custody at cleanup.
        /// # Errors
        /// Propagate the first invocation failure without retrying it.
        fn submit(
            &self,
            probe: &PassProbe<'_>,
            inputs: &mut CatalogueInputs<'_>,
            worker: PassWorker<ManagedWorker>,
            gap: Gap,
        ) -> Result<CompletedDispatch, Failure> {
            if matches!(gap, Gap::MissingStamp { .. }) {
                Ok((
                    self.execute(probe, inputs, worker.lend(), gap)?,
                    Some(worker),
                ))
            } else {
                Ok((self.execute(probe, inputs, worker, gap)?, None))
            }
        }

        /// Arm the original target while the first reservation is dormant.
        /// # Errors
        /// Reject duplicate attachment or failed native registration. Return
        /// the original native close result to the common retirement path.
        /// # Panics
        /// Reject a duplicate close or a retained native callback after release.
        fn register(
            &self,
            probe: &PassProbe<'_>,
            target: Arc<PowerTarget>,
        ) -> Result<impl FnOnce() -> Result<(), NonZeroU32>, ()> {
            let cutoff: Instant = probe.cutoff;
            assert_eq!(self.slot.observer().poll_until(cutoff), Observation::Busy);
            probe
                .observer
                .set(target)
                .map_err(|_: Arc<PowerTarget>| ())?;
            #[cfg(windows)]
            let (scripted, native) = match self.watch {
                Watch::Scripted(error) => (error, None),
                Watch::Windows => {
                    let original: &Arc<PowerTarget> = probe.observer.get().ok_or(())?;
                    let close =
                        crate::nts_ke_experiment::subscribe_managed_power(Arc::clone(original))?;
                    (None, Some((Arc::downgrade(original), close)))
                }
            };
            #[cfg(not(windows))]
            let Watch::Scripted(scripted) = self.watch;
            Ok(move || -> Result<(), NonZeroU32> {
                // Even a rejected spawn or a Stop before provider entry owns
                // this close. Judge the observations after the original result.
                let observed: (Observation, Option<usize>) = (
                    self.slot.observer().poll_until(cutoff),
                    self.witness.get().map(Weak::strong_count),
                );
                #[cfg(windows)]
                if let Some((capture, close)) = native {
                    let before: usize = capture.strong_count();
                    let result: Result<(), NonZeroU32> = close();
                    assert!(self.closed.set(observed).is_ok());
                    assert_eq!(capture.strong_count().checked_add(1), Some(before));
                    return result;
                }
                assert!(self.closed.set(observed).is_ok());
                scripted.map_or(Ok(()), Err)
            })
        }

        /// Invoke the real owner. Vary only the worker's controlled edges.
        /// # Errors
        /// Preserve setup or worker errors before the first report.
        /// # Panics
        /// Check exclusive reservations, real dispatch, registration and release order.
        fn execute<Owner: std::borrow::Borrow<ManagedWorker>>(
            &self,
            probe: &PassProbe<'_>,
            inputs: &mut CatalogueInputs<'_>,
            worker: PassWorker<Owner>,
            gap: Gap,
        ) -> Result<ManagedProtectedCataloguePairReport, Failure> {
            let (case, utc): (Case, Option<SystemTime>) = series_vector(SeriesTrial::Aligned)?;
            let retained: bool = worker.retained;
            let result: ManagedProtectedCataloguePairReport = probe
                .authority
                .invoke_catalogue_for_test(
                    (
                        probe.positions,
                        probe.cutoff,
                        probe.comparison()?,
                        CataloguePasses::Refresh,
                    ),
                    || -> Owner { worker.owner },
                    |target: Arc<PowerTarget>| self.register(probe, target),
                    |reservation: SubmissionReservation,
                     selection: ProtectedRequests|
                     -> Result<SubmittedJob, SubmitError> {
                        let count: usize = self.sent.get();
                        assert!(
                            count < 12
                                && self.closed.get().is_none()
                                && probe.observer.get().is_some()
                        );
                        assert!(matches!(selection, ProtectedRequests::History));
                        let position: usize = count % 2;
                        assert!(matches!(
                            probe.authority.history_slot(&probe.positions[position]),
                            Err(SourcePolicyError::Contended)
                        ));
                        self.sent.set(count + 1);
                        submit_pass_member(
                            reservation,
                            selection,
                            (self.admission, Arc::clone(&self.witness)),
                            probe
                                .authority
                                .source(position)
                                .map_err(|_| SubmitError::Control)?,
                            if count == 4
                                && matches!(gap, Gap::MissingStamp { .. } | Gap::Watched(_))
                            {
                                (
                                    position,
                                    PassTrial::Complete,
                                    PassReplies::Missing(GapCase::Receive),
                                )
                            } else {
                                probe.submission_position(count - self.start.get(), RENEW)?
                            },
                            (
                                case,
                                match &self.wall {
                                    Some(wall) => Some(wall.capture(utc)?),
                                    None => utc,
                                },
                            ),
                            probe.cutoff,
                        )
                    },
                    inputs,
                )
                .map_err(|error: SourceProtectedProbeFailure| -> Failure {
                    eprintln!(
                        "catalogue {:?}, primary {:?}, stop failed {}, close {:?}",
                        error.labels(),
                        error.primary_labels(),
                        error.power_stop_failed(),
                        error.power_unregistration_error()
                    );
                    Failure::Control
                })?;
            // A cancellation after spawn is a joined terminal, not a launch
            // error. Surface its own cause and the independent observer close.
            if self.witness.get().is_none()
                && let [member] = result.first().series()
                && let super::ManagedProtectedTerminal::Refused(error) = member.terminal()
            {
                eprintln!(
                    "first job {:?}, power {:?}, close {:?}",
                    error.labels(),
                    member.power_observation(),
                    result.first().power_unregistration_error()
                );
                return Err(Failure::Control);
            }
            assert_eq!(
                self.closed.get(),
                Some(&(Observation::Taken, Some(usize::from(retained))))
            );
            assert_eq!(self.admission.claim().err(), Some(Failure::ProcessUsed));
            Ok(result)
        }
    }

    /// Require complete triplets and independent final observer status.
    /// # Errors
    /// Refuse missing or unsuccessful comparisons.
    /// # Panics
    /// Reject any incomplete or substituted operation.
    pub(super) fn check_pair(
        pair: &ManagedProtectedCataloguePairReport,
        close: Option<NonZeroU32>,
    ) -> Result<(), Failure> {
        for report in [pair.first(), pair.second().ok_or(Failure::Control)?] {
            assert_eq!(report.series().len(), 2);
            assert_eq!(report.power_unregistration_error(), close);
            assert!(report.interruption().is_none() && report.idle_interruption().is_none());
            assert!(
                report
                    .operator_decision()
                    .is_some_and(|decision| decision.is_ok())
            );
            for member in report.series() {
                assert_eq!(member.driver_work(), Case::NewestAdvertised.work().0);
                assert_eq!(
                    member.remaining_association_work(),
                    Case::NewestAdvertised.work().1
                );
                assert!(member.evidence().is_some());
            }
        }
        Ok(())
    }

    /// First close spends ordinal 41. Its reserved handoff alone can issue
    /// ordinal 42 on the complete fresh estimate.
    /// # Errors
    /// Propagate unavailable controlled inputs and failed settlement.
    /// # Panics
    /// Require one close per completed turn under every original lease.
    fn settle(
        original: (&PassProbe<'_>, &[Arc<HistoryMappingOwner>], &HistoryClock),
        fresh: Option<&Replacement<'_>>,
        report: &ProtectedOperatorObservation,
        turn: ReferenceTurn<'_, '_>,
        [gap, last]: [Gap; 2],
        operations: &Cell<usize>,
    ) -> Check {
        assert_eq!(operations.get(), usize::from(fresh.is_some()));
        operations.set(operations.get() + 1);
        if let Some(next) = fresh {
            assert_ne!(gap, Gap::EarlyMapping, "loan after an early mapping");
            assert!(next.issued.in_use());
            check_refresh_gates(&next.probe, &next.renewed, 2, true);
            return next_request(report, turn, Condition::Issued(last.response()));
        }
        let delivery: Delivery = match gap {
            Gap::Unconfirmed => Delivery::Abandoned,
            Gap::NoTransfer => Delivery::Brief,
            _ => Delivery::Continue,
        };
        let (probe, later, clock): (&PassProbe<'_>, &[Arc<HistoryMappingOwner>], &HistoryClock) =
            original;
        assert!(clock.in_use());
        issue(
            probe,
            later,
            &clock.reference,
            report,
            turn.initial().ok_or("first loan")?,
            delivery,
        )
    }

    /// A completed invocation and the original provider only if retained
    /// for an explicit later request. No power subscription crosses this edge.
    type CompletedDispatch = (
        ManagedProtectedCataloguePairReport,
        Option<PassWorker<ManagedWorker>>,
    );

    /// An admitted pair still retains all individual refusal details.
    type Outcome = Result<ManagedProtectedCataloguePairReport, ProtectedReceiptAdmission>;

    /// The two turns borrow their original issuers for the whole measurement.
    /// Keep each result slot separately accessible after that turn completes.
    type TurnSlots<'leases, 'view, 'result> = (
        &'leases OnceCell<Vec<Arc<HistoryMappingOwner>>>,
        &'view OnceCell<Replacement<'leases>>,
        &'result mut Option<Outcome>,
    );

    /// Keep the leases, observer and individual reports with the same
    /// submitter through both transitions. No caller can hold the worker
    /// after a final take, except the separate subscription trial.
    /// # Errors
    /// Propagate chart preparation or an unavailable initial invocation.
    /// # Panics
    /// Require each request, withdrawal and controller only at its own edge.
    fn drive<'first, 'next>(
        dispatch: &Dispatch,
        worker: PassWorker<ManagedWorker>,
        original: (
            &'first PassProbe<'_>,
            &[Arc<HistoryMappingOwner>],
            &HistoryClock,
        ),
        [gap, last]: [Gap; 2],
        jobs: &RefCell<Vec<Option<HistoryMappingLease>>>,
        (issuers, fresh, follow): TurnSlots<'first, 'next, '_>,
        (observers, measured, final_read): TurnSlots<'next, '_, '_>,
    ) -> Result<CompletedDispatch, Failure> {
        let operations: Cell<usize> = Cell::new(0);
        let (probe, base): (&PassProbe<'_>, u32) = (original.0, next_capture_window());
        let active = || -> Option<&Replacement<'_>> { measured.get().or_else(|| fresh.get()) };
        let mut install_last = |installed: CatalogueInstallation| -> () {
            let parent: Option<&PassProbe<'_>> =
                fresh.get().map(|pass: &Replacement<'_>| &pass.probe);
            dispatch.activate(parent, installed, jobs, (observers, measured), (last, None));
        };
        let requested: Cell<bool> = Cell::new(false);
        let mut ask = |reports: &ManagedProtectedCataloguePairReport| -> bool {
            assert!(!requested.replace(true));
            let Gap::Watched(trial) = gap else {
                return false;
            };
            let choice: Result<bool, Failure> =
                dispatch.request(reports, fresh.get(), jobs, observers, measured, trial);
            assert!(choice.is_ok(), "inspect the original gap: {choice:?}");
            choice == Ok(true)
        };
        let transition: CatalogueTransition<'_> = match (gap, last) {
            // A rejected early lease lacks the authenticated missing stamp.
            // Its explicit request must stop before the callback.
            (Gap::Watched(_), _) | (Gap::EarlyMapping, Gap::AtHandoff) => {
                CatalogueTransition::Request(&mut ask)
            }
            _ => CatalogueTransition::Successor(last.chart()?, &mut install_last),
        };
        let withdrawn: Cell<bool> = Cell::new(false);
        let mut inputs: CatalogueInputs<'_> = CatalogueInputs {
            prepare: &mut |index: usize, config: &mut Config| {
                dispatch.prepare(
                    probe,
                    active(),
                    &mut jobs.borrow_mut(),
                    if measured.get().is_some() { last } else { gap },
                    index,
                    config,
                )
            },
            read: Some(&mut |edge: CatalogueRead| -> Instant {
                dispatch.sample(probe, original.1, active(), gap, edge)
            }),
            capture: &|guard, job| pass_captures(guard, job, (base, dispatch.sent.get()), Ordered),
            before_close: Some(&mut |estimate: Option<
                &time_core::FixtureConditionedCombination,
            >,
                                     support: Option<&time_core::FixtureOperatorSupport>|
             -> () {
                if gap == Gap::Watched(Request::Withdraw)
                    && let Some(pass) = measured.get()
                {
                    assert_eq!(dispatch.sent.get(), 8);
                    assert!(!withdrawn.replace(true) && estimate.is_some() && support.is_none());
                    assert_eq!(pass.probe.issuers[0].replace(None), Ok(()));
                }
            }),
            after_reference: Some(&|report: &ProtectedOperatorObservation,
                                    loan: Option<ReferenceTurn<'_, '_>>|
             -> () {
                if let Some(turn) = loan {
                    assert!(
                        measured.get().is_none() || gap.permits_feedback(),
                        "unexpected third loan"
                    );
                    let result: Check =
                        settle(original, active(), report, turn, [gap, last], &operations);
                    assert!(result.is_ok(), "settlement {gap:?} {last:?} {result:?}");
                }
            }),
            transpose_absence: None,
            continuation: Some([
                CatalogueContinuation {
                    transition: CatalogueTransition::Successor(
                        next_frames(43, if gap == Gap::WrongChart { 46 } else { 47 })?,
                        &mut |installed: CatalogueInstallation| -> () {
                            dispatch.activate(
                                Some(probe),
                                installed,
                                jobs,
                                (issuers, fresh),
                                (gap, Some(last)),
                            );
                        },
                    ),
                    result: follow,
                },
                CatalogueContinuation {
                    transition,
                    result: final_read,
                },
            ]),
        };
        let (pair, retained): CompletedDispatch =
            dispatch.submit(probe, &mut inputs, worker, gap)?;
        assert_eq!(
            requested.get(),
            matches!(gap, Gap::Watched(trial) if trial != Request::BeforeProcessing),
            "request after {gap:?}"
        );
        assert_eq!(withdrawn.get(), gap == Gap::Watched(Request::Withdraw));
        check_attempts(probe, dispatch, [gap, last], operations.get())?;
        Ok((pair, retained))
    }

    /// Exercise one declared sequence. Only the separate subscription
    /// controls lend the provider beyond the single observer retirement.
    /// # Errors
    /// Propagate setup, admission or comparison failures.
    /// # Panics
    /// Require first-turn chronology, fresh-only work and single cleanup.
    fn exercise(
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
        watch: Watch,
        wall: Option<SettledWall>,
        [gap, last]: [Gap; 2],
    ) -> Result<(), Failure> {
        let worker: PassWorker<ManagedWorker> = PassWorker::new(owners);
        let dispatch: &Dispatch = &Dispatch::new(&worker, watch, wall);
        let original: Arc<HistoryClock> =
            super::super::super::super::persistent_source::history_clock()?;
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22])?;
        let passes: PhaseLeases = phase_leases(&positions, &original)?;
        let mut probe: PassProbe<'_> =
            phase_probe(&authority, &positions, &passes.issuers, passes.cutoff);
        probe.accounting = Some(gap.accounting(AFTER));
        let jobs: RefCell<Vec<Option<HistoryMappingLease>>> = RefCell::new(passes.jobs);
        let issuers: OnceCell<Vec<Arc<HistoryMappingOwner>>> = OnceCell::new();
        let fresh: OnceCell<Replacement<'_>> = OnceCell::new();
        let observers: OnceCell<Vec<Arc<HistoryMappingOwner>>> = OnceCell::new();
        let measured: OnceCell<Replacement<'_>> = OnceCell::new();
        let mut follow: Option<Outcome> = None;
        let mut final_read: Option<Outcome> = None;
        let (pair, retained): CompletedDispatch = drive(
            dispatch,
            worker,
            (&probe, &passes.later, &original),
            [gap, last],
            &jobs,
            (&issuers, &fresh, &mut follow),
            (&observers, &measured, &mut final_read),
        )?;
        verify_first(&pair, dispatch, gap)?;
        challenge_handoff(&original, fresh.get(), &probe, [gap, last], dispatch)?;
        verify_next(
            &pair,
            follow.as_ref(),
            fresh.get(),
            [gap, last],
            dispatch,
            (final_read.as_ref(), measured.get()),
            retained,
        )
    }

    /// Try the reserved supplier itself, after the caller refused an
    /// out-of-order reading or crossed chart. Keep the movement spent.
    /// # Errors
    /// Require the original allocation and the attempted reading.
    /// # Panics
    /// The exact roster and a correct chart must not replace that reading.
    fn challenge_handoff(
        original: &Arc<HistoryClock>,
        fresh: Option<&Replacement<'_>>,
        probe: &PassProbe<'_>,
        gaps: [Gap; 2],
        dispatch: &Dispatch,
    ) -> Result<(), Failure> {
        let positions: &[SourceConfigurationSnapshot] = probe.positions;
        let (owner, frames, sampled): (
            &Arc<HistoryClock>,
            time_core::FixtureChartFrames,
            Option<Instant>,
        ) = match gaps {
            [Gap::LostRead | Gap::WrongChart | Gap::Revoked, _] => (
                original,
                next_frames(43, 47)?,
                dispatch.first_handoff.get().copied(),
            ),
            [
                Gap::AtHandoff,
                Gap::LostRead | Gap::WrongChart | Gap::Revoked,
            ] => (
                &fresh.ok_or(Failure::Control)?.issued,
                Gap::AtHandoff.chart()?,
                dispatch.second_handoff.get().copied(),
            ),
            _ => return Ok(()),
        };
        // A refused chart leaves a real handoff. A one-tick substitution
        // must still fail even with the proper replacement frames.
        if let Some(at) = sampled {
            let attempted: Instant = if gaps.contains(&Gap::WrongChart) {
                at.checked_add(TICK).ok_or(Failure::Deadline)?
            } else {
                at
            };
            assert_eq!(
                owner
                    .issue_successor(probe.authority, frames, Some((positions, attempted)))
                    .err(),
                Some(ProtectedReceiptAdmission::MappingUnavailable),
                "direct handoff {gaps:?}"
            );
        } else {
            assert!(gaps.contains(&Gap::Revoked));
        }
        if matches!(gaps[0], Gap::LostRead | Gap::Revoked | Gap::WrongChart) {
            let result: Result<bool, ProtectedReceiptAdmission> =
                match owner.successor(probe.authority, frames) {
                    Ok(next) => Ok(next
                        .closing()
                        .map_err(|_| Failure::Control)?
                        .pending_for(positions.iter())),
                    Err(reason) => Err(reason),
                };
            assert_eq!(
                result,
                Err(ProtectedReceiptAdmission::MappingUnavailable),
                "reserved successor after failed handoff {gaps:?}"
            );
            assert!(owner.for_handoff().is_ok());
        }
        Ok(())
    }

    /// Distinguish attempted preparation from an issued job and committed corrections.
    /// # Errors
    /// Preserve a lost history owner.
    /// # Panics
    /// Check every original attempt count including the refused boundary.
    fn check_attempts(
        probe: &PassProbe<'_>,
        dispatch: &Dispatch,
        [gap, last]: [Gap; 2],
        operations: usize,
    ) -> Result<(), Failure> {
        // Submissions and controller calls do not include a rejected dormant
        // reservation. The next invocation identifier does account for it.
        let (submitted, issued, counts): (usize, usize, [u64; 2]) = match (gap, last) {
            (Gap::Watched(request), _) => match request {
                Request::Measure | Request::AtProjection | Request::AtProcessing => (10, 2, [6, 6]),
                Request::Withdraw => (8, 1, [5, 5]),
                Request::Decline | Request::BeforeProcessing => (6, 1, [4, 4]),
                Request::BeforeProjection
                | Request::Suspend
                | Request::Resume
                | Request::PowerCycle => (6, 1, [5, 4]),
            },
            (Gap::AtHandoff, Gap::AtHandoff) => (12, 2, [7, 7]),
            (Gap::AtHandoff, Gap::Detached | Gap::EarlyMapping) => (10, 2, [6, 6]),
            (Gap::AtHandoff, Gap::BeforeHandoff | Gap::IdleResume) => (8, 2, [6, 5]),
            (Gap::AtHandoff, _) => (8, 2, [5, 5]),
            (Gap::EarlyMapping | Gap::MissingStamp { .. }, _) => (6, 1, [4, 4]),
            (Gap::BeforeHandoff | Gap::IdleResume, _) => (4, 1, [4, 3]),
            _ => (4, 1, [3, 3]),
        };
        assert_eq!(operations, issued);
        assert_eq!(dispatch.sent.get(), submitted);
        for (source, count) in probe.positions.iter().zip(counts) {
            let next: Option<NonZeroU64> = probe
                .authority
                .history_slot(source)
                .map_err(Failure::SourcePolicy)?
                .next_invocation();
            assert_eq!(next, NonZeroU64::new(count));
        }
        Ok(())
    }

    /// Preserve the first issue and both of its reads independently of
    /// whether the worker can begin a new acquisition.
    /// # Errors
    /// Propagate a failed or missing joined observation.
    /// # Panics
    /// No refused origin or lost authority may erase a paid first request.
    fn verify_first(
        pair: &ManagedProtectedCataloguePairReport,
        dispatch: &Dispatch,
        gap: Gap,
    ) -> Result<(), Failure> {
        use crate::ProtectedCorrectionObservation::{Acknowledged, Outstanding};
        let sample: Readback = gap.accounting(AFTER);

        let error: Option<NonZeroU32> = dispatch.watch.expected_error();
        check_pair(pair, error)?;
        let last: ProtectedOperatorObservation = pair
            .second()
            .and_then(ManagedProtectedCatalogueReport::operator_decision)
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        // A missing first record must never impersonate a lost reply or
        // cause an early return before the reversed reading is taken.
        if gap == Gap::Unconfirmed {
            assert_eq!(last.correction(), Some(Outstanding));
        } else {
            let Some(Acknowledged {
                ordinal,
                receipt,
                movement_age: Some(_),
                ..
            }) = last.correction()
            else {
                return Err(Failure::Control);
            };
            assert_eq!(ordinal.get(), 41);
            assert_eq!(
                receipt.kind(),
                time_core::FixtureRateSettlementKind::Cancelled
            );
        }
        let published: Instant = last
            .checked_at()
            .checked_add(AFTER)
            .ok_or(Failure::Control)?;
        if gap == Gap::Revoked {
            assert!(dispatch.first_handoff.get().is_none());
            return verify_handoff(&last, sample);
        }
        let expected_read: Option<Instant> = if gap == Gap::LostRead {
            published.checked_sub(TICK)
        } else {
            published.checked_add(TICK)
        };
        assert_eq!(
            dispatch
                .first_handoff
                .get()
                .copied()
                .ok_or(Failure::Control)?,
            expected_read.ok_or(Failure::Control)?
        );
        verify_handoff(&last, sample)
    }

    /// Inspect the second retirement, including a missing reservation or
    /// regressed reading even when no later measurement is admissible.
    /// # Errors
    /// Preserve a missing prediction, controller, or receipt.
    /// # Panics
    /// Require the ordinal, accounting read, effective movement and actual handoff.
    fn check_second(
        dispatch: &Dispatch,
        renewal: &Replacement<'_>,
        reports: &ManagedProtectedCataloguePairReport,
        gap: Gap,
    ) -> Result<(), Failure> {
        let response: Response = gap.response();
        let sample: Readback = renewal.probe.accounting.ok_or(Failure::Control)?;
        let expected: Condition = Condition::Issued(response);
        check_turn(reports, 1, expected, expected, sample)?;
        let last: ProtectedOperatorObservation =
            observation(reports.second().ok_or(Failure::Control)?)?;
        let published: Instant = last
            .checked_at()
            .checked_add(if gap == Gap::LostRead {
                AFTER
            } else {
                Duration::from_micros(31_250)
            })
            .ok_or(Failure::Deadline)?;
        let handoff: Option<Instant> = match gap {
            Gap::Revoked => None,
            Gap::LostRead => Some(published.checked_sub(TICK).ok_or(Failure::Control)?),
            _ => Some(published.checked_add(TICK).ok_or(Failure::Control)?),
        };
        assert_eq!(dispatch.second_handoff.get().copied(), handoff);
        let forecast: Option<time_core::FixtureSettledPrediction> =
            if response == Response::Immediate {
                None
            } else {
                Some(super::confirmed_prediction(&renewal.issued, reports)?)
            };
        check_receipt(
            &renewal.issued,
            response,
            last.closing_coordinate(),
            forecast.as_ref(),
        )?;
        if forecast.is_some() {
            assert_eq!(
                renewal
                    .issued
                    .successor(renewal.probe.authority, Gap::AtHandoff.chart()?)
                    .err(),
                Some(ProtectedReceiptAdmission::HistoryDuplicate)
            );
        }
        Ok(())
    }

    /// Replay the actual second handoff only after its successor has been issued.
    /// # Errors
    /// Preserve absent samples and invalid chart arguments.
    /// # Panics
    /// The transfer must stay spent and the retired chart must stay closed.
    fn check_spent_handoff(
        renewal: &Replacement<'_>,
        positions: &[SourceConfigurationSnapshot],
        last: Gap,
        dispatch: &Dispatch,
    ) -> Result<(), Failure> {
        let through: Instant = *dispatch.second_handoff.get().ok_or(Failure::Control)?;
        assert_eq!(
            renewal
                .issued
                .issue_successor(
                    renewal.probe.authority,
                    last.chart()?,
                    Some((positions, through))
                )
                .err(),
            Some(ProtectedReceiptAdmission::HistoryDuplicate)
        );
        assert_eq!(
            renewal.issued.for_handoff().err(),
            Some(crate::ProtectedHistoryError::MappingWithdrawn)
        );
        Ok(())
    }

    /// Check each admission separately. Refusal before installation must leave
    /// previous clocks and charges attributable to their actual producers.
    /// # Errors
    /// Preserve absence of a required attempted transition or a missing decision.
    /// # Panics
    /// No observation may borrow the next ordinal or clear spent work.
    /// Only an independently requested measured return may claim the loan.
    fn verify_next(
        pair: &ManagedProtectedCataloguePairReport,
        outcome: Option<&Outcome>,
        fresh: Option<&Replacement<'_>>,
        [gap, last]: [Gap; 2],
        dispatch: &Dispatch,
        (next, measured): (Option<&Outcome>, Option<&Replacement<'_>>),
        retained: Option<PassWorker<ManagedWorker>>,
    ) -> Result<(), Failure> {
        use ProtectedReceiptAdmission::{ForeignMapping, MappingUnavailable, MappingWithdrawn};
        let outcome: &Outcome = outcome.ok_or(Failure::Control)?;
        let refusal: Option<ProtectedReceiptAdmission> = match gap {
            Gap::Unconfirmed | Gap::LostRead | Gap::Revoked => Some(MappingUnavailable),
            Gap::NoTransfer => Some(MappingWithdrawn),
            Gap::WrongChart => Some(ForeignMapping),
            _ => None,
        };
        if let Some(reason) = refusal {
            assert_eq!(outcome.as_ref().err(), Some(&reason));
            assert!(fresh.is_none() && next.is_none() && measured.is_none());
            return Ok(());
        }
        let reports: &ManagedProtectedCataloguePairReport =
            outcome.as_ref().map_err(|_| Failure::Control)?;
        let renewal: &Replacement<'_> = fresh.ok_or(Failure::Control)?;
        if let Gap::Watched(trial) = gap {
            assert!(retained.is_none());
            return check_watch(pair, (renewal, reports), (next, measured), dispatch, trial);
        }
        inspect(
            renewal,
            reports,
            measured,
            gap,
            dispatch.watch.expected_error(),
        )?;
        let final_result: &Outcome = next.ok_or(Failure::Control)?;
        if gap != Gap::AtHandoff {
            assert!(measured.is_none() && dispatch.second_handoff.get().is_none());
            assert_eq!(final_result.as_ref().err(), Some(&MappingUnavailable));
            check_successor(&renewal.issued, renewal.probe.positions)?;
            if let Gap::MissingStamp { withdraw_return } = gap {
                return recover(
                    retained.ok_or(Failure::Control)?,
                    dispatch.wall.as_ref().ok_or(Failure::Control)?,
                    pair,
                    renewal,
                    reports.first(),
                    withdraw_return,
                );
            }
            return Ok(());
        }
        compare(pair, reports, 41)?;
        check_second(dispatch, renewal, reports, last)?;
        let reason: Option<ProtectedReceiptAdmission> = match last {
            Gap::Stationary | Gap::LostRead | Gap::Revoked => Some(MappingUnavailable),
            Gap::NoTransfer => Some(MappingWithdrawn),
            Gap::WrongChart | Gap::RetiredTarget(_, _) => Some(ForeignMapping),
            _ => None,
        };
        assert_eq!(
            final_result.as_ref().err(),
            reason.as_ref(),
            "second admission {last:?}"
        );
        if reason.is_some() {
            assert!(measured.is_none());
            return Ok(());
        }
        let acquired: &ManagedProtectedCataloguePairReport =
            final_result.as_ref().map_err(|_| Failure::Control)?;
        let new: &Replacement<'_> = measured.ok_or(Failure::Control)?;
        let positions: &[SourceConfigurationSnapshot] = new.probe.positions;
        check_spent_handoff(renewal, positions, last, dispatch)?;
        inspect(new, acquired, None, last, dispatch.watch.expected_error())?;
        check_observer(&new.issued, positions)?;
        if last == Gap::AtHandoff {
            compare(reports, acquired, 42)?;
            if let Some(wall) = &dispatch.wall {
                wall.check([pair, reports, acquired])?;
            }
            for report in [acquired.first(), acquired.second().ok_or(Failure::Control)?] {
                let decision: ProtectedOperatorObservation = observation(report)?;
                assert_eq!(
                    decision.emission().ok_or(Failure::Control)?.frames(),
                    Gap::AtHandoff.chart()?
                );
                assert!(
                    decision.correction().is_none() && decision.correction_at_handoff().is_none()
                );
                assert_eq!(decision.delivery, Ok(None));
            }
        }
        Ok(())
    }

    /// Bind each scenario to its own pair of one-use process resources.
    /// # Errors
    /// Preserve a missing producer or failed preparation.
    /// # Panics
    /// Each complete case must retire its own provider and observer.
    fn trials<const N: usize>(
        slots: &'static [WorkerSlot; N],
        claims: &'static [ProcessAdmission; N],
        cases: [[Gap; 2]; N],
        error: Option<NonZeroU32>,
    ) -> Result<(), Failure> {
        for ((slot, admission), gaps) in slots.iter().zip(claims).zip(cases) {
            exercise((slot, admission), Watch::Scripted(error), None, gaps)?;
        }
        Ok(())
    }

    /// A retained report can never borrow another pass's fresh slots.
    /// A new query has its own instant, independent of the original refusal.
    /// # Errors
    /// Propagate loss of the original request.
    /// # Panics
    /// Both historical readers must preserve the local refusal.
    fn check_gap_report(
        probe: &PassProbe<'_>,
        pass: &ManagedProtectedCatalogueReport,
        gap: Gap,
    ) -> Result<(), Failure> {
        use crate::nts_ke_experiment::managed_preview::CatalogueComparison;
        use crate::{ProtectedAgreementKind, ProtectedHistoryError};
        let request: CatalogueComparison = probe.comparison()?.ok_or(Failure::Control)?;
        let stale: ProtectedHistoryError = ProtectedHistoryError::Policy(SourcePolicyError::Stale);
        let at: Instant = Instant::now();
        assert_quorum(pass, Some((2, ProtectedAgreementKind::AvailabilityUnknown)));
        let refused: ProtectedHistoryError = if gap == Gap::Watched(Request::BeforeProcessing) {
            ProtectedHistoryError::Core(time_core::FixtureConditionedError::Chronology)
        } else {
            stale
        };
        assert_eq!(pass.operator_decision(), Some(Err(refused)));
        assert_eq!(
            pass.compare_at(probe.authority, at, request.horizon, request.quorum)
                .err(),
            Some(stale)
        );
        assert_eq!(
            pass.compare_operators_at(probe.authority, at, request.horizon, request.quorum)
                .err(),
            Some(stale)
        );
        Ok(())
    }

    /// Keep the old position and the newly committed neighbor distinct.
    /// # Errors
    /// Report absent receipts, clock, policy or measurement evidence.
    /// # Panics
    /// Require a missing authenticated receive stamp, no witness, no
    /// comparison, and no use of the old clock to excuse the missing input.
    fn check_gap(
        renewal: &Replacement<'_>,
        reports: &ManagedProtectedCataloguePairReport,
        rows: &[PassEpoch],
        gap: Gap,
    ) -> Result<(), Failure> {
        use super::ManagedProtectedTerminal;
        use crate::nts_ke_experiment::managed_preview::CatalogueComparison;
        let probe: &PassProbe<'_> = &renewal.probe;
        let pass: &ManagedProtectedCatalogueReport = reports.first();
        assert!(reports.second().is_none() && reports.intermediate_decision(1).is_none());
        assert!(pass.interruption().is_none() && pass.idle_interruption().is_none());
        assert!(probe.checked.get().is_none() && renewal.issued.prior_prediction().is_some());
        assert_eq!(pass.series().len(), 2);
        let absent: &crate::ManagedProtectedSeriesReport = &pass.series()[0];
        let ManagedProtectedTerminal::Ordinary(last) = absent.terminal() else {
            return Err(Failure::Control);
        };
        GapCase::Receive.check_admissions([
            absent.first().ok_or(Failure::Control)?,
            absent.middle().ok_or(Failure::Control)?,
            last,
        ]);
        assert_eq!(
            absent.unmeasured_admission(),
            Some(Err(ProtectedReceiptAdmission::ForeignMapping))
        );
        assert!(absent.evidence().is_none());
        check_same_epoch(&renewal.before[0], &rows[0]);
        assert!(!Weak::ptr_eq(
            &renewal.before[1].terminal,
            &rows[1].terminal
        ));
        check_series_evidence(&pass.series()[1], &rows[1])?;
        check_gap_report(probe, pass, gap)?;
        let request: CatalogueComparison = probe.comparison()?.ok_or(Failure::Control)?;
        assert_eq!(
            probe
                .authority
                .compare_protected_history(Instant::now(), request.horizon, request.quorum)
                .err(),
            Some(crate::ProtectedHistoryError::MappingWithdrawn)
        );
        Ok(())
    }

    /// Verify the original, already paid cooldown through the regular sender
    /// and then request all mappings again on the actual issued clock.
    /// # Errors
    /// Refuse a missing debit, authentication authority or lease.
    /// # Panics
    /// The refused send must not reach the transport or move either floor.
    fn fresh_jobs(
        gap: &Replacement<'_>,
        paid: &[SourcePolicySnapshot; 2],
        at: Instant,
    ) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
        use super::super::super::poll;
        let probe: &PassProbe<'_> = &gap.probe;
        let source: crate::SourceHandle =
            probe.authority.source(0).map_err(Failure::SourcePolicy)?;
        let due: Instant = paid[0].source().floor().ok_or(Failure::Control)?;
        poll::attempt(
            probe.authority,
            &probe.positions[0],
            &source,
            due.checked_sub(paid[0].source().interval())
                .ok_or(Failure::Deadline)?,
            due.checked_sub(TICK).ok_or(Failure::Deadline)?,
            poll::Attempt::Early,
        )?;
        let mut jobs: Vec<Option<HistoryMappingLease>> = Vec::new();
        for _ in 0..2 {
            jobs.extend(pass_leases_with(
                probe.positions,
                &gap.issued,
                at..probe.cutoff,
                INITIAL,
                47,
                |_: usize, _: &HistoryMappingOwner| -> () {},
            )?);
        }
        Ok(jobs)
    }

    /// Each reading follows the measured movement once, even across requests.
    /// # Errors
    /// A claimed complete pass must supply every original receipt.
    /// # Panics
    /// Refuse a lost movement or a second application at any position.
    fn check_shift(
        report: &ManagedProtectedCatalogueReport,
        shifted: SystemTime,
    ) -> Result<(), Failure> {
        assert_eq!(report.series().len(), 2);
        for member in report.series() {
            let super::ManagedProtectedTerminal::Ordinary(last) = member.terminal() else {
                return Err(Failure::Control);
            };
            for receipt in [
                member.first().ok_or(Failure::Control)?,
                member.middle().ok_or(Failure::Control)?,
                last,
            ] {
                for stamp in receipt.application_clock_captures() {
                    assert_eq!(stamp.utc(), shifted);
                }
            }
        }
        Ok(())
    }

    /// Reuse the real provider with a new power subscription.
    /// A withdrawal just after preparation must leave the old comparison
    /// and the ordered controller transfer individually available.
    /// # Errors
    /// Propagate failure of the separately requested acquisition.
    /// # Panics
    /// Distinguish staging, guarded publication and terminal issuance.
    fn request_again(
        worker: PassWorker<ManagedWorker>,
        fresh: &Replacement<'_>,
        jobs: Vec<Option<HistoryMappingLease>>,
        withdraw: bool,
    ) -> Result<ManagedProtectedCataloguePairReport, Failure> {
        let probe: &PassProbe<'_> = &fresh.probe;
        let stage: Cell<usize> = Cell::new(0);
        let calls: Cell<usize> = Cell::new(0);
        let (pair, count): (ManagedProtectedCataloguePairReport, usize) = probe.run_on(
            worker,
            RENEW,
            jobs,
            Some(&|report: &ProtectedOperatorObservation,
                   loan: Option<ReferenceTurn<'_, '_>>|
             -> () {
                assert!(!withdraw && fresh.issued.in_use());
                check_refresh_gates(probe, &fresh.renewed, 2, true);
                assert_eq!(calls.replace(1), 0);
                let result: Check = loan
                    .ok_or_else(|| "missing replacement controller".into())
                    .and_then(|turn: ReferenceTurn<'_, '_>| -> Check {
                        next_request(report, turn, Condition::Issued(Response::Immediate))
                    });
                assert!(result.is_ok(), "fresh issuance: {result:?}");
            }),
            &mut |edge: CatalogueRead| -> Instant {
                let projected: usize = stage.get() + usize::from(edge == CatalogueRead::Projection);
                read(probe, &fresh.renewed, 1 + projected, edge)
            },
            &mut |estimate: Option<&time_core::FixtureConditionedCombination>,
                  support: Option<&time_core::FixtureOperatorSupport>|
             -> () {
                let previous: usize = stage.get();
                assert!(support.is_none());
                assert_eq!(estimate.is_some(), previous != 1);
                stage.set(previous + 1);
                if withdraw {
                    assert_eq!(previous, 0);
                    assert_eq!(probe.issuers[0].replace(None), Ok(()));
                }
            },
        )?;
        assert_eq!(count, if withdraw { 2 } else { 4 });
        assert_eq!(stage.get(), if withdraw { 1 } else { 3 });
        assert_eq!(calls.get(), usize::from(!withdraw));
        if !withdraw {
            let issue: Condition = Condition::Issued(Response::Immediate);
            check_turn(
                &pair,
                calls.get(),
                issue,
                issue,
                probe.accounting.ok_or(Failure::Control)?,
            )?;
        }
        Ok(pair)
    }

    /// Prepare a separate request with all-new leases on the already
    /// issued chart. Preserve the original paid floors and exclusive cutoff.
    /// # Errors
    /// Refuse missing source history, jobs or wall measurement.
    /// # Panics
    /// Require exactly one movement before any new observation.
    fn return_inputs<'a>(
        gap: &'a Replacement<'_>,
        wall: &SettledWall,
        refused: &ManagedProtectedCatalogueReport,
        issuers: &'a OnceCell<Vec<Arc<HistoryMappingOwner>>>,
        lease_start: Option<Instant>,
    ) -> Result<(Replacement<'a>, Vec<Option<HistoryMappingLease>>), Failure> {
        let old: &PassProbe<'_> = &gap.probe;
        let paid: [SourcePolicySnapshot; 2] = charges(old.authority)?;
        let before: Vec<PassEpoch> = pass_epochs(old.authority, old.positions)?;
        let at: Instant = lease_start.unwrap_or_else(Instant::now);
        let jobs: Vec<Option<HistoryMappingLease>> = fresh_jobs(gap, &paid, at)?;
        issuers
            .set(originals(&jobs[..2]))
            .map_err(|_| Failure::Control)?;
        let renewed: Vec<Arc<HistoryMappingOwner>> = originals(&jobs[2..]);
        let mut probe: PassProbe<'a> = phase_probe(
            old.authority,
            old.positions,
            issuers.get().ok_or(Failure::Control)?,
            old.cutoff,
        );
        // The immediate zero-effect reply has its own accounting origin.
        let sample: Readback = Readback::Elapsed(Duration::from_micros(31_250));
        probe.accounting = Some(sample);
        let (_, origin): (Case, Option<SystemTime>) = series_vector(SeriesTrial::Aligned)?;
        let shifted: SystemTime = wall.capture(origin).map_err(|_| Failure::Control)?;
        assert_eq!(
            origin.and_then(|base: SystemTime| base.checked_sub(Duration::from_nanos(45_800))),
            Some(shifted)
        );
        check_shift(refused, shifted)?;
        probe.pass_walls = Some([shifted; 6]);
        let fresh: Replacement<'_> = Replacement {
            issued: Arc::clone(&gap.issued),
            at,
            before,
            paid,
            probe,
            renewed,
        };
        Ok((fresh, jobs))
    }

    /// Read both the withdrawn and completed return using the same oracle
    /// regardless of whether the caller retained the first subscription.
    /// # Errors
    /// Propagate missing history, charges, decisions and settlement.
    /// # Panics
    /// Require exact movement, stable controller ownership and a single 42.
    fn check_return(
        original: &ManagedProtectedCataloguePairReport,
        fresh: &Replacement<'_>,
        reports: &ManagedProtectedCataloguePairReport,
        withdraw: bool,
    ) -> Result<(), Failure> {
        let old: &PassProbe<'_> = &fresh.probe;
        let shifted: SystemTime = fresh.probe.pass_walls.ok_or(Failure::Control)?[0];
        check_shift(reports.first(), shifted)?;
        if let Some(last) = reports.second() {
            check_shift(last, shifted)?;
        }
        if withdraw {
            let pass: &ManagedProtectedCatalogueReport = reports.first();
            assert_eq!(
                pass.operator_decision(),
                Some(Err(crate::ProtectedHistoryError::MappingWithdrawn))
            );
            assert!(pass.interruption().is_none() && pass.power_unregistration_error().is_none());
            assert!(reports.second().is_none() && reports.intermediate_decision(1).is_none());
            assert!(
                fresh.probe.checked.get().is_none() && fresh.issued.prior_prediction().is_some()
            );
            let rows: Vec<PassEpoch> = pass_epochs(old.authority, old.positions)?;
            check_epoch_prefix(&fresh.before, &rows, 2);
            for (index, after) in charges(old.authority)?.iter().enumerate() {
                check_series_evidence(&pass.series()[index], &rows[index])?;
                check_charges(fresh, reports, index, after)?;
            }
            return check_successor(&fresh.issued, old.positions);
        }
        inspect(fresh, reports, None, Gap::AtHandoff, None)?;
        compare(original, reports, 41)?;
        let report: ProtectedOperatorObservation =
            observation(reports.second().ok_or(Failure::Control)?)?;
        check_receipt(
            &fresh.issued,
            Response::Immediate,
            report.closing_coordinate(),
            None,
        )?;
        assert!(
            !fresh
                .issued
                .closing()
                .map_err(|_| Failure::Control)?
                .pending_for(old.positions.iter())
        );
        Ok(())
    }

    /// Exercise another request after the first subscription retired. The
    /// provider stays alive, the earlier displacement applies just once, and
    /// neither the original cutoff nor the pending transfer is renewed.
    /// # Errors
    /// Preserve any failure to prepare, acquire or retire the owned work.
    /// # Panics
    /// Check the first comparison against 41 and the sole no-effect 42.
    fn recover(
        worker: PassWorker<ManagedWorker>,
        wall: &SettledWall,
        original: &ManagedProtectedCataloguePairReport,
        gap: &Replacement<'_>,
        refused: &ManagedProtectedCatalogueReport,
        withdraw: bool,
    ) -> Result<(), Failure> {
        let old: &PassProbe<'_> = &gap.probe;
        let issuers: OnceCell<Vec<Arc<HistoryMappingOwner>>> = OnceCell::new();
        let (fresh, jobs): (Replacement<'_>, Vec<Option<HistoryMappingLease>>) =
            return_inputs(gap, wall, refused, &issuers, None)?;
        let witness: Arc<OnceLock<Weak<()>>> = Arc::clone(&worker.witness);
        assert_eq!(witness.get().map(Weak::strong_count), Some(1));
        let reports: ManagedProtectedCataloguePairReport =
            request_again(worker, &fresh, jobs, withdraw)?;
        assert_eq!(witness.get().map(Weak::strong_count), Some(0));
        assert!(!Arc::ptr_eq(
            old.observer.get().ok_or(Failure::Control)?,
            fresh.probe.observer.get().ok_or(Failure::Control)?
        ));
        check_gap_report(
            old,
            refused,
            Gap::MissingStamp {
                withdraw_return: withdraw,
            },
        )?;
        check_return(original, &fresh, &reports, withdraw)
    }

    /// Check the original gap after retirement. A power event must stop
    /// before submission, and the watch closes once even on an empty attempt.
    /// # Errors
    /// Propagate missing reports, leases, submission facts or settlement.
    /// # Panics
    /// Preserve original power, identity, charge and retirement evidence.
    fn check_watch(
        original: &ManagedProtectedCataloguePairReport,
        (gap, refused): (&Replacement<'_>, &ManagedProtectedCataloguePairReport),
        (result, measured): (Option<&Outcome>, Option<&Replacement<'_>>),
        dispatch: &Dispatch,
        trial: Request,
    ) -> Result<(), Failure> {
        let old: &PassProbe<'_> = &gap.probe;
        assert_eq!(dispatch.witness.get().map(Weak::strong_count), Some(0));
        assert_eq!(
            dispatch.slot.observer().poll_until(old.cutoff),
            Observation::Taken
        );
        assert_eq!(
            refused.first().power_unregistration_error(),
            dispatch.watch.expected_error()
        );
        assert!(refused.second().is_none());
        if matches!(trial, Request::BeforeProcessing | Request::Decline) {
            if trial == Request::BeforeProcessing {
                let denied: &Outcome = result.ok_or(Failure::Control)?;
                assert_eq!(
                    denied.as_ref().err(),
                    Some(&ProtectedReceiptAdmission::MappingUnavailable)
                );
            } else {
                assert!(result.is_none());
            }
            assert!(measured.is_none() && dispatch.second_handoff.get().is_none());
            inspect(
                gap,
                refused,
                None,
                Gap::Watched(trial),
                dispatch.watch.expected_error(),
            )?;
            return check_successor(&gap.issued, old.positions);
        }
        check_gap_report(old, refused.first(), Gap::Watched(trial))?;
        let fresh: &Replacement<'_> = measured.ok_or(Failure::Control)?;
        let reports: &ManagedProtectedCataloguePairReport = result
            .and_then(|outcome: &Outcome| outcome.as_ref().ok())
            .ok_or(Failure::Control)?;
        assert_eq!(fresh.probe.cutoff, old.cutoff);
        assert!(Arc::ptr_eq(&gap.issued, &fresh.issued));
        assert!(Arc::ptr_eq(
            old.observer.get().ok_or(Failure::Control)?,
            fresh.probe.observer.get().ok_or(Failure::Control)?
        ));
        assert_eq!(
            reports.first().power_unregistration_error(),
            dispatch.watch.expected_error()
        );
        match trial {
            Request::Measure
            | Request::AtProjection
            | Request::AtProcessing
            | Request::Withdraw => {
                if trial == Request::Withdraw {
                    assert!(dispatch.second_handoff.get().is_none());
                } else {
                    check_second(dispatch, fresh, reports, Gap::Stationary)?;
                }
                check_return(original, fresh, reports, trial == Request::Withdraw)
            }
            Request::BeforeProjection
            | Request::Suspend
            | Request::Resume
            | Request::PowerCycle => {
                assert!(dispatch.second_handoff.get().is_none());
                // The request asked for comparison. An interrupted empty pass
                // retains its explicit refusal separately from the worker error.
                assert_eq!(
                    reports.first().operator_decision(),
                    Some(Err(crate::ProtectedHistoryError::Policy(
                        SourcePolicyError::InvalidSelection
                    )))
                );
                assert_quorum(
                    reports.first(),
                    Some((2, crate::ProtectedAgreementKind::AvailabilityUnknown)),
                );
                let event: Gap = if trial == Request::BeforeProjection {
                    assert!(
                        old.observer
                            .get()
                            .ok_or(Failure::Control)?
                            .lock_after_pass()
                            .is_ok()
                    );
                    Gap::BeforeHandoff
                } else if trial == Request::Suspend {
                    // Suspended preparation leaves the delivery pending. Resume
                    // instead reaches activation and returns its idle marker.
                    let target: &Arc<PowerTarget> = old.observer.get().ok_or(Failure::Control)?;
                    assert_eq!(
                        target.lock_after_pass().err(),
                        Some(ManagedPowerObservation::Invalidated)
                    );
                    Gap::IdleSuspend
                } else {
                    Gap::IdleResume
                };
                inspect(fresh, reports, None, event, dispatch.watch.expected_error())?;
                check_successor(&fresh.issued, old.positions)
            }
            Request::Decline | Request::BeforeProcessing => Err(Failure::Control),
        }
    }

    /// # Errors
    /// Preserve setup, preparation and settlement failures.
    /// # Panics
    /// Only a fresh request at or after the refused projection may issue
    /// 42 on the original watch. Each trial owns an independent worker.
    #[test]
    fn history_worker_accepts_a_fresh_request_on_the_original_watch() -> Result<(), Failure> {
        const CASES: [Request; 5] = [
            Request::Measure,
            Request::AtProjection,
            Request::BeforeProjection,
            Request::AtProcessing,
            Request::BeforeProcessing,
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        for ((slot, claim), trial) in SLOTS.iter().zip(&CLAIMS).zip(CASES) {
            exercise(
                (slot, claim),
                Watch::Scripted(None),
                Some(SettledWall::default()),
                [Gap::Watched(trial), Gap::Stationary],
            )?;
        }
        Ok(())
    }

    /// # Errors
    /// Preserve acquisition and settlement failures on the real subscription.
    /// # Panics
    /// Require one live observer across the joined gap, one successful close
    /// after job ten and permanent refusal of a second registration.
    #[cfg(windows)]
    #[test]
    #[ignore = "requires an isolated Windows process for the persistent power observer"]
    fn history_worker_keeps_the_native_watch_through_a_fresh_request() -> Result<(), Failure> {
        use windows_platform_native::{ResumeEvent, ResumeRegistrationError, ResumeWatch};

        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(
            (&SLOT, &CLAIM),
            Watch::Windows,
            Some(SettledWall::default()),
            [Gap::Watched(Request::Measure), Gap::Stationary],
        )?;
        assert!(matches!(
            ResumeWatch::subscribe_persistent(|_: ResumeEvent| -> Result<(), ()> { Ok(()) }),
            Err(ResumeRegistrationError::AlreadyUsed)
        ));
        Ok(())
    }

    /// # Errors
    /// Preserve setup, preparation and settlement failures.
    /// # Panics
    /// A joined refusal must not schedule a retry on its own.
    #[test]
    fn history_worker_declines_new_work_on_the_original_watch() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(None),
            Some(SettledWall::default()),
            [Gap::Watched(Request::Decline), Gap::Stationary],
        )
    }

    /// # Errors
    /// Preserve setup, preparation and settlement failures.
    /// # Panics
    /// Suspension must prevent the first new submission.
    #[test]
    fn history_worker_blocks_a_fresh_request_during_suspension() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(None),
            Some(SettledWall::default()),
            [Gap::Watched(Request::Suspend), Gap::Stationary],
        )
    }

    /// Keep a refused launch distinct from a collected, cancelled first job.
    /// # Errors
    /// Refuse a missing result, missing refusal or unexpected series count.
    /// # Panics
    /// Require the original cause, independent close and no datagram work.
    fn startup_disposition(
        attempted: Result<ManagedProtectedCataloguePairReport, SourceProtectedProbeFailure>,
        refusal: Option<std::io::ErrorKind>,
    ) -> Result<Observation, Failure> {
        let expected: Observation = if let Some(kind) = refusal {
            let failure: SourceProtectedProbeFailure = attempted.err().ok_or(Failure::Control)?;
            assert_eq!(failure.labels(), ("worker-submission", "interrupted"));
            assert_eq!(failure.power_unregistration_error(), NonZeroU32::new(87));
            Observation::NotSubmitted(SubmitError::Spawn(kind))
        } else {
            let pair: ManagedProtectedCataloguePairReport =
                attempted.map_err(|_| Failure::Control)?;
            let [member] = pair.first().series() else {
                return Err(Failure::Control);
            };
            let super::ManagedProtectedTerminal::Refused(error) = member.terminal() else {
                return Err(Failure::Control);
            };
            assert_eq!(error.labels(), ("currentness", "cancelled"));
            assert_eq!(
                member.power_observation(),
                Some(ManagedPowerObservation::Invalidated)
            );
            assert_eq!(
                pair.first().power_unregistration_error(),
                NonZeroU32::new(87)
            );
            assert!(
                pair.second().is_none() && member.first().is_none() && member.middle().is_none()
            );
            assert_eq!((member.driver_work().0, member.driver_work().1), (0, 0));
            Observation::Taken
        };
        Ok(expected)
    }

    /// Interrupt the very first job on each side of the spawn boundary
    /// using the same registrar as the successful acquisition.
    /// # Errors
    /// Refuse setup failure or an unexpected report.
    /// # Panics
    /// Require the original refusal, one close with code 87, no provider
    /// entry and no history for either position.
    fn check_refused_start() -> Result<(), Failure> {
        use super::super::super::{
            Control, Failed, FirstReceiptWriter, Hooks, Operation, ProviderScope,
            component_provider,
        };
        use std::io::ErrorKind;

        static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
        static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
        let close: NonZeroU32 = NonZeroU32::new(87).ok_or(Failure::Control)?;
        for ((slot, admission), refusal) in SLOTS
            .iter()
            .zip(&CLAIMS)
            .zip([Some(ErrorKind::Interrupted), None])
        {
            let worker: PassWorker<ManagedWorker> = PassWorker::new((slot, admission));
            let dispatch: Dispatch = Dispatch::new(&worker, Watch::Scripted(Some(close)), None);
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue([44, 22])?;
            let cutoff: Instant = Instant::now()
                .checked_add(super::super::super::super::WAIT)
                .ok_or(Failure::Deadline)?;
            let probe: PassProbe<'_> = phase_probe(&authority, &positions, &[], cutoff);
            let attempted: Result<
                ManagedProtectedCataloguePairReport,
                SourceProtectedProbeFailure,
            > = authority.invoke_catalogue_for_test(
                (&positions, cutoff, None, CataloguePasses::One),
                || -> ManagedWorker { worker.owner },
                |target: Arc<PowerTarget>| {
                    let retire = dispatch.register(&probe, target)?;
                    if refusal.is_none() {
                        probe
                            .observer
                            .get()
                            .ok_or(())?
                            .deliver(PowerEvent::AutomaticResume)
                            .map_err(|_| ())?;
                    }
                    Ok(retire)
                },
                |reservation: SubmissionReservation,
                 selection: ProtectedRequests|
                 -> Result<SubmittedJob, SubmitError> {
                    assert_eq!(dispatch.sent.replace(1), 0);
                    let mut hooks: Hooks = Hooks::none();
                    hooks.spawn_refusal = refusal;
                    reservation.submit_selected_fixture(
                        selection,
                        admission,
                        component_provider,
                        |_: &Config,
                         _: &ProviderScope<'_>,
                         _: Control,
                         _: FirstReceiptWriter<'_>|
                         -> Operation {
                            Err(Failed::from(Failure::Control))
                        },
                        hooks,
                    )
                },
                &mut CatalogueInputs {
                    prepare: &mut |index: usize, _: &mut Config| {
                        assert_eq!(index, 0);
                        None
                    },
                    capture: &crate::nts_ke_experiment::unmodified_receiving,
                    read: None,
                    before_close: None,
                    after_reference: None,
                    transpose_absence: None,
                    continuation: None,
                },
            );
            let expected: Observation = startup_disposition(attempted, refusal)?;
            assert_eq!(dispatch.sent.get(), 1);
            assert_eq!(dispatch.closed.get(), Some(&(expected, None)));
            assert!(admission.claim().is_ok());
            for position in &positions {
                assert!(
                    authority
                        .history_slot(position)
                        .map_err(Failure::SourcePolicy)?
                        .committed()
                        .is_none()
                );
            }
        }
        Ok(())
    }

    /// # Errors
    /// Preserve setup, preparation and settlement failures.
    /// # Panics
    /// Retirement error 87 must leave the resume observation intact.
    #[test]
    fn history_worker_keeps_idle_resume_and_watch_retirement_failure() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        check_refused_start()?;
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(NonZeroU32::new(87)),
            Some(SettledWall::default()),
            [Gap::Watched(Request::Resume), Gap::Stationary],
        )
    }

    /// # Errors
    /// Preserve setup, preparation and settlement failures.
    /// # Panics
    /// An automatic resume must not erase the preceding suspension.
    #[test]
    fn history_worker_keeps_a_completed_idle_power_cycle() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(None),
            Some(SettledWall::default()),
            [Gap::Watched(Request::PowerCycle), Gap::Stationary],
        )
    }

    /// # Errors
    /// Preserve setup, preparation and settlement failures.
    /// # Panics
    /// A staged withdrawal must not consume either pending right.
    #[test]
    fn history_worker_keeps_pending_rights_on_watch_withdrawal() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(None),
            Some(SettledWall::default()),
            [Gap::Watched(Request::Withdraw), Gap::Stationary],
        )
    }

    /// # Errors
    /// Preserve acquisition and retirement failures.
    /// # Panics
    /// Only a complete new request may compare with 41 and issue 42.
    #[test]
    fn history_worker_recovers_support_after_missing_stamp() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(None),
            Some(SettledWall::default()),
            [
                Gap::MissingStamp {
                    withdraw_return: false,
                },
                Gap::Stationary,
            ],
        )
    }

    /// # Errors
    /// Preserve acquisition and retirement failures.
    /// # Panics
    /// Revoking one fresh issuer after staging must spend neither right.
    #[test]
    fn history_worker_retains_paid_handoff_after_missing_stamp() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(None),
            Some(SettledWall::default()),
            [
                Gap::MissingStamp {
                    withdraw_return: true,
                },
                Gap::Stationary,
            ],
        )
    }

    /// # Errors
    /// Preserve any failure to reach either real dispatch boundary.
    /// # Panics
    /// One tick before readback refuses. Equality permits fresh support.
    #[test]
    fn history_worker_reacquires_at_original_handoff() -> Result<(), Failure> {
        use Gap::{AtHandoff, BeforeHandoff, EarlyMapping, Stationary};
        const CASES: [[Gap; 2]; 7] = [
            [AtHandoff, Stationary],
            [BeforeHandoff, Stationary],
            [AtHandoff, AtHandoff],
            [AtHandoff, BeforeHandoff],
            [EarlyMapping, Stationary],
            [EarlyMapping, AtHandoff],
            [AtHandoff, EarlyMapping],
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        static SLOT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        trials(&SLOTS, &CLAIMS, CASES, None)?;
        exercise(
            (&SLOT, &CLAIM),
            Watch::Scripted(None),
            Some(SettledWall::default()),
            [AtHandoff, AtHandoff],
        )
    }

    /// # Errors
    /// Propagate the first operational failure.
    /// # Panics
    /// An idle resume must refuse preparation before the fifth or ninth job.
    #[test]
    fn history_worker_keeps_power_across_movement() -> Result<(), Failure> {
        const CASES: [[Gap; 2]; 2] = [
            [Gap::IdleResume, Gap::Stationary],
            [Gap::AtHandoff, Gap::IdleResume],
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        trials(&SLOTS, &CLAIMS, CASES, NonZeroU32::new(995))
    }

    /// # Errors
    /// Propagate setup or settlement failures.
    /// # Panics
    /// No missing or mismatched transfer may authorize another pass.
    #[test]
    fn history_worker_requires_reserved_successor() -> Result<(), Failure> {
        use Gap::{
            AtHandoff, LostRead, NoTransfer, RetiredTarget, Stationary, Unconfirmed, WrongChart,
        };
        const CASES: [[Gap; 2]; 14] = [
            [NoTransfer, Stationary],
            [Unconfirmed, Stationary],
            [AtHandoff, LostRead],
            [WrongChart, Stationary],
            [AtHandoff, NoTransfer],
            [LostRead, Stationary],
            [Gap::Revoked, Stationary],
            [AtHandoff, Gap::Revoked],
            [AtHandoff, WrongChart],
            [AtHandoff, Gap::Detached],
            [AtHandoff, RetiredTarget(11, 73)],
            [AtHandoff, RetiredTarget(71, 37)],
            [AtHandoff, RetiredTarget(53, 73)],
            [AtHandoff, RetiredTarget(71, 47)],
        ];
        static SLOTS: [WorkerSlot; CASES.len()] = [const { WorkerSlot::new() }; CASES.len()];
        static CLAIMS: [ProcessAdmission; CASES.len()] =
            [const { ProcessAdmission::new() }; CASES.len()];
        trials(&SLOTS, &CLAIMS, CASES, None)
    }
}
