// SPDX-License-Identifier: GPL-2.0-only
//! Observe the terminal advisory request inside a real ordered acquisition.
//! Only the two test clocks and simulated delivery are supplied here.
//! No native clock, Broker request, source correction or wait runs in the callback.

use std::cell::{Cell, OnceCell};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::{Duration, Instant};

use time_core::{
    FixtureAffineChart, FixtureChartFrames, FixtureConditionedCombination,
    FixtureConditionedForecast, FixtureConditionedFrequency, FixtureFrequencyClockAssociation,
    FixtureFrequencyError, FixtureOperatorFaultBudget, FixtureOperatorSupport,
    FixturePhaseBaseline, FixturePhaseError, FixturePhaseNow, FixturePhasePlanOwner,
    FixturePhaseProfile, FixturePhaseProposal, FixturePhaseReferenceAdmission,
    FixturePhaseResidualPermission, FixturePhaseRetirementReason, FixturePhaseSettlement,
    FixtureRateClockContext, FixtureRateCursorStatus, FixtureRateDeliveryError,
    FixtureRateSettlement, FixtureRateSettlementCursor, FixtureRateSpan, FixtureReferenceReadiness,
    FixtureSettledPrediction, FixtureSettledRateInterval, FixtureTerminalFeedback,
    FixtureTerminalReference,
};
use time_domain::{ActiveAwakeNs, MonotonicNs};

use super::{
    Case, Failure, HistoryClock, HistoryMappingLease, HistoryMappingOwner, PassCalculation,
    PassDecision, PassEpoch, PassProbe, PassTrial, ProcessAdmission, RefreshTrial,
    SourceConfigurationSnapshot, SourcePolicyAuthority, WorkerSlot, check_epoch_prefix,
    check_refresh_gates, operator_catalogue, pass_epochs, pass_leases, run_refresh,
};
use crate::nts_ke_experiment::managed_preview::{
    CatalogueComparison, CatalogueRead, ReferenceTurn,
};
mod cycle;

use crate::nts_ke_experiment::receiving::history::{ClockDisposition, HistoryClockClosing};
use crate::source_policy::{FixtureRequest, SourceBinding, fixture_control, fixture_send};
use crate::{
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport, ManagedProtectedTerminal,
    ProtectedHistoryError, ProtectedOperatorObservation, ProtectedReceiptAdmission, SourceHandle,
    SourcePolicySnapshot,
};

/// Preserve the typed Core failures across the synchronous observer.
type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;
const SECOND: u64 = 1_000_000_000;
/// The second position has its own authenticated RATE restriction.
const RESTRICTED: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2)), 123);

/// Declare fixture identities independently of the readback.
/// # Errors
/// Refuse a zero label.
fn label(value: u64) -> Check<NonZeroU64> {
    NonZeroU64::new(value).ok_or_else(|| "missing fixture label".into())
}

/// Deliver at −3/512 for one or 1/128 active second. Monotonic time
/// advances twice as far before the interval ends. The baseline is +1/512.
/// # Errors
/// Preserve clock, chart and interval refusals.
/// # Panics
/// Require one consumed operation, the actual remainder and original row.
fn settle(
    mut owner: FixturePhasePlanOwner<'_, '_>,
    context: FixtureRateClockContext,
    baseline: FixturePhaseBaseline,
    debt: f64,
    delivery: Delivery,
    closing_round: NonZeroU64,
) -> Check {
    let start: FixturePhaseNow = owner.current_time();
    let after = |reading_from_zero: MonotonicNs| -> Check<MonotonicNs> {
        Ok(start
            .monotonic()
            .checked_add(reading_from_zero.duration_since(MonotonicNs::new(0))?)?)
    };
    let brief: bool = matches!(
        delivery,
        Delivery::Brief | Delivery::Continue | Delivery::DelayedBrief
    );
    let active_span: u64 = if brief { SECOND / 128 } else { SECOND };
    let end: FixturePhaseNow = FixturePhaseNow::new(
        context,
        ActiveAwakeNs::new(11 * SECOND + active_span),
        after(MonotonicNs::new(2 * active_span))?,
    );
    let event: FixtureRateSettlement =
        FixtureRateSettlement::Cancelled(FixtureSettledRateInterval::new(
            context,
            label(41)?,
            FixtureRateSpan::new(
                (start.active(), end.active()),
                (start.monotonic(), end.monotonic()),
            )?,
            -3.0 / 512.0,
            FixtureChartFrames::new(label(31)?, label(37)?, label(43)?, label(47)?)?,
            owner.chart().domain(),
        )?);
    let active: ActiveAwakeNs = owner.active_deadline().ok_or("active expiry")?;
    let monotonic: MonotonicNs = owner.monotonic_deadline().ok_or("monotonic expiry")?;
    assert_eq!(active, ActiveAwakeNs::new(15 * SECOND));
    assert_eq!(monotonic, after(MonotonicNs::new(16 * SECOND))?);
    let observed: FixturePhaseNow = match delivery {
        Delivery::Continue | Delivery::Brief => FixturePhaseNow::new(
            context,
            ActiveAwakeNs::new(
                11 * SECOND
                    + if delivery == Delivery::Continue {
                        SECOND / 64
                    } else {
                        SECOND / 128
                    },
            ),
            after(MonotonicNs::new(3 * SECOND / 128))?,
        ),
        Delivery::DelayedBrief => FixturePhaseNow::new(
            context,
            end.active(),
            after(MonotonicNs::new(super::MODEL_AGE_NS))?,
        ),
        Delivery::Partial => end,
        Delivery::ActiveLimit => {
            FixturePhaseNow::new(context, active, after(MonotonicNs::new(5 * SECOND))?)
        }
        Delivery::MonotonicLimit => FixturePhaseNow::new(context, end.active(), monotonic),
        Delivery::Late => {
            owner.retire(FixturePhaseRetirementReason::Stop);
            FixturePhaseNow::new(context, active, monotonic)
        }
        _ => return Err("expected a known delivery".into()),
    };
    let FixturePhaseSettlement::Known(retired) = owner.settle(event, Some(baseline), observed)
    else {
        return Err("missing terminal settlement".into());
    };
    assert_eq!(
        retired.debt_error(),
        (!matches!(
            delivery,
            Delivery::Brief | Delivery::Continue | Delivery::DelayedBrief | Delivery::Partial
        ))
        .then_some(&FixturePhaseError::Expired),
        "settlement limit {delivery:?}"
    );
    check_retirement(&retired, debt, brief, end, closing_round)?;
    match delivery {
        Delivery::Continue => retired.reserve_catalogue_handoff()?,
        Delivery::Late => assert_eq!(
            retired.reserve_catalogue_handoff().err(),
            Some(FixturePhaseError::Retired {
                reason: FixturePhaseRetirementReason::Stop
            })
        ),
        Delivery::ActiveLimit | Delivery::MonotonicLimit => assert_eq!(
            retired.reserve_catalogue_handoff().err(),
            Some(FixturePhaseError::Expired)
        ),
        _ => {}
    }
    Ok(())
}

/// Account movement directly from the prescribed interval and base.
/// # Errors
/// Preserve unavailable delivery, cursor or remaining work.
/// # Panics
/// Check the measured operation independently of retention.
fn check_retirement(
    retired: &time_core::FixturePhaseRetirement<'_>,
    debt: f64,
    brief: bool,
    end: FixturePhaseNow,
    closing_round: NonZeroU64,
) -> Check {
    let actual: f64 = retired.remaining_phase_seconds().ok_or("remaining debt")?;
    let returned: f64 = if brief { 4.0 / 65_536.0 } else { 1.0 / 128.0 };
    assert!((actual - (debt + returned)).abs() <= f64::EPSILON);
    assert_eq!(
        retired
            .replacement()?
            .phase_at_reference_seconds()
            .to_bits(),
        (if brief {
            -3.0_f64 / 65_536.0
        } else {
            -3.0_f64 / 512.0
        })
        .to_bits()
    );
    let cursor: &FixtureRateSettlementCursor = retired.cursor().ok_or("cursor")?;
    assert_eq!(cursor.last_active_end(), Some(end.active()));
    assert_eq!(cursor.last_monotonic_end(), Some(end.monotonic()));
    assert_eq!(cursor.next_ordinal(), Some(label(42)?));
    assert_eq!(
        retired
            .catalogue_reference()
            .ok_or("source")?
            .0
            .emitted_round(),
        closing_round
    );
    Ok(())
}

/// A terminal callback returning success is independent of the actual delivery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Delivery {
    /// Actual movement and delayed acknowledgement inside forecast limits.
    Brief,
    /// Also entrust the charged sequence to this loan's closing producer.
    Continue,
    /// Same applied change, but acknowledgement outlives the learned frequency.
    DelayedBrief,
    /// A partial correction really moved the original coordinates.
    Partial,
    /// Active time reaches its exclusive limit with monotonic time still valid.
    ActiveLimit,
    /// Monotonic time reaches its exclusive limit with active time still valid.
    MonotonicLimit,
    /// A matching record arrived after Stop at both deadlines.
    Late,
    /// The operation consumed its ordinal without any clock effect.
    NoEffect,
    /// The loan ends before anyone requests a correction.
    NotIssued,
    /// The original generation was lost before proposal issuance.
    RetiredBeforeIssue,
    /// The issued operation left no terminal record.
    Abandoned,
    /// The only reply did not name the issued operation.
    WrongOrdinal,
    /// A genuine no-effect record followed the wrong ordinal.
    Corrected,
    /// The operation ended without a known result.
    Unknown,
    /// Generation was lost before the matching no-effect record.
    Retired,
    /// Conflict was discovered after no effect but before leaving custody.
    Conflict,
}

/// Close the original operation, observing the ordinal independently of history.
/// # Errors
/// Preserve mismatches or an unexpected class of feedback.
/// # Panics
/// Require only a matching record to consume the ordinal. A rejected
/// acknowledgement leaves the original operation available for settlement.
fn acknowledge(
    mut owner: FixturePhasePlanOwner<'_, '_>,
    context: FixtureRateClockContext,
    baseline: FixturePhaseBaseline,
    debt: f64,
    delivery: Delivery,
    closing_round: NonZeroU64,
) -> Check {
    let start: FixturePhaseNow = owner.current_time();
    let ordinal: NonZeroU64 = label(41)?;
    match delivery {
        Delivery::Continue
        | Delivery::Brief
        | Delivery::DelayedBrief
        | Delivery::Partial
        | Delivery::Late
        | Delivery::ActiveLimit
        | Delivery::MonotonicLimit => {
            return settle(owner, context, baseline, debt, delivery, closing_round);
        }
        Delivery::NotIssued | Delivery::RetiredBeforeIssue => return Err("unexpected issue".into()),
        Delivery::Unknown => {
            let event: FixtureRateSettlement = FixtureRateSettlement::Unknown { context, ordinal };
            let FixturePhaseSettlement::Unknown(blocked) = owner.settle(event, None, start) else {
                return Err("missing unresolved operation".into());
            };
            assert_eq!(
                blocked.cursor().status(),
                FixtureRateCursorStatus::Unresolved
            );
            assert!(blocked.cursor().next_ordinal().is_none());
            return Ok(());
        }
        Delivery::WrongOrdinal | Delivery::Corrected => {
            let other: FixtureRateSettlement = FixtureRateSettlement::ProvenNoEffect {
                context,
                ordinal: label(42)?,
            };
            let FixturePhaseSettlement::OuterRejected {
                owner: original,
                error:
                    FixturePhaseError::Delivery {
                        source: FixtureRateDeliveryError::OrdinalMismatch,
                    },
            } = owner.settle(other, None, start)
            else {
                return Err("accepted unrelated terminal".into());
            };
            assert_eq!(
                original.proposal().ok_or("lost proposal")?.ordinal(),
                ordinal
            );
            if delivery == Delivery::WrongOrdinal {
                return Ok(());
            }
            owner = original;
        }
        Delivery::Abandoned => return Ok(()),
        Delivery::Retired => owner.retire(FixturePhaseRetirementReason::Generation),
        Delivery::NoEffect | Delivery::Conflict => {}
    }
    let event: FixtureRateSettlement = FixtureRateSettlement::ProvenNoEffect { context, ordinal };
    let FixturePhaseSettlement::ProvenNoEffect(mut retained) = owner.settle(event, None, start)
    else {
        return Err("missing proof of no effect".into());
    };
    if delivery == Delivery::Conflict {
        retained.retire(FixturePhaseRetirementReason::Conflict);
    }
    assert_eq!(retained.cursor().next_ordinal(), Some(label(42)?));
    assert!(retained.cursor().last_active_end().is_none());
    assert!(retained.cursor().last_monotonic_end().is_none());
    Ok(())
}

/// Receive the one scoped permit while the worker still owns the pass.
/// The refresh readback checks these projected means independently by
/// cross-multiplying the distances of both captured pulse series.
/// # Errors
/// Propagate missing evidence or rejected model requests.
/// # Panics
/// Require a new emission, actual final gates and exact projected debt.
fn issue(
    probe: &PassProbe<'_>,
    later: &[Arc<HistoryMappingOwner>],
    chart: &FixtureAffineChart,
    report: &ProtectedOperatorObservation,
    terminal: FixtureTerminalReference<'_, '_>,
    delivery: Delivery,
) -> Check {
    let estimate: &FixtureConditionedCombination = report
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or("estimate")?;
    assert_eq!(terminal.estimate(), Some(estimate));
    assert_eq!(terminal.frequency(), report.frequency());
    assert_eq!(terminal.emission(), report.emission());
    assert_eq!(terminal.closed_at(), report.closing_coordinate());
    let context: FixtureRateClockContext =
        FixtureRateClockContext::new(label(101)?, label(103)?, label(107)?);
    let association: FixtureFrequencyClockAssociation =
        FixtureFrequencyClockAssociation::new(label(11)?, label(23)?, label(101)?, label(107)?);
    let profile: FixturePhaseProfile = FixturePhaseProfile::new(
        ActiveAwakeNs::new(4 * SECOND).duration_since(ActiveAwakeNs::new(0))?,
        MonotonicNs::new(16 * SECOND).duration_since(MonotonicNs::new(0))?,
        0.5,
        0.125,
        0.25,
    )?;
    let baseline: FixturePhaseBaseline = FixturePhaseBaseline::new(1.0 / 512.0)?;
    let active: ActiveAwakeNs = ActiveAwakeNs::new(11 * SECOND);
    let (mut owner, admission): (
        FixturePhasePlanOwner<'_, '_>,
        FixturePhaseReferenceAdmission,
    ) = FixturePhasePlanOwner::from_catalogue(
        terminal,
        FixtureRateSettlementCursor::new(chart, context, label(41)?),
        context,
        active,
        association,
        profile,
        baseline,
    )?;
    let closing_round: u64 = u64::try_from(probe.positions.len())?
        .checked_add(1)
        .ok_or("population")?;
    assert!(
        matches!(admission, FixturePhaseReferenceAdmission::Accepted { emitted_round }
        if emitted_round.get() == closing_round)
    );
    assert!(std::ptr::eq(chart, owner.chart()));
    let debt: f64 = estimate.phase_seconds();
    assert!(debt < -1.0 / 64.0);
    assert!(
        owner
            .remaining_phase_seconds()
            .is_some_and(|value: f64| value.to_bits() == debt.to_bits())
    );
    if matches!(delivery, Delivery::NotIssued | Delivery::RetiredBeforeIssue) {
        if delivery == Delivery::RetiredBeforeIssue {
            let reason: FixturePhaseRetirementReason = FixturePhaseRetirementReason::Generation;
            owner.retire(reason);
            assert_eq!(
                owner
                    .issue(owner.current_time(), FixturePhaseResidualPermission::Deny)
                    .err(),
                Some(FixturePhaseError::Retired { reason })
            );
        }
        assert_eq!(owner.cursor().next_ordinal(), Some(label(41)?));
        assert!(owner.proposal().is_none());
        return Ok(());
    }
    let now: FixturePhaseNow = FixturePhaseNow::new(context, active, report.closing_coordinate());
    let proposal: FixturePhaseProposal<'_> =
        owner.issue(now, FixturePhaseResidualPermission::Deny)?;
    check_refresh_gates(probe, later, probe.positions.len(), true);
    assert_eq!(proposal.ordinal(), label(41)?);
    assert!((proposal.transient_rate() - debt / 4.0).abs() <= f64::EPSILON);
    assert!((proposal.aggregate_rate() - (debt / 4.0 + 1.0 / 512.0)).abs() <= f64::EPSILON);
    acknowledge(
        owner,
        context,
        baseline,
        debt,
        delivery,
        label(closing_round)?,
    )?;
    check_refresh_gates(probe, later, probe.positions.len(), true);
    Ok(())
}

