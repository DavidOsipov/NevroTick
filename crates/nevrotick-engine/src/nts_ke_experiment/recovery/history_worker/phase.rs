// SPDX-License-Identifier: GPL-2.0-only
//! Observe the terminal advisory request inside a real ordered acquisition.
//! Only the two test clocks and simulated delivery are supplied here.
//! No native clock, Broker request, source correction or wait runs in the callback.

use std::cell::{Cell, OnceCell};
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::Instant;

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
use crate::nts_ke_experiment::managed_preview::{CatalogueComparison, CatalogueRead};
use crate::nts_ke_experiment::receiving::history::HistoryClockClosing;
use crate::{
    ManagedProtectedCataloguePairReport, ManagedProtectedCatalogueReport, ManagedProtectedTerminal,
    ProtectedHistoryError, ProtectedOperatorObservation, ProtectedReceiptAdmission,
};

/// Preserve the typed Core failures across the synchronous observer.
type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;
const SECOND: u64 = 1_000_000_000;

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
) -> Check {
    let start: FixturePhaseNow = owner.current_time();
    let after = |reading_from_zero: MonotonicNs| -> Check<MonotonicNs> {
        Ok(start
            .monotonic()
            .checked_add(reading_from_zero.duration_since(MonotonicNs::new(0))?)?)
    };
    let brief: bool = delivery == Delivery::Brief;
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
        Delivery::Brief => FixturePhaseNow::new(
            context,
            end.active(),
            after(MonotonicNs::new(3 * SECOND / 128))?,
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
        (!matches!(delivery, Delivery::Brief | Delivery::Partial))
            .then_some(&FixturePhaseError::Expired),
        "settlement limit {delivery:?}"
    );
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
        label(3)?
    );
    Ok(())
}