/// Simulate losing the delivery confirmation at the last decision in the
/// polling control. The earlier decisions must not issue a request.
/// # Panics
/// Fail if the request or its unresolved settlement was not admitted under
/// all original gates. The caller must independently observe a retired chart.
pub(super) fn lose_confirmation<'a>(
    probe: &'a PassProbe<'_>,
    later: &'a [Arc<HistoryMappingOwner>],
    clock: &'a HistoryClock,
) -> impl Fn(&ProtectedOperatorObservation, Option<ReferenceTurn<'_, '_>>) + 'a {
    move |report: &ProtectedOperatorObservation, terminal: Option<ReferenceTurn<'_, '_>>| -> () {
        if let Some(input) = terminal.and_then(ReferenceTurn::initial) {
            assert!(clock.in_use());
            let result: Check = issue(
                probe,
                later,
                &clock.reference,
                report,
                input,
                Delivery::Unknown,
            );
            assert!(result.is_ok(), "lost confirmation setup failed: {result:?}");
        }
    }
}

/// Retain every controlled issuer until its corresponding locks retire.
fn originals(leases: &[Option<HistoryMappingLease>]) -> Vec<Arc<HistoryMappingOwner>> {
    leases
        .iter()
        .flatten()
        .map(HistoryMappingLease::original_issuer)
        .collect()
}

/// Repeat both passes on one eligible clock. Fresh comparisons can still
/// commit. A second terminal loan would allow a consumed ordinal to restart.
/// # Errors
/// Preserve any setup, worker or history refusal.
/// # Panics
/// Allow a new terminal loan only when the original operation never issued.
fn challenge_loan(
    prior: &PassProbe<'_>,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    clock: &Arc<HistoryClock>,
    start: Instant,
    delivery: Delivery,
) -> Result<ProtectedOperatorObservation, Failure> {
    let previous: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    let issue_pass = || -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
        super::pass_leases_with(
            prior.positions,
            clock,
            start..prior.cutoff,
            prior.trial,
            if delivery == Delivery::Brief { 47 } else { 23 },
            |_: usize, _: &HistoryMappingOwner| -> () {},
        )
    };
    let mut leases: Vec<Option<HistoryMappingLease>> = issue_pass()?;
    let next: Vec<Option<HistoryMappingLease>> = issue_pass()?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let later: Vec<Arc<HistoryMappingOwner>> = originals(&next);
    leases.extend(next);
    let mut probe: PassProbe<'_> = PassProbe::new(
        prior.authority,
        prior.positions,
        &issuers,
        prior.trial,
        prior.decision,
        prior.cutoff,
    );
    probe.frequency = true;
    if delivery == Delivery::Brief {
        probe.expected_clock = super::forecast::ExpectedClock::Replacement;
    }
    let loans: Cell<usize> = Cell::new(0);
    let pair: ManagedProtectedCataloguePairReport = super::collect_refresh(
        &probe,
        RefreshTrial::Equal,
        leases,
        &later,
        owners,
        Some(
            &|_: &ProtectedOperatorObservation, terminal: Option<ReferenceTurn<'_, '_>>| -> () {
                if terminal.is_some() {
                    check_refresh_gates(&probe, &later, 2, true);
                    assert!(clock.in_use());
                    loans.set(loans.get() + 1);
                }
            },
        ),
    )?;
    let current: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    check_epoch_prefix(&previous, &current, 2);
    let unused: bool = delivery == Delivery::NotIssued;
    assert_eq!(
        loans.get(),
        usize::from(unused),
        "repeat terminal after {delivery:?}"
    );
    assert_eq!(
        clock
            .closing()
            .map(|proof: HistoryClockClosing<'_>| proof.unused()),
        Ok(unused)
    );
    let second: ProtectedOperatorObservation = pair
        .second()
        .and_then(ManagedProtectedCatalogueReport::operator_decision)
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert!(
        pair.intermediate_decision(1)
            .ok_or(Failure::Control)?
            .settled_difference()
            .is_none()
    );
    assert!(second.settled_difference().is_none());
    pair.first()
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)
}

/// Attempt another full collection on the same clock. The first lease
/// predates feedback and the other comes from a newly installed issuer.
/// # Errors
/// Preserve the original acquisition, owner or readback failure.
/// # Panics
/// Both positions must charge the real work. Refusal preserves complete
/// epochs, including the last admission, original cutoffs and raw fit.
fn next_collection(
    prior: &PassProbe<'_>,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    mut leases: Vec<Option<HistoryMappingLease>>,
    clock: &Arc<HistoryClock>,
    start: Instant,
    delivery: Delivery,
    restricted: Option<SourcePolicySnapshot>,
) -> Result<(), Failure> {
    let before: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    let initial_charge: Option<(SourceHandle, SourcePolicySnapshot)> = restricted
        .as_ref()
        .map(|seed: &SourcePolicySnapshot| first_retry(prior, seed, &before))
        .transpose()?;
    let mut fresh: Vec<Option<HistoryMappingLease>> =
        pass_leases(prior.positions, clock, start..prior.cutoff, prior.trial)?;
    assert_eq!(leases.len(), 2);
    leases[1] = fresh[1].take();
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let next: PassProbe<'_> = PassProbe::new(
        prior.authority,
        prior.positions,
        &issuers,
        prior.trial,
        PassDecision::CollectionOnly,
        prior.cutoff,
    );
    let compared: Cell<bool> = Cell::new(false);
    let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = next.run(
        owners,
        None,
        leases,
        None,
        &mut |_: CatalogueRead| -> Instant {
            compared.set(true);
            Instant::now()
        },
        &mut |_: Option<&FixtureConditionedCombination>,
              _: Option<&FixtureOperatorSupport>|
         -> () {
            compared.set(true);
        },
    )?;
    let pass: &ManagedProtectedCatalogueReport = pair.first();
    assert!(!compared.get());
    assert_eq!(sent, 2);
    assert_eq!(pass.series().len(), sent);
    assert!(pair.second().is_none() && pass.operator_decision().is_none());
    assert!(pass.interruption().is_none() && pass.idle_interruption().is_none());
    assert!(pass.power_unregistration_error().is_none());
    let reuse: bool = matches!(
        delivery,
        Delivery::NoEffect | Delivery::Corrected | Delivery::NotIssued
    );
    let expected: ProtectedReceiptAdmission = if reuse {
        ProtectedReceiptAdmission::HistoryCommitted
    } else {
        ProtectedReceiptAdmission::MappingWithdrawn
    };
    check_collection(&next, pass, expected)?;
    if let Some((principal, debit)) = initial_charge {
        check_debit(&principal, &debit, pass, Duration::from_millis(4))?;
    }
    let after: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    check_epoch_prefix(&before, &after, if reuse { sent } else { 0 });
    // Only voluntary nonissuance leaves this chart available for another loan.
    assert_eq!(
        clock
            .closing()
            .map(|proof: HistoryClockClosing<'_>| proof.unused()),
        if reuse {
            Ok(delivery == Delivery::NotIssued)
        } else {
            Err(ProtectedHistoryError::MappingWithdrawn)
        }
    );
    Ok(())
}

/// Read the configuration, debit and all receipt decisions after worker retirement.
/// # Errors
/// Preserve a missing terminal report or incomplete series.
/// # Panics
/// Refusing a new chart must never refund the actual send or hide a lost lease.
fn check_collection(
    prior: &PassProbe<'_>,
    pass: &ManagedProtectedCatalogueReport,
    expected: ProtectedReceiptAdmission,
) -> Result<(), Failure> {
    let issuers: &[Arc<HistoryMappingOwner>] = prior.issuers;
    for (position, member) in pass.series().iter().enumerate() {
        assert_eq!(Arc::strong_count(&issuers[position]), 1);
        assert!(!issuers[position].gate_is_held());
        assert!(
            member
                .configuration()
                .same_configuration(&prior.positions[position])
        );
        assert_eq!(member.driver_work(), Case::NewestAdvertised.work().0);
        assert_eq!(
            member.remaining_association_work(),
            Case::NewestAdvertised.work().1
        );
        let ManagedProtectedTerminal::Ordinary(last) = member.terminal() else {
            return Err(Failure::Control);
        };
        for receipt in [
            member.first().ok_or(Failure::Control)?,
            member.middle().ok_or(Failure::Control)?,
            last,
        ] {
            assert_eq!(receipt.admission(), expected);
        }
        assert_eq!(
            member.evidence().is_some(),
            expected == ProtectedReceiptAdmission::HistoryCommitted
        );
    }
    Ok(())
}

/// Renew two distinct operators. Withdraw just the first replacement after
/// staging the last estimate, then restore on an independent acquisition.
/// # Errors
/// Preserve the original processing or settlement failure.
/// # Panics
/// Require exactly one guarded use on success and zero after withdrawal.
#[test]
fn history_worker_delivers_terminal_phase() -> Result<(), Failure> {
    const CASES: [(RefreshTrial, Delivery); 7] = [
        (RefreshTrial::Equal, Delivery::Brief),
        (RefreshTrial::Equal, Delivery::Partial),
        (RefreshTrial::RenewedWithdrawn, Delivery::Partial),
        (RefreshTrial::Equal, Delivery::Partial),
        (RefreshTrial::Equal, Delivery::Late),
        (RefreshTrial::Equal, Delivery::ActiveLimit),
        (RefreshTrial::Equal, Delivery::MonotonicLimit),
    ];
    static SLOTS: [Workers; CASES.len()] = [const { Workers::new() }; CASES.len()];
    for ((trial, delivery), workers) in CASES.into_iter().zip(&SLOTS) {
        let result: Result<(), Failure> = exercise(trial, delivery, workers, None);
        assert!(result.is_ok(), "{trial:?} {delivery:?}: {result:?}");
        result?;
    }
    after_calendar_movement()
}

/// Retire the prior calendar, confirm movement on the admitted chart and
/// collect on its sole successor using the original two operators and RATE floor.
/// # Errors
/// Preserve missing evidence, clock transitions and acquisition failures.
/// # Panics
/// A confirmed change must produce fresh support without losing the original settlement.
fn after_calendar_movement() -> Result<(), Failure> {
    use super::super::persistent_source::{
        after_event, await_processing_floor, history_clock_on_mapping,
    };
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    static OWNERS: Workers = Workers::new();
    static REFUSALS: Workers = Workers::new();
    let Workers { slots, claims } = &OWNERS;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let prior: Arc<HistoryClock> = history_clock_on_mapping(22)?;
    let through: Instant = Instant::now();
    let clock: Arc<HistoryClock> =
        after_event(&authority, &prior, through, 23).map_err(|_| Failure::Control)?;
    await_processing_floor(through)?;
    let _restricted: SourcePolicySnapshot = restrict(&authority)?;
    let passes: PhaseLeases = phase_leases(&positions, &clock)?;
    let mut probe: PassProbe<'_> =
        phase_probe(&authority, &positions, &passes.issuers, passes.cutoff);
    // The bundled 2017 transition at NTP second 3_692_217_600 installed +37.
    probe.expected_offset = 37;
    let (initial, last): (ProtectedOperatorObservation, ProtectedOperatorObservation) = deliver(
        &probe,
        &clock,
        passes.jobs,
        &passes.later,
        (&slots[0], &claims[0]),
        RefreshTrial::Equal,
        Delivery::Brief,
    )?
    .ok_or(Failure::Control)?;
    let read = || -> Result<Option<FixtureSettledPrediction>, Failure> {
        observe_settlement(&clock, Delivery::Brief, &initial, &last).map_err(|_| Failure::Control)
    };
    let settled: Option<FixtureSettledPrediction> = read()?;
    assert!(settled.is_some());
    let (foreign, _): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    assert_eq!(
        clock.successor(&foreign, next_frames(43, 47)?).err(),
        Some(ProtectedReceiptAdmission::SourcePolicy(
            crate::SourcePolicyError::Foreign
        ))
    );
    let next: Arc<HistoryClock> =
        authorize_successor(probe.authority, &clock, Delivery::Brief, None)?
            .ok_or(Failure::Control)?;
    check_projection(&probe, Delivery::Brief)?;
    let at: Instant = brief_movement(Delivery::Brief, &last)?.ok_or(Failure::Control)?;
    let copy: Arc<HistoryClock> = detached_chart(&next)?;
    for (index, (chart, trial)) in [
        (&clock, Reentry::CalendarMismatch(23)),
        (&copy, Reentry::CalendarMismatch(47)),
        (&next, Reentry::CalendarMismatch(23)),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(
            after_movement(
                &probe,
                chart,
                at,
                trial,
                (&REFUSALS.slots[index], &REFUSALS.claims[index])
            )?
            .is_none()
        );
    }
    assert!(after_movement(&probe, &next, at, Reentry::Early, (&slots[1], &claims[1]))?.is_none());
    let (fresh, _): (ProtectedOperatorObservation, FixtureOperatorSupport) =
        after_movement(&probe, &next, at, Reentry::Current, (&slots[2], &claims[2]))?
            .ok_or(Failure::Control)?;
    assert_eq!(
        fresh.comparison().exchange_offset(),
        time_domain::LeapOffsetKnowledge::Known(37)
    );
    let principal: SourceHandle = probe.authority.source(1).map_err(Failure::SourcePolicy)?;
    let paid: SourcePolicySnapshot = principal
        .policy_snapshot(RESTRICTED)
        .map_err(Failure::SourcePolicy)?;
    let current: Arc<HistoryClock> = second_guard(
        probe.authority,
        probe.positions,
        &next,
        fresh.checked_at(),
        None,
    )?;
    let pass: ManagedProtectedCatalogueReport = fresh_after_guard(
        probe.authority,
        probe.positions,
        &current,
        fresh.checked_at(),
        (&SLOT, &CLAIM),
    )?;
    check_debit(&principal, &paid, &pass, Duration::from_millis(4))?;
    assert_eq!(read()?, settled);
    Ok(())
}

/// Retire the measured successor even if a conflicting operator missed
/// its first pass. A replay cannot extend the guard or restart settlement.
/// # Errors
/// Preserve the original retirement or mapping failure.
/// # Panics
/// Require the complete initial roster and exactly one guarded transition.
fn second_guard(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    moved: &Arc<HistoryClock>,
    through: Instant,
    settled: Option<(&Arc<HistoryClock>, &Arc<HistoryClock>)>,
) -> Result<Arc<HistoryClock>, Failure> {
    use super::super::persistent_source::{await_processing_floor, next_guard};
    let before: Vec<PassEpoch> = pass_epochs(authority, positions)?;
    let working: usize = before.len();
    if !matches!(working, 2 | 5) {
        return Err(Failure::Control);
    }
    for (index, epoch) in before.iter().enumerate() {
        let skipped: bool = working == 5 && index == 0;
        assert_eq!(
            epoch.rows[0].context.mapping_generation().get(),
            if skipped { 23 } else { 47 }
        );
        if working == 5 {
            assert_eq!(epoch.association.get(), if skipped { 2 } else { 3 });
        }
    }
    let current: Arc<HistoryClock> =
        next_guard(authority, moved, through).map_err(|_| Failure::Control)?;
    let later: Instant = through
        .checked_add(Duration::from_secs(1))
        .ok_or(Failure::Deadline)?;
    assert_eq!(
        next_guard(authority, moved, later).err(),
        Some(ProtectedReceiptAdmission::HistoryCalendar)
    );
    check_epoch_prefix(&before, &pass_epochs(authority, positions)?, 0);
    await_processing_floor(through)?;
    if let Some((original, foreign)) = settled {
        use super::{FIRST_TRANSMIT, HistoryMapping, SeriesTrial, series_evidence, series_lease};
        let start: Instant = Instant::now();
        let until: Instant = start
            .checked_add(super::super::WAIT)
            .ok_or(Failure::Deadline)?;
        let mapping: HistoryMapping = series_evidence(
            SeriesTrial::Aligned,
            &positions[0],
            &current,
            start..until,
            FIRST_TRANSMIT,
        )?;
        let lease: HistoryMappingLease =
            series_lease(mapping, 48, |_: &HistoryMappingOwner| -> () {})?;
        assert_eq!(lease.check_predecessor(authority, original), Ok(()));
        assert_eq!(
            lease.check_predecessor(authority, foreign),
            Err(ProtectedReceiptAdmission::MappingWithdrawn)
        );
        check_epoch_prefix(&before, &pass_epochs(authority, positions)?, 0);
    }
    Ok(current)
}

/// Require every position to earn new evidence after the last guarded close.
/// # Errors
/// Preserve worker and comparison failures, rejecting unexpected rosters.
/// # Panics
/// Require fresh silent claims in the second calendar without a new loan.
fn fresh_after_guard(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    current: &Arc<HistoryClock>,
    through: Instant,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<ManagedProtectedCatalogueReport, Failure> {
    let before: Vec<PassEpoch> = pass_epochs(authority, positions)?;
    let (working, required): (u8, u8) = match before.len() {
        2 => (2, 2),
        5 => (5, 3),
        _ => return Err(Failure::Control),
    };
    let pass: ManagedProtectedCatalogueReport = super::collect_on_revision(
        authority,
        positions,
        current,
        48,
        PassTrial::Complete,
        owners,
        PassDecision::Compare(required),
    )?;
    if working == 5 {
        super::absence::check_population(&pass, positions, required, None)?;
    }
    let observed: ProtectedOperatorObservation = pass
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert_eq!(observed.comparison().calendar_revision(), 2);
    assert_eq!(observed.comparison().threshold().working(), working);
    assert_eq!(observed.comparison().threshold().required(), required);
    assert_eq!(
        observed.agreement_kind(),
        crate::ProtectedAgreementKind::Witnessed
    );
    assert!(observed.correction().is_none());
    let after: Vec<PassEpoch> = pass_epochs(authority, positions)?;
    check_epoch_prefix(&before, &after, positions.len());
    for (job, epoch) in pass.series().iter().zip(&after) {
        super::check_series_evidence(job, epoch)?;
        let ManagedProtectedTerminal::Ordinary(last) = job.terminal() else {
            return Err(Failure::Control);
        };
        let first: &crate::ManagedProtectedReceipt = job.first().ok_or(Failure::Control)?;
        for receipt in [first, job.middle().ok_or(Failure::Control)?, last] {
            assert_eq!(receipt.leap_indicator(), 0);
        }
        if working == 5 {
            // Every attempted triplet spends its association, even on conflict.
            assert_eq!(
                before[1].association.checked_add(1),
                Some(epoch.association)
            );
        }
        assert!(first.application_clock_captures()[0].monotonic() > through);
        for row in &epoch.rows {
            assert_eq!(row.context.mapping_generation().get(), 48);
            assert_eq!(row.context.clock_generation().get(), 43);
        }
    }
    let close: HistoryClockClosing<'_> = current.closing().map_err(|_| Failure::Control)?;
    assert!(!close.unused() && !close.pending_for(positions.iter()));
    Ok(pass)
}

/// A missing record, a foreign record and an admitted unknown all block reuse.
/// # Errors
/// Preserve acquisition or settlement failure.
/// # Panics
/// Require both the original and newly issued mappings to refuse publication.
#[test]
fn history_worker_refuses_uncertain_delivery() -> Result<(), Failure> {
    const CASES: [Delivery; 4] = [
        Delivery::Abandoned,
        Delivery::WrongOrdinal,
        Delivery::Unknown,
        Delivery::Corrected,
    ];
    static SLOTS: [Workers; CASES.len()] = [const { Workers::new() }; CASES.len()];
    for (delivery, workers) in CASES.into_iter().zip(&SLOTS) {
        exercise(RefreshTrial::Equal, delivery, workers, None)?;
    }
    Ok(())
}

/// Only unchanged, independently current coordinates can accept new inputs.
/// # Errors
/// Preserve acquisition or settlement failure.
/// # Panics
/// Distinguish proof before and after retirement from a usable proof.
#[test]
fn history_worker_checks_authority_after_no_effect() -> Result<(), Failure> {
    const CASES: [Delivery; 5] = [
        Delivery::NotIssued,
        Delivery::RetiredBeforeIssue,
        Delivery::Retired,
        Delivery::Conflict,
        Delivery::NoEffect,
    ];
    static SLOTS: [Workers; CASES.len()] = [const { Workers::new() }; CASES.len()];
    for (delivery, workers) in CASES.into_iter().zip(&SLOTS) {
        exercise(RefreshTrial::Equal, delivery, workers, None)?;
    }
    Ok(())
}

/// What the first fresh acquisition asks Core to report. Each case starts
/// with an independently earned, delivered and acknowledged operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FirstSupport {
    /// An actual estimate, but no support was requested.
    Unrequested,
    /// Disjoint measured groups give no common no-fault hypothesis.
    Empty,
    /// Nonempty support under a different premise from the old model.
    ChangedBudget,
    /// A matching standalone request on the replacement chart.
    Matching,
    /// Close one nanosecond before the original model expires.
    Inside,
    /// Reach the original exclusive age limit only at close.
    Expired,
    /// No historical value was available even at acknowledgement.
    ExpiredAtReceipt,
}

impl FirstSupport {
    /// Declare the request before issuing the replacement leases.
    const fn request(self) -> PassTrial {
        use FixtureOperatorFaultBudget::{NoFaults, OneFault};
        match self {
            Self::Unrequested => PassTrial::Ranked {
                preferred: 1,
                end: None,
                calculation: PassCalculation::Pulses,
            },
            Self::ChangedBudget => PassTrial::Support {
                budget: OneFault,
                split: false,
            },
            Self::Empty
            | Self::Matching
            | Self::Inside
            | Self::Expired
            | Self::ExpiredAtReceipt => PassTrial::Support {
                budget: NoFaults,
                split: false,
            },
        }
    }
}

/// Empty and unrequested support leave the comparison for the first
/// eligible update. An incompatible assumption spends it without credit.
/// # Errors
/// Propagate actual measurement, comparison or renewal failure.
/// # Panics
/// Match the earned history once and never lend the old terminal a second time.
#[test]
fn history_worker_reserves_first_nonempty_support() -> Result<(), Failure> {
    const CASES: [FirstSupport; 4] = [
        FirstSupport::Unrequested,
        FirstSupport::Empty,
        FirstSupport::ChangedBudget,
        FirstSupport::Matching,
    ];
    static SLOTS: [Workers; CASES.len()] = [const { Workers::new() }; CASES.len()];
    for (case, owners) in CASES.into_iter().zip(&SLOTS) {
        exercise(RefreshTrial::Equal, Delivery::Brief, owners, Some(case))?;
    }
    Ok(())
}

/// Advance only the closing sample of the fresh operator pass.
/// # Errors
/// Keep acquisition and deadline errors separate from old-model refusal.
/// # Panics
/// Both neighbors retain fresh support, but only one may expose a difference.
#[test]
fn history_worker_closes_at_original_prediction_limit() -> Result<(), Failure> {
    const CASES: [FirstSupport; 2] = [FirstSupport::Inside, FirstSupport::Expired];
    static SLOTS: [Workers; CASES.len()] = [const { Workers::new() }; CASES.len()];
    for (case, owners) in CASES.into_iter().zip(&SLOTS) {
        exercise(RefreshTrial::Equal, Delivery::Brief, owners, Some(case))?;
    }
    Ok(())
}

/// The movement remains usable even when the earlier forecast is unavailable.
/// # Errors
/// Propagate failed handoff, fresh measurement and owner retirement.
/// # Panics
/// Preserve the explicit earlier refusal once and still accept a fresh fit.
#[test]
fn history_worker_carries_expired_receipt_to_first_support() -> Result<(), Failure> {
    static OWNERS: Workers = Workers::new();
    exercise(
        RefreshTrial::Equal,
        Delivery::DelayedBrief,
        &OWNERS,
        Some(FirstSupport::ExpiredAtReceipt),
    )
}

/// Keep one provider per invocation across issue, collection and renewal.
struct Workers {
    slots: [WorkerSlot; 3],
    claims: [ProcessAdmission; 3],
}

impl Workers {
    /// Reserve isolated process claims without starting a worker.
    const fn new() -> Self {
        Self {
            slots: [const { WorkerSlot::new() }; 3],
            claims: [const { ProcessAdmission::new() }; 3],
        }
    }
}

/// Ask for a new projection at the previously successful close. The
/// historical estimate stays sealed even when a new use must fail.
/// # Errors
/// Preserve unavailable comparison settings or missing closing samples.
/// # Panics
/// Require the exact withdrawal refusal whenever the chart is retired.
fn check_projection(probe: &PassProbe<'_>, delivery: Delivery) -> Result<(), Failure> {
    let request: CatalogueComparison = probe
        .decision
        .request(probe.trial)?
        .ok_or(Failure::Control)?;
    let at: Instant = probe.checked.get().ok_or(Failure::Control)?;
    let refusal: Option<ProtectedHistoryError> = probe
        .authority
        .compare_protected_history(at, request.horizon, request.quorum)
        .err();
    assert_eq!(
        refusal,
        match delivery {
            Delivery::NotIssued | Delivery::NoEffect | Delivery::Corrected => None,
            Delivery::Continue
            | Delivery::Brief
            | Delivery::DelayedBrief
            | Delivery::Partial
            | Delivery::Late
            | Delivery::ActiveLimit
            | Delivery::MonotonicLimit
            | Delivery::Unknown
            | Delivery::Abandoned
            | Delivery::WrongOrdinal
            | Delivery::RetiredBeforeIssue
            | Delivery::Retired
            | Delivery::Conflict => Some(ProtectedHistoryError::MappingWithdrawn),
        }
    );

    Ok(())
}

/// Read through custody even after use of this clock is denied. A brief
/// cancellation displaces the anchor by total movement. The controller
/// independently refunded baseline when it calculated the remaining debt.
/// # Errors
/// Report missing evidence or a failed test conversion.
/// # Panics
/// Require the original learned model, receipt instant and actual disposition.
fn observe_settlement(
    clock: &HistoryClock,
    delivery: Delivery,
    initial: &ProtectedOperatorObservation,
    last: &ProtectedOperatorObservation,
) -> Check<Option<FixtureSettledPrediction>> {
    let held: std::sync::RwLockReadGuard<'_, ClockDisposition> =
        clock.terminal().ok_or("history busy")?;
    let FixtureTerminalFeedback::Settled {
        ordinal,
        replacement,
        observed_at,
        readiness,
        retirement,
        prediction,
    } = &held.feedback
    else {
        assert!(matches!(
            (delivery, &held.feedback),
            (Delivery::NotIssued, FixtureTerminalFeedback::Unissued)
                | (
                    Delivery::RetiredBeforeIssue,
                    FixtureTerminalFeedback::RetiredBeforeIssue {
                        reason: FixturePhaseRetirementReason::Generation
                    }
                )
                | (
                    Delivery::Abandoned | Delivery::WrongOrdinal,
                    FixtureTerminalFeedback::Unsettled
                )
        ));
        return Ok(None);
    };
    let delay: u64 = match delivery {
        Delivery::Continue | Delivery::Brief => 3 * SECOND / 128,
        Delivery::DelayedBrief => super::MODEL_AGE_NS,
        Delivery::Partial => 2 * SECOND,
        Delivery::ActiveLimit => 5 * SECOND,
        Delivery::MonotonicLimit | Delivery::Late => 16 * SECOND,
        _ => 0,
    };
    assert_eq!(*ordinal, label(41)?);
    assert_eq!(
        *observed_at,
        MonotonicNs::new(last.closing_coordinate().nanoseconds() + delay)
    );
    let delivered: FixtureChartFrames =
        FixtureChartFrames::new(label(11)?, label(23)?, label(43)?, label(47)?)?;
    assert_eq!(*replacement, (delay != 0).then_some(delivered));
    match delivery {
        Delivery::Continue | Delivery::Brief => {}
        Delivery::DelayedBrief
        | Delivery::Partial
        | Delivery::ActiveLimit
        | Delivery::MonotonicLimit => {
            assert_eq!(*readiness, FixtureReferenceReadiness::CoordinateChanged);
            assert!(retirement.is_none());
            assert_eq!(*prediction, Some(Err(FixtureFrequencyError::Expired)));
            return Ok(None);
        }
        Delivery::NotIssued
        | Delivery::RetiredBeforeIssue
        | Delivery::Abandoned
        | Delivery::WrongOrdinal => {
            return Err("invented settlement".into());
        }
        Delivery::NoEffect
        | Delivery::Corrected
        | Delivery::Retired
        | Delivery::Conflict
        | Delivery::Late
        | Delivery::Unknown => {
            assert!(prediction.is_none());
            if delivery == Delivery::Late {
                assert_eq!(*retirement, Some(FixturePhaseRetirementReason::Stop));
                assert_eq!(*readiness, FixtureReferenceReadiness::CoordinateChanged);
            }
            return Ok(None);
        }
    }
    assert_eq!(*readiness, FixtureReferenceReadiness::CoordinateChanged);
    assert!(retirement.is_none());
    let actual: FixtureSettledPrediction = prediction.ok_or("missing calculation")??;
    let forecast: FixtureConditionedForecast = last
        .frequency()
        .and_then(FixtureConditionedFrequency::closing_forecast)
        .ok_or("closed model")?;
    assert!(actual.follows(&forecast));
    assert_eq!(actual.emitted_round(), label(3)?);
    assert_eq!(actual.ordinal(), label(41)?);
    assert_eq!(
        actual.frames(),
        FixtureChartFrames::new(label(11)?, label(23)?, label(43)?, label(47)?)?
    );
    assert_eq!(actual.projected_at(), last.projection_coordinate());
    let at: u64 = last.closing_coordinate().nanoseconds() + 3 * SECOND / 128;
    assert_eq!(actual.evaluated_at(), MonotonicNs::new(at));
    let received: MonotonicNs = last.emission().ok_or("latest source")?.received_at();
    assert_eq!(actual.received_at(), received);
    assert_eq!(
        actual.evidence_age().nanoseconds(),
        at - received.nanoseconds()
    );

    check_movement(&actual, initial, last, at, 3.0 / 65_536.0)?;
    Ok(Some(actual))
}

/// The two real estimates have equal declared skews. Learn using the
/// prescribed 3/4 gain independently of the returned forecast values.
/// # Errors
/// Require both estimates and a short, supported monotonic span.
/// # Panics
/// Distinguish drift from the signed external correction. Build that
/// correction from the confirmed rate and active span at each caller.
fn expected_movement(
    initial: &ProtectedOperatorObservation,
    last: &ProtectedOperatorObservation,
    at: u64,
    correction: f64,
) -> Check<(f64, f64)> {
    let old: &FixtureConditionedCombination = initial
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or("seed estimate")?;
    let new: &FixtureConditionedCombination = last
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or("renewal estimate")?;
    let prior: f64 = old.phase_rate_seconds_per_second();
    let rate: f64 = new.phase_rate_seconds_per_second();
    let mean: f64 = prior + 0.75 * (rate - prior);
    let skew: f64 =
        old.tracking_skew_seconds_per_second() + (rate - prior).abs() * 3.0_f64.sqrt() / 4.0;
    let ns: u32 = u32::try_from(at - last.projection_coordinate().nanoseconds())?;
    let elapsed: f64 = f64::from(ns) / 1_000_000_000.0;
    let phase: f64 = new.phase_seconds() + correction + mean * elapsed;
    let growth: f64 = (skew + (rate - mean).abs() + 0.125) * elapsed;
    let tolerance: f64 = 32.0 * f64::EPSILON * phase.abs().max(1.0);
    assert!(correction.abs() > tolerance);
    assert!((elapsed * mean).abs() > tolerance);
    Ok((phase, growth))
}

/// Check the historical result at acknowledgement, independently of later support.
/// # Errors
/// Preserve missing or inconsistent upstream estimates.
/// # Panics
/// Require both roundoff and oscillator growth around the shifted mean.
fn check_movement(
    actual: &FixtureSettledPrediction,
    initial: &ProtectedOperatorObservation,
    last: &ProtectedOperatorObservation,
    at: u64,
    correction: f64,
) -> Check {
    let new: &FixtureConditionedCombination = last
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or("renewal estimate")?;
    let (phase, growth): (f64, f64) = expected_movement(initial, last, at, correction)?;
    let tolerance: f64 = 32.0 * f64::EPSILON * phase.abs().max(1.0);
    assert!((actual.nominal_phase_seconds() - phase).abs() <= tolerance);
    assert!(actual.phase_roundoff_seconds() >= new.phase_roundoff_seconds());
    assert!(actual.phase_roundoff_seconds() < 1.0 / 65_536.0);
    assert!((actual.added_growth_seconds() - growth).abs() <= 64.0 * f64::EPSILON * growth);
    assert!(actual.added_growth_upper_seconds() >= actual.added_growth_seconds());
    Ok(())
}