/// A terminal callback returning success is independent of the actual delivery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Delivery {
    /// Actual movement and delayed acknowledgement inside forecast limits.
    Brief,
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
) -> Check {
    let start: FixturePhaseNow = owner.current_time();
    let ordinal: NonZeroU64 = label(41)?;
    match delivery {
        Delivery::Brief
        | Delivery::Partial
        | Delivery::Late
        | Delivery::ActiveLimit
        | Delivery::MonotonicLimit => {
            return settle(owner, context, baseline, debt, delivery);
        }
        Delivery::NotIssued => return Err("unexpected issue".into()),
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
    assert!(
        matches!(admission, FixturePhaseReferenceAdmission::Accepted { emitted_round }
        if emitted_round.get() == 3)
    );
    assert!(std::ptr::eq(chart, owner.chart()));
    let debt: f64 = estimate.phase_seconds();
    assert!(debt < -1.0 / 64.0);
    assert!(
        owner
            .remaining_phase_seconds()
            .is_some_and(|value: f64| value.to_bits() == debt.to_bits())
    );
    if delivery == Delivery::NotIssued {
        assert_eq!(owner.cursor().next_ordinal(), Some(label(41)?));
        assert!(owner.proposal().is_none());
        return Ok(());
    }
    let now: FixturePhaseNow = FixturePhaseNow::new(context, active, report.closing_coordinate());
    let proposal: FixturePhaseProposal<'_> =
        owner.issue(now, FixturePhaseResidualPermission::Deny)?;
    check_refresh_gates(probe, later, 2, true);
    assert_eq!(proposal.ordinal(), label(41)?);
    assert!((proposal.transient_rate() - debt / 4.0).abs() <= f64::EPSILON);
    assert!((proposal.aggregate_rate() - (debt / 4.0 + 1.0 / 512.0)).abs() <= f64::EPSILON);
    acknowledge(owner, context, baseline, debt, delivery)?;
    check_refresh_gates(probe, later, 2, true);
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
) -> impl Fn(&ProtectedOperatorObservation, Option<FixtureTerminalReference<'_, '_>>) + 'a {
    move |report: &ProtectedOperatorObservation,
          terminal: Option<FixtureTerminalReference<'_, '_>>|
          -> () {
        if let Some(input) = terminal {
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

/// Repeat both passes on an unchanged clock. Fresh comparisons can still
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
) -> Result<(), Failure> {
    let previous: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(prior.positions, clock, start..prior.cutoff, prior.trial)?;
    let next: Vec<Option<HistoryMappingLease>> =
        pass_leases(prior.positions, clock, start..prior.cutoff, prior.trial)?;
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
    let loans: Cell<usize> = Cell::new(0);
    run_refresh(
        &probe,
        RefreshTrial::Equal,
        leases,
        &later,
        owners,
        Some(&|_: &ProtectedOperatorObservation,
               terminal: Option<FixtureTerminalReference<'_, '_>>|
         -> () {
            if terminal.is_some() {
                check_refresh_gates(&probe, &later, 2, true);
                assert!(clock.in_use());
                loans.set(loans.get() + 1);
            }
        }),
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
    Ok(())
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
) -> Result<(), Failure> {
    let before: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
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
            assert_eq!(
                receipt.admission(),
                expected,
                "history reuse after {delivery:?}"
            );
        }
        assert_eq!(member.evidence().is_some(), reuse);
    }
    let after: Vec<PassEpoch> = pass_epochs(prior.authority, prior.positions)?;
    check_epoch_prefix(&before, &after, if reuse { sent } else { 0 });
    // Only a loan that never issued the plan leaves the ordinal available.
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
        exercise(trial, delivery, workers)?;
    }
    Ok(())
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
        exercise(RefreshTrial::Equal, delivery, workers)?;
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
    const CASES: [Delivery; 4] = [
        Delivery::NotIssued,
        Delivery::Retired,
        Delivery::Conflict,
        Delivery::NoEffect,
    ];
    static SLOTS: [Workers; CASES.len()] = [const { Workers::new() }; CASES.len()];
    for (delivery, workers) in CASES.into_iter().zip(&SLOTS) {
        exercise(RefreshTrial::Equal, delivery, workers)?;
    }
    Ok(())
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
            Delivery::Brief
            | Delivery::Partial
            | Delivery::Late
            | Delivery::ActiveLimit
            | Delivery::MonotonicLimit
            | Delivery::Unknown
            | Delivery::Abandoned
            | Delivery::WrongOrdinal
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
    let held: std::sync::RwLockReadGuard<'_, FixtureTerminalFeedback> =
        clock.terminal().ok_or("history busy")?;
    let FixtureTerminalFeedback::Settled {
        readiness,
        retirement,
        prediction,
    } = &*held
    else {
        assert!(matches!(
            (delivery, &*held),
            (Delivery::NotIssued, FixtureTerminalFeedback::Unissued)
                | (
                    Delivery::Abandoned | Delivery::WrongOrdinal,
                    FixtureTerminalFeedback::Unsettled
                )
        ));
        return Ok(None);
    };
    match delivery {
        Delivery::Brief => {}
        Delivery::Partial | Delivery::ActiveLimit | Delivery::MonotonicLimit => {
            assert_eq!(*readiness, FixtureReferenceReadiness::CoordinateChanged);
            assert!(retirement.is_none());
            assert_eq!(*prediction, Some(Err(FixtureFrequencyError::Expired)));
            return Ok(None);
        }
        Delivery::NotIssued | Delivery::Abandoned | Delivery::WrongOrdinal => {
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

    check_movement(&actual, initial, last, at)?;
    Ok(Some(actual))
}

/// The two real estimates have equal declared skews. Learn using the
/// prescribed 3/4 gain independently of the returned forecast values.
/// # Errors
/// Require both estimates and a short, supported monotonic span.
/// # Panics
/// Distinguish drift, delivered movement and separate growth.
fn check_movement(
    actual: &FixtureSettledPrediction,
    initial: &ProtectedOperatorObservation,
    last: &ProtectedOperatorObservation,
    at: u64,
) -> Check {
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
    let phase: f64 = new.phase_seconds() + 3.0 / 65_536.0 + mean * elapsed;
    let growth: f64 = (skew + (rate - mean).abs() + 0.125) * elapsed;
    let tolerance: f64 = 32.0 * f64::EPSILON * phase.abs().max(1.0);
    assert!((elapsed * mean).abs() > tolerance);
    assert!((actual.nominal_phase_seconds() - phase).abs() <= tolerance);
    assert!(actual.phase_roundoff_seconds() >= new.phase_roundoff_seconds());
    assert!(actual.phase_roundoff_seconds() < 1.0 / 65_536.0);
    assert!((actual.added_growth_seconds() - growth).abs() <= 64.0 * f64::EPSILON * growth);
    assert!(actual.added_growth_upper_seconds() >= actual.added_growth_seconds());
    Ok(())
}

/// Try a missing model, a different earned round, a different instant
/// and a contradictory disposition at the same actual clock consumer.
/// # Errors
/// Preserve any failure to obtain or inspect a fresh isolated clock.
/// # Panics
/// No mismatch can retain the point or grant reuse, even on claimed Ready.
fn require_origin(
    value: FixtureSettledPrediction,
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

/// Seed genuine histories before supplying one inconsistent decision at
/// the record boundary. Neither projection nor six more receipts can undo it.
/// # Errors
/// Propagate setup, comparison and collection failures.
/// # Panics
/// Observe healthy use first and the same retained refusal on both sides
/// of downstream operations, including unchanged source epochs.
fn reject_join(
    value: FixtureSettledPrediction,
    readiness: FixtureReferenceReadiness,
    closing: MonotonicNs,
    model: Option<&FixtureConditionedFrequency>,
    workers: &'static Workers,
) -> Result<(), Failure> {
    let Workers { slots, claims } = workers;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let request: PassTrial = PassTrial::Ranked {
        preferred: 1,
        end: None,
        calculation: PassCalculation::Supported(FixtureOperatorFaultBudget::NoFaults),
    };
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    let next: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let later: Vec<Arc<HistoryMappingOwner>> = originals(&next);
    let reserved: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    leases.extend(next);
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &issuers,
        request,
        PassDecision::Compare(2),
        cutoff,
    );
    probe.frequency = true;
    run_refresh(
        &probe,
        RefreshTrial::Equal,
        leases,
        &later,
        (&slots[0], &claims[0]),
        None,
    )?;
    check_projection(&probe, Delivery::NotIssued)?;
    let permit: HistoryClockClosing<'_> = clock
        .closing()
        .map_err(|_: ProtectedHistoryError| -> Failure { Failure::Control })?;
    assert!(permit.unused());
    permit.record(
        FixtureTerminalFeedback::Settled {
            readiness,
            retirement: None,
            prediction: Some(Ok(value)),
        },
        closing,
        model,
    );
    let expected: FixtureTerminalFeedback = FixtureTerminalFeedback::Settled {
        readiness,
        retirement: None,
        prediction: Some(Err(FixtureFrequencyError::ValidationInvariant)),
    };
    assert_eq!(clock.terminal().as_deref(), Some(&expected));
    assert_eq!(
        clock.closing().err(),
        Some(ProtectedHistoryError::MappingWithdrawn)
    );
    check_projection(&probe, Delivery::Brief)?;
    next_collection(
        &probe,
        (&slots[1], &claims[1]),
        reserved,
        &clock,
        start,
        Delivery::Brief,
    )?;
    assert_eq!(clock.terminal().as_deref(), Some(&expected));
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
) -> Result<(), Failure> {
    let Workers { slots, claims } = workers;
    let (authority, positions): (SourcePolicyAuthority, Vec<SourceConfigurationSnapshot>) =
        operator_catalogue([44, 22])?;
    let clock: Arc<HistoryClock> = super::super::persistent_source::history_clock()?;
    let start: Instant = Instant::now();
    let cutoff: Instant = start
        .checked_add(super::super::WAIT)
        .ok_or(Failure::Deadline)?;
    let request: PassTrial = PassTrial::Ranked {
        preferred: 1,
        end: None,
        calculation: PassCalculation::Supported(FixtureOperatorFaultBudget::NoFaults),
    };
    let mut leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    let next: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let later: Vec<Arc<HistoryMappingOwner>> = originals(&next);
    let reserved: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, request)?;
    leases.extend(next);
    let mut probe: PassProbe<'_> = PassProbe::new(
        &authority,
        &positions,
        &issuers,
        request,
        PassDecision::Compare(2),
        cutoff,
    );
    probe.frequency = true;
    let committed: Cell<usize> = Cell::new(0);
    let outcome: Cell<Option<Check>> = Cell::new(None);
    let seed: OnceCell<ProtectedOperatorObservation> = OnceCell::new();
    let renewed: OnceCell<ProtectedOperatorObservation> = OnceCell::new();
    run_refresh(
        &probe,
        trial,
        leases,
        &later,
        (&slots[0], &claims[0]),
        Some(&|report: &ProtectedOperatorObservation,
               terminal: Option<FixtureTerminalReference<'_, '_>>|
         -> () {
            let prefix: usize = committed.get();
            assert!(clock.terminal().is_none());
            if prefix == 0 {
                assert!(seed.set(*report).is_ok());
            } else if prefix == 2 {
                assert!(renewed.set(*report).is_ok());
            }
            check_refresh_gates(&probe, &later, prefix, true);
            assert!(clock.in_use());
            assert_eq!(report.emission().is_some(), matches!(prefix, 0 | 2));
            assert_eq!(terminal.is_some(), prefix == 2);
            if let Some(input) = terminal {
                let result: Check =
                    issue(&probe, &later, &clock.reference, report, input, delivery);
                assert!(outcome.replace(Some(result)).is_none());
            }
            committed.set(prefix + 1);
        }),
    )?;
    if trial == RefreshTrial::RenewedWithdrawn {
        assert_eq!(committed.get(), 2);
        assert!(outcome.take().is_none());
    } else {
        assert_eq!(committed.get(), 3);
        let settled: Check = outcome.take().ok_or(Failure::Control)?;
        assert!(settled.is_ok(), "terminal settlement failed: {settled:?}");
        let initial: &ProtectedOperatorObservation = seed.get().ok_or(Failure::Control)?;
        let last: &ProtectedOperatorObservation = renewed.get().ok_or(Failure::Control)?;
        let recorded: Option<FixtureSettledPrediction> =
            observe_settlement(&clock, delivery, initial, last)
                .map_err(|_| -> Failure { Failure::Control })?;
        check_projection(&probe, delivery)?;
        next_collection(
            &probe,
            (&slots[1], &claims[1]),
            reserved,
            &clock,
            start,
            delivery,
        )?;
        assert_eq!(
            observe_settlement(&clock, delivery, initial, last)
                .map_err(|_| -> Failure { Failure::Control })?,
            recorded
        );
        if matches!(
            delivery,
            Delivery::NoEffect | Delivery::Corrected | Delivery::NotIssued
        ) {
            challenge_loan(&probe, (&slots[2], &claims[2]), &clock, start, delivery)?;
        }
        // Each invalid join has its own cutoff. Keep these trials outside the first one.
        if let Some(value) = recorded {
            require_origin(value, initial, last)?;
        }
    }
    Ok(())
}