/// Remove the exact Q33 support endpoints and original displacement before
/// comparing the two remaining terms independently in seconds. The fixture
/// uses the actual signed rate and active span for each ordinal. Limit
/// outward slack to less than the smallest movement under comparison.
/// # Errors
/// Preserve missing evidence and reject results outside the fixture's scale.
/// # Panics
/// Require the old age, actual ordinal, pre-learning model and both signed ends.
fn check_difference(
    initial: &ProtectedOperatorObservation,
    last: &ProtectedOperatorObservation,
    current: &ProtectedOperatorObservation,
    support: FixtureOperatorSupport,
    (ordinal, correction): (u64, f64),
) -> Check {
    let value: time_core::FixtureSettledDifference =
        current.settled_difference().ok_or("no comparison")??;
    let received: MonotonicNs = last.emission().ok_or("old emission")?.received_at();
    let projected: MonotonicNs = current.projection_coordinate();
    assert_eq!(value.ordinal(), label(ordinal)?);
    assert_eq!(value.prior_round(), label(3)?);
    assert_eq!(value.projected_at(), projected);
    assert_eq!(value.evidence_age(), projected.duration_since(received)?);
    assert_eq!(format!("{value:?}"), "FixtureSettledDifference { .. }");
    let earlier: Option<time_core::FixtureSettledDifference> =
        initial.settled_difference().transpose()?;
    assert_eq!(
        earlier.map(|prior: time_core::FixtureSettledDifference| prior.ordinal().get()),
        (ordinal == 42).then_some(41)
    );
    assert!(last.settled_difference().is_none());
    let previous: &FixtureConditionedCombination = last
        .reference_update()
        .and_then(time_core::FixtureReferenceUpdate::estimate)
        .ok_or("old estimate")?;
    let distance: i128 = i128::from(previous.maximum_displacement_q33().ok_or("old distance")?);
    let (low, high): (i64, i64) = support.bounds_q33().ok_or("fresh support")?;
    let (lower, upper): (i128, i128) = value.bounds_q33();
    let seconds = |ticks: i128| -> Check<f64> {
        let whole: i32 = i32::try_from(ticks >> 32)?;
        let remainder: u32 = u32::try_from(ticks & i128::from(u32::MAX))?;
        Ok(f64::from(whole) / 2.0 + f64::from(remainder) / 8_589_934_592.0)
    };
    let (phase, growth): (f64, f64) =
        expected_movement(initial, last, projected.nanoseconds(), correction)?;
    let below: f64 = seconds(i128::from(low) - lower - distance)? - (phase + growth);
    let above: f64 = seconds(upper - i128::from(high) - distance)? - (growth - phase);
    // Independent binary64 centers may round in either direction.
    let slack: f64 = 32.0 * f64::EPSILON * (phase.abs() + growth).max(1.0);
    let limit: f64 = (1.0_f64 / 131_072.0).min(correction.abs() / 2.0);
    assert!(slack < limit);
    assert!(
        (-slack..limit).contains(&below),
        "lower {ordinal}: {below:e}"
    );
    assert!(
        (-slack..limit).contains(&above),
        "upper {ordinal}: {above:e}"
    );
    Ok(())
}

/// Try a missing model, a different earned round, a different instant
/// and a contradictory disposition at the same actual clock consumer.
/// # Errors
/// Preserve any failure to obtain or inspect a fresh isolated clock.
/// # Panics
/// No mismatch can retain the point or grant reuse, even on claimed Ready.
fn require_origin(
    value: &FixtureSettledPrediction,
    initial: &ProtectedOperatorObservation,
    last: &ProtectedOperatorObservation,
) -> Result<(), Failure> {
    use FixtureReferenceReadiness::{CoordinateChanged, Ready};
    static SLOTS: [Workers; 4] = [const { Workers::new() }; 4];
    let cases: [(
        FixtureReferenceReadiness,
        MonotonicNs,
        Option<&FixtureConditionedFrequency>,
    ); 4] = [
        (CoordinateChanged, last.closing_coordinate(), None),
        (
            CoordinateChanged,
            initial.closing_coordinate(),
            initial.frequency(),
        ),
        (
            CoordinateChanged,
            initial.closing_coordinate(),
            last.frequency(),
        ),
        (Ready, last.closing_coordinate(), last.frequency()),
    ];
    for ((readiness, closing, model), workers) in cases.into_iter().zip(&SLOTS) {
        reject_join(value, readiness, closing, model, workers)?;
    }
    Ok(())
}

/// Independently supplied leases for the original catalogue and refresh,
/// plus a lease obtained before settlement for the old-clock challenge.
struct PhaseLeases {
    start: Instant,
    cutoff: Instant,
    jobs: Vec<Option<HistoryMappingLease>>,
    issuers: Vec<Arc<HistoryMappingOwner>>,
    later: Vec<Arc<HistoryMappingOwner>>,
    reserved: Vec<Option<HistoryMappingLease>>,
}

/// The permitted fault count is fixed before the first authenticated job.
const INITIAL: PassTrial = PassTrial::Ranked {
    preferred: 1,
    end: None,
    calculation: PassCalculation::Supported(FixtureOperatorFaultBudget::NoFaults),
};

/// Supply the same three independent sets to the positive and crossed joins.
/// # Errors
/// Preserve deadline and issuance failures, dropping earlier leases on error.
fn phase_leases(
    positions: &[SourceConfigurationSnapshot],
    clock: &Arc<HistoryClock>,
) -> Result<PhaseLeases, Failure> {
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let issue = || -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
        pass_leases(positions, clock, start..cutoff, INITIAL)
    };
    let mut jobs: Vec<Option<HistoryMappingLease>> = issue()?;
    let next: Vec<Option<HistoryMappingLease>> = issue()?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&jobs);
    let later: Vec<Arc<HistoryMappingOwner>> = originals(&next);
    jobs.extend(next);
    Ok(PhaseLeases {
        start,
        cutoff,
        jobs,
        issuers,
        later,
        reserved: issue()?,
    })
}

/// Observe the identical request and profile in every terminal trial.
fn phase_probe<'a>(
    authority: &'a SourcePolicyAuthority,
    positions: &'a [SourceConfigurationSnapshot],
    issuers: &'a [Arc<HistoryMappingOwner>],
    cutoff: Instant,
) -> PassProbe<'a> {
    let mut probe: PassProbe<'a> = PassProbe::new(
        authority,
        positions,
        issuers,
        INITIAL,
        PassDecision::Compare(2),
        cutoff,
    );
    probe.frequency = true;
    probe
}

/// Seed genuine histories before supplying one inconsistent decision at
/// the record boundary. Neither projection nor six more receipts can undo it.
/// # Errors
/// Propagate setup, comparison and collection failures.
/// # Panics
/// Observe healthy use first and the same retained refusal on both sides
/// of downstream operations, including unchanged source epochs.
fn reject_join(
    value: &FixtureSettledPrediction,
    readiness: FixtureReferenceReadiness,
    closing: MonotonicNs,
    model: Option<&FixtureConditionedFrequency>,
    workers: &'static Workers,
) -> Result<(), Failure> {
    let Workers { slots, claims } = workers;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let passes: PhaseLeases = phase_leases(&positions, &clock)?;
    let probe: PassProbe<'_> = phase_probe(&authority, &positions, &passes.issuers, passes.cutoff);
    run_refresh(
        &probe,
        RefreshTrial::Equal,
        passes.jobs,
        &passes.later,
        (&slots[0], &claims[0]),
        None,
    )?;
    check_projection(&probe, Delivery::NotIssued)?;
    // The real close retains its writer through accounting. Release the
    // injected close before challenging the retired chart as a new reader.
    {
        let mut permit: HistoryClockClosing<'_> = clock
            .closing()
            .map_err(|_: ProtectedHistoryError| -> Failure { Failure::Control })?;
        assert!(permit.unused());
        permit.record(
            FixtureTerminalFeedback::Settled {
                ordinal: value.ordinal(),
                observed_at: value.evaluated_at(),
                replacement: Some(value.frames()),
                readiness,
                retirement: None,
                prediction: Some(Ok(*value)),
            },
            closing,
            model,
            None,
        );
    }
    let expected: FixtureTerminalFeedback = FixtureTerminalFeedback::Settled {
        ordinal: value.ordinal(),
        observed_at: value.evaluated_at(),
        replacement: None,
        readiness,
        retirement: None,
        prediction: Some(Err(FixtureFrequencyError::ValidationInvariant)),
    };
    assert_eq!(clock.terminal().ok_or(Failure::Control)?.feedback, expected);
    assert_eq!(
        clock.closing().err(),
        Some(ProtectedHistoryError::MappingWithdrawn)
    );
    check_projection(&probe, Delivery::Brief)?;
    next_collection(
        &probe,
        (&slots[1], &claims[1]),
        passes.reserved,
        &clock,
        passes.start,
        Delivery::Brief,
        None,
    )?;
    assert_eq!(clock.terminal().ok_or(Failure::Control)?.feedback, expected);
    Ok(())
}

/// Supply independent expected frames for the changed clock.
/// # Errors
/// Reject invalid labels before requesting a supplier.
fn next_frames(source: u64, revision: u64) -> Result<FixtureChartFrames, Failure> {
    let id = |n: u64| -> Result<NonZeroU64, Failure> { NonZeroU64::new(n).ok_or(Failure::Control) };
    FixtureChartFrames::new(id(source)?, id(revision)?, id(53)?, id(59)?)
        .map_err(|_| Failure::Control)
}

/// Submit the ordered passes and retain the two actual closed decisions.
/// # Errors
/// Preserve the first failed acquisition or missing terminal observation.
/// # Panics
/// Require the precise callback order and original guards through settlement.
fn deliver(
    probe: &PassProbe<'_>,
    clock: &Arc<HistoryClock>,
    leases: Vec<Option<HistoryMappingLease>>,
    later: &[Arc<HistoryMappingOwner>],
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    trial: RefreshTrial,
    delivery: Delivery,
) -> Result<Option<(ProtectedOperatorObservation, ProtectedOperatorObservation)>, Failure> {
    let committed: Cell<usize> = Cell::new(0);
    let outcome: Cell<Option<Check>> = Cell::new(None);
    let seed: OnceCell<ProtectedOperatorObservation> = OnceCell::new();
    let renewed: OnceCell<ProtectedOperatorObservation> = OnceCell::new();
    let requested: FixtureChartFrames = next_frames(43, 47)?;
    assert_eq!(
        clock.successor(probe.authority, requested).err(),
        Some(ProtectedReceiptAdmission::MappingWithdrawn)
    );
    run_refresh(
        probe,
        trial,
        leases,
        later,
        owners,
        Some(&|report: &ProtectedOperatorObservation,
               terminal: Option<ReferenceTurn<'_, '_>>|
         -> () {
            let prefix: usize = committed.get();
            assert!(clock.terminal().is_none());
            if prefix == 0 {
                assert!(seed.set(*report).is_ok());
            } else if prefix == 2 {
                assert!(renewed.set(*report).is_ok());
            }
            check_refresh_gates(probe, later, prefix, true);
            assert!(clock.in_use());
            assert_eq!(report.emission().is_some(), matches!(prefix, 0 | 2));
            assert_eq!(terminal.is_some(), prefix == 2);
            if let Some(input) = terminal.and_then(ReferenceTurn::initial) {
                let result: Check = issue(probe, later, &clock.reference, report, input, delivery);
                assert!(outcome.replace(Some(result)).is_none());
            }
            committed.set(prefix + 1);
        }),
    )?;
    if trial == RefreshTrial::RenewedWithdrawn {
        assert_eq!(committed.get(), 2);
        assert!(outcome.take().is_none());
        return Ok(None);
    }
    assert_eq!(committed.get(), 3);
    let settled: Check = outcome.take().ok_or(Failure::Control)?;
    assert!(settled.is_ok(), "terminal settlement failed: {settled:?}");

    Ok(Some((
        seed.into_inner().ok_or(Failure::Control)?,
        renewed.into_inner().ok_or(Failure::Control)?,
    )))
}

/// Check both suppliers at the actual post-settlement boundary. Only a
/// continuation supplies the original ordered roster and guarded read.
/// # Errors
/// Require exactly one issuance for every confirmed replacement frame.
/// # Panics
/// Even a numerically expired prediction cannot erase known movement.
fn authorize_successor(
    authority: &SourcePolicyAuthority,
    clock: &Arc<HistoryClock>,
    delivery: Delivery,
    continuing: Option<(&[SourceConfigurationSnapshot], Instant)>,
) -> Result<Option<Arc<HistoryClock>>, Failure> {
    let requested: FixtureChartFrames = next_frames(43, 47)?;
    assert_eq!(continuing.is_some(), delivery == Delivery::Continue);
    if let Some((positions, at)) = continuing {
        assert_eq!(
            clock.successor(authority, requested).err(),
            Some(ProtectedReceiptAdmission::MappingUnavailable)
        );
        let early: Instant = at
            .checked_sub(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?;
        assert_eq!(
            clock
                .issue_successor(authority, requested, Some((positions, early)))
                .err(),
            Some(ProtectedReceiptAdmission::MappingUnavailable)
        );
        assert_eq!(
            clock
                .issue_successor(authority, requested, Some((&positions[..1], at)))
                .err(),
            Some(ProtectedReceiptAdmission::ForeignMapping)
        );
    }
    let issue =
        |frames: FixtureChartFrames| -> Result<Arc<HistoryClock>, ProtectedReceiptAdmission> {
            match continuing {
                Some(handoff) => clock.issue_successor(authority, frames, Some(handoff)),
                None => clock.successor(authority, frames),
            }
        };
    if matches!(
        delivery,
        Delivery::Continue
            | Delivery::Brief
            | Delivery::DelayedBrief
            | Delivery::Partial
            | Delivery::ActiveLimit
            | Delivery::MonotonicLimit
    ) {
        for crossed in [
            next_frames(11, 23)?,
            next_frames(11, 47)?,
            next_frames(43, 23)?,
        ] {
            assert_eq!(
                issue(crossed).err(),
                Some(ProtectedReceiptAdmission::ForeignMapping)
            );
        }
        let next: Arc<HistoryClock> = issue(requested).map_err(|_| Failure::Control)?;
        assert_eq!(next.reference.frames(), requested);
        assert_eq!(
            issue(requested).err(),
            Some(ProtectedReceiptAdmission::HistoryDuplicate)
        );
        Ok(Some(next))
    } else {
        assert_eq!(
            issue(requested).err(),
            Some(ProtectedReceiptAdmission::MappingWithdrawn)
        );
        Ok(None)
    }
}

/// Settle one actual terminal proposal without installing a RATE floor
/// that could mask the next poll. Keep the original evidence coordinate
/// and deadline through acquisition on the sole successor.
/// # Errors
/// Propagate missing movement, clock issuance or observation failures.
/// # Panics
/// Require an expired historical prediction only on delayed acknowledgement.
pub(super) fn poll_successor(
    authority: &SourcePolicyAuthority,
    positions: &[SourceConfigurationSnapshot],
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    expired: bool,
) -> Result<(Arc<HistoryClock>, std::ops::Range<Instant>, MonotonicNs), Failure> {
    let delivery: Delivery = if expired {
        Delivery::DelayedBrief
    } else {
        Delivery::Brief
    };
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let passes: PhaseLeases = phase_leases(positions, &clock)?;
    let probe: PassProbe<'_> = phase_probe(authority, positions, &passes.issuers, passes.cutoff);
    let (initial, last): (ProtectedOperatorObservation, ProtectedOperatorObservation) = deliver(
        &probe,
        &clock,
        passes.jobs,
        &passes.later,
        owners,
        RefreshTrial::Equal,
        delivery,
    )?
    .ok_or(Failure::Control)?;
    let model: Option<FixtureSettledPrediction> =
        observe_settlement(&clock, delivery, &initial, &last).map_err(|_| Failure::Control)?;
    assert_eq!(model.is_none(), expired);
    let received: MonotonicNs = last.emission().ok_or(Failure::Control)?.received_at();
    let next: Arc<HistoryClock> =
        authorize_successor(probe.authority, &clock, delivery, None)?.ok_or(Failure::Control)?;
    let at: Instant = brief_movement(delivery, &last)?.ok_or(Failure::Control)?;
    Ok((next, at..passes.cutoff, received))
}

/// Capture both original counters immediately after the stronger restriction.
/// # Errors
/// Preserve missing policy, endpoint, send or authenticated control failures.
fn restrict(authority: &SourcePolicyAuthority) -> Result<SourcePolicySnapshot, Failure> {
    let principal: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    let binding: SourceBinding = principal.bind(RESTRICTED).map_err(Failure::SourcePolicy)?;
    let mut pending: FixtureRequest =
        fixture_send(&binding, &Arc::new(()), Instant::now()).map_err(Failure::SourcePolicy)?;
    fixture_control(
        &binding,
        &mut pending,
        u32::from_be_bytes(*b"RATE"),
        Instant::now(),
    )
    .map_err(Failure::SourcePolicy)?;
    principal
        .policy_snapshot(RESTRICTED)
        .map_err(Failure::SourcePolicy)
}

/// Issue the same declared path for both positions. The caller retains the
/// original two issuers through renewal and supplies fresh ones after delivery.
/// # Errors
/// Refuse any invalid measurement, ratio, declaration or lease.
fn filtered_leases(
    positions: &[SourceConfigurationSnapshot],
    clock: &Arc<HistoryClock>,
    interval: std::ops::Range<Instant>,
    revision: u64,
    ratio: f64,
) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
    let rule: time_core::FixtureDelayRatio =
        time_core::FixtureDelayRatio::new(ratio).map_err(|_| Failure::Control)?;
    let mut leases: Vec<Option<HistoryMappingLease>> = Vec::new();
    for (index, position) in positions.iter().enumerate() {
        let mapping: super::HistoryMapping = super::series_evidence(
            super::SeriesTrial::Aligned,
            position,
            clock,
            interval.clone(),
            super::pass_claim_start(index, INITIAL.acquisition()),
        )?
        .redeclare(|input: &mut super::HistoryDeclaration| -> () {
            input.delay_ratio = Some(rule);
        })
        .map_err(|_| Failure::Control)?;
        leases.push(Some(super::series_lease(
            mapping,
            revision,
            |_: &HistoryMappingOwner| -> () {},
        )?));
    }
    Ok(leases)
}

/// Acknowledged movement retires the old clock, not the path declaration.
/// # Errors
/// Preserve setup, delivery, cutoff and collection failures.
/// # Panics
/// Keep both six-donor paths until expiry. Then refuse a changed multiplier
/// before accepting measurements under the original one on the new clock.
#[test]
fn history_worker_checks_delay_rule_after_settlement() -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 4] = [const { WorkerSlot::new() }; 4];
    static CLAIMS: [ProcessAdmission; 4] = [const { ProcessAdmission::new() }; 4];
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let paid: SourcePolicySnapshot = restrict(&authority)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let mut jobs: Vec<Option<HistoryMappingLease>> =
        filtered_leases(&positions, &clock, start..cutoff, 23, 1.125)?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&jobs);
    for issuer in &issuers {
        jobs.push(Some(issuer.lease().ok_or(Failure::Control)?));
    }
    let mut probe: PassProbe<'_> = phase_probe(&authority, &positions, &issuers, cutoff);
    probe.shared_issuers = true;
    // A later successful read must not postpone the start of a standalone chart.
    probe.accounting = Some(super::Readback::Elapsed(Duration::from_millis(32)));
    let (first, last): (ProtectedOperatorObservation, ProtectedOperatorObservation) = deliver(
        &probe,
        &clock,
        jobs,
        &issuers,
        (&SLOTS[0], &CLAIMS[0]),
        RefreshTrial::Equal,
        Delivery::Brief,
    )?
    .ok_or(Failure::Control)?;
    let recorded: Option<FixtureSettledPrediction> =
        observe_settlement(&clock, Delivery::Brief, &first, &last).map_err(|_| Failure::Control)?;
    let sampled: Instant = clock
        .for_handoff()
        .map_err(|_| Failure::Control)?
        .movement()
        .and_then(crate::nts_ke_experiment::managed_preview::CatalogueMovement::handoff_at)
        .ok_or(Failure::Control)?;
    assert_eq!(
        Some(sampled),
        last.checked_at()
            .checked_add(Duration::from_nanos(32_000_001))
    );
    let next: Arc<HistoryClock> =
        authorize_successor(probe.authority, &clock, Delivery::Brief, None)?
            .ok_or(Failure::Control)?;
    let at: Instant = brief_movement(Delivery::Brief, &last)?.ok_or(Failure::Control)?;
    assert!(at < sampled);
    super::super::persistent_source::await_processing_floor(sampled)?;
    assert!(recorded.is_some());
    let previous: Vec<PassEpoch> = pass_epochs(&authority, &positions)?;
    let (principal, before): (SourceHandle, SourcePolicySnapshot) =
        first_retry(&probe, &paid, &previous)?;
    let collect = |trial: Reentry, index: usize| -> Result<bool, Failure> {
        Ok(after_movement(&probe, &next, at, trial, (&SLOTS[index], &CLAIMS[index]))?.is_some())
    };
    assert!(!collect(Reentry::LiveDelays, 1)?);
    let after: SourcePolicySnapshot = principal
        .policy_snapshot(RESTRICTED)
        .map_err(Failure::SourcePolicy)?;
    assert_eq!(after.source().revision(), before.source().revision() + 3);
    assert!(Instant::now() < start.checked_add(super::AGE).ok_or(Failure::Deadline)?);
    let expired: Instant = last
        .checked_at()
        .checked_add(super::AGE)
        .and_then(|end: Instant| end.checked_add(Duration::from_nanos(1)))
        .ok_or(Failure::Deadline)?;
    super::super::persistent_source::await_processing_floor(expired)?;
    assert!(!collect(Reentry::ChangedDelayRule, 2)?);
    assert!(collect(Reentry::ExpiredDelays, 3)?);
    assert_eq!(
        clock.closing().err(),
        Some(ProtectedHistoryError::MappingWithdrawn)
    );
    Ok(())
}

/// Each acquisition uses the same two source slots and distinct packet owners.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reentry {
    /// The supplied allocation or issuer revision differs from the event requirement.
    CalendarMismatch(u64),
    Copied,
    /// A response is missing, inconclusive or arrived after retirement.
    Blocked,
    ForeignEarly,
    ForeignSuccessor,
    Early,
    OldRevision,
    WithdrawBeforePublication,
    WithdrawAfterProjection,
    LiveDelays,
    ChangedDelayRule,
    ExpiredDelays,
    Current,
    Original,
}

impl Reentry {
    /// Expected per-receipt outcome before any population comparison.
    fn admission(self) -> ProtectedReceiptAdmission {
        use ProtectedReceiptAdmission::{
            ForeignMapping, HistoryCommitted, MappingValidity, MappingWithdrawn,
        };
        match self {
            Self::CalendarMismatch(_) => ProtectedReceiptAdmission::HistoryCalendar,
            Self::Early => MappingValidity,
            Self::OldRevision
            | Self::ForeignSuccessor
            | Self::ForeignEarly
            | Self::LiveDelays
            | Self::ChangedDelayRule => ForeignMapping,
            Self::Copied | Self::Blocked | Self::Original | Self::WithdrawBeforePublication => {
                MappingWithdrawn
            }
            Self::WithdrawAfterProjection | Self::Current | Self::ExpiredDelays => HistoryCommitted,
        }
    }
}

/// Verify the new evidence directly against the two retained Core allocations.
/// # Errors
/// Reject any missing receipt, cutoff or report.
/// # Panics
/// Detect stale context, borrowed lifetime or authority, and a retained estimate
/// after late withdrawal. A standalone pass cannot learn a new model.
fn read_fresh(
    pass: &ManagedProtectedCatalogueReport,
    epochs: &[PassEpoch],
    acknowledged: Instant,
    withdrawn: bool,
) -> Result<(), Failure> {
    use time_core::FixtureCombinationSourceStatus::{Contributor, Principal};
    assert_eq!(epochs.len(), 2);
    for (member, epoch) in pass.series().iter().zip(epochs) {
        super::check_series_evidence(member, epoch)?;
        let evidence: &crate::ProtectedSeriesEvidence =
            member.evidence().ok_or(Failure::Control)?;
        assert_eq!(evidence.context().clock_generation().get(), 43);
        assert_eq!(evidence.context().mapping_generation().get(), 47);
        assert_eq!(
            evidence.context().association_generation(),
            epoch.association
        );
        let first: &crate::ManagedProtectedReceipt = member.first().ok_or(Failure::Control)?;
        assert!(first.application_clock_captures()[0].monotonic() >= acknowledged);
        for input in evidence.inputs() {
            assert!(
                input.received_at() <= epoch.published && epoch.published <= input.valid_through()
            );
        }
    }
    if withdrawn {
        assert_eq!(
            pass.operator_decision(),
            Some(Err(ProtectedHistoryError::MappingWithdrawn))
        );
        assert!(pass.combined_estimate().is_none() && pass.initial_principal().is_none());
        return Ok(());
    }
    let result: ProtectedOperatorObservation = pass
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert_eq!(result.comparison().threshold().working(), 2);
    super::check_comparison_times(&result, &[&epochs[0], &epochs[1]])?;
    assert!(result.frequency().is_none() && result.emission().is_none());
    let estimate: &FixtureConditionedCombination =
        pass.combined_estimate().ok_or(Failure::Control)?;
    assert_eq!(estimate.principal_position(), 1);
    assert_eq!(estimate.statuses(), [Contributor, Principal]);
    assert!(
        estimate
            .operator_support()
            .as_ref()
            .and_then(FixtureOperatorSupport::bounds_q33)
            .is_some()
    );
    Ok(())
}

/// Wait for the independently timed acknowledgement before another collection.
/// # Errors
/// Refuse an unrepresentable instant or an exhausted wait budget.
fn brief_movement(
    delivery: Delivery,
    last: &ProtectedOperatorObservation,
) -> Result<Option<Instant>, Failure> {
    let delay: u64 = match delivery {
        Delivery::Continue | Delivery::Brief => 3 * SECOND / 128,
        Delivery::DelayedBrief => super::MODEL_AGE_NS,
        _ => return Ok(None),
    };
    let acknowledged: Instant = last
        .checked_at()
        .checked_add(Duration::from_nanos(delay))
        .ok_or(Failure::Deadline)?;
    super::super::persistent_source::await_processing_floor(acknowledged)?;
    Ok(Some(acknowledged))
}

/// Anchor the first retry in the last actual reservation and the original
/// post-RATE counters. Later paid attempts could hide a shortened first floor.
/// # Errors
/// Preserve unavailable evidence and refusal to exercise the sender.
/// # Panics
/// Both records must include exactly two paid triplets before this attempt.
fn first_retry(
    prior: &PassProbe<'_>,
    seed: &SourcePolicySnapshot,
    epochs: &[PassEpoch],
) -> Result<(SourceHandle, SourcePolicySnapshot), Failure> {
    let principal: SourceHandle = prior.authority.source(1).map_err(Failure::SourcePolicy)?;
    let paid: SourcePolicySnapshot = principal
        .policy_snapshot(RESTRICTED)
        .map_err(Failure::SourcePolicy)?;
    let sent: Instant = epochs
        .get(1)
        .and_then(|epoch: &PassEpoch| epoch.terminal.upgrade())
        .ok_or(Failure::Control)?
        .history()
        .captures()[0]
        .monotonic_after();
    let due: Instant = sent
        .checked_add(Duration::from_millis(4))
        .ok_or(Failure::Deadline)?;
    for (initial, retained) in [
        (seed.source(), paid.source()),
        (seed.endpoint(), paid.endpoint()),
    ] {
        assert_eq!(initial.interval(), Duration::from_millis(4));
        assert_eq!(retained.revision(), initial.revision() + 6);
        assert_eq!(retained.floor(), Some(due));
    }
    challenge_spacing(prior, &principal, &paid)?;
    Ok((principal, paid))
}

/// Observe the original source and endpoint debits across the new acquisition.
/// # Errors
/// Preserve unavailable policy, time conversion or sender failures.
/// # Panics
/// Neither loss of the chart nor its replacement permits one early send.
fn challenge_spacing(
    prior: &PassProbe<'_>,
    principal: &SourceHandle,
    original: &SourcePolicySnapshot,
) -> Result<(), Failure> {
    const SPACING: Duration = Duration::from_millis(4);
    let due: Instant = original.source().floor().ok_or(Failure::Control)?;
    assert_eq!(original.endpoint().floor(), Some(due));
    assert_eq!(original.source().interval(), SPACING);
    assert_eq!(original.endpoint().interval(), SPACING);
    super::poll::attempt(
        prior.authority,
        &prior.positions[1],
        principal,
        due.checked_sub(SPACING).ok_or(Failure::Deadline)?,
        due.checked_sub(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?,
        super::poll::Attempt::Early,
    )
}

/// Bind a replacement to an explicit revision and inclusive start. Keep
/// the optional withdrawal at the original slot's publication edge.
/// # Errors
/// Preserve incomplete declarations and deadline conversion failures.
/// # Panics
/// Both selected issuers must withdraw exactly once in request order.
fn replacement_leases(
    prior: &PassProbe<'_>,
    clock: &Arc<HistoryClock>,
    acknowledged: Instant,
    trial: Reentry,
    observed: Arc<std::sync::atomic::AtomicUsize>,
) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
    let start: Instant = if matches!(trial, Reentry::Early | Reentry::ForeignEarly) {
        acknowledged
            .checked_sub(Duration::from_nanos(1))
            .ok_or(Failure::Deadline)?
    } else {
        acknowledged
    };
    let revision: u64 = match trial {
        Reentry::CalendarMismatch(revision) => revision,
        Reentry::Original | Reentry::OldRevision => 23,
        _ => 47,
    };
    if matches!(
        trial,
        Reentry::LiveDelays | Reentry::ChangedDelayRule | Reentry::ExpiredDelays
    ) {
        let rule: f64 = if trial == Reentry::ChangedDelayRule {
            2.0
        } else {
            1.125
        };
        return filtered_leases(prior.positions, clock, start..prior.cutoff, revision, rule);
    }
    super::pass_leases_with(
        prior.positions,
        clock,
        start..prior.cutoff,
        prior.trial,
        revision,
        move |index: usize, owner: &HistoryMappingOwner| -> () {
            if trial == Reentry::WithdrawBeforePublication {
                assert_eq!(owner.replace(None), Ok(()));
                assert_eq!(
                    observed.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                    index
                );
            }
        },
    )
}

/// Submit the real jobs even on refusal. Separate slot publication from
/// the subsequent decision about the population as a whole.
/// # Errors
/// Preserve setup, retirement, source and comparison errors.
/// # Panics
/// Observe the actual injection, both independent work budgets, disposition,
/// replacement or preservation of each epoch, and the closing read count.
fn after_movement(
    prior: &PassProbe<'_>,
    clock: &Arc<HistoryClock>,
    acknowledged: Instant,
    trial: Reentry,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<Option<(ProtectedOperatorObservation, FixtureOperatorSupport)>, Failure> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let expected: ProtectedReceiptAdmission = trial.admission();
    let revoked: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let leases: Vec<Option<HistoryMappingLease>> =
        replacement_leases(prior, clock, acknowledged, trial, Arc::clone(&revoked))?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let compare: bool = expected == ProtectedReceiptAdmission::HistoryCommitted;
    let decision: PassDecision = if compare {
        prior.decision
    } else {
        PassDecision::CollectionOnly
    };
    let probe: PassProbe<'_> = PassProbe::new(
        prior.authority,
        prior.positions,
        &issuers,
        prior.trial,
        decision,
        prior.cutoff,
    );
    let before: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    let principal: SourceHandle = prior.authority.source(1).map_err(Failure::SourcePolicy)?;
    let debit: SourcePolicySnapshot = principal
        .policy_snapshot(RESTRICTED)
        .map_err(Failure::SourcePolicy)?;
    if trial == Reentry::Current {
        challenge_spacing(prior, &principal, &debit)?;
    }
    let late: bool = trial == Reentry::WithdrawAfterProjection;
    let staged: Cell<bool> = Cell::new(false);
    let mut reads: Vec<CatalogueRead> = Vec::new();
    let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
        owners,
        None,
        leases,
        None,
        &mut |edge: CatalogueRead| -> Instant {
            assert_eq!(staged.get(), edge == CatalogueRead::Closing);
            reads.push(edge);
            Instant::now()
        },
        &mut |estimate: Option<&FixtureConditionedCombination>,
              support: Option<&FixtureOperatorSupport>|
         -> () {
            assert!(estimate.is_some() && support.is_none() && !staged.replace(true));
            if late {
                assert_eq!(issuers[1].replace(None), Ok(()));
            }
        },
    )?;
    let pass: &ManagedProtectedCatalogueReport = pair.first();
    assert_eq!(sent, 2);
    assert!(pair.second().is_none() && pass.series().len() == sent);
    assert!(pass.interruption().is_none() && pass.idle_interruption().is_none());
    assert!(pass.power_unregistration_error().is_none());
    assert_eq!(
        revoked.load(Ordering::Relaxed),
        2 * usize::from(trial == Reentry::WithdrawBeforePublication)
    );
    check_collection(&probe, pass, expected)?;
    assert_eq!(staged.get(), compare);
    assert_eq!(
        reads.len(),
        usize::from(compare) + usize::from(compare && !late)
    );
    let after: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    check_epoch_prefix(&before, &after, if compare { 2 } else { 0 });
    if compare {
        read_fresh(pass, &after, acknowledged, late)?;
    } else {
        assert!(pass.operator_decision().is_none());
    }
    // The second renewed pair already brought the 4 ms RATE floor back
    // to the 2 ms catalogue minimum. Earlier re-entry probes retain 4 ms.
    let spacing: Duration = Duration::from_millis(if trial == Reentry::Blocked { 2 } else { 4 });
    check_debit(&principal, &debit, pass, spacing)?;
    let observation: Option<ProtectedOperatorObservation> =
        pass.operator_decision().and_then(Result::ok);
    Ok(observation.zip(
        pass.combined_estimate()
            .and_then(FixtureConditionedCombination::operator_support),
    ))
}

/// Read actual reservations at the entry interval fixed by the caller.
/// Observe the same retained source and endpoint before and after the pass.
/// # Errors
/// Reject missing captures or unavailable policy state.
/// # Panics
/// Only three new sends may advance either floor, even on a refused pass.
fn check_debit(
    source: &SourceHandle,
    debit: &SourcePolicySnapshot,
    pass: &ManagedProtectedCatalogueReport,
    spacing: Duration,
) -> Result<(), Failure> {
    let member: &crate::ManagedProtectedSeriesReport = &pass.series()[1];
    let first: &crate::ManagedProtectedReceipt = member.first().ok_or(Failure::Control)?;
    let ManagedProtectedTerminal::Ordinary(last) = member.terminal() else {
        return Err(Failure::Control);
    };
    let next: SourcePolicySnapshot = source
        .policy_snapshot(RESTRICTED)
        .map_err(Failure::SourcePolicy)?;
    let sent: Instant = last.application_clock_captures()[0].monotonic_after();
    let actual: Instant = first.application_clock_captures()[0].monotonic_after();
    for (old, new) in [
        (debit.source(), next.source()),
        (debit.endpoint(), next.endpoint()),
    ] {
        assert!(actual >= old.floor().ok_or(Failure::Control)?);
        assert_eq!(old.interval(), spacing);
        assert_eq!(new.interval(), old.interval());
        assert_eq!(new.revision(), old.revision() + 3);
        assert_eq!(new.floor(), sent.checked_add(old.interval()));
    }
    Ok(())
}