/// Block the original clock when the first operator reported an authenticated
/// absence. Losing that clock must not turn into a numerical shortage or a
/// successful two-operator estimate. Earlier admissions remain historical.
/// # Errors
/// Propagate failures obtaining real controlled receipts and preparing the pass.
/// # Panics
/// Require the selected edge, exact refusal, retained history and full cleanup.
fn blocked_chart(
    edge: CatalogueRead,
    owners: (&'static WorkerSlot, &'static ProcessAdmission),
) -> Result<(), Failure> {
    use super::{MissingStamp, OpeningRequest, assert_quorum, check_pass_jobs};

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
        missing: Some(MissingStamp::Receive),
        request: OpeningRequest::Ranked(PassCalculation::Pulses),
    };
    let leases: Vec<Option<HistoryMappingLease>> =
        pass_leases(&positions, &clock, start..cutoff, trial)?;
    let issuers: Vec<Arc<HistoryMappingOwner>> = originals(&leases);
    let (decision, minimum): (PassDecision, u8) = match edge {
        CatalogueRead::Projection => (PassDecision::Insufficient(3), 3),
        CatalogueRead::Closing => (PassDecision::Compare(2), 2),
    };
    let probe: PassProbe<'_> =
        PassProbe::new(&authority, &positions, &issuers, trial, decision, cutoff);
    let held: Cell<Option<HistoryClockClosing<'_>>> = Cell::new(None);
    let block = || -> () {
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
            if edge == read {
                block();
            }
            at
        },
        &mut |_: Option<&FixtureConditionedCombination>,
              _: Option<&FixtureOperatorSupport>|
         -> () {
            assert_eq!(edge, CatalogueRead::Closing);
            block();
        },
    )?;
    assert!(held.take().is_some());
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
    for issuer in &issuers {
        assert_eq!(Arc::strong_count(issuer), 1);
        assert!(!issuer.gate_is_held());
    }
    assert!(
        clock
            .closing()
            .is_ok_and(|closing: HistoryClockClosing<'_>| closing.unused())
    );
    Ok(())
}

/// Refuse a busy clock before deriving the population and after staging.
/// # Errors
/// Preserve setup and collection failures from either independent pass.
#[test]
fn history_worker_requires_available_chart() -> Result<(), Failure> {
    static OWNERS: Workers = Workers::new();
    let Workers { slots, claims } = &OWNERS;
    blocked_chart(CatalogueRead::Projection, (&slots[0], &claims[0]))?;
    blocked_chart(CatalogueRead::Closing, (&slots[1], &claims[1]))
}