/// Detached terminal data cannot recover the original catalogue close.
/// # Errors
/// Preserve missing feedback and clock custody failures.
/// # Panics
/// Both an absent forecast and a copied numerical refusal must leave the
/// clock spent without making the announced replacement available.
fn reject_detached(authority: &SourcePolicyAuthority, old: &HistoryClock) -> Result<(), Failure> {
    let held: std::sync::RwLockReadGuard<'_, ClockDisposition> =
        old.terminal().ok_or(Failure::Control)?;
    let FixtureTerminalFeedback::Settled {
        ordinal,
        observed_at,
        replacement,
        ..
    } = &held.feedback
    else {
        return Err(Failure::Control);
    };
    for prediction in [None, Some(Err(FixtureFrequencyError::Expired))] {
        let other: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
        other.closing().map_err(|_| Failure::Control)?.record(
            FixtureTerminalFeedback::Settled {
                ordinal: *ordinal,
                observed_at: *observed_at,
                replacement: *replacement,
                readiness: FixtureReferenceReadiness::CoordinateChanged,
                retirement: None,
                prediction,
            },
            *observed_at,
            None,
            None,
        );
        assert_eq!(
            other.successor(authority, next_frames(43, 47)?).err(),
            Some(ProtectedReceiptAdmission::MappingWithdrawn)
        );
        assert_eq!(
            other.closing().err(),
            Some(ProtectedHistoryError::MappingWithdrawn)
        );
    }
    Ok(())
}

/// Repeat every replacement label and calendar on a detached allocation.
/// # Errors
/// Refuse an invalid chart before presenting it to the real receiver.
fn detached_chart(next: &HistoryClock) -> Result<Arc<HistoryClock>, Failure> {
    Ok(Arc::new(
        HistoryClock::controlled(
            next.profile,
            next.calendar(),
            next.generation,
            FixtureAffineChart::new(next_frames(43, 47)?, next.reference.domain(), 0.0, 0.0)
                .map_err(|_| Failure::Control)?,
        )
        .map_err(|_| Failure::Control)?,
    ))
}

/// A copy of the declared replacement has no succession right. The original
/// and its prediction stay historical through all subsequent jobs.
/// # Errors
/// Preserve clock, job and settlement errors.
/// # Panics
/// A fresh acquisition on the new chart must not restart the old ordinal.
fn reacquire(
    prior: &PassProbe<'_>,
    old: &Arc<HistoryClock>,
    next: &Arc<HistoryClock>,
    acknowledged: Instant,
    previous: (&ProtectedOperatorObservation, &ProtectedOperatorObservation),
) -> Result<(), Failure> {
    use Reentry::{
        Copied, Current, Early, OldRevision, Original, WithdrawAfterProjection,
        WithdrawBeforePublication,
    };
    const TRIALS: [Reentry; 8] = [
        Copied,
        Early,
        OldRevision,
        WithdrawBeforePublication,
        WithdrawAfterProjection,
        Current,
        Current,
        Original,
    ];
    static SLOTS: [WorkerSlot; TRIALS.len()] = [const { WorkerSlot::new() }; TRIALS.len()];
    static CLAIMS: [ProcessAdmission; TRIALS.len()] =
        [const { ProcessAdmission::new() }; TRIALS.len()];
    static RENEW: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let copy: Arc<HistoryClock> = detached_chart(next)?;
    reject_detached(prior.authority, old)?;
    let mut published: usize = 0;
    for ((trial, slot), claim) in TRIALS.into_iter().zip(&SLOTS).zip(&CLAIMS) {
        let chart: &Arc<HistoryClock> = match trial {
            Copied => &copy,
            Original => old,
            _ => next,
        };
        let report: Option<(ProtectedOperatorObservation, FixtureOperatorSupport)> =
            after_movement(prior, chart, acknowledged, trial, (slot, claim))?;
        assert_eq!(report.is_some(), trial == Current);
        if let Some((fresh, support)) = report {
            if published == 0 {
                let result: Check = check_difference(
                    previous.0,
                    previous.1,
                    &fresh,
                    support,
                    (41, 3.0 / 65_536.0),
                );
                assert!(result.is_ok(), "comparison failed: {result:?}");
            } else {
                assert!(fresh.settled_difference().is_none());
            }
            published += 1;
        }
        assert_eq!(next.prior_prediction().is_some(), published == 0);
        assert_eq!(
            old.closing().err(),
            Some(ProtectedHistoryError::MappingWithdrawn)
        );
    }
    assert_eq!(published, 2);
    let seed: ProtectedOperatorObservation =
        challenge_loan(prior, (&RENEW, &CLAIM), next, acknowledged, Delivery::Brief)?;
    assert!(seed.settled_difference().is_none());
    Ok(())
}

/// Seed a separate actual policy root on the same original clock before
/// the moving root exists. Equal operators and addresses confer no ownership.
/// # Errors
/// Preserve original source, acquisition or supervision failures.
/// # Panics
/// Require two independent full histories without requesting a comparison.
fn other_catalogue(
    clock: &Arc<HistoryClock>,
) -> Result<(SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>), Failure> {
    static SLOT: WorkerSlot = WorkerSlot::new();
    static CLAIM: ProcessAdmission = ProcessAdmission::new();
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let seed: SourcePolicySnapshot = restrict(&authority)?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, clock, start..cutoff, PassTrial::Complete)?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &issuers,
        PassTrial::Complete,
        PassDecision::CollectionOnly,
        cutoff,
    );
    let observed: Cell<bool> = Cell::new(false);
    let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
        (&SLOT, &CLAIM),
        None,
        leases,
        None,
        &mut |_: CatalogueRead| -> Instant {
            observed.set(true);
            Instant::now()
        },
        &mut |_: Option<&FixtureConditionedCombination>,
              _: Option<&FixtureOperatorSupport>|
         -> () {
            observed.set(true);
        },
    )?;
    assert!(!observed.get() && pair.second().is_none() && sent == 2);
    super::check_pass_jobs(
        pair.first(),
        &positions,
        PassTrial::Complete,
        sent,
        None,
        None,
    )?;
    let principal: SourceHandle = authority.source(1).map_err(Failure::SourcePolicy)?;
    check_debit(&principal, &seed, pair.first(), Duration::from_millis(4))?;
    Ok((authority, positions))
}

/// A different owner cannot move the acknowledgement time backwards or
/// adopt another catalogue's chart at the correct instant.
/// # Errors
/// Preserve history, observation and authority failures.
/// # Panics
/// Refuse a comparison on both attempts by the foreign catalogue.
fn challenge_catalogue(
    other: &(SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>),
    prior: &PassProbe<'_>,
    next: &Arc<HistoryClock>,
    acknowledged: Instant,
) -> Result<(), Failure> {
    static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
    static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
    let probe: PassProbe<'_> = PassProbe::new(
        &other.0,
        &other.1,
        &[],
        prior.trial,
        PassDecision::CollectionOnly,
        prior.cutoff,
    );
    for ((trial, slot), claim) in [Reentry::ForeignEarly, Reentry::ForeignSuccessor]
        .into_iter()
        .zip(&SLOTS)
        .zip(&CLAIMS)
    {
        assert!(after_movement(&probe, next, acknowledged, trial, (slot, claim))?.is_none());
    }
    Ok(())
}

/// Derive the exclusive age boundary from the original receive and the
/// independently observed close, never from the shifted prediction.
/// # Errors
/// Reject missing input, reversed time or an unrepresentable deadline.
fn comparison_close(
    last: &ProtectedOperatorObservation,
    case: FirstSupport,
) -> Result<Option<Instant>, Failure> {
    if !matches!(case, FirstSupport::Inside | FirstSupport::Expired) {
        return Ok(None);
    }
    let received: MonotonicNs = last.emission().ok_or(Failure::Control)?.received_at();
    let age: u64 = last
        .closing_coordinate()
        .duration_since(received)
        .map_err(|_| Failure::Deadline)?
        .nanoseconds();
    let delay: u64 = super::MODEL_AGE_NS
        .checked_sub(age)
        .and_then(|ns: u64| -> Option<u64> {
            ns.checked_sub(u64::from(case == FirstSupport::Inside))
        })
        .ok_or(Failure::Deadline)?;
    last.checked_at()
        .checked_add(Duration::from_nanos(delay))
        .map(Some)
        .ok_or(Failure::Deadline)
}

/// Read the first independent pass and its actual standalone or omitted
/// support. Alter only the two authenticated wall inputs for the empty case.
/// # Errors
/// Preserve setup, clock and source failures separately from the observation.
/// # Panics
/// Require both committed histories, their original charges and retirement.
fn first_support(
    prior: &PassProbe<'_>,
    next: &Arc<HistoryClock>,
    acknowledged: Instant,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
    case: FirstSupport,
    closing: Option<Instant>,
) -> Result<ProtectedOperatorObservation, Failure> {
    use FixtureOperatorFaultBudget::OneFault;
    use std::time::SystemTime;
    let trial: PassTrial = case.request();
    let leases: Vec<Option<HistoryMappingLease>> = super::pass_leases_with(
        prior.positions,
        next,
        acknowledged..prior.cutoff,
        trial,
        47,
        |_: usize, _: &HistoryMappingOwner| -> () {},
    )?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let mut probe: PassProbe<'_> = PassProbe::new(
        prior.authority,
        prior.positions,
        &issuers,
        trial,
        prior.decision,
        prior.cutoff,
    );
    if case == FirstSupport::Empty {
        let middle: SystemTime = super::series_vector(super::SeriesTrial::Aligned)?
            .1
            .ok_or(Failure::Control)?;
        let shift: Duration = Duration::from_secs(1 << 28);
        probe.pass_walls = Some([
            middle.checked_sub(shift).ok_or(Failure::Deadline)?,
            middle.checked_add(shift).ok_or(Failure::Deadline)?,
            middle,
            middle,
            middle,
            middle,
        ]);
    }
    let principal: SourceHandle = prior.authority.source(1).map_err(Failure::SourcePolicy)?;
    let debit: SourcePolicySnapshot = principal
        .policy_snapshot(RESTRICTED)
        .map_err(Failure::SourcePolicy)?;
    let mut staged: bool = false;
    let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
        owners,
        None,
        leases,
        None,
        &mut |edge: CatalogueRead| -> Instant {
            if edge == CatalogueRead::Closing
                && let Some(at) = closing
            {
                return at;
            }
            Instant::now()
        },
        &mut |estimate: Option<&FixtureConditionedCombination>,
              support: Option<&FixtureOperatorSupport>|
         -> () {
            assert!(!std::mem::replace(&mut staged, true));
            assert_eq!(estimate.is_some(), case == FirstSupport::Unrequested);
            assert_eq!(support.is_some(), case != FirstSupport::Unrequested);
            assert!(next.prior_prediction().is_some());
        },
    )?;
    let pass: &ManagedProtectedCatalogueReport = pair.first();
    assert!(staged && pair.second().is_none());
    assert_eq!(sent, 2);
    assert_eq!(pass.series().len(), sent);
    assert!(pass.interruption().is_none() && pass.idle_interruption().is_none());
    assert!(pass.power_unregistration_error().is_none());
    check_collection(&probe, pass, ProtectedReceiptAdmission::HistoryCommitted)?;
    check_debit(&principal, &debit, pass, Duration::from_millis(4))?;
    let report: ProtectedOperatorObservation = pass
        .operator_decision()
        .and_then(Result::ok)
        .ok_or(Failure::Control)?;
    assert_eq!(report.comparison().threshold().working(), 2);
    assert!(report.frequency().is_none() && report.emission().is_none());
    if let Some(at) = closing {
        assert!(report.projected_at() < at);
        assert_eq!(report.checked_at(), at);
    }
    if case == FirstSupport::Unrequested {
        let estimate: &FixtureConditionedCombination =
            pass.combined_estimate().ok_or(Failure::Control)?;
        assert!(estimate.operator_support().is_none() && report.operator_support().is_none());
    } else {
        let current: FixtureOperatorSupport = report.operator_support().ok_or(Failure::Control)?;
        assert_eq!(
            current.budget() == OneFault,
            case == FirstSupport::ChangedBudget
        );
        assert_eq!(current.bounds_q33().is_none(), case == FirstSupport::Empty);
    }
    Ok(report)
}

/// Observe one difference at the first nonempty successful close. The
/// successor may learn, but the old feedback must never seed its new fit.
/// # Errors
/// Reject missing observations, lifetime errors and failed acquisition.
/// # Panics
/// Check exclusion, spend, renewed model and the signed discrepancy.
fn compare_first(
    prior: &PassProbe<'_>,
    next: &Arc<HistoryClock>,
    acknowledged: Instant,
    previous: (&ProtectedOperatorObservation, &ProtectedOperatorObservation),
    workers: &'static Workers,
    case: FirstSupport,
) -> Result<(), Failure> {
    use time_core::FixtureConditionedCombinationError::{Frequency, IncompatibleSupport};
    let Workers { slots, claims } = workers;
    let (initial, last): (&ProtectedOperatorObservation, &ProtectedOperatorObservation) = previous;
    let prior_result: &Result<FixtureSettledPrediction, FixtureFrequencyError> =
        next.prior_prediction().ok_or(Failure::Control)?;
    if case == FirstSupport::ExpiredAtReceipt {
        assert_eq!(*prior_result, Err(FixtureFrequencyError::Expired));
    } else {
        assert!(prior_result.is_ok());
    }
    let close: Option<Instant> = comparison_close(last, case)?;
    let current: ProtectedOperatorObservation = first_support(
        prior,
        next,
        acknowledged,
        (&slots[1], &claims[1]),
        case,
        close,
    )?;
    let available: bool = matches!(case, FirstSupport::Unrequested | FirstSupport::Empty);
    assert_eq!(next.prior_prediction().is_some(), available);
    match case {
        FirstSupport::Unrequested | FirstSupport::Empty => {
            assert!(current.settled_difference().is_none());
        }
        FirstSupport::ChangedBudget => {
            assert_eq!(current.settled_difference(), Some(Err(IncompatibleSupport)));
        }
        FirstSupport::Expired | FirstSupport::ExpiredAtReceipt => assert_eq!(
            current.settled_difference(),
            Some(Err(Frequency(FixtureFrequencyError::Expired)))
        ),
        FirstSupport::Matching | FirstSupport::Inside => {
            let support: FixtureOperatorSupport =
                current.operator_support().ok_or(Failure::Control)?;
            let result: Check =
                check_difference(initial, last, &current, support, (41, 3.0 / 65_536.0));
            assert!(result.is_ok(), "standalone comparison failed: {result:?}");
        }
    }
    // The age trials intentionally close in the future. Never schedule a
    // real-time retry behind the sampled closing instant.
    if close.is_none() {
        let seed: ProtectedOperatorObservation = challenge_loan(
            prior,
            (&slots[2], &claims[2]),
            next,
            acknowledged,
            Delivery::Brief,
        )?;
        let frequency: &FixtureConditionedFrequency = seed.frequency().ok_or(Failure::Control)?;
        assert!(frequency.forecast_difference().is_none());
        assert_eq!(
            frequency
                .forecast()
                .map_err(|_| Failure::Control)?
                .emitted_round()
                .get(),
            1
        );
        let support: FixtureOperatorSupport = seed
            .reference_update()
            .and_then(time_core::FixtureReferenceUpdate::estimate)
            .and_then(FixtureConditionedCombination::operator_support)
            .ok_or(Failure::Control)?;
        if available {
            let result: Check =
                check_difference(initial, last, &seed, support, (41, 3.0 / 65_536.0));
            assert!(
                result.is_ok(),
                "initial update comparison failed: {result:?}"
            );
        } else {
            assert!(seed.settled_difference().is_none());
        }
        assert!(next.prior_prediction().is_none());
    }
    Ok(())
}

/// Give both passes the original clock and independently supplied leases.
/// # Errors
/// Propagate any authority, job, readback or controller refusal.
/// # Panics
/// Check the original guards, historical report and the next history effect.
fn exercise(
    trial: RefreshTrial,
    delivery: Delivery,
    workers: &'static Workers,
    comparison: Option<FirstSupport>,
) -> Result<(), Failure> {
    let Workers { slots, claims } = workers;
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let other: Option<(SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>)> =
        (delivery == Delivery::Brief && comparison.is_none())
            .then(|| other_catalogue(&clock))
            .transpose()?;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let restricted: Option<SourcePolicySnapshot> =
        matches!(delivery, Delivery::Brief | Delivery::DelayedBrief)
            .then(|| restrict(&authority))
            .transpose()?;
    let passes: PhaseLeases = phase_leases(&positions, &clock)?;
    let probe: PassProbe<'_> = phase_probe(&authority, &positions, &passes.issuers, passes.cutoff);
    let Some((initial, last)) = deliver(
        &probe,
        &clock,
        passes.jobs,
        &passes.later,
        (&slots[0], &claims[0]),
        trial,
        delivery,
    )?
    else {
        return Ok(());
    };
    let read_back = || -> Result<Option<FixtureSettledPrediction>, Failure> {
        observe_settlement(&clock, delivery, &initial, &last).map_err(|_| Failure::Control)
    };
    let recorded: Option<FixtureSettledPrediction> = read_back()?;
    let successor: Option<Arc<HistoryClock>> =
        authorize_successor(probe.authority, &clock, delivery, None)?;
    check_projection(&probe, delivery)?;
    let movement: Option<Instant> = brief_movement(delivery, &last)?;
    if let Some(case) = comparison {
        let next: &Arc<HistoryClock> = successor.as_ref().ok_or(Failure::Control)?;
        compare_first(
            &probe,
            next,
            movement.ok_or(Failure::Control)?,
            (&initial, &last),
            workers,
            case,
        )?;
        assert_eq!(read_back()?, recorded);
        assert_eq!(
            clock.closing().err(),
            Some(ProtectedHistoryError::MappingWithdrawn)
        );
        return Ok(());
    }
    next_collection(
        &probe,
        (&slots[1], &claims[1]),
        passes.reserved,
        &clock,
        passes.start,
        delivery,
        restricted,
    )?;
    assert_eq!(read_back()?, recorded);
    if matches!(
        delivery,
        Delivery::NoEffect | Delivery::Corrected | Delivery::NotIssued
    ) {
        let seed: ProtectedOperatorObservation = challenge_loan(
            &probe,
            (&slots[2], &claims[2]),
            &clock,
            passes.start,
            delivery,
        )?;
        assert!(seed.settled_difference().is_none());
    }
    if let Some(acknowledged) = movement {
        let next: &Arc<HistoryClock> = successor.as_ref().ok_or(Failure::Control)?;
        challenge_catalogue(
            other.as_ref().ok_or(Failure::Control)?,
            &probe,
            next,
            acknowledged,
        )?;
        reacquire(&probe, &clock, next, acknowledged, (&initial, &last))?;
        assert_eq!(read_back()?, recorded);
    }
    // Each invalid join has its own cutoff. Keep these trials outside the first one.
    if let Some(value) = &recorded {
        require_origin(value, &initial, &last)?;
    }
    Ok(())
}

/// Block the common clock or withdraw one issuer when the first operator
/// reported an authenticated absence. Earlier admissions remain historical.
/// # Errors
/// Propagate failures obtaining real controlled receipts and preparing the pass.
/// # Panics
/// Require the selected edge, exact refusal, retained history and full cleanup.
fn blocked_chart(
    edge: CatalogueRead,
    withdraw: Option<usize>,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    use super::{GapCase, OpeningRequest, assert_quorum, check_pass_jobs};

    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22, 33])?;
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let start: Instant = Instant::now();
    let at: Instant = start.checked_add(super::AGE / 2).ok_or(Failure::Deadline)?;
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let trial: PassTrial = PassTrial::Opening {
        at,
        expired: &[],
        last_valid: None,
        missing: Some(GapCase::Receive),
        request: OpeningRequest::Ranked(PassCalculation::Pulses),
    };
    let leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, trial)?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let (decision, minimum): (PassDecision, u8) = match edge {
        CatalogueRead::Projection => (PassDecision::Insufficient(3), 3),
        CatalogueRead::Closing => (PassDecision::Compare(2), 2),
        CatalogueRead::Accounting | CatalogueRead::Released | CatalogueRead::Handoff => {
            return Err(Failure::Control);
        }
    };
    let probe: PassProbe<'_> =
        PassProbe::new(&authority, &positions, &issuers, trial, decision, cutoff);
    let held: Cell<Option<HistoryClockClosing<'_>>> = Cell::new(None);
    let projected: Cell<bool> = Cell::new(false);
    let prepared: Cell<bool> = Cell::new(false);
    let block = || -> () {
        if let Some(index) = withdraw {
            assert!(issuers[index].lease().is_some());
            assert_eq!(issuers[index].replace(None), Ok(()));
            return;
        }
        let busy: Option<HistoryClockClosing<'_>> = clock.closing().ok();
        assert!(busy.is_some() && held.replace(busy).is_none());
    };
    let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run(
        owners,
        None,
        leases,
        None,
        &mut |read: CatalogueRead| -> Instant {
            assert_eq!(read, CatalogueRead::Projection);
            assert!(!projected.replace(true));
            if edge == read {
                block();
            }
            at
        },
        &mut |_: Option<&FixtureConditionedCombination>,
              _: Option<&FixtureOperatorSupport>|
         -> () {
            assert_eq!(edge, CatalogueRead::Closing);
            assert!(!prepared.replace(true));
            block();
        },
    )?;
    assert!(projected.get());
    assert_eq!(prepared.get(), edge == CatalogueRead::Closing);
    assert_eq!(held.take().is_some(), withdraw.is_none());
    let pass: &ManagedProtectedCatalogueReport = pair.first();
    check_pass_jobs(pass, &positions, trial, sent, None, None)?;
    assert_eq!(pass.series()[0].unmeasured_admission(), Some(Ok(())));
    assert_eq!(pass_epochs(&authority, &positions[1..])?.len(), 2);
    assert_eq!(
        pass.operator_decision(),
        Some(Err(ProtectedHistoryError::MappingWithdrawn))
    );
    assert_quorum(
        pass,
        Some((minimum, crate::ProtectedAgreementKind::AvailabilityUnknown)),
    );
    assert!(pass.operator_members().is_none());
    assert!(pass.initial_principal().is_none());
    assert!(pass.combined_estimate().is_none());
    for (index, issuer) in issuers.iter().enumerate() {
        assert_eq!(Arc::strong_count(issuer), 1);
        assert!(!issuer.gate_is_held());
        assert_eq!(issuer.lease().is_none(), withdraw == Some(index));
    }
    assert!(
        clock
            .closing()
            .is_ok_and(|closing: HistoryClockClosing<'_>| closing.unused())
    );
    Ok(())
}

/// Refuse a busy clock before deriving the population and after staging.
/// At a short count check the absent issuer and each measured one separately.
/// # Errors
/// Preserve setup and collection failures from each independent pass.
#[test]
fn history_worker_requires_available_chart() -> Result<(), Failure> {
    static OWNERS: Workers = Workers::new();
    static WITHDRAWALS: Workers = Workers::new();
    let Workers { slots, claims } = &OWNERS;
    blocked_chart(CatalogueRead::Projection, None, (&slots[0], &claims[0]))?;
    blocked_chart(CatalogueRead::Closing, None, (&slots[1], &claims[1]))?;
    let Workers { slots, claims } = &WITHDRAWALS;
    for (position, owners) in slots.iter().zip(claims).enumerate() {
        blocked_chart(CatalogueRead::Projection, Some(position), owners)?;
    }
    Ok(())
}

/// Drive the default threshold through a real measured return. These
/// declarations exercise a fault premise, not operator independence.
mod working {
    use super::super::{
        FIRST_TRANSMIT, HistoryMapping, ManagedWorker, OpeningRequest, PassWorker, Readback,
        ReturnTrial, SeriesTrial, SupportRenewal, check_renewal_jobs, correction_sample, delay,
        forecast, read_refresh_on, renewal_inputs, sample_working_support, series_evidence,
        series_lease,
    };
    use super::{
        Arc, Cell, Check, Delivery, Duration, Failure, FixtureConditionedCombination,
        FixtureOperatorFaultBudget, FixtureOperatorSupport, HistoryClock, HistoryMappingLease,
        HistoryMappingOwner, Instant, ManagedProtectedCataloguePairReport,
        ManagedProtectedTerminal, PassCalculation, PassDecision, PassProbe, PassTrial,
        ProcessAdmission, ProtectedHistoryError, ProtectedOperatorObservation, ReferenceTurn,
        SourceConfigurationSnapshot, SourceHandle, SourcePolicyAuthority, SourcePolicySnapshot,
        WorkerSlot, issue, observe_settlement, operator_catalogue, originals, pass_leases,
    };
    use crate::{
        ManagedProtectedSeriesReport, ProtectedAgreementKind, ProtectedCorrectionObservation,
        SourcePolicyError,
    };
    use time_core::{FixturePositionRole, FixtureRateSettlementKind};

    /// A single preselected edge. Never retry a possibly spent operation.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Edge {
        /// Still no measurement on the third operator's own turn.
        MissingAgain,
        /// Three supporters suffice even before the measured return.
        Default,
        /// Four are required from the original roster throughout.
        Four,
        /// Withdraw the returned operator after staging the final estimate.
        BeforeIssue,
        /// Withdraw the final principal only after accounting.
        AfterReceipt,
        /// End a known transient before acquiring a new operator population.
        Movement,
    }

    /// Ordinary limits for the first four positions. Bind both last
    /// associations to the earlier transmit time in the stratum-two reply.
    /// # Errors
    /// Propagate a malformed declaration or unavailable original lease.
    fn leases(
        positions: &[SourceConfigurationSnapshot],
        clock: &Arc<HistoryClock>,
        span: std::ops::Range<Instant>,
    ) -> Result<Vec<Option<HistoryMappingLease>>, Failure> {
        let (last, rest): (&SourceConfigurationSnapshot, &[SourceConfigurationSnapshot]) =
            positions.split_last().ok_or(Failure::Arguments)?;
        let mut jobs: Vec<Option<HistoryMappingLease>> =
            pass_leases(rest, clock, span.clone(), PassTrial::Complete)?;
        let claim: HistoryMapping = series_evidence(
            SeriesTrial::Aligned,
            last,
            clock,
            span,
            FIRST_TRANSMIT - (1 << 21),
        )?;
        jobs.push(Some(series_lease(
            claim,
            23,
            |_: &HistoryMappingOwner| -> () {},
        )?));
        Ok(jobs)
    }

    /// Sample each source and its actual endpoint before and after ownership.
    /// # Errors
    /// Propagate missing or contended policy.
    fn charges(authority: &SourcePolicyAuthority) -> Result<Vec<SourcePolicySnapshot>, Failure> {
        (1u8..=5)
            .map(|address: u8| -> Result<SourcePolicySnapshot, Failure> {
                let source: SourceHandle = authority
                    .source(usize::from(address - 1))
                    .map_err(Failure::SourcePolicy)?;
                source
                    .policy_snapshot(([127, 0, 0, address], 123).into())
                    .map_err(Failure::SourcePolicy)
            })
            .collect()
    }

    /// The attempted prefix pays even if no reference survived. The final
    /// ordinary reservation sets both floors, including after settlement.
    /// # Errors
    /// Reject an absent or unmeasurable closing attempt.
    /// # Panics
    /// Require debits for both jobs only where a second one ran.
    fn paid(
        pair: &ManagedProtectedCataloguePairReport,
        probe: &PassProbe<'_>,
        before: &[SourcePolicySnapshot],
    ) -> Result<(), Failure> {
        let later: &[ManagedProtectedSeriesReport] =
            pair.second().ok_or(Failure::Control)?.series();
        let after: Vec<SourcePolicySnapshot> = charges(probe.authority)?;
        for (index, job) in pair.first().series().iter().enumerate() {
            let last: &ManagedProtectedSeriesReport = later.get(index).unwrap_or(job);
            let ManagedProtectedTerminal::Ordinary(terminal) = last.terminal() else {
                return Err(Failure::Control);
            };
            delay::check_debit(
                terminal,
                &before[index],
                &after[index],
                if index < later.len() { 6 } else { 3 },
            )?;
        }
        Ok(())
    }

    /// Read the historical decision and check the original members. A
    /// returned supporter changes the vote before it can change the model.
    /// # Errors
    /// Preserve missing decisions or original evidence.
    /// # Panics
    /// Verify independent counts, origin, support and the two earned estimates.
    fn check_round(
        pair: &ManagedProtectedCataloguePairReport,
        minimum: u8,
        expected_offset: i32,
        replaced: usize,
        sample: (Instant, (i64, i64)),
        closed: Instant,
        staged: Option<FixtureOperatorSupport>,
    ) -> Result<(), Failure> {
        use FixturePositionRole::{ComparedOnly, OuterSupporter, Unmeasured};
        let absent: bool = replaced < 3;
        let working: u8 = if absent { 4 } else { 5 };
        let agreeing: u8 = working - 1;
        let witnessed: bool = agreeing >= minimum;
        let decision: ProtectedOperatorObservation = read_refresh_on(
            pair,
            replaced,
            expected_offset,
            |index: usize,
             member: &ManagedProtectedSeriesReport,
             role: FixturePositionRole|
             -> Result<(), Failure> {
                let expected: FixturePositionRole = if absent && index == 2 {
                    Unmeasured
                } else if index == 3 || !witnessed {
                    ComparedOnly
                } else {
                    OuterSupporter
                };
                assert_eq!(role, expected, "replacement {replaced}, member {index}");
                assert_eq!(member.evidence().is_none(), role == Unmeasured);
                if index == 4 {
                    let ManagedProtectedTerminal::Ordinary(receipt) = member.terminal() else {
                        return Err(Failure::Control);
                    };
                    assert_eq!(receipt.peer_stratum(), 2);
                }
                Ok(())
            },
        )?;
        assert_eq!(decision.projected_at(), sample.0);
        assert_eq!(decision.checked_at(), closed);
        assert!(decision.closing_coordinate() <= decision.earliest_input_cutoff());
        let comparison: crate::ProtectedHistoryComparison = decision.comparison();
        assert_eq!(comparison.threshold().configured(), minimum);
        assert_eq!(comparison.threshold().working(), working);
        assert_eq!(comparison.threshold().required(), minimum);
        assert_eq!(comparison.maximum_depth(), usize::from(agreeing));
        assert_eq!(
            decision.agreement_kind(),
            if witnessed {
                ProtectedAgreementKind::Witnessed
            } else {
                ProtectedAgreementKind::BelowMinimum
            }
        );
        let first: usize = if minimum == 3 { 0 } else { 3 };
        forecast::check_seed_gap(&decision, replaced, staged, sample.1, first, true, working)?;
        let update: &time_core::FixtureReferenceUpdate =
            decision.reference_update().ok_or(Failure::Control)?;
        assert_eq!(
            update.principal_position(),
            witnessed.then_some(4),
            "replacement {replaced}"
        );
        assert_eq!(
            update.estimate().is_some(),
            replaced == first || replaced == 5
        );
        if witnessed {
            let round: u64 = if replaced == 5 {
                6
            } else if minimum == 3 {
                1
            } else {
                4
            };
            assert_eq!(
                decision
                    .frequency()
                    .and_then(time_core::FixtureConditionedFrequency::closing_forecast)
                    .ok_or(Failure::Control)?
                    .emitted_round()
                    .get(),
                round
            );
        }
        if replaced < 5 {
            assert!(decision.correction().is_none() && decision.correction_at_handoff().is_none());
        }
        Ok(())
    }

    /// Reconcile the guarded no-effect acknowledgement and its distinct
    /// handoff without inferring a second request or a clock movement.
    /// # Errors
    /// Preserve missing accounting or custody.
    /// # Panics
    /// Losing an issuer after accounting must withhold only the later view.
    fn check_receipt(
        clock: &HistoryClock,
        pair: &ManagedProtectedCataloguePairReport,
        edge: Edge,
    ) -> Result<(), Failure> {
        let first: ProtectedOperatorObservation = pair
            .first()
            .operator_decision()
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        let last: ProtectedOperatorObservation = pair
            .second()
            .and_then(super::ManagedProtectedCatalogueReport::operator_decision)
            .and_then(Result::ok)
            .ok_or(Failure::Control)?;
        if edge == Edge::Movement {
            assert_eq!(
                last.comparison().exchange_offset(),
                time_domain::LeapOffsetKnowledge::Known(37)
            );
            let Some(ProtectedCorrectionObservation::Acknowledged {
                ordinal,
                receipt,
                movement_age: Some(_),
                ..
            }) = last.correction_at_handoff()
            else {
                return Err(Failure::Control);
            };
            assert_eq!(ordinal.get(), 41);
            assert_eq!(receipt.kind(), FixtureRateSettlementKind::Cancelled);
            assert!(receipt.ended_at().is_some());
            let _acknowledged: Instant =
                super::brief_movement(Delivery::Brief, &last)?.ok_or(Failure::Control)?;
            return Ok(());
        }
        assert!(
            observe_settlement(clock, Delivery::NoEffect, &first, &last)
                .map_err(|_| Failure::Control)?
                .is_none()
        );
        let mut prior: Option<time_core::FixtureRateReceipt> = None;
        for (index, take) in [last.correction(), last.correction_at_handoff()]
            .into_iter()
            .enumerate()
        {
            if index == 1 && edge == Edge::AfterReceipt {
                assert!(take.is_none());
                continue;
            }
            let Some(ProtectedCorrectionObservation::Acknowledged {
                ordinal,
                receipt_age,
                movement_age,
                receipt,
            }) = take
            else {
                return Err(Failure::Control);
            };
            assert_eq!(ordinal.get(), 41);
            assert_eq!(receipt.kind(), FixtureRateSettlementKind::ProvenNoEffect);
            assert!(movement_age.is_none() && receipt.ended_at().is_none());
            assert_eq!(
                receipt_age.nanoseconds(),
                if index == 0 { 32_000_000 } else { 32_000_001 }
            );
            if let Some(original) = prior {
                assert_eq!(receipt, original);
            }
            prior = Some(receipt);
        }
        Ok(())
    }
    /// Attempt the single no-effect settlement on the guarded initial
    /// reference. Intermediate observations have no right to issue.
    /// # Panics
    /// Require an active chart, at most one offer and successful accounting.
    fn observe_turn(
        probe: &PassProbe<'_>,
        fresh: &[Arc<HistoryMappingOwner>],
        clock: &HistoryClock,
        issued: &Cell<bool>,
        delivery: Delivery,
        report: &ProtectedOperatorObservation,
        turn: Option<ReferenceTurn<'_, '_>>,
    ) {
        if let Some(input) = turn {
            assert!(clock.in_use() && !issued.replace(true));
            let operation: Check = match input.initial() {
                Some(first) => issue(probe, fresh, &clock.reference, report, first, delivery),
                None => Err("initial reference required".into()),
            };
            assert!(operation.is_ok(), "{operation:?}");
        }
    }

    /// Reconcile the attempted prefix, each closing and the exact refusal.
    /// # Errors
    /// Reject missing decisions, unexpected jobs or failed receipt readback.
    /// # Panics
    /// Require the declared number of samples, proposals and guarded offers.
    fn check_pass(
        (edge, case, minimum): (Edge, SupportRenewal, u8),
        probe: &PassProbe<'_>,
        pair: &ManagedProtectedCataloguePairReport,
        (sent, issued): (usize, bool),
        samples: &[(Instant, (i64, i64))],
        staged: &[Option<FixtureOperatorSupport>],
        closed: &[Instant],
    ) -> Result<(), Failure> {
        let (submitted, prepared, decided, refusal): (
            usize,
            usize,
            usize,
            Option<ProtectedHistoryError>,
        ) = match edge {
            Edge::MissingAgain => (
                8,
                3,
                3,
                Some(ProtectedHistoryError::Policy(SourcePolicyError::Stale)),
            ),
            Edge::BeforeIssue => (10, 6, 5, Some(ProtectedHistoryError::MappingWithdrawn)),
            Edge::Default | Edge::Four | Edge::AfterReceipt | Edge::Movement => (10, 6, 6, None),
        };
        assert_eq!(
            (sent, samples.len(), staged.len(), closed.len()),
            (submitted, submitted - 4, prepared, decided),
            "{edge:?}"
        );
        assert_eq!(issued, refusal.is_none());
        check_renewal_jobs(case, probe, pair, sent - 5, refusal)?;
        for n in 0..decided {
            check_round(
                pair,
                minimum,
                probe.expected_offset,
                n,
                samples[n],
                closed[n],
                staged[n],
            )?;
        }

        Ok(())
    }

    /// Confirm the terminal response, previously charged work and actual
    /// release of both sets of leases and the power target.
    /// # Errors
    /// Preserve missing receipt, clock or source evidence.
    /// # Panics
    /// No refusal may spend a terminal or leave a borrowed mapping behind.
    fn check_retirement(
        (edge, issued): (Edge, bool),
        clock: &HistoryClock,
        probe: &PassProbe<'_>,
        pair: &ManagedProtectedCataloguePairReport,
        before: &[SourcePolicySnapshot],
        issuers: &[Arc<HistoryMappingOwner>],
        fresh: &[Arc<HistoryMappingOwner>],
    ) -> Result<(), Failure> {
        if issued {
            check_receipt(clock, pair, edge)?;
        } else {
            assert!(matches!(
                clock.terminal().ok_or(Failure::Control)?.feedback,
                super::FixtureTerminalFeedback::Unissued
            ));
        }
        paid(pair, probe, before)?;
        assert!(
            issuers
                .iter()
                .chain(fresh)
                .all(|issuer: &Arc<HistoryMappingOwner>| -> bool {
                    Arc::strong_count(issuer) == 1 && !issuer.gate_is_held()
                })
        );
        assert!(probe.observer.get().is_some_and(
            |target: &Arc<super::super::PowerTarget>| -> bool { target.prepare().is_ok() }
        ));
        Ok(())
    }

    /// Select the independent ledger offset and where the operation ends.
    /// A possible post-event correction is confined to its own test.
    fn delivery(edge: Edge, probe: &mut PassProbe<'_>) -> Delivery {
        if edge == Edge::Movement {
            probe.expected_offset = 37;
            Delivery::Brief
        } else {
            Delivery::NoEffect
        }
    }

    /// Run one bounded request on the original worker. A new request
    /// after refusal gets new leases and spends its own reservations.
    /// # Errors
    /// Preserve incomplete acquisition, delivery and cleanup evidence.
    /// # Panics
    /// Require the selected independent refusal, with no hidden extra turn.
    fn acquire(
        worker: &PassWorker<ManagedWorker>,
        authority: &SourcePolicyAuthority,
        positions: &[SourceConfigurationSnapshot],
        clock: &Arc<HistoryClock>,
        edge: Edge,
    ) -> Result<(), Failure> {
        let start: Instant = Instant::now();
        let cutoff: Instant = start
            .checked_add(super::super::super::WAIT)
            .ok_or(Failure::Deadline)?;
        let case: SupportRenewal = if edge == Edge::MissingAgain {
            SupportRenewal::RepeatedGap
        } else {
            SupportRenewal::Return
        };
        let request: OpeningRequest = OpeningRequest::Ranked(PassCalculation::Supported(
            FixtureOperatorFaultBudget::OneFault,
        ));
        let (_, trial, repeat): (PassTrial, PassTrial, super::RefreshTrial) =
            renewal_inputs(case, (start, cutoff), request);
        let mut jobs: Vec<Option<HistoryMappingLease>> = leases(positions, clock, start..cutoff)?;
        let renew: Vec<Option<HistoryMappingLease>> = leases(positions, clock, start..cutoff)?;
        let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&jobs);
        let fresh: Vec<Arc<HistoryMappingOwner>> = originals(&renew);
        jobs.extend(renew);
        let minimum: u8 = if edge == Edge::Four { 4 } else { 3 };
        let mut probe: PassProbe<'_> = PassProbe::new(
            authority,
            positions,
            &issuers,
            trial,
            PassDecision::Compare(minimum),
            cutoff,
        );
        probe.frequency = true;
        probe.principal_pulse = Some(4);
        let delivery: Delivery = delivery(edge, &mut probe);
        probe.accounting = Some(if edge == Edge::AfterReceipt {
            Readback::Revoke
        } else {
            Readback::Elapsed(Duration::from_millis(32))
        });
        let before: Vec<SourcePolicySnapshot> = charges(authority)?;
        let mut samples: Vec<(Instant, (i64, i64))> = Vec::new();
        let mut closed: Vec<Instant> = Vec::new();
        let mut staged: Vec<Option<FixtureOperatorSupport>> = Vec::new();
        let issued: Cell<bool> = Cell::new(false);
        let withdrawn: Cell<bool> = Cell::new(false);
        let observer =
            |report: &ProtectedOperatorObservation, turn: Option<ReferenceTurn<'_, '_>>| -> () {
                observe_turn(&probe, &fresh, clock, &issued, delivery, report, turn);
            };
        let (pair, sent): (ManagedProtectedCataloguePairReport, usize) = probe.run_on(
            worker.lend(),
            Some(ReturnTrial::Refresh(repeat)),
            jobs,
            Some(&observer),
            &mut |read: super::CatalogueRead| -> Instant {
                correction_sample(&probe, &fresh, read).unwrap_or_else(|| -> Instant {
                    sample_working_support(
                        case,
                        &probe,
                        &fresh,
                        &mut samples,
                        &mut closed,
                        (start, cutoff),
                        read,
                    )
                })
            },
            &mut |estimate: Option<&FixtureConditionedCombination>,
                  support: Option<&FixtureOperatorSupport>|
             -> () {
                assert!(!probe.prepared.replace(true) && support.is_none());
                staged.push(estimate.and_then(FixtureConditionedCombination::operator_support));
                if edge == Edge::BeforeIssue && staged.len() == 6 {
                    assert!(staged[5].is_some() && !withdrawn.replace(true));
                    assert_eq!(fresh[2].replace(None), Ok(()));
                }
            },
        )?;
        assert_eq!(withdrawn.get(), edge == Edge::BeforeIssue);
        check_pass(
            (edge, case, minimum),
            &probe,
            &pair,
            (sent, issued.get()),
            &samples,
            &staged,
            &closed,
        )?;
        check_retirement(
            (edge, issued.get()),
            clock,
            &probe,
            &pair,
            &before,
            &issuers,
            &fresh,
        )
    }

    /// Share the actual process claim, chart and roster until every
    /// independent request and observer has retired.
    /// # Errors
    /// Preserve a setup, dispatch or inspection failure.
    /// # Panics
    /// Require no sealed panic and release of the sole provider.
    fn exercise(
        edges: &[Edge],
        owners: (&'static WorkerSlot, &'static ProcessAdmission),
    ) -> Result<(), Failure> {
        let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
            operator_catalogue([44, 22, 33, 55, 66])?;
        let clock: Arc<HistoryClock> = super::super::super::persistent_source::history_clock()?;
        let worker: PassWorker<ManagedWorker> = PassWorker::new(owners);
        for &edge in edges {
            acquire(&worker, &authority, &positions, &clock, edge)?;
        }
        let witness: Arc<std::sync::OnceLock<std::sync::Weak<()>>> = Arc::clone(&worker.witness);
        drop(worker);
        assert_eq!(witness.get().map(std::sync::Weak::strong_count), Some(0));
        assert_eq!(owners.0.sealed_count(), Ok(0));
        Ok(())
    }

    /// Inspect all original principals and endpoints against one real pass.
    /// # Errors
    /// Preserve a missing terminal or invalid reservation time.
    /// # Panics
    /// Every position, including a nonvoter, must pay exactly three times.
    fn check_triplets(
        pass: &super::ManagedProtectedCatalogueReport,
        before: &[SourcePolicySnapshot],
        after: &[SourcePolicySnapshot],
    ) -> Result<(), Failure> {
        assert_eq!((pass.series().len(), before.len(), after.len()), (5, 5, 5));
        for (position, job) in pass.series().iter().enumerate() {
            let ManagedProtectedTerminal::Ordinary(last) = job.terminal() else {
                return Err(Failure::Control);
            };
            delay::check_debit(last, &before[position], &after[position], 3)?;
        }
        Ok(())
    }

    /// Read the original settlement without borrowing its controller.
    /// # Errors
    /// Refuse an unavailable terminal or a missing successful prediction.
    fn settled_prediction(
        clock: &HistoryClock,
    ) -> Result<super::FixtureSettledPrediction, Failure> {
        let state: std::sync::RwLockReadGuard<'_, super::ClockDisposition> =
            clock.terminal().ok_or(Failure::Control)?;
        let super::FixtureTerminalFeedback::Settled {
            prediction: Some(Ok(value)),
            ..
        } = &state.feedback
        else {
            return Err(Failure::Control);
        };
        Ok(*value)
    }

    /// Settle on the restored quorum, then conflict on the first successor
    /// pass. A withdrawn nonvoter must still block the closing comparison.
    /// # Errors
    /// Preserve the actual acquisition, movement and comparison refusals.
    /// # Panics
    /// Require one settled operation, no restored charges and no live worker.
    fn after_guarded_movement() -> Result<(), Failure> {
        use super::super::super::persistent_source::{
            after_event, await_processing_floor, history_clock_on_mapping,
        };
        static OWNERS: [super::Workers; 3] = [const { super::Workers::new() }; 3];
        static REPEAT: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        let mut foreign: Option<Arc<HistoryClock>> = None;
        for ((decision, repeat), super::Workers { slots, claims }) in [
            (PassDecision::WithdrawMapping(0), None),
            (PassDecision::Compare(3), None),
            (PassDecision::Compare(3), Some((&REPEAT, &CLAIM))),
        ]
        .into_iter()
        .zip(&OWNERS)
        {
            let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
                operator_catalogue([44, 22, 33, 55, 66])?;
            let prior: Arc<HistoryClock> = history_clock_on_mapping(22)?;
            let through: Instant = Instant::now();
            let clock: Arc<HistoryClock> =
                after_event(&authority, &prior, through, 23).map_err(|_| Failure::Control)?;
            await_processing_floor(through)?;
            let worker: PassWorker<ManagedWorker> = PassWorker::new((&slots[0], &claims[0]));
            acquire(&worker, &authority, &positions, &clock, Edge::Movement)?;
            let witness: Arc<std::sync::OnceLock<std::sync::Weak<()>>> =
                Arc::clone(&worker.witness);
            drop(worker);
            assert_eq!(witness.get().map(std::sync::Weak::strong_count), Some(0));
            assert_eq!(slots[0].sealed_count(), Ok(0));
            let original: super::FixtureSettledPrediction = settled_prediction(&clock)?;
            assert_eq!(
                (original.emitted_round().get(), original.ordinal().get()),
                (6, 41)
            );
            let moved: Arc<HistoryClock> =
                super::authorize_successor(&authority, &clock, Delivery::Brief, None)?
                    .ok_or(Failure::Control)?;
            let before: Vec<SourcePolicySnapshot> = charges(&authority)?;
            let pass: super::ManagedProtectedCatalogueReport =
                super::super::absence::conflict_after_movement(
                    &authority,
                    &positions,
                    &moved,
                    47,
                    (&slots[1], &claims[1]),
                    decision,
                )?;
            let after: Vec<SourcePolicySnapshot> = charges(&authority)?;
            check_triplets(&pass, &before, &after)?;
            if decision == PassDecision::Compare(3) {
                let mut through: Instant = pass
                    .operator_decision()
                    .and_then(Result::ok)
                    .ok_or(Failure::Control)?
                    .checked_at();
                let current: Arc<HistoryClock> = super::second_guard(
                    &authority,
                    &positions,
                    &moved,
                    through,
                    Some((&clock, foreign.as_ref().ok_or(Failure::Control)?)),
                )?;
                if let Some(owners) = repeat {
                    let again: super::ManagedProtectedCatalogueReport =
                        super::super::absence::conflict_after_movement(
                            &authority, &positions, &current, 48, owners, decision,
                        )?;
                    check_triplets(&again, &after, &charges(&authority)?)?;
                    assert_eq!(settled_prediction(&clock)?, original);
                    through = again
                        .operator_decision()
                        .and_then(Result::ok)
                        .ok_or(Failure::Control)?
                        .checked_at();
                    await_processing_floor(through)?;
                }
                let paid: Vec<SourcePolicySnapshot> = charges(&authority)?;
                let fresh: super::ManagedProtectedCatalogueReport = super::fresh_after_guard(
                    &authority,
                    &positions,
                    &current,
                    through,
                    (&slots[2], &claims[2]),
                )?;
                check_triplets(&fresh, &paid, &charges(&authority)?)?;
            } else {
                // An independent settlement issued the same 43/47 labels.
                foreign = Some(Arc::clone(&clock));
            }
            assert_eq!(settled_prediction(&clock)?, original);
        }
        Ok(())
    }

    /// A repeated absence cannot spend a correction. A separately acquired
    /// measured return can do so once, on its own full terminal comparison.
    /// # Errors
    /// Preserve worker, comparison and settlement failures.
    #[test]
    fn history_worker_settles_under_the_default_quorum() -> Result<(), Failure> {
        static SLOT: WorkerSlot = WorkerSlot::new();
        static ADMISSION: ProcessAdmission = ProcessAdmission::new();
        static OTHER: WorkerSlot = WorkerSlot::new();
        static CLAIM: ProcessAdmission = ProcessAdmission::new();
        exercise(&[Edge::MissingAgain, Edge::Default], (&SLOT, &ADMISSION))?;
        exercise(&[Edge::Four], (&OTHER, &CLAIM))?;
        after_guarded_movement()
    }

    /// The returned supporter is mandatory at close. A later withdrawal
    /// preserves the accounting record and blocks handoff.
    /// # Errors
    /// Preserve unexpected worker or guard failure.
    #[test]
    fn history_worker_requires_fresh_support_at_settlement() -> Result<(), Failure> {
        static SLOTS: [WorkerSlot; 2] = [const { WorkerSlot::new() }; 2];
        static CLAIMS: [ProcessAdmission; 2] = [const { ProcessAdmission::new() }; 2];
        exercise(&[Edge::BeforeIssue], (&SLOTS[0], &CLAIMS[0]))?;
        exercise(&[Edge::AfterReceipt], (&SLOTS[1], &CLAIMS[1]))
    }
}
